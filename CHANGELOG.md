# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Added named stream profiles, device aliases, searchable process tables and pause, follow and search controls for the log console.
- **Input / Mapping Mode Coexistence**: Added explicit `mappingMode` selector (`external` for Panda / GG Mouse Pro / Shizuku and `direct` for pure scrcpy `-K -M` mirroring without mapper activation). Mirroring is no longer hard-locked behind external activation when ADB, scrcpy, and an authorized device are ready.
- **No Key Repeat Option**: Added `noKeyRepeat` toggle passing `--no-key-repeat` to scrcpy for games affected by OS key repeat.
- **Missing Mirror Controls Exposed**: Added `Panda Gamepad Pro` and `Panda Touch Pro` to the target keymapper selector, plus `Start fullscreen` and `Open selected Keymapper when mirroring starts` toggles.
- **FPS Percentiles & Skipped Frames**: Parsed scrcpy's `(+N frames skipped)` suffix and exposed `fpsP1`, `fpsP5`, and `skippedFrames` in `ScrcpyDiagnostics` and the Diagnostics Capture FPS card.
- **Explicit Verbose Debug Logs Toggle**: Added an independent `verboseLogs` checkbox in Diagnostics Tuning so debug verbosity is no longer forced when switching jitter buffer values.
- **Wireless ADB & Server Maintenance**: Added `src-tauri/src/wireless.rs` and `WirelessAdbModal` supporting Android 11+ mDNS discovery (`adb mdns services`), `adb pair`, `adb connect`, `adb disconnect`, classic USB-to-Wi-Fi `adb tcpip 5555`, `adb reconnect`, and `adb kill-server`/`start-server`, plus bundled Linux udev rule `src-tauri/resources/51-android-aether.rules`.
- **Hardware Encoder Picker & Input Backends**: Added `list_video_encoders` (`scrcpy --list-encoders`), `--video-encoder`, selectable `--keyboard` / `--mouse` backends (`uhid`, `sdk`, `aoa`, `disabled`), `--gamepad=uhid`, and configurable `--new-display` DPI (`160`, `240`, `320`) with target app package field.
- **Reversible Android Tuning Ledger**: Added `src-tauri/src/tuning.rs` and `AndroidTuningCard` persisting prior device settings in `tuning-ledger.json` for 1-click revert (`window/transition/animator` scales, `cached_apps_freezer`, Android 12+ `cmd game mode performance`, `am set-standby-bucket active`, Doze whitelist, `RUN_ANY_IN_BACKGROUND deny`, plus `cmd package compile -m speed -f`).
- **Native Desktop Keymapper (Phase 3)**: Added `src-tauri/src/mapper/` (`protocol.rs`, `profile.rs`, `evdev.rs`, `engine.rs`) with 32-byte `INJECT_TOUCH_EVENT` encoding, 100 ms pointer slot reuse cooldown, in-place coalescing `ACTION_MOVE` queue, raw Linux `evdev` reader ignoring autorepeat (`EV_KEY value == 2`), high-frequency camera thread (`clock_nanosleep` + `PR_SET_TIMERSLACK`), MIUI/HyperOS `persist.security.adbinput` detection, BlueStacks `.cfg` importer, and `NativeMapperPanel` coexisting as the third mode (`external` / `direct` / `native`).
- **Phase 4 Parity Pack (9 Improvements)**:
  - Sub-pixel `pf=16` server detection (`tools/scrcpy-server-mapper`) plus reproducible builder script `scripts/build-scrcpy-mapper.sh`.
  - 12-segment ballistic mouse acceleration curve, compound gestures (`zoom`, `rotate`, `scroll`, `radial`), and threaded `script` macro runner.
  - Transparent drag-and-drop keymapper overlay window (`/overlay`, `open_mapper_overlay` / `close_mapper_overlay`).
  - Foreign ADB server probe (`000chost:devices`) and claim helper (`adb_list_foreign_devices`, `adb_claim_from_foreign_server`).
  - Linux sysfs USB charge-only detector (`diagnose_usb_cable`, `ff/42/01`).
  - Autonomous resolution watchdog (`aether_guarda.sh`, 15 s heartbeat auto-reset via `set_temp_resolution` / `confirm_temp_resolution` / `reset_temp_resolution`).
  - Experimental dual-process input mode (`--no-control` video + `256x192 --no-video --no-audio` input window).
  - Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) and virtual display activity auto-launch + center tap focus.
  - `SurfaceFlinger --latency` FPS fallback (`probe_surfaceflinger_fps`, using `frameReadyTime` column 3 when presentation timestamps are stuck) and Android 15 `cmd game list-modes` fix in `tuning.rs`.

