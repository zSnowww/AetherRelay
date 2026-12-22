//! Native desktop keymapper session runtime: manages the dedicated scrcpy
//! control server (`video=false control=true`), touch injection writer thread,
//! high-frequency camera loop, and active evdev capture.

use crate::errors;
use crate::mapper::{
    evdev::{self, RawInputEvent},
    profile::{BindingKind, MacroStep, MapperProfile, DEFAULT_BALLISTIC_CURVE},
    protocol::{encode_inject_touch_event, PointerAllocator, TouchQueue, ACTION_DOWN, ACTION_MOVE, ACTION_UP},
};
use crate::tools::{hidden_command, resolve_tool};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    io::{Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicI32, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{path::BaseDirectory, AppHandle, Manager};

const REMOTE_SERVER_PATH: &str = "/data/local/tmp/aether-scrcpy-server.jar";

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeMapperStatus {
    pub(crate) running: bool,
    pub(crate) serial: Option<String>,
    pub(crate) profile_id: Option<String>,
    pub(crate) profile_name: Option<String>,
    pub(crate) screen_width: u16,
    pub(crate) screen_height: u16,
    pub(crate) poll_hz: u32,
    pub(crate) evdev_available: bool,
    pub(crate) readable_input_devices: usize,
    pub(crate) permission_hint: Option<String>,
    pub(crate) miui_input_warning: bool,
    pub(crate) aim_locked: bool,
    pub(crate) subpixel_scale: i32,
}

pub(crate) fn apply_ballistic_curve(delta: f32, curve: &[f32; 12]) -> f32 {
    let mag = delta.abs();
    if mag < 0.001 {
        return 0.0;
    }
    // Map magnitude 1..24 raw counts smoothly across 12 curve segments.
    let norm = ((mag - 1.0) / 23.0).clamp(0.0, 1.0) * 11.0;
    let idx = norm.floor() as usize;
    let frac = norm - idx as f32;
    let mult = if idx >= 11 {
        curve[11]
    } else {
        curve[idx] + (curve[idx + 1] - curve[idx]) * frac
    };
    delta * mult
}

fn spawn_macro_runner(
    steps: Vec<MacroStep>,
    screen_w: u16,
    screen_h: u16,
    subpixel_scale: i32,
    q: Arc<TouchQueue>,
    aim_locked: Arc<AtomicBool>,
) {
    thread::spawn(move || {
        const MACRO_POINTER_ID: u64 = 14;
        let mut last_x = screen_w as f32 * 0.5;
        let mut last_y = screen_h as f32 * 0.5;
        for step in steps {
            match step.op.to_ascii_lowercase().as_str() {
                "tap" => {
                    let px = step.x.unwrap_or(0.5) * screen_w as f32;
                    let py = step.y.unwrap_or(0.5) * screen_h as f32;
                    q.push(encode_inject_touch_event(ACTION_DOWN, MACRO_POINTER_ID, px, py, screen_w, screen_h, subpixel_scale));
                    thread::sleep(Duration::from_millis(step.wait_ms.unwrap_or(30) as u64));
                    q.push(encode_inject_touch_event(ACTION_UP, MACRO_POINTER_ID, px, py, screen_w, screen_h, subpixel_scale));
                    last_x = px;
                    last_y = py;
                }
                "down" => {
                    let px = step.x.unwrap_or(0.5) * screen_w as f32;
                    let py = step.y.unwrap_or(0.5) * screen_h as f32;
                    q.push(encode_inject_touch_event(ACTION_DOWN, MACRO_POINTER_ID, px, py, screen_w, screen_h, subpixel_scale));
                    last_x = px;
                    last_y = py;
                }
                "move" => {
                    let px = step.x.unwrap_or(0.5) * screen_w as f32;
                    let py = step.y.unwrap_or(0.5) * screen_h as f32;
                    q.push(encode_inject_touch_event(ACTION_MOVE, MACRO_POINTER_ID, px, py, screen_w, screen_h, subpixel_scale));
                    last_x = px;
                    last_y = py;
                }
                "up" => {
                    q.push(encode_inject_touch_event(ACTION_UP, MACRO_POINTER_ID, last_x, last_y, screen_w, screen_h, subpixel_scale));
                }
                "wait" => {
                    thread::sleep(Duration::from_millis(step.wait_ms.unwrap_or(50) as u64));
                }
                "lockmouse" => aim_locked.store(true, Ordering::Relaxed),
                "unlockmouse" => aim_locked.store(false, Ordering::Relaxed),
                _ => {}
            }
        }
    });
}

pub(crate) struct RunningMapper {
    pub(crate) serial: String,
    pub(crate) profile_id: String,
    pub(crate) profile_name: String,
    pub(crate) screen_w: u16,
    pub(crate) screen_h: u16,
    pub(crate) poll_hz: u32,
    pub(crate) local_port: u16,
    pub(crate) subpixel_scale: i32,
    pub(crate) stop: Arc<AtomicBool>,
    pub(crate) aim_locked: Arc<AtomicBool>,
    pub(crate) queue: Arc<TouchQueue>,
    pub(crate) server_child: Child,
    pub(crate) adb_path: PathBuf,
}

impl RunningMapper {
    pub(crate) fn shutdown(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.queue.close();
        let _ = self.server_child.kill();
        let _ = self.server_child.wait();
        let _ = hidden_command(&self.adb_path)
            .args([
                "-s",
                &self.serial,
                "forward",
                "--remove",
                &format!("tcp:{}", self.local_port),
            ])
            .output();
    }
}

#[derive(Default)]
pub(crate) struct NativeMapperState(pub(crate) Mutex<Option<RunningMapper>>);

/// Resolves the scrcpy server JAR and its sub-pixel coordinate scale (`16` for
/// a custom `scrcpy-server-mapper` build, `1` for stock `scrcpy-server`).
fn resolve_scrcpy_server(app: &AppHandle) -> Option<(PathBuf, i32)> {
    if let Ok(custom) = app
        .path()
        .resolve("tools/scrcpy-server-mapper", BaseDirectory::Resource)
    {
        if custom.is_file() {
            return Some((custom, 16));
        }
    }
    let dev_custom = PathBuf::from("src-tauri/tools/scrcpy-server-mapper");
    if dev_custom.is_file() {
        return Some((dev_custom, 16));
    }
    if let Ok(bundled) = app
        .path()
        .resolve("tools/scrcpy-server", BaseDirectory::Resource)
    {
        if bundled.is_file() {
            return Some((bundled, 1));
        }
    }
    for path in [
        "src-tauri/tools/scrcpy-server",
        "/usr/share/scrcpy/scrcpy-server",
        "/usr/local/share/scrcpy/scrcpy-server",
    ] {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Some((p, 1));
        }
    }
    None
}

