//! scrcpy process management: start, stop, FPS telemetry, dual-pipe log capture.

use crate::diagnostics::{start_telemetry_worker, DiagnosticsState, SessionTracker};
use crate::errors;
use crate::keymapper::{find_target_by_name_or_auto, FALLBACK_MAPPER_PACKAGE};
use crate::tools::{hidden_command, resolve_tool};
use crate::types::{
    MirrorOptions, MirrorState, ScrcpyLogEntry, ScrcpyLogLevel, ScrcpyLogSource, VideoEncoderInfo,
};
use std::{
    collections::VecDeque,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tauri::{path::BaseDirectory, AppHandle, Manager, State};

// ── State types ───────────────────────────────────────────────────────────────

pub(crate) struct RunningMirror {
    pub(crate) child: Child,
    pub(crate) input_child: Option<Child>,
    pub(crate) serial: String,
}

#[derive(Default)]
pub(crate) struct MirrorProcess(pub(crate) Mutex<Option<RunningMirror>>);

pub(crate) struct TelemetryInner {
    pub(crate) fps: Option<u32>,
    pub(crate) fps_samples: VecDeque<u32>,
    pub(crate) skipped_frames: u32,
    pub(crate) logs: VecDeque<ScrcpyLogEntry>,
    pub(crate) warning_count: u32,
    pub(crate) observed_dropped_frames: Option<u32>,
}

impl Default for TelemetryInner {
    fn default() -> Self {
        Self {
            fps: None,
            fps_samples: VecDeque::with_capacity(600),
            skipped_frames: 0,
            logs: VecDeque::with_capacity(500),
            warning_count: 0,
            observed_dropped_frames: None,
        }
    }
}

pub(crate) fn fps_percentiles(samples: &VecDeque<u32>) -> (Option<u32>, Option<u32>) {
    if samples.len() < 2 {
        return (None, None);
    }
    let mut sorted: Vec<u32> = samples.iter().copied().collect();
    sorted.sort_unstable();
    let last = (sorted.len() - 1) as f64;
    let p1 = sorted[(last * 0.01).floor() as usize];
    let p5 = sorted[(last * 0.05).floor() as usize];
    (Some(p1), Some(p5))
}

pub(crate) struct MirrorTelemetry(pub(crate) Arc<Mutex<TelemetryInner>>);

impl Default for MirrorTelemetry {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(TelemetryInner::default())))
    }
}

// ── Line Parsing ──────────────────────────────────────────────────────────────

pub(crate) fn fps_and_skips_from_line(line: &str) -> Option<(u32, u32)> {
    let lower = line.to_ascii_lowercase();
    let index = lower.find(" fps")?;
    let fps = line[..index].split_whitespace().last()?.parse::<u32>().ok()?;
    let skipped = lower[index + 4..]
        .split_once("(+")
        .and_then(|(_, rest)| rest.split_whitespace().next())
        .and_then(|num| num.parse::<u32>().ok())
        .unwrap_or(0);
    Some((fps, skipped))
}

#[cfg(test)]
pub(crate) fn fps_from_line(line: &str) -> Option<u32> {
    fps_and_skips_from_line(line).map(|(fps, _)| fps)
}

fn normalize_input_mode(mode: Option<&str>) -> &'static str {
    match mode.map(str::trim) {
        Some("sdk") => "sdk",
        Some("aoa") => "aoa",
        Some("disabled") => "disabled",
        _ => "uhid",
    }
}

pub(crate) fn parse_video_encoders(output: &str) -> Vec<VideoEncoderInfo> {
    let mut encoders = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("--video-codec=") else {
            continue;
        };
        let Some((codec, after_codec)) = rest.split_once("--video-encoder=") else {
            continue;
        };
        let codec = codec.trim().to_string();
        let name = after_codec
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if codec.is_empty() || name.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let hardware = if lower.contains("(hw)") {
            Some(true)
        } else if lower.contains("(sw)") {
            Some(false)
        } else {
            None
        };
        encoders.push(VideoEncoderInfo {
            codec,
            name,
            hardware,
        });
    }
    encoders
}