### Changed
- Vexel introduces Graphite Mint, persistent desktop navigation, a session action bar, categorized settings and separate device and resource views. Existing application identifiers and preferences remain in place.
- Graphite Mint Flat replaces nested panels with compact memory and telemetry readings, shared stream fields, a binding table, a settings index and a single console toolbar. Profiles now support editing without changing the current session.
- Diagnostics changes now stay temporary. Missing samples no longer imply healthy thermals or memory pressure.
- **Graceful scrcpy Shutdown & Anti-Orphan Supervision**: On Unix, stopping the mirror now sends `SIGTERM` with an 800 ms wait before falling back to `SIGKILL` (also invoked on app exit), wraps Linux stdout with `stdbuf -oL` when available for line-buffered telemetry, and sets `PR_SET_PDEATHSIG` to prevent orphan processes.
- **Parallel Icon Extraction**: `list_phone_processes` now fetches all APK paths in a single `pm list packages -f` call and extracts uncached icons across up to 4 concurrent worker threads.
- **Honest Defaults & Diagnostics**: `launchPandaMousePro` defaults to `false` so starting a mirror does not yank focus from an already-running game; jitter buffer pills only update `videoBufferMs`; `.deb` / `TargetsNotFound` updater responses report that updates are managed externally instead of claiming the app is up to date; `updateInstalledRestart` asks the user to restart.
- **UI Polish, Contrast & Accessibility**: Upgraded `--text-subtle` (`#9ca3af`) and `--text-muted` (`#bdbdc7`) to meet WCAG AA contrast across all 5 themes, replaced `transition: all` with explicit properties using `--ease-out`, gated hover lifts behind `@media (hover: hover) and (pointer: fine)`, added `:active` press feedback and `prefers-reduced-motion`, removed infinite button/dot pulses and decorative emojis/`Sparkles`, added `Escape` dismissal to `ActivationModal`, synced `<html lang>`, replaced all em dashes (`--` or punctuation), localized remaining hardcoded strings, and added responsive mobile layout refinements.

### Fixed
- Corrected long-edge resolution labels, duplicate startup probes and accidental Enter confirmation in destructive dialogs.
- Prevented pending session reads from reporting an unexpected exit after stopping scrcpy.
- **Keymapper Detection & Error Reporting**: Distinguished privileged daemon markers (`inject_server`, `chaozhuo`, `shizuku_server`, or `shell`/`root`/`app_process` rows) from plain `u0_a*` UI processes; made explicit uninstalled target selection return `E_MAPPER_MISSING`; added fallback from failed Shizuku scripts to `target.script_paths` for GG Mouse Pro; removed the error-suppression bypass so failed activations return `E_MAPPER_ACTIVATE`.
- **Phone Icon Cache & Shell Safety**: Keyed `ICON_CACHE` by `(serial, package)`, added single-quote shell escaping for APK and zip entry paths, and replaced hardcoded Spanish errors in `boost_phone_memory` and `kill_phone_apps` with stable error codes (`E_APP_NOT_INSTALLED`, `E_APP_FOREGROUND`, `E_APP_PROTECTED`, `E_APP_CLOSE`).
- **Device State Labels**: `DeviceList` now displays localized `Offline` and `No permissions` states instead of labeling every non-`device` state as unauthorized.
- **--start-app Hygiene**: Direct mode never invokes `--start-app`, and external mode only invokes `--start-app` when explicitly requested (or when `virtualDisplay` specifies a package).

