//! Raw Linux evdev input reader (`/dev/input/event*`) using `libc` directly.
//! Ignores kernel autorepeat (`EV_KEY` `value == 2`) so WASD/joystick bindings
//! never suffer from OS key-repeat jitter on Wayland or X11.

#[derive(Clone, Debug)]
pub(crate) enum RawInputEvent {
    Key { key: String, pressed: bool },
    MouseMove { dx: i32, dy: i32 },
}

#[derive(Clone, Debug)]
pub(crate) struct EvdevStatus {
    pub(crate) available: bool,
    pub(crate) readable_devices: usize,
    pub(crate) permission_hint: Option<String>,
}

#[cfg(target_os = "linux")]
pub(crate) fn check_evdev_access() -> EvdevStatus {
    use std::fs;
    let Ok(entries) = fs::read_dir("/dev/input") else {
        return EvdevStatus {
            available: false,
            readable_devices: 0,
            permission_hint: Some("Linux /dev/input is unavailable.".into()),
        };
    };
    let mut readable = 0usize;
    let mut total = 0usize;
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !name.to_string_lossy().starts_with("event") {
            continue;
        }
        total += 1;
        if fs::OpenOptions::new().read(true).open(entry.path()).is_ok() {
            readable += 1;
        }
    }
    if readable == 0 {
        return EvdevStatus {
            available: false,
            readable_devices: 0,
            permission_hint: Some(if total > 0 {
                "No read access to /dev/input/event*. Add user to 'input' group or install a udev uaccess rule.".into()
            } else {
                "No /dev/input/event* devices detected.".into()
            }),
        };
    }
    EvdevStatus {
        available: true,
        readable_devices: readable,
        permission_hint: None,
    }
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn check_evdev_access() -> EvdevStatus {
    EvdevStatus {
        available: false,
        readable_devices: 0,
        permission_hint: Some("Raw evdev capture is currently implemented on Linux.".into()),
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn linux_key_name(code: u16) -> Option<String> {
    let name = match code {
        1 => "Escape",
        2 => "1",
        3 => "2",
        4 => "3",
        5 => "4",
        6 => "5",
        7 => "6",
        8 => "7",
        9 => "8",
        10 => "9",
        11 => "0",
        15 => "Tab",
        16 => "Q",
        17 => "W",
        18 => "E",
        19 => "R",
        20 => "T",
        21 => "Y",
        22 => "U",
        23 => "I",
        24 => "O",
        25 => "P",
        29 | 97 => "Ctrl",
        30 => "A",
        31 => "S",
        32 => "D",
        33 => "F",
        34 => "G",
        35 => "H",
        36 => "J",
        37 => "K",
        38 => "L",
        42 | 54 => "Shift",
        44 => "Z",
        45 => "X",
        46 => "C",
        47 => "V",
        48 => "B",
        49 => "N",
        50 => "M",
        56 | 100 => "Alt",
        57 => "Space",
        59 => "F1",
        60 => "F2",
        61 => "F3",
        62 => "F4",
        63 => "F5",
        272 => "MouseLeft",
        273 => "MouseRight",
        274 => "MouseMiddle",
        275 => "MouseBack",
        276 => "MouseForward",
        _ => return None,
    };
    Some(name.to_string())
}

#[cfg(target_os = "linux")]
pub(crate) fn run_evdev_loop(
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    grab: bool,
    mut on_event: impl FnMut(RawInputEvent),
) -> Result<(), String> {
    use std::{
        fs::{self, OpenOptions},
        os::unix::io::AsRawFd,
    };

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct InputEvent {
        tv_sec: libc::time_t,
        tv_usec: libc::suseconds_t,
        ev_type: u16,
        code: u16,
        value: i32,
    }

    const EV_KEY: u16 = 0x01;
    const EV_REL: u16 = 0x02;
    const REL_X: u16 = 0x00;
    const REL_Y: u16 = 0x01;
    // Linux ioctl `_IOW('E', 0x90, int)` = 0x40044590
    const EVIOCGRAB: libc::c_ulong = 0x4004_4590;

    let mut files = Vec::new();
    let entries = fs::read_dir("/dev/input").map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("event") {
            continue;
        }
        if let Ok(file) = OpenOptions::new().read(true).open(entry.path()) {
            let fd = file.as_raw_fd();
            if grab {
                unsafe {
                    let _ = libc::ioctl(fd, EVIOCGRAB, 1 as libc::c_int);
                }
            }
            files.push((file, fd));
        }
    }

    if files.is_empty() {
        return Err("No readable /dev/input/event* devices".into());
    }

    struct GrabGuard<'a> {
        files: &'a [(std::fs::File, i32)],
        grab: bool,
    }
    impl Drop for GrabGuard<'_> {
        fn drop(&mut self) {
            if self.grab {
                for &(_, fd) in self.files {
                    unsafe {
                        let _ = libc::ioctl(fd, EVIOCGRAB, 0 as libc::c_int);
                    }
                }
            }
        }
    }
    let _guard = GrabGuard { files: &files, grab };

    let mut pollfds: Vec<libc::pollfd> = files
        .iter()
        .map(|&(_, fd)| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        })
        .collect();

    let ev_size = std::mem::size_of::<InputEvent>();
    let mut buf = [InputEvent {
        tv_sec: 0,
        tv_usec: 0,
        ev_type: 0,
        code: 0,
        value: 0,
    }; 16];

    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
        let rc = unsafe { libc::poll(pollfds.as_mut_ptr(), pollfds.len() as libc::nfds_t, 25) };
        if rc <= 0 {
            continue;
        }
        for pfd in &mut pollfds {
            if (pfd.revents & libc::POLLIN) == 0 {
                continue;
            }
            let n = unsafe {
                libc::read(
                    pfd.fd,
                    buf.as_mut_ptr() as *mut libc::c_void,
                    buf.len() * ev_size,
                )
            };
            if n <= 0 {
                continue;
            }
            let count = (n as usize) / ev_size;
            for ev in &buf[..count] {
                if ev.ev_type == EV_KEY {
                    // Ignore autorepeat (value == 2) completely.
                    if ev.value == 2 {
                        continue;
                    }
                    if let Some(key) = linux_key_name(ev.code) {
                        on_event(RawInputEvent::Key {
                            key,
                            pressed: ev.value == 1,
                        });
                    }
                } else if ev.ev_type == EV_REL {
                    if ev.code == REL_X && ev.value != 0 {
                        on_event(RawInputEvent::MouseMove { dx: ev.value, dy: 0 });
                    } else if ev.code == REL_Y && ev.value != 0 {
                        on_event(RawInputEvent::MouseMove { dx: 0, dy: ev.value });
                    }
                }
            }
        }
    }

    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn run_evdev_loop(
    _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    _grab: bool,
    _on_event: impl FnMut(RawInputEvent),
) -> Result<(), String> {
    Err("Raw evdev capture is only available on Linux".into())
}

#[cfg(target_os = "linux")]
pub(crate) fn sleep_interval_precise(next_deadline: &mut libc::timespec, period_ns: i64) {
    next_deadline.tv_nsec += period_ns;
    while next_deadline.tv_nsec >= 1_000_000_000 {
        next_deadline.tv_sec += 1;
        next_deadline.tv_nsec -= 1_000_000_000;
    }
    unsafe {
        libc::clock_nanosleep(
            libc::CLOCK_MONOTONIC,
            libc::TIMER_ABSTIME,
            next_deadline,
            std::ptr::null_mut(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn maps_core_gaming_keys() {
        assert_eq!(linux_key_name(17).as_deref(), Some("W"));
        assert_eq!(linux_key_name(57).as_deref(), Some("Space"));
        assert_eq!(linux_key_name(272).as_deref(), Some("MouseLeft"));
        assert_eq!(linux_key_name(273).as_deref(), Some("MouseRight"));
        assert_eq!(linux_key_name(56).as_deref(), Some("Alt"));
    }
}