#[tauri::command(async)]
pub(crate) fn list_video_encoders(
    serial: String,
    app: AppHandle,
) -> Result<Vec<VideoEncoderInfo>, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let scrcpy = resolve_tool("scrcpy", &app).ok_or(errors::SCRCPY_MISSING)?;
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let mut command = hidden_command(&scrcpy);
    command.args(["--serial", &serial, "--list-encoders"]);
    command.env("ADB", &adb);
    #[cfg(not(windows))]
    if let Ok(server) = app
        .path()
        .resolve("tools/scrcpy-server", BaseDirectory::Resource)
    {
        if server.is_file() {
            command.env("SCRCPY_SERVER_PATH", server);
        }
    }
    let output = command
        .output()
        .map_err(|e| errors::detail(errors::ADB_FAILED, e))?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(parse_video_encoders(&combined))
}

#[cfg(unix)]
fn resolve_stdbuf() -> Option<PathBuf> {
    let candidate = PathBuf::from("/usr/bin/stdbuf");
    if candidate.is_file() {
        return Some(candidate);
    }
    let path_var = std::env::var_os("PATH")?;
    std::env::split_paths(&path_var)
        .map(|dir| dir.join("stdbuf"))
        .find(|path| path.is_file())
}

fn stop_child_gracefully(child: &mut Child) -> Result<(), std::io::Error> {
    #[cfg(unix)]
    {
        let pid = child.id() as libc::pid_t;
        // SIGTERM lets scrcpy restore phone screen power, stay-awake and UHID cleanly.
        unsafe {
            libc::kill(pid, libc::SIGTERM);
        }
        let deadline = Instant::now() + Duration::from_millis(800);
        while Instant::now() < deadline {
            if child.try_wait()?.is_some() {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Ok(())
}

#[cfg(windows)]
fn attach_kill_on_close_job(child: &Child) {
    use std::os::windows::io::AsRawHandle;
    #[repr(C)]
    struct BasicLimitInfo {
        per_process_user_time_limit: i64,
        per_job_user_time_limit: i64,
        limit_flags: u32,
        minimum_working_set_size: usize,
        maximum_working_set_size: usize,
        active_process_limit: u32,
        affinity: usize,
        priority_class: u32,
        scheduling_class: u32,
    }
    #[repr(C)]
    struct IoCounters {
        _fields: [u64; 6],
    }
    #[repr(C)]
    struct ExtendedLimitInfo {
        basic: BasicLimitInfo,
        io: IoCounters,
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }
    const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
    const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;
    extern "system" {
        fn CreateJobObjectW(attrs: *const core::ffi::c_void, name: *const u16) -> isize;
        fn SetInformationJobObject(
            job: isize,
            class: i32,
            info: *const core::ffi::c_void,
            len: u32,
        ) -> i32;
        fn AssignProcessToJobObject(job: isize, process: isize) -> i32;
    }
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job != 0 {
            let mut info: ExtendedLimitInfo = std::mem::zeroed();
            info.basic.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job,
                JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                &info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<ExtendedLimitInfo>() as u32,
            );
            AssignProcessToJobObject(job, child.as_raw_handle() as isize);
            // Intentionally keep the job handle open for the app's lifetime so the
            // OS closes it and terminates scrcpy if aether-relay exits unexpectedly.
        }
    }
}

pub(crate) fn stop_mirror_on_exit(app: &AppHandle) {
    if let Some(process) = app.try_state::<MirrorProcess>() {
        if let Ok(mut guard) = process.0.lock() {
            if let Some(mut running) = guard.take() {
                if let Some(mut ic) = running.input_child.take() {
                    let _ = stop_child_gracefully(&mut ic);
                }
                let _ = stop_child_gracefully(&mut running.child);
            }
        }
    }
}

pub(crate) fn parse_log_line(line: &str) -> (ScrcpyLogSource, ScrcpyLogLevel, String) {
    let source = if line.starts_with("[server]") {
        ScrcpyLogSource::Server
    } else {
        ScrcpyLogSource::Client
    };

    let upper = line.to_uppercase();
    let level = if upper.contains("ERROR") || upper.contains("ERR:") || upper.contains("FATAL") {
        ScrcpyLogLevel::Error
    } else if upper.contains("WARN") {
        ScrcpyLogLevel::Warn
    } else if upper.contains("DEBUG") || upper.contains("VERBOSE") {
        ScrcpyLogLevel::Debug
    } else {
        ScrcpyLogLevel::Info
    };

    (source, level, line.to_string())
}

pub(crate) fn parse_scrcpy_stream_line(
    line: &str,
    elapsed_ms: u64,
    tracker: &SessionTracker,
    telemetry: &Arc<Mutex<TelemetryInner>>,
) {
    let (source, level, msg) = parse_log_line(line);

    // 1. Capture FPS and skipped frame suffix from print-fps lines
    if let Some((fps_val, skipped)) = fps_and_skips_from_line(line) {
        if let Ok(mut current) = telemetry.lock() {
            current.fps = Some(fps_val);
            if current.fps_samples.len() >= 600 {
                current.fps_samples.pop_front();
            }
            current.fps_samples.push_back(fps_val);
            current.skipped_frames = current.skipped_frames.saturating_add(skipped);
        }
    }

    // 2. Capture scrcpy version banner
    if line.starts_with("scrcpy ") {
        if let Ok(mut v) = tracker.scrcpy_version.lock() {
            *v = Some(line.to_string());
        }
    }

    // 3. Capture encoder (check from both stdout and stderr)
    let lower = line.to_lowercase();
    if line.contains("Creating encoder by name:")
        || line.contains("--video-encoder=")
        || line.contains("Encoder:")
        || lower.contains("video encoder:")
    {
        if let Some(enc) = line
            .split('\'')
            .nth(1)
            .or_else(|| line.split(':').next_back())
            .or_else(|| line.split('=').nth(1))
        {
            let clean = enc.split_whitespace().next().unwrap_or(enc.trim());
            if !clean.is_empty() && !clean.contains("INFO") && !clean.contains("DEBUG") {
                if let Ok(mut p) = tracker.pipeline.lock() {
                    p.encoder = Some(clean.to_string());
                }
            }
        }
    }

    // 4. Capture decoder
    if line.contains("Using decoder")
        || line.contains("Decoder:")
        || lower.contains("video decoder:")
    {
        if let Ok(mut p) = tracker.pipeline.lock() {
            p.decoder = Some(line.trim().to_string());
            p.hardware_decoding = Some(!lower.contains("software"));
        }
    }

    // scrcpy 5+: "INFO: Video decoding: vaapi" (or d3d11va, videotoolbox, software)
    if let Some((_, method)) = line.split_once("Video decoding:") {
        let method = method.trim();
        if let Ok(mut p) = tracker.pipeline.lock() {
            p.decoder = Some(method.to_string());
            p.hardware_decoding = Some(!method.eq_ignore_ascii_case("software"));
        }
    }

    // 5. Capture renderer & video display driver
    if line.contains("Renderer:") {
        if let Ok(mut p) = tracker.pipeline.lock() {
            p.renderer = Some(line.trim().to_string());
        }
    }
    if line.contains("SDL video driver:") || line.contains("Video driver:") {
        if let Ok(mut p) = tracker.pipeline.lock() {
            p.display_backend = Some(line.trim().to_string());
        }
    }

    // 6. Track dropped frames and warning counts
    let is_drop = line.contains("Dropping frame");
    let is_warn = level == ScrcpyLogLevel::Warn || level == ScrcpyLogLevel::Error;

    if let Ok(mut current) = telemetry.lock() {
        if is_drop {
            let prev = current.observed_dropped_frames.unwrap_or(0);
            current.observed_dropped_frames = Some(prev + 1);
        }
        if is_warn {
            current.warning_count = current.warning_count.saturating_add(1);
        }

        if current.logs.len() >= 500 {
            current.logs.pop_front();
        }
        current.logs.push_back(ScrcpyLogEntry {
            elapsed_ms,
            source,
            level,
            message: msg,
        });
    }
}

// ── Commands ──────────────────────────────────────────────────────────────────

// Runs off the main thread: it spawns adb/scrcpy and can block for seconds.
#[tauri::command(async)]
pub(crate) fn start_mirror(
    options: MirrorOptions,
    process: State<'_, MirrorProcess>,
    telemetry: State<'_, MirrorTelemetry>,
    diagnostics: State<'_, DiagnosticsState>,
    app: AppHandle,
) -> Result<MirrorState, String> {
    if options.serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let scrcpy = resolve_tool("scrcpy", &app).ok_or(errors::SCRCPY_MISSING)?;
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;

    if options.virtual_display {
        let sdk = crate::device::android_sdk(&adb, &options.serial)?;
        if sdk < 29 {
            return Err(errors::detail(errors::VIRTUAL_DISPLAY_SDK, sdk));
        }
    }

    let mut guard = process.0.lock().map_err(|_| errors::MIRROR_STATE)?;
    if let Some(running) = guard.as_mut() {
        if running
            .child
            .try_wait()
            .map_err(|e| e.to_string())?
            .is_none()
        {
            return Err(errors::MIRROR_RUNNING.into());
        }
        *guard = None;
    }

    let is_native_mode = options.mapping_mode.as_deref() == Some("native");
    let use_dual = options.dual_process_mode && !is_native_mode;
    let keyboard_mode = if is_native_mode || use_dual {
        "disabled"
    } else {
        normalize_input_mode(options.keyboard_mode.as_deref())
    };
    let mouse_mode = if is_native_mode || use_dual {
        "disabled"
    } else {
        normalize_input_mode(options.mouse_mode.as_deref())
    };
    let mut arguments = vec![
        "--serial".to_string(),
        options.serial.clone(),
        format!("--keyboard={keyboard_mode}"),
        format!("--mouse={mouse_mode}"),
        "--mouse-bind=++++:++++".to_string(),
        "--max-size".to_string(),
        options.max_size.to_string(),
        "--video-bit-rate".to_string(),
        format!("{}M", options.video_bit_rate_mbps),
        "--max-fps".to_string(),
        options.max_fps.to_string(),
        "--print-fps".to_string(),
        "--window-title".to_string(),
        "Aether Mirror".to_string(),
    ];
    if use_dual {
        arguments.push("--no-control".to_string());
    }
    if options.gamepad_enabled && !use_dual {
        arguments.push("--gamepad=uhid".to_string());
    }

    if let Some(shortcut_mod) = options.shortcut_mod.filter(|v| !v.trim().is_empty()) {
        arguments.push("--shortcut-mod".to_string());
        arguments.push(shortcut_mod);
    }
    if let Some(ref codec) = options
        .video_codec
        .filter(|c| !c.trim().is_empty() && c != "auto")
    {
        arguments.push("--video-codec".to_string());
        arguments.push(codec.clone());
    }
    if let Some(ref encoder) = options
        .video_encoder
        .filter(|e| !e.trim().is_empty() && e != "auto")
    {
        arguments.push(format!("--video-encoder={encoder}"));
    }
    if let Some(ref codec) = options
        .audio_codec
        .filter(|c| !c.trim().is_empty() && c != "auto")
    {
        arguments.push("--audio-codec".to_string());
        arguments.push(codec.clone());
    }
    if let Some(ms) = options.audio_buffer_ms.filter(|&ms| ms > 0) {
        arguments.push(format!("--audio-buffer={ms}"));
    }
    if options.low_latency_encoder {
        // MediaCodec KEY_PRIORITY=0 (realtime) and KEY_LATENCY=0; encoders that
        // don't support a key ignore it.
        arguments.push("--video-codec-options=priority:int=0,latency:int=0".to_string());
    }
    if let Some(ms) = options.video_buffer_ms.filter(|&ms| ms > 0) {
        arguments.push(format!("--video-buffer={ms}"));
    }
    if let Some(ref hwdec) = options
        .hwdec
        .filter(|v| !v.trim().is_empty() && v != "auto")
    {
        arguments.push(format!("--hwdec={hwdec}"));
    }
    if options.virtual_display {
        let height = options.max_size.saturating_mul(9) / 16;
        if let Some(dpi) = options.virtual_display_dpi.filter(|&d| (120..=640).contains(&d)) {
            arguments.push(format!("--new-display={}x{}/{dpi}", options.max_size, height));
        } else {
            arguments.push(format!("--new-display={}x{}", options.max_size, height));
        }
        arguments.push("--display-ime-policy=local".to_string());
    }
    if options.turn_screen_off && !options.virtual_display {
        arguments.push("--turn-screen-off".to_string());
    }
    if options.stay_awake {
        arguments.push(
            if options.virtual_display {
                "--keep-active"
            } else {
                "--stay-awake"
            }
            .to_string(),
        );
    }
    if options.fullscreen {
        arguments.push("--fullscreen".to_string());
    }
    if !options.audio {
        arguments.push("--no-audio".to_string());
    }
    if options.always_on_top {
        arguments.push("--always-on-top".to_string());
    }
    if options.no_key_repeat {
        arguments.push("--no-key-repeat".to_string());
    }
    // In diagnostic mode, ask scrcpy for debug verbosity to capture the hardware encoder name
    if options.verbose_logs || options.force_wayland.is_some() {
        arguments.push("--verbosity=debug".to_string());
    }

    let is_direct_mode = matches!(options.mapping_mode.as_deref(), Some("direct") | Some("native"));
    let explicit_pkg = options
        .launch_app_package
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if let Some(custom_pkg) = explicit_pkg {
        if options.virtual_display || (!is_direct_mode && options.launch_panda_mouse_pro) {
            arguments.push(format!("--start-app={custom_pkg}"));
        }
    } else if !is_direct_mode && options.launch_panda_mouse_pro {
        let pkg_to_start = if let Ok(Some((_, pkg))) =
            find_target_by_name_or_auto(&adb, &options.serial, options.target_app.as_deref())
        {
            pkg
        } else {
            FALLBACK_MAPPER_PACKAGE.to_string()
        };
        arguments.push(format!("--start-app={pkg_to_start}"));
    }

    #[cfg(unix)]
    let mut command = if let Some(stdbuf) = resolve_stdbuf() {
        let mut cmd = hidden_command(stdbuf);
        cmd.arg("-oL").arg(&scrcpy);
        cmd
    } else {
        hidden_command(&scrcpy)
    };
    #[cfg(not(unix))]
    let mut command = hidden_command(&scrcpy);
    command.args(&arguments);

    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        let parent_pid = unsafe { libc::getpid() };
        unsafe {
            command.pre_exec(move || {
                // Ensure scrcpy terminates if aether-relay exits or crashes abruptly.
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                if libc::getppid() != parent_pid {
                    libc::raise(libc::SIGTERM);
                }
                Ok(())
            });
        }
    }

    #[cfg(windows)]
    {
        let tools_dir = scrcpy.parent().ok_or(errors::SCRCPY_MISSING)?;
        command.current_dir(tools_dir);
    }
    command.env("ADB", &adb);

    if options.force_wayland == Some(true) {
        command.env("SDL_VIDEODRIVER", "wayland");
    }

    #[cfg(not(windows))]
    {
        if let Ok(server) = app
            .path()
            .resolve("tools/scrcpy-server", BaseDirectory::Resource)
        {
            if server.is_file() {
                command.env("SCRCPY_SERVER_PATH", server);
            }
        }
    }

    // Capture BOTH stdout and stderr concurrently to prevent buffer deadlocks
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| errors::detail(errors::MIRROR_START, e))?;

    #[cfg(windows)]
    attach_kill_on_close_job(&child);

    // Dual-process experimental input window (256x192, --no-video --no-audio).
    let input_child = if use_dual {
        let kb = normalize_input_mode(options.keyboard_mode.as_deref());
        let ms = normalize_input_mode(options.mouse_mode.as_deref());
        let mut icmd = hidden_command(&scrcpy);
        icmd.args([
            "--serial",
            &options.serial,
            "--no-video",
            "--no-audio",
            "--always-on-top",
            "--window-title",
            "Aether Input",
            "--window-width",
            "256",
            "--window-height",
            "192",
            &format!("--keyboard={kb}"),
            &format!("--mouse={ms}"),
            "--mouse-bind=++++:++++",
        ]);
        if options.gamepad_enabled {
            icmd.arg("--gamepad=uhid");
        }
        icmd.env("ADB", &adb);
        #[cfg(not(windows))]
        if let Ok(server) = app
            .path()
            .resolve("tools/scrcpy-server", BaseDirectory::Resource)
        {
            if server.is_file() {
                icmd.env("SCRCPY_SERVER_PATH", server);
            }
        }
        let spawned = icmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
        #[cfg(windows)]
        if let Some(ref c) = spawned {
            attach_kill_on_close_job(c);
        }
        spawned
    } else {
        None
    };

    // Reset telemetry
    let telemetry_arc = telemetry.0.clone();
    if let Ok(mut t) = telemetry_arc.lock() {
        t.fps = None;
        t.fps_samples.clear();
        t.skipped_frames = 0;
        t.logs.clear();
        t.warning_count = 0;
        t.observed_dropped_frames = None;
    }

    // Set up new session tracker & telemetry worker
    let tracker = Arc::new(SessionTracker::new(
        options.serial.clone(),
        telemetry_arc.clone(),
    ));
    if options.force_wayland == Some(true) {
        if let Ok(mut pipe) = tracker.pipeline.lock() {
            pipe.display_backend = Some("Wayland (forced)".into());
        }
    }

    // Stop prior session if one was running
    if let Ok(mut diag_guard) = diagnostics.0.lock() {
        if let Some(ref old_tracker) = *diag_guard {
            old_tracker.stop("NewSessionStarted".into());
        }
        *diag_guard = Some(tracker.clone());
    }

    // Start background probe coordinator
    start_telemetry_worker(tracker.clone(), adb.to_string_lossy().to_string());

    // ── Thread A: Drain stdout (+ virtual display auto-focus) ────────────────
    let vd_focus_pkg = if options.virtual_display {
        options
            .launch_app_package
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    } else {
        None
    };
    let vd_adb = adb.clone();
    let vd_serial = options.serial.clone();
    let vd_w = options.max_size;
    let vd_h = options.max_size.saturating_mul(9) / 16;

    if let Some(stdout) = child.stdout.take() {
        let t_inner = telemetry_arc.clone();
        let tracker_stdout = tracker.clone();
        let mut focus_launched = false;
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let elapsed = tracker_stdout.elapsed_ms();
                parse_scrcpy_stream_line(&line, elapsed, &tracker_stdout, &t_inner);
                if !focus_launched {
                    if let (Some(ref pkg), Some((_, rest))) = (&vd_focus_pkg, line.split_once("(id=")) {
                        if let Some(id_str) = rest.split(')').next() {
                            if let Ok(display_id) = id_str.trim().parse::<u32>() {
                                focus_launched = true;
                                let adb_p = vd_adb.clone();
                                let ser = vd_serial.clone();
                                let pkg_c = pkg.clone();
                                thread::spawn(move || {
                                    let res = hidden_command(&adb_p)
                                        .args(["-s", &ser, "shell", "cmd", "package", "resolve-activity", "--brief", &pkg_c])
                                        .output();
                                    if let Ok(out) = res {
                                        if let Some(comp) = String::from_utf8_lossy(&out.stdout).lines().last().map(str::trim).filter(|s| s.contains('/')) {
                                            let _ = hidden_command(&adb_p)
                                                .args(["-s", &ser, "shell", "am", "start", "--display", &display_id.to_string(), "-n", comp])
                                                .output();
                                        }
                                    }
                                    thread::sleep(Duration::from_millis(1500));
                                    let _ = hidden_command(&adb_p)
                                        .args(["-s", &ser, "shell", "input", "-d", &display_id.to_string(), "tap", &(vd_w / 2).to_string(), &(vd_h / 2).to_string()])
                                        .output();
                                });
                            }
                        }
                    }
                }
            }
        });
    }

    // ── Thread B: Drain stderr ────────────────────────────────────────────────
    if let Some(stderr) = child.stderr.take() {
        let t_inner = telemetry_arc.clone();
        let tracker_stderr = tracker.clone();
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let elapsed = tracker_stderr.elapsed_ms();
                parse_scrcpy_stream_line(&line, elapsed, &tracker_stderr, &t_inner);
            }
        });
    }

    let state = MirrorState {
        running: true,
        pid: Some(child.id()),
        serial: Some(options.serial.clone()),
    };
    *guard = Some(RunningMirror {
        child,
        input_child,
        serial: options.serial,
    });
    Ok(state)
}