### Security
- Keep host command lines out of process IPC, restrict termination of desktop and streaming services, and redact sensitive strings before serializing diagnostic reports.
- **CSP & Release Devtools**: Configured an explicit Tauri Content Security Policy compatible with the Next.js static export and GitHub Releases updater, removed `"devtools": true` from `tauri.conf.json`, and removed unconditional `devtools` feature from `src-tauri/Cargo.toml`.

## [0.3.0] - 2026-11-19

### Added
- **Entry-level Gaming Profile**: One-click preset in Preferences for phones with entry-level chips and 4 GB RAM (1600px, 60 FPS, hardware H.264 at 8 Mbps, realtime encoder, phone screen off to limit thermal throttling).
- **Realtime Encoder Option**: New Preferences toggle that passes `--video-codec-options=priority:int=0,latency:int=0` to scrcpy, asking the device encoder for realtime priority without frame batching.
- **Computer Decoding Option**: Preferences selector for scrcpy's host decoder (`--hwdec`): hardware (auto, default) or software as a fallback for problematic GPU drivers.

### Changed
- **scrcpy 5.0.1**: Bundled scrcpy upgraded from 4.1 to 5.0.1, bringing hardware video decoding on the computer (much lower CPU use), improved video buffering, fixed dropped keys with UHID keyboards, and adb 37.0.1.
- Diagnostics debug verbosity is now an explicit `verboseLogs` option instead of being inferred from the video buffer setting.

- Mirror defaults and the Gaming/Baseline presets now live in a single module (`src/config/profiles.ts`). "Reset" now restores the same values as a first launch (12 Mbps instead of 16 Mbps) and keeps the selected device and target app.

- **On-demand Diagnostics Probes**: The adb latency, battery/thermal `dumpsys` and USB probes now run only while the Diagnostics panel is open or a stutter bookmark is collecting, instead of spawning adb shells on the phone every 2–4 seconds during every session. FPS and warning samples are still recorded.
- **Push-based Device Detection**: Device connect/disconnect now arrives as an event from the adb server (`host:track-devices` over its local socket) instead of polling `adb devices` every 2.5 seconds (a 15-second fallback poll remains). No helper process is left behind if the app is killed.
- `list_devices`, `start_mirror`, `stop_mirror` and `mirror_state` now run off the main thread, so adb calls no longer freeze the window.

- **Backend Module Layout**: `adb.rs` (1,350 lines) is split into `device.rs`, `keymapper.rs` and `phone.rs`. Supported mappers, their packages and daemon process markers now live in one registry instead of three separate lists.
- **Error Codes**: Backend commands return stable codes (`E_ADB_MISSING`, `E_MIRROR_START: <detail>`, …) instead of Chinese/Spanish/English sentences, and the frontend translates by code. Errors in the Performance and Diagnostics panels are now localized too.
- **Frontend Structure**: `page.tsx` drops from 519 to ~300 lines; activation, options persistence, locale, theme, toasts and stutter shortcuts move into dedicated hooks. Settings rows in Preferences use a shared `PrefRow` component, and theme palettes move to `src/config/themes.ts`.
- **Styles and Large Panels**: `globals.css` (2,085 lines) is split into ten area files under `src/styles/`, imported in the original order (compiled CSS verified unchanged). The Diagnostics panel (691 lines) and Performance panel (673 lines) are split into section components under `src/components/diagnostics/` and `src/components/performance/` (rendered HTML verified identical).
- The saved language now uses the `aether-locale` storage key; the old `panda-locale` value is migrated automatically.