fn scrcpy_server_version(scrcpy: &Path) -> String {
    hidden_command(scrcpy)
        .arg("--version")
        .output()
        .ok()
        .and_then(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .map(str::to_string)
        })
        .unwrap_or_else(|| "5.0.1".into())
}

fn query_screen_size(adb: &Path, serial: &str) -> (u16, u16) {
    let out = hidden_command(adb)
        .args(["-s", serial, "shell", "wm", "size"])
        .output();
    if let Ok(out) = out {
        let text = String::from_utf8_lossy(&out.stdout);
        // Prefer Override size if set, otherwise Physical size.
        let line = text
            .lines()
            .find(|l| l.contains("Override size:"))
            .or_else(|| text.lines().find(|l| l.contains("Physical size:")));
        if let Some(line) = line {
            if let Some(dim) = line.split(':').next_back() {
                if let Some((w, h)) = dim.trim().split_once('x') {
                    if let (Ok(w), Ok(h)) = (w.trim().parse::<u16>(), h.trim().parse::<u16>()) {
                        // In landscape games, width >= height.
                        return if w >= h { (w, h) } else { (h, w) };
                    }
                }
            }
        }
    }
    (2400, 1080)
}

pub(crate) fn check_miui_adb_input_warning(adb: &Path, serial: &str) -> bool {
    let brand_out = hidden_command(adb)
        .args(["-s", serial, "shell", "getprop", "ro.miui.ui.version.name"])
        .output();
    let is_miui = brand_out
        .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(false);
    if !is_miui {
        return false;
    }
    let perm_out = hidden_command(adb)
        .args([
            "-s",
            serial,
            "shell",
            "getprop",
            "persist.security.adbinput",
        ])
        .output();
    perm_out
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() != "1")
        .unwrap_or(false)
}