// Runs off the main thread: it spawns adb/scrcpy and can block for seconds.
#[tauri::command(async)]
pub(crate) fn stop_mirror(
    process: State<'_, MirrorProcess>,
    telemetry: State<'_, MirrorTelemetry>,
    diagnostics: State<'_, DiagnosticsState>,
) -> Result<MirrorState, String> {
    let mut guard = process.0.lock().map_err(|_| errors::MIRROR_STATE)?;
    if let Some(mut running) = guard.take() {
        if let Some(mut ic) = running.input_child.take() {
            let _ = stop_child_gracefully(&mut ic);
        }
        stop_child_gracefully(&mut running.child)
            .map_err(|e| errors::detail(errors::MIRROR_STOP, e))?;
    }
    if let Ok(mut value) = telemetry.0.lock() {
        value.fps = None;
    }
    if let Ok(diag_guard) = diagnostics.0.lock() {
        if let Some(ref tracker) = *diag_guard {
            tracker.stop("ManualStop".into());
        }
    }
    Ok(MirrorState {
        running: false,
        pid: None,
        serial: None,
    })
}

#[tauri::command]
pub(crate) fn mirror_fps(telemetry: State<'_, MirrorTelemetry>) -> Option<u32> {
    telemetry.0.lock().ok().and_then(|t| t.fps)
}