### Fixed
- **Performance Panel Language**: Errors in the Performance panel stayed in the previous language after switching languages.
- **False "Keymapper Active" on Honor Phones**: Mapper detection matched any process containing `gameassistant`, including Honor's system Game Assistant, which starts with games. Detection and the deactivation kill script now only match mapper-specific names.
- **Console Windows During Play (Windows)**: Diagnostics probes launched `adb` without the hidden-console flag, which could flash a console window every 2 seconds and steal focus from the mirror.
- **Video Buffer Preference**: The "Video Buffer" selector in Preferences toggled Virtual Display mode instead of the buffer; choosing "50 ms" silently started an extra virtual display. It now sets `--video-buffer` as labelled.
- **Diagnostics Decoder Detection**: Session diagnostics now read scrcpy 5's `Video decoding: <method>` line, so hardware decoding (VA-API, D3D11VA, VideoToolbox) is reported correctly.
- **Session Diagnostics & Stutter/Delay Testing Toolkit**:
  - **Dual-Pipe Real-Time Telemetry**: Multi-threaded concurrent draining of scrcpy `stdout` and `stderr` into an in-memory 500-line ring buffer (`ScrcpyLogEntry`), eliminating telemetry blindness and pipe deadlocks.
  - **Staggered Probe Coordinator**: Independent low-overhead probes with strict timeouts, background stdout draining (128 KB cap), and child process reaping for ADB command latency (every 2s, 1.5s timeout), battery temperature & 7-level Android `ThermalStatus` (every 4s), and Linux sysfs USB link speed negotiation (`/sys/bus/usb/devices/<port>/speed`) with transport ID reconnect tracking (every 10s).
  - **Stutter Incident Bookmarking**: 1-click and global hotkey incident marker capturing samples from -60s prior and deferred +30s following windows (`BookmarkState::Collecting` -> `Complete` or `Interrupted`).
  - **Global IPC Compositor Integration**: Added local IPC socket and `--mark-stutter` CLI trigger (`aether-relay --mark-stutter`), enabling seamless Hyprland/Wayland compositor keybindings during full-screen gameplay without window focus.
  - **Video Pipeline Telemetry**: Auto-detection of Android hardware encoder, host video decoder, display backend (Wayland vs Auto), and observed dropped frame warnings parsed across both stdout and stderr.
  - **Controlled Test Baseline & Display Tuning**: 1-click control preset (1920 px max, 60 FPS, H.264, 8 Mbps, Audio OFF, buffer 0 ms), native Wayland toggle (`SDL_VIDEODRIVER=wayland`), and video jitter buffer selector (0 ms, 10 ms, 20 ms).
  - **Privacy-Preserving JSON Exporter**: Schema v1 diagnostic exporter with automatic serial number masking, IPv4 LAN masking, and personal filesystem path redaction (Windows `%USERPROFILE%` and Linux `$HOME`).
  - **Interactive Root-Cause Isolator**: Step-by-step diagnostic guide to isolate display latency versus UHID input queue backpressure.
  - **Full Tri-lingual Localization**: Complete UI translations across Spanish (`es`), English (`en`), and Chinese (`zh-CN`).

### Changed
- **Eliminated HUD Mock & Fallback Metrics**: Replaced misleading fallback values (60 FPS, 480 Mbps, hardcoded Qualcomm encoder) with truthful `—` / `N/A` indicators when telemetry has not yet been measured or is unavailable.
- **Separated Host Decoder from Display Backend**: Split display backend (Wayland / Auto) and hardware video decoder into distinct metadata fields.
- **Decoupled Diagnostic Export Download**: Separated clipboard copy from JSON file download so clipboard permission denials on Wayland never block report downloads.

### Fixed
- **Unified Scrcpy Telemetry with Session Diagnostics**: Linked `TelemetryInner` state directly to `SessionTracker`, ensuring live capture FPS, warning counts, and dropped frames are accurately recorded in session snapshots, historical samples, and stutter bookmarks.
- **Concurrent Collecting Bookmarks**: Replaced single active bookmark ID with concurrent updates across all active `BookmarkState::Collecting` instances, allowing rapid consecutive markers to capture their full deferred windows independently.
- **ADB Pipe Buffer Deadlock Prevention**: Drained probe child stdout concurrently in dedicated threads with a 128 KB limit, preventing OS pipe buffer full deadlocks on large `dumpsys` outputs.
- **Monotonic Probe Interval Deadlines**: Switched probe scheduler to `Instant`-based deadlines, eliminating measurement interval drift caused by slow probes.
- **Timeline Stutter Visual Markers**: Derived visual sparkline incident markers from `StutterBookmark.elapsedMs` and flagged samples, ensuring all marked incidents display prominently on the latency graph.
- **Auto-Updater Check Resolution**: Resolved `Could not check for updates` failure caused by missing `latest.json` release manifest on GitHub Releases, and added graceful fallback handling in `PreferencesPanel` for 404/ReleaseNotFound states when running the latest release version.