pub(crate) fn status_snapshot(
    serial: Option<&str>,
    state: &NativeMapperState,
    app: &AppHandle,
) -> NativeMapperStatus {
    let ev = evdev::check_evdev_access();
    let miui_warning = match (serial.filter(|s| !s.trim().is_empty()), resolve_tool("adb", app)) {
        (Some(s), Some(adb)) => check_miui_adb_input_warning(&adb, s),
        _ => false,
    };

    if let Ok(guard) = state.0.lock() {
        if let Some(ref running) = *guard {
            return NativeMapperStatus {
                running: true,
                serial: Some(running.serial.clone()),
                profile_id: Some(running.profile_id.clone()),
                profile_name: Some(running.profile_name.clone()),
                screen_width: running.screen_w,
                screen_height: running.screen_h,
                poll_hz: running.poll_hz,
                evdev_available: ev.available,
                readable_input_devices: ev.readable_devices,
                permission_hint: ev.permission_hint,
                miui_input_warning: miui_warning,
                aim_locked: running.aim_locked.load(Ordering::Relaxed),
                subpixel_scale: running.subpixel_scale,
            };
        }
    }

    let detected_scale = resolve_scrcpy_server(app).map(|(_, s)| s).unwrap_or(1);
    NativeMapperStatus {
        running: false,
        serial: serial.map(str::to_string),
        profile_id: None,
        profile_name: None,
        screen_width: 0,
        screen_height: 0,
        poll_hz: 0,
        evdev_available: ev.available,
        readable_input_devices: ev.readable_devices,
        permission_hint: ev.permission_hint,
        miui_input_warning: miui_warning,
        aim_locked: false,
        subpixel_scale: detected_scale,
    }
}