// Runs off the main thread: it spawns adb/scrcpy and can block for seconds.
#[tauri::command(async)]
pub(crate) fn mirror_state(
    process: State<'_, MirrorProcess>,
    diagnostics: State<'_, DiagnosticsState>,
) -> Result<MirrorState, String> {
    let mut guard = process.0.lock().map_err(|_| errors::MIRROR_STATE)?;
    let Some(running) = guard.as_mut() else {
        return Ok(MirrorState {
            running: false,
            pid: None,
            serial: None,
        });
    };
    if running
        .child
        .try_wait()
        .map_err(|e| e.to_string())?
        .is_some()
    {
        *guard = None;
        if let Ok(diag_guard) = diagnostics.0.lock() {
            if let Some(ref tracker) = *diag_guard {
                tracker.stop("UnexpectedExit".into());
            }
        }
        return Ok(MirrorState {
            running: false,
            pid: None,
            serial: None,
        });
    }
    Ok(MirrorState {
        running: true,
        pid: Some(running.child.id()),
        serial: Some(running.serial.clone()),
    })
}

#[tauri::command]
pub(crate) fn get_scrcpy_logs(
    limit: Option<usize>,
    telemetry: State<'_, MirrorTelemetry>,
) -> Vec<ScrcpyLogEntry> {
    if let Ok(guard) = telemetry.0.lock() {
        let count = limit.unwrap_or(guard.logs.len()).min(guard.logs.len());
        let skip = guard.logs.len().saturating_sub(count);
        guard.logs.iter().skip(skip).cloned().collect()
    } else {
        Vec::new()
    }
}