## [0.2.0] - 2026-10-10

### Added
- Real-time Android App Icon Extraction: Extracts high-resolution app launcher icons directly from device APK assets over ADB, streaming PNG/WEBP bytes into Base64 data URLs with an in-memory session cache (`ICON_CACHE`) and fallback gradient initials avatars.
- Complete Phone Process Management: Expanded process detection using Android's full `Total PSS by process` dumpsys memory metrics, listing all active application packages, primary PIDs, memory usage, and protection statuses on par with the Host PC process list.
- Individual Phone App Termination: Added individual `X` termination buttons for optimizable Android apps with dedicated glassmorphic confirmation modals and quick batch select/deselect controls for Game Boost.
- Granular Android Game Boost process list: shows running third-party apps by reported RAM and lets the user choose precisely which apps to close.
- Game Boost now reports the precise number of managed apps closed and the measured RAM change before and after the operation.

### Changed
- Transformed the phone processes UI from cramped cards into full-width structured process rows matching the desktop process list aesthetic with app icons, PIDs, memory, and status badges.
- Enhanced package protection logic to automatically protect games (Free Fire), mappers (Panda Mouse Pro, Shizuku), and core Android system infrastructure (SystemUI, Settings, Telephony, Keyboards, Launchers) from accidental termination.
- Game Boost now closes only third-party apps explicitly selected by the user, and no longer runs global Android task or cache purges.
- Free Fire, Free Fire MAX, Shizuku, and supported GG Mouse/Panda mapper packages are protected from Android Game Boost termination.

### Fixed
- Fixed foreground app safety: implemented generic window focus detection (`foreground_package`) to guard any active foreground game or application from termination during Game Boost and individual app kills, and automatically flag foreground apps as protected in process listings.
- Fixed black screen on application startup under Linux (Wayland / Hyprland) by configuring `WEBKIT_DISABLE_DMABUF_RENDERER=1` in `src-tauri/src/main.rs`.
- Fixed `Text file busy (os error 26)` build failures during packaging by automatically stopping background ADB server processes in `scripts/package.mjs`.
- Fixed Next.js static asset export configuration by adding `images: { unoptimized: true }` in `next.config.mjs`.
- Fixed ADB device auto-discovery: removed the `document.hasFocus()` restriction on device polling, probed immediately on mount, displayed unauthorized devices with status badges, and synchronized device selection automatically in `src/app/page.tsx`.
- Production builds now use the TypeScript compiler API, avoiding the Next.js CLI `--showConfig` parsing failure that prevented Tauri packages from being created.
- App termination requests are validated against that allow-list before they reach ADB.
- Auto-updater client integration using `@tauri-apps/plugin-updater` with GitHub Releases endpoint.
- "Check for updates" button and real-time status feedback inside the Preferences panel.
- Integrated settings panel architecture replacing disjointed cards with cohesive rows and compact icon spacing.

## [0.1.7] - 2026-09-29

### Added
- **Android Game Boost**: 1-click RAM cleaner and background task trimmer via ADB (`am kill-all` & `pm trim-caches`).
- **Heavy Background Apps Manager**: Real-time detection of installed RAM-heavy Android apps (Google Chrome, YouTube, TikTok, Facebook, Instagram, Twitter/X, Discord, Spotify, Firefox) with live `ps -A` execution tracking.
- **Batch & Individual App Termination**: Ability to force-stop all running preset apps or individual target apps directly from the desktop.
- **Custom Non-Native Modals & HUD Toasts**: Glassmorphic `ConfirmModal` and console-styled `ToastContainer` adhering to the `~dev/aether` design system, eliminating native browser dialogs.
- **Dynamic Theme-Reactive SVG Logo**: Vector logo component (`AetherLogo`) dynamically inheriting `--lime`, `--surface`, and `--bg` CSS variables.
- **Atmospheric Dark Themes**: Multi-palette styling (Aether Lime, Cyber Cyan, Stealth Violet, Sakura Pink, Solar Amber) with dual ambient radial glows and tinted panels, replacing flat pitch black.
- **Expanded Audio & Video Preferences**: Codec pickers (H.264, H.265, AV1, Opus, RAW, FLAC), buffer latency presets (0 ms low-latency gaming vs 50 ms smooth), theme chips, language switcher, and modifier key selectors.
- **Key Repeat Diagnostics**: In-app guidance to troubleshoot WASD/joystick stuttering caused by OS key repeat policies.