pub(crate) fn start_session(
    serial: String,
    profile: MapperProfile,
    grab_input: bool,
    state: &NativeMapperState,
    app: &AppHandle,
) -> Result<NativeMapperStatus, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let ev = evdev::check_evdev_access();
    if !ev.available {
        return Err(errors::detail(
            errors::MAPPER_FAILED,
            ev.permission_hint.unwrap_or_else(|| "evdev unavailable".into()),
        ));
    }

    let adb = resolve_tool("adb", app).ok_or(errors::ADB_MISSING)?;
    let scrcpy = resolve_tool("scrcpy", app).ok_or(errors::SCRCPY_MISSING)?;
    let (server_jar, subpixel_scale) = resolve_scrcpy_server(app)
        .ok_or_else(|| errors::detail(errors::MAPPER_FAILED, "scrcpy-server not found"))?;
    let server_version = scrcpy_server_version(&scrcpy);
    let (screen_w, screen_h) = query_screen_size(&adb, &serial);

    // Stop any previous native mapper session cleanly.
    if let Ok(mut guard) = state.0.lock() {
        if let Some(mut old) = guard.take() {
            old.shutdown();
        }
    }

    // Push scrcpy-server to device.
    let push = hidden_command(&adb)
        .args([
            "-s",
            &serial,
            "push",
            server_jar.to_string_lossy().as_ref(),
            REMOTE_SERVER_PATH,
        ])
        .output()
        .map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?;
    if !push.status.success() {
        return Err(errors::detail(errors::MAPPER_FAILED, "Failed to push scrcpy-server"));
    }

    let scid = format!("{:08x}", (std::process::id() ^ 0x5a5a_1234) & 0x7fff_ffff);
    let fwd = hidden_command(&adb)
        .args([
            "-s",
            &serial,
            "forward",
            "tcp:0",
            &format!("localabstract:scrcpy_{scid}"),
        ])
        .output()
        .map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?;
    let local_port: u16 = String::from_utf8_lossy(&fwd.stdout)
        .trim()
        .parse()
        .map_err(|_| errors::detail(errors::MAPPER_FAILED, "Failed to parse adb forward port"))?;

    let pf_arg = if subpixel_scale == 16 { " pf=16" } else { "" };
    let server_cmd = format!(
        "CLASSPATH={REMOTE_SERVER_PATH} app_process / com.genymobile.scrcpy.Server {server_version} scid={scid} video=false audio=false control=true send_device_meta=false send_dummy_byte=true cleanup=false{pf_arg}"
    );
    let mut server_child = hidden_command(&adb)
        .args(["-s", &serial, "shell", &server_cmd])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?;

    // Connect TCP control socket with retries while app_process boots.
    let mut stream = None;
    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
        if let Ok(mut s) = TcpStream::connect(("127.0.0.1", local_port)) {
            let _ = s.set_nodelay(true);
            let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
            let mut dummy = [0u8; 1];
            if s.read_exact(&mut dummy).is_ok() {
                stream = Some(s);
                break;
            }
        }
        thread::sleep(Duration::from_millis(80));
    }

    let Some(mut tcp) = stream else {
        let _ = server_child.kill();
        let _ = server_child.wait();
        let _ = hidden_command(&adb)
            .args(["-s", &serial, "forward", "--remove", &format!("tcp:{local_port}")])
            .output();
        return Err(errors::detail(
            errors::MAPPER_FAILED,
            "Timed out connecting to scrcpy control socket",
        ));
    };

    let stop = Arc::new(AtomicBool::new(false));
    let aim_locked = Arc::new(AtomicBool::new(false));
    let queue = Arc::new(TouchQueue::default());
    let pending_dx = Arc::new(AtomicI32::new(0));
    let pending_dy = Arc::new(AtomicI32::new(0));

    // Writer thread drains TouchQueue over TCP_NODELAY socket.
    let q_writer = queue.clone();
    thread::spawn(move || {
        while let Some(pkt) = q_writer.pop_blocking() {
            if tcp.write_all(&pkt.bytes).is_err() {
                break;
            }
        }
    });

    // High-frequency aim camera thread (125 / 250 / 500 / 1000 Hz).
    if let Some(aim) = profile.bindings.iter().find(|b| b.kind == BindingKind::Aim).cloned() {
        let stop_cam = stop.clone();
        let lock_cam = aim_locked.clone();
        let q_cam = queue.clone();
        let dx_cam = pending_dx.clone();
        let dy_cam = pending_dy.clone();
        let sens_x = profile.sensitivity_x;
        let sens_y = profile.sensitivity_y;
        let curve = profile.ballistic_curve.unwrap_or(DEFAULT_BALLISTIC_CURVE);
        let poll_hz = profile.poll_hz.clamp(125, 1000);
        let period_ns = (1_000_000_000u64 / poll_hz as u64) as i64;

        thread::spawn(move || {
            #[cfg(target_os = "linux")]
            let mut deadline = {
                unsafe {
                    libc::prctl(libc::PR_SET_TIMERSLACK, 1 as libc::c_ulong);
                }
                let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
                unsafe {
                    libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts);
                }
                ts
            };

            let anchor_x = aim.x * screen_w as f32;
            let anchor_y = aim.y * screen_h as f32;
            let max_offset = aim.radius.unwrap_or(0.22) * screen_h as f32;
            let mut cur_x = anchor_x;
            let mut cur_y = anchor_y;
            let mut active = false;
            const AIM_POINTER_ID: u64 = 15;

            while !stop_cam.load(Ordering::Relaxed) {
                let locked = lock_cam.load(Ordering::Relaxed);
                let dx = dx_cam.swap(0, Ordering::Relaxed);
                let dy = dy_cam.swap(0, Ordering::Relaxed);

                if locked && !active {
                    cur_x = anchor_x;
                    cur_y = anchor_y;
                    q_cam.push(encode_inject_touch_event(ACTION_DOWN, AIM_POINTER_ID, cur_x, cur_y, screen_w, screen_h, subpixel_scale));
                    active = true;
                } else if !locked && active {
                    q_cam.push(encode_inject_touch_event(ACTION_UP, AIM_POINTER_ID, cur_x, cur_y, screen_w, screen_h, subpixel_scale));
                    active = false;
                } else if locked && active && (dx != 0 || dy != 0) {
                    cur_x += apply_ballistic_curve(dx as f32, &curve) * sens_x;
                    cur_y += apply_ballistic_curve(dy as f32, &curve) * sens_y;
                    if (cur_x - anchor_x).abs() > max_offset || (cur_y - anchor_y).abs() > max_offset {
                        q_cam.push(encode_inject_touch_event(ACTION_UP, AIM_POINTER_ID, cur_x, cur_y, screen_w, screen_h, subpixel_scale));
                        cur_x = anchor_x;
                        cur_y = anchor_y;
                        q_cam.push(encode_inject_touch_event(ACTION_DOWN, AIM_POINTER_ID, cur_x, cur_y, screen_w, screen_h, subpixel_scale));
                    } else {
                        q_cam.push(encode_inject_touch_event(ACTION_MOVE, AIM_POINTER_ID, cur_x, cur_y, screen_w, screen_h, subpixel_scale));
                    }
                }

                #[cfg(target_os = "linux")]
                evdev::sleep_interval_precise(&mut deadline, period_ns);
                #[cfg(not(target_os = "linux"))]
                thread::sleep(Duration::from_nanos(period_ns as u64));
            }
            if active {
                q_cam.push(encode_inject_touch_event(ACTION_UP, AIM_POINTER_ID, cur_x, cur_y, screen_w, screen_h, subpixel_scale));
            }
        });
    }

    // Raw evdev input thread.
    let stop_in = stop.clone();
    let lock_in = aim_locked.clone();
    let q_in = queue.clone();
    let dx_in = pending_dx;
    let dy_in = pending_dy;
    let bindings = profile.bindings.clone();

    thread::spawn(move || {
        let mut allocator = PointerAllocator::default();
        let mut active_keys: HashMap<String, u64> = HashMap::new();
        let mut joy_keys_down: HashSet<String> = HashSet::new();
        let mut joy_pointer: Option<u64> = None;

        let joystick = bindings.iter().find(|b| b.kind == BindingKind::Joystick).cloned();
        let aim_key = bindings
            .iter()
            .find(|b| b.kind == BindingKind::Aim)
            .map(|b| b.key.clone());

        let _ = evdev::run_evdev_loop(stop_in, grab_input, |event| match event {
            RawInputEvent::MouseMove { dx, dy } => {
                if lock_in.load(Ordering::Relaxed) {
                    if dx != 0 {
                        dx_in.fetch_add(dx, Ordering::Relaxed);
                    }
                    if dy != 0 {
                        dy_in.fetch_add(dy, Ordering::Relaxed);
                    }
                }
            }
            RawInputEvent::Key { key, pressed } => {
                let now = Instant::now();
                if aim_key.as_deref() == Some(key.as_str()) && pressed {
                    let prev = lock_in.load(Ordering::Relaxed);
                    lock_in.store(!prev, Ordering::Relaxed);
                    return;
                }

                // Handle WASD joystick bindings.
                if let Some(ref joy) = joystick {
                    let is_dir = [
                        joy.key_up.as_deref(),
                        joy.key_down.as_deref(),
                        joy.key_left.as_deref(),
                        joy.key_right.as_deref(),
                    ]
                    .contains(&Some(key.as_str()));
                    if is_dir {
                        if pressed {
                            joy_keys_down.insert(key.clone());
                        } else {
                            joy_keys_down.remove(&key);
                        }
                        let mut vx = 0.0f32;
                        let mut vy = 0.0f32;
                        if joy.key_left.as_deref().is_some_and(|k| joy_keys_down.contains(k)) { vx -= 1.0; }
                        if joy.key_right.as_deref().is_some_and(|k| joy_keys_down.contains(k)) { vx += 1.0; }
                        if joy.key_up.as_deref().is_some_and(|k| joy_keys_down.contains(k)) { vy -= 1.0; }
                        if joy.key_down.as_deref().is_some_and(|k| joy_keys_down.contains(k)) { vy += 1.0; }

                        let cx = joy.x * screen_w as f32;
                        let cy = joy.y * screen_h as f32;
                        let r = joy.radius.unwrap_or(0.09) * screen_h as f32;

                        if vx == 0.0 && vy == 0.0 {
                            if let Some(pid) = joy_pointer.take() {
                                q_in.push(encode_inject_touch_event(ACTION_UP, pid, cx, cy, screen_w, screen_h, 1));
                                allocator.release(pid, now);
                            }
                        } else {
                            let len = (vx * vx + vy * vy).sqrt();
                            let tx = cx + (vx / len) * r;
                            let ty = cy + (vy / len) * r;
                            if let Some(pid) = joy_pointer {
                                q_in.push(encode_inject_touch_event(ACTION_MOVE, pid, tx, ty, screen_w, screen_h, 1));
                            } else if let Some(pid) = allocator.acquire(now) {
                                joy_pointer = Some(pid);
                                q_in.push(encode_inject_touch_event(ACTION_DOWN, pid, cx, cy, screen_w, screen_h, 1));
                                q_in.push(encode_inject_touch_event(ACTION_MOVE, pid, tx, ty, screen_w, screen_h, 1));
                            }
                        }
                        return;
                    }
                }

                // Handle Tap / Hold / Repeat / Swipe bindings.
                for b in &bindings {
                    if b.key != key || matches!(b.kind, BindingKind::Joystick | BindingKind::Aim) {
                        continue;
                    }
                    let px = b.x * screen_w as f32;
                    let py = b.y * screen_h as f32;
                    if pressed {
                        if b.kind == BindingKind::Script {
                            if let Some(steps) = b.macro_steps.clone() {
                                spawn_macro_runner(steps, screen_w, screen_h, subpixel_scale, q_in.clone(), lock_in.clone());
                            }
                            continue;
                        }
                        if b.kind == BindingKind::Zoom {
                            let r = b.radius.unwrap_or(0.08) * screen_h as f32;
                            if let (Some(p1), Some(p2)) = (allocator.acquire(now), allocator.acquire(now)) {
                                q_in.push(encode_inject_touch_event(ACTION_DOWN, p1, px - r * 0.3, py, screen_w, screen_h, subpixel_scale));
                                q_in.push(encode_inject_touch_event(ACTION_DOWN, p2, px + r * 0.3, py, screen_w, screen_h, subpixel_scale));
                                q_in.push(encode_inject_touch_event(ACTION_MOVE, p1, px - r, py, screen_w, screen_h, subpixel_scale));
                                q_in.push(encode_inject_touch_event(ACTION_MOVE, p2, px + r, py, screen_w, screen_h, subpixel_scale));
                                q_in.push(encode_inject_touch_event(ACTION_UP, p1, px - r, py, screen_w, screen_h, subpixel_scale));
                                q_in.push(encode_inject_touch_event(ACTION_UP, p2, px + r, py, screen_w, screen_h, subpixel_scale));
                                allocator.release(p1, now);
                                allocator.release(p2, now);
                            }
                            continue;
                        }
                        if active_keys.contains_key(&b.id) {
                            continue;
                        }
                        if let Some(pid) = allocator.acquire(now) {
                            q_in.push(encode_inject_touch_event(ACTION_DOWN, pid, px, py, screen_w, screen_h, subpixel_scale));
                            if matches!(b.kind, BindingKind::Swipe | BindingKind::Rotate) {
                                let tx = b.x2.unwrap_or(b.x + 0.08) * screen_w as f32;
                                let ty = b.y2.unwrap_or(b.y) * screen_h as f32;
                                q_in.push(encode_inject_touch_event(ACTION_MOVE, pid, tx, ty, screen_w, screen_h, subpixel_scale));
                                q_in.push(encode_inject_touch_event(ACTION_UP, pid, tx, ty, screen_w, screen_h, subpixel_scale));
                                allocator.release(pid, now);
                            } else {
                                active_keys.insert(b.id.clone(), pid);
                            }
                        }
                    } else if let Some(pid) = active_keys.remove(&b.id) {
                        q_in.push(encode_inject_touch_event(ACTION_UP, pid, px, py, screen_w, screen_h, subpixel_scale));
                        allocator.release(pid, now);
                    }
                }
            }
        });

        // Release every lingering pointer on exit.
        for pid in allocator.active_ids() {
            q_in.push(encode_inject_touch_event(ACTION_UP, pid, 0.0, 0.0, screen_w, screen_h, 1));
        }
    });

    if let Ok(mut guard) = state.0.lock() {
        *guard = Some(RunningMapper {
            serial: serial.clone(),
            profile_id: profile.id,
            profile_name: profile.name,
            screen_w,
            screen_h,
            poll_hz: profile.poll_hz,
            local_port,
            subpixel_scale,
            stop,
            aim_locked,
            queue,
            server_child,
            adb_path: adb,
        });
    }

    Ok(status_snapshot(Some(&serial), state, app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ballistic_curve_scales_slow_and_fast_deltas() {
        let slow = apply_ballistic_curve(1.0, &DEFAULT_BALLISTIC_CURVE);
        let fast = apply_ballistic_curve(24.0, &DEFAULT_BALLISTIC_CURVE);
        assert!(slow > 0.0 && slow < 1.0);
        assert!(fast > 24.0);
        assert_eq!(apply_ballistic_curve(-24.0, &DEFAULT_BALLISTIC_CURVE), -fast);
    }
}