#[tauri::command]
pub(crate) fn clear_scrcpy_logs(telemetry: State<'_, MirrorTelemetry>) {
    if let Ok(mut guard) = telemetry.0.lock() {
        guard.logs.clear();
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fps_from_line_parses_correctly() {
        assert_eq!(fps_from_line("Capturing at 60 fps"), Some(60));
        assert_eq!(fps_from_line("[scrcpy] 45 fps"), Some(45));
    }

    #[test]
    fn fps_from_line_returns_none_when_absent() {
        assert_eq!(fps_from_line("no frame rate here"), None);
        assert_eq!(fps_from_line(""), None);
    }

    #[test]
    fn parse_log_line_identifies_server_and_levels() {
        let (src, lvl, _) = parse_log_line("[server] WARN: Dropping frame");
        assert_eq!(src, ScrcpyLogSource::Server);
        assert_eq!(lvl, ScrcpyLogLevel::Warn);

        let (src, lvl, _) = parse_log_line("INFO: Connected to device");
        assert_eq!(src, ScrcpyLogSource::Client);
        assert_eq!(lvl, ScrcpyLogLevel::Info);

        let (src, lvl, _) = parse_log_line("[server] ERROR: Decoder failed");
        assert_eq!(src, ScrcpyLogSource::Server);
        assert_eq!(lvl, ScrcpyLogLevel::Error);
    }

    #[test]
    fn parse_scrcpy_stream_extracts_metadata_from_both_stdout_and_stderr() {
        let telemetry = Arc::new(Mutex::new(TelemetryInner::default()));
        let tracker = Arc::new(SessionTracker::new(
            "TEST_SERIAL_789".into(),
            telemetry.clone(),
        ));

        // From stdout
        parse_scrcpy_stream_line(
            "scrcpy 3.1 <https://github.com/Genymobile/scrcpy>",
            100,
            &tracker,
            &telemetry,
        );
        parse_scrcpy_stream_line("Capturing at 60 fps", 200, &tracker, &telemetry);

        // From stderr
        parse_scrcpy_stream_line(
            "[server] INFO: Creating encoder by name: 'c2.qti.avc.encoder'",
            300,
            &tracker,
            &telemetry,
        );
        parse_scrcpy_stream_line("Renderer: opengl", 400, &tracker, &telemetry);
        parse_scrcpy_stream_line("[server] WARN: Dropping frame", 500, &tracker, &telemetry);

        assert_eq!(
            *tracker.scrcpy_version.lock().unwrap(),
            Some("scrcpy 3.1 <https://github.com/Genymobile/scrcpy>".to_string())
        );
        assert_eq!(telemetry.lock().unwrap().fps, Some(60));
        assert_eq!(
            tracker.pipeline.lock().unwrap().encoder,
            Some("c2.qti.avc.encoder".to_string())
        );
        assert_eq!(
            tracker.pipeline.lock().unwrap().renderer,
            Some("Renderer: opengl".to_string())
        );
        assert_eq!(telemetry.lock().unwrap().observed_dropped_frames, Some(1));
        assert_eq!(telemetry.lock().unwrap().warning_count, 1);
    }

    #[test]
    fn parse_scrcpy5_hardware_decoding_line() {
        let telemetry = Arc::new(Mutex::new(TelemetryInner::default()));
        let tracker = Arc::new(SessionTracker::new("S".into(), telemetry.clone()));
        parse_scrcpy_stream_line("INFO: Video decoding: vaapi", 0, &tracker, &telemetry);
        let p = tracker.pipeline.lock().unwrap();
        assert_eq!(p.decoder.as_deref(), Some("vaapi"));
        assert_eq!(p.hardware_decoding, Some(true));
        drop(p);
        parse_scrcpy_stream_line("50 fps (+1 frames skipped)", 0, &tracker, &telemetry);
        parse_scrcpy_stream_line("58 fps (+2 frames skipped)", 0, &tracker, &telemetry);
        let t = telemetry.lock().unwrap();
        assert_eq!(t.fps, Some(58));
        assert_eq!(t.skipped_frames, 3);
        assert_eq!(fps_percentiles(&t.fps_samples), (Some(50), Some(50)));
    }

    #[test]
    fn parse_video_encoders_extracts_codec_name_and_hw_flag() {
        let sample = "\
[server] INFO: List of video encoders:\n\
    --video-codec=h264 --video-encoder=c2.qti.avc.encoder         (hw) [vendor]\n\
    --video-codec=h264 --video-encoder=c2.android.avc.encoder     (sw)\n\
    --video-codec=h265 --video-encoder=OMX.qcom.video.encoder.hevc (hw)\n\
[server] INFO: List of audio encoders:\n\
    --audio-codec=opus --audio-encoder=c2.android.opus.encoder    (sw)\n";
        let encoders = parse_video_encoders(sample);
        assert_eq!(encoders.len(), 3);
        assert_eq!(encoders[0].codec, "h264");
        assert_eq!(encoders[0].name, "c2.qti.avc.encoder");
        assert_eq!(encoders[0].hardware, Some(true));
        assert_eq!(encoders[1].hardware, Some(false));
        assert_eq!(encoders[2].codec, "h265");
    }

    #[test]
    fn fps_percentiles_handles_insufficient_and_multi_samples() {
        let mut samples = VecDeque::new();
        assert_eq!(fps_percentiles(&samples), (None, None));
        samples.push_back(60);
        assert_eq!(fps_percentiles(&samples), (None, None));
        for v in [30, 45, 50, 55, 58, 59, 60, 60, 60, 60] {
            samples.push_back(v);
        }
        let (p1, p5) = fps_percentiles(&samples);
        assert_eq!(p1, Some(30));
        assert_eq!(p5, Some(30));
    }
}