### Changed
- Replaced static `img` logo in the main header with reactive SVG component.
- Polished Performance panel layout with dedicated Phone and PC RAM metric cards.

### Fixed
- Fixed scrollbar collision in the host process list overlapping process termination buttons using `scrollbar-gutter: stable` and safety padding.
- Fixed black screen upon launching release binary by enforcing production static asset bundling (`npx tauri build --no-bundle`).

### Removed
- Removed legacy Panda desktop entries, obsolete AppImages, and duplicate application icons.

## [0.1.6] - 2026-09-28

### Added
- Dual RAM monitoring: Host PC memory metrics alongside Android device RAM stats via ADB `dumpsys meminfo`.
- Next.js Turbopack migration and static HTML export pipeline.
- Multilingual support for English, Spanish, and Simplified Chinese.

### Changed
- Refactored frontend state management with custom device and mirror hooks (`useDevices`, `useMirror`).
- Upgraded scrcpy runtime arguments to support high-frame-rate low-latency gaming.

## [0.1.5] - 2026-09-22

### Added
- Support for GG Mouse Pro activation scripts alongside Panda Mouse Pro.
- Automatic target app detector (`targetApp: "auto"`) discovering whether Panda Mouse Pro, Gamepad Pro, Touch Pro, or GG Mouse Pro is installed.
- Live activation progress log modal with real-time step-by-step diagnostic breakdown.

### Fixed
- Resolved ADB port collisions and zombie daemon cleanup when stopping mirror sessions.

## [0.1.4] - 2026-09-18

### Added
- Experimental independent display mode (`--new-display`) support on Android 10+ devices.
- Audio forwarding toggle and customizable video bitrate controls (8–32 Mbps).

### Changed
- Improved device polling performance with debounced USB connect/disconnect detection.

### Fixed
- Audio buffer underruns on Linux PulseAudio and PipeWire audio backends.

## [0.1.3] - 2026-09-15

### Added
- Shortcut modifier key configuration (`--shortcut-mod`) allowing selection between Alt, Super, and Ctrl.
- Fullscreen mode on start and stay-awake flags for uninterrupted gaming sessions.

### Changed
- Updated embedded scrcpy release to v4.1 across Windows, macOS, and Linux bundles.

### Fixed
- Window positioning and initial viewport sizing issues on multi-monitor setups.

## [0.1.2] - 2026-09-10

### Added
- Portable tool bundler (`scripts/prepare-tools.mjs`) automatically pulling and validating platform-specific `adb` and `scrcpy` binaries.
- Automated macOS Apple Silicon (arm64) and Intel (x64) notarization workflow in GitHub Actions.
- NSIS installer pre-install hooks on Windows to safely stop ADB server before upgrades.

### Fixed
- Permission issues when executing non-root daemon injection scripts on Android 12+.

## [0.1.1] - 2026-09-05

### Added
- Raw mouse mode flags (`-K`, `-M`, `--mouse-bind=++++:++++`) for direct, uncaptured camera control in shooter games.
- Turn screen off on mirror start (`--turn-screen-off`) to save device battery and prevent thermal throttling.

### Fixed
- Mouse capture release shortcut behavior on Linux desktop environments.

## [0.1.0] - 2026-09-01

### Added
- Initial release of Aether Relay desktop client.
- Low-latency screen mirroring and direct keyboard/mouse forwarding using scrcpy.
- Keymapper activation script injector for Panda Mouse Pro.
- Device discovery and connection status indicators over USB and Wi-Fi.
