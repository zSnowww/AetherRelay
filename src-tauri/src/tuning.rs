//! Reversible rootless Android performance tuning with a per-device JSON ledger.

use crate::device::command_error;
use crate::errors;
use crate::tools::{hidden_command, resolve_tool};
use crate::types::TuningState;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager};

const ANIMATION_KEYS: [&str; 3] = [
    "window_animation_scale",
    "transition_animation_scale",
    "animator_duration_scale",
];

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct DeviceLedger {
    animations: Option<[String; 3]>,
    cached_apps_freezer: Option<String>,
    game_modes: HashMap<String, String>,
    standby_buckets: HashMap<String, String>,
    doze_added: Vec<String>,
    restricted_appops: HashMap<String, String>,
    aot_compiled: Vec<String>,
}

type FullLedger = HashMap<String, DeviceLedger>;

pub(crate) fn is_valid_package_name(pkg: &str) -> bool {
    let trimmed = pkg.trim();
    !trimmed.is_empty()
        && trimmed.contains('.')
        && !trimmed.starts_with('.')
        && !trimmed.ends_with('.')
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_'))
}

fn ledger_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| errors::detail(errors::TUNING_FAILED, e))?;
    fs::create_dir_all(&dir).map_err(|e| errors::detail(errors::TUNING_FAILED, e))?;
    Ok(dir.join("tuning-ledger.json"))
}

fn load_ledger(app: &AppHandle) -> FullLedger {
    let Ok(path) = ledger_path(app) else {
        return HashMap::new();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_ledger(app: &AppHandle, ledger: &FullLedger) -> Result<(), String> {
    let path = ledger_path(app)?;
    let raw = serde_json::to_string_pretty(ledger)
        .map_err(|e| errors::detail(errors::TUNING_FAILED, e))?;
    fs::write(path, raw).map_err(|e| errors::detail(errors::TUNING_FAILED, e))
}

fn adb_shell(adb: &Path, serial: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd_args = Vec::with_capacity(args.len() + 3);
    cmd_args.extend(["-s", serial, "shell"]);
    cmd_args.extend(args);
    let output = hidden_command(adb)
        .args(&cmd_args)
        .output()
        .map_err(|e| errors::detail(errors::ADB_FAILED, e))?;
    if !output.status.success() {
        return Err(errors::detail(errors::TUNING_FAILED, command_error(&output)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn normalize_setting(val: &str, fallback: &str) -> String {
    let t = val.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("null") {
        fallback.to_string()
    } else {
        t.to_string()
    }
}

fn ledger_to_state(serial: &str, ledger: &DeviceLedger) -> TuningState {
    let mut restricted_packages: Vec<String> = ledger.restricted_appops.keys().cloned().collect();
    restricted_packages.sort();
    let game_package = ledger
        .game_modes
        .keys()
        .next()
        .or_else(|| ledger.standby_buckets.keys().next())
        .cloned();
    let has_revertible_changes = ledger.animations.is_some()
        || ledger.cached_apps_freezer.is_some()
        || !ledger.game_modes.is_empty()
        || !ledger.standby_buckets.is_empty()
        || !ledger.doze_added.is_empty()
        || !ledger.restricted_appops.is_empty();
    TuningState {
        serial: serial.to_string(),
        game_package,
        animations_off: ledger.animations.is_some(),
        cached_apps_freezer: ledger.cached_apps_freezer.is_some(),
        game_mode_active: !ledger.game_modes.is_empty(),
        standby_active: !ledger.standby_buckets.is_empty(),
        doze_whitelisted: !ledger.doze_added.is_empty(),
        restricted_packages,
        aot_compiled_packages: ledger.aot_compiled.clone(),
        has_revertible_changes,
    }
}

#[tauri::command(async)]
pub(crate) fn get_tuning_state(serial: String, app: AppHandle) -> Result<TuningState, String> {
    let ledger = load_ledger(&app);
    let entry = ledger.get(&serial).cloned().unwrap_or_default();
    Ok(ledger_to_state(&serial, &entry))
}

#[tauri::command(async)]
pub(crate) fn set_animations_disabled(
    serial: String,
    disabled: bool,
    app: AppHandle,
) -> Result<TuningState, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let mut full = load_ledger(&app);
    let entry = full.entry(serial.clone()).or_default();

    if disabled {
        if entry.animations.is_none() {
            let mut prev = [String::new(), String::new(), String::new()];
            for (i, key) in ANIMATION_KEYS.iter().enumerate() {
                let raw = adb_shell(&adb, &serial, &["settings", "get", "global", key])
                    .unwrap_or_else(|_| "1.0".into());
                prev[i] = normalize_setting(&raw, "1.0");
            }
            entry.animations = Some(prev);
        }
        for key in ANIMATION_KEYS {
            adb_shell(&adb, &serial, &["settings", "put", "global", key, "0"])?;
        }
    } else {
        let restore = entry
            .animations
            .take()
            .unwrap_or_else(|| ["1.0".into(), "1.0".into(), "1.0".into()]);
        for (key, value) in ANIMATION_KEYS.iter().zip(restore.iter()) {
            let _ = adb_shell(&adb, &serial, &["settings", "put", "global", key, value]);
        }
    }

    let state = ledger_to_state(&serial, entry);
    save_ledger(&app, &full)?;
    Ok(state)
}

#[tauri::command(async)]
pub(crate) fn set_cached_freezer_enabled(
    serial: String,
    enabled: bool,
    app: AppHandle,
) -> Result<TuningState, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let mut full = load_ledger(&app);
    let entry = full.entry(serial.clone()).or_default();

    if enabled {
        if entry.cached_apps_freezer.is_none() {
            let raw = adb_shell(
                &adb,
                &serial,
                &["settings", "get", "global", "cached_apps_freezer"],
            )
            .unwrap_or_else(|_| "device_default".into());
            entry.cached_apps_freezer = Some(normalize_setting(&raw, "device_default"));
        }
        adb_shell(
            &adb,
            &serial,
            &["settings", "put", "global", "cached_apps_freezer", "enabled"],
        )?;
    } else {
        let prev = entry
            .cached_apps_freezer
            .take()
            .unwrap_or_else(|| "device_default".into());
        let _ = adb_shell(
            &adb,
            &serial,
            &["settings", "put", "global", "cached_apps_freezer", &prev],
        );
    }

    let state = ledger_to_state(&serial, entry);
    save_ledger(&app, &full)?;
    Ok(state)
}

fn parse_game_mode(stdout: &str) -> Option<String> {
    // Android 15 `cmd game list-modes <pkg>` outputs:
    // "com.example current mode: standard, available game modes: [standard,custom]"
    let (_, after) = stdout.split_once("current mode:")?;
    let mode = after.split(',').next()?.trim().to_ascii_lowercase();
    match mode.as_str() {
        "standard" | "performance" | "battery" | "custom" => Some(mode),
        _ => None,
    }
}

#[tauri::command(async)]
pub(crate) fn apply_game_tuning(
    serial: String,
    package: String,
    app: AppHandle,
) -> Result<TuningState, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let pkg = package.trim().to_string();
    if !is_valid_package_name(&pkg) {
        return Err(errors::detail(errors::INVALID_PACKAGE, pkg));
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let mut full = load_ledger(&app);
    let entry = full.entry(serial.clone()).or_default();

    // 1. Android 12+ Game Mode API (read via `list-modes` because Android 15 `mode <pkg>` rejects missing mode arg).
    if let Ok(modes_out) = adb_shell(&adb, &serial, &["cmd", "game", "list-modes", &pkg]) {
        if let Some(prev_mode) = parse_game_mode(&modes_out) {
            if modes_out.contains("performance")
                && adb_shell(&adb, &serial, &["cmd", "game", "mode", "performance", &pkg]).is_ok()
            {
                entry.game_modes.entry(pkg.clone()).or_insert(prev_mode);
            }
        }
    }

    // 2. App Standby Bucket -> active.
    let prev_bucket = adb_shell(&adb, &serial, &["am", "get-standby-bucket", &pkg])
        .unwrap_or_else(|_| "active".into());
    if adb_shell(&adb, &serial, &["am", "set-standby-bucket", &pkg, "active"]).is_ok() {
        entry
            .standby_buckets
            .entry(pkg.clone())
            .or_insert_with(|| normalize_standby_bucket(&prev_bucket));
    }

    // 3. Doze whitelist (only record if not already present).
    let already_whitelisted = adb_shell(&adb, &serial, &["dumpsys", "deviceidle", "whitelist"])
        .map(|out| out.lines().any(|line| line.contains(&pkg)))
        .unwrap_or(false);
    if !already_whitelisted {
        let plus_pkg = format!("+{pkg}");
        if adb_shell(&adb, &serial, &["dumpsys", "deviceidle", "whitelist", &plus_pkg]).is_ok()
            && !entry.doze_added.contains(&pkg)
        {
            entry.doze_added.push(pkg);
        }
    }

    let state = ledger_to_state(&serial, entry);
    save_ledger(&app, &full)?;
    Ok(state)
}

fn normalize_standby_bucket(raw: &str) -> String {
    match raw.trim() {
        "5" | "exempted" => "active".into(),
        "10" | "active" => "active".into(),
        "20" | "working_set" => "working_set".into(),
        "30" | "frequent" => "frequent".into(),
        "40" | "rare" => "rare".into(),
        "45" | "restricted" => "restricted".into(),
        _ => "working_set".into(),
    }
}

#[tauri::command(async)]
pub(crate) fn compile_game_aot(
    serial: String,
    package: String,
    app: AppHandle,
) -> Result<TuningState, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let pkg = package.trim().to_string();
    if !is_valid_package_name(&pkg) {
        return Err(errors::detail(errors::INVALID_PACKAGE, pkg));
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    adb_shell(&adb, &serial, &["cmd", "package", "compile", "-m", "speed", "-f", &pkg])?;

    let mut full = load_ledger(&app);
    let entry = full.entry(serial.clone()).or_default();
    if !entry.aot_compiled.contains(&pkg) {
        entry.aot_compiled.push(pkg);
    }
    let state = ledger_to_state(&serial, entry);
    save_ledger(&app, &full)?;
    Ok(state)
}

fn parse_appops_mode(stdout: &str) -> String {
    let lower = stdout.to_ascii_lowercase();
    if lower.contains("ignore") {
        "ignore".into()
    } else if lower.contains("deny") {
        "deny".into()
    } else if lower.contains("allow") {
        "allow".into()
    } else {
        "default".into()
    }
}

#[tauri::command(async)]
pub(crate) fn set_background_restricted(
    serial: String,
    package: String,
    restricted: bool,
    app: AppHandle,
) -> Result<TuningState, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let pkg = package.trim().to_string();
    if !is_valid_package_name(&pkg) {
        return Err(errors::detail(errors::INVALID_PACKAGE, pkg));
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let mut full = load_ledger(&app);
    let entry = full.entry(serial.clone()).or_default();

    if restricted {
        let prev = adb_shell(
            &adb,
            &serial,
            &["cmd", "appops", "get", &pkg, "RUN_ANY_IN_BACKGROUND"],
        )
        .map(|s| parse_appops_mode(&s))
        .unwrap_or_else(|_| "default".into());
        adb_shell(
            &adb,
            &serial,
            &["cmd", "appops", "set", &pkg, "RUN_ANY_IN_BACKGROUND", "deny"],
        )?;
        entry.restricted_appops.entry(pkg).or_insert(prev);
    } else {
        let prev = entry
            .restricted_appops
            .remove(&pkg)
            .unwrap_or_else(|| "default".into());
        let _ = adb_shell(
            &adb,
            &serial,
            &["cmd", "appops", "set", &pkg, "RUN_ANY_IN_BACKGROUND", &prev],
        );
    }

    let state = ledger_to_state(&serial, entry);
    save_ledger(&app, &full)?;
    Ok(state)
}

#[tauri::command(async)]
pub(crate) fn revert_all_tuning(serial: String, app: AppHandle) -> Result<TuningState, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let mut full = load_ledger(&app);
    let prev = full.remove(&serial).unwrap_or_default();

    if let Some(anims) = prev.animations {
        for (key, val) in ANIMATION_KEYS.iter().zip(anims.iter()) {
            let _ = adb_shell(&adb, &serial, &["settings", "put", "global", key, val]);
        }
    }
    if let Some(freezer) = prev.cached_apps_freezer {
        let _ = adb_shell(
            &adb,
            &serial,
            &["settings", "put", "global", "cached_apps_freezer", &freezer],
        );
    }
    for (pkg, mode) in prev.game_modes {
        let _ = adb_shell(&adb, &serial, &["cmd", "game", "mode", &mode, &pkg]);
    }
    for (pkg, bucket) in prev.standby_buckets {
        let _ = adb_shell(&adb, &serial, &["am", "set-standby-bucket", &pkg, &bucket]);
    }
    for pkg in prev.doze_added {
        let minus = format!("-{pkg}");
        let _ = adb_shell(&adb, &serial, &["dumpsys", "deviceidle", "whitelist", &minus]);
    }
    for (pkg, mode) in prev.restricted_appops {
        let _ = adb_shell(
            &adb,
            &serial,
            &["cmd", "appops", "set", &pkg, "RUN_ANY_IN_BACKGROUND", &mode],
        );
    }

    let remaining = DeviceLedger {
        aot_compiled: prev.aot_compiled,
        ..DeviceLedger::default()
    };
    if !remaining.aot_compiled.is_empty() {
        full.insert(serial.clone(), remaining.clone());
    }
    save_ledger(&app, &full)?;
    Ok(ledger_to_state(&serial, &remaining))
}

const GUARDA_SCRIPT_PATH: &str = "/data/local/tmp/aether_guarda.sh";
const GUARDA_HB_PATH: &str = "/data/local/tmp/aether_guarda.hb";

/// Apply a temporary `wm size` / `wm density` override guarded by an autonomous
/// watchdog script on the device that resets both after 15 s without confirmation.
#[tauri::command(async)]
pub(crate) fn set_temp_resolution(
    serial: String,
    width: u32,
    height: u32,
    density: Option<u32>,
    app: AppHandle,
) -> Result<(), String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    if !(480..=4096).contains(&width) || !(480..=4096).contains(&height) {
        return Err(errors::detail(errors::INVALID_INPUT, "resolution out of range"));
    }
    if let Some(d) = density {
        if !(120..=640).contains(&d) {
            return Err(errors::detail(errors::INVALID_INPUT, "density out of range"));
        }
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let script = format!(
        "echo ok > {GUARDA_HB_PATH}\n\
         START=$(stat -c %Y {GUARDA_HB_PATH} 2>/dev/null || echo 0)\n\
         i=0\n\
         while [ $i -lt 15 ]; do\n\
           sleep 1\n\
           [ -f {GUARDA_HB_PATH} ] || exit 0\n\
           NOW=$(stat -c %Y {GUARDA_HB_PATH} 2>/dev/null || echo 0)\n\
           if [ \"$NOW\" != \"$START\" ]; then exit 0; fi\n\
           i=$((i+1))\n\
         done\n\
         wm size reset\n\
         wm density reset\n\
         rm -f {GUARDA_HB_PATH} {GUARDA_SCRIPT_PATH}\n\
         cmd notification post -S bigtext -t 'Aether Relay' aether_guarda 'Resolution reverted automatically' 2>/dev/null || true\n"
    );
    let setup_cmd = format!(
        "cat <<'EOF' > {GUARDA_SCRIPT_PATH}\n{script}EOF\nchmod 700 {GUARDA_SCRIPT_PATH}\nsetsid nohup sh {GUARDA_SCRIPT_PATH} >/dev/null 2>&1 &"
    );
    adb_shell(&adb, &serial, &[&setup_cmd])?;
    adb_shell(&adb, &serial, &["wm", "size", &format!("{width}x{height}")])?;
    if let Some(d) = density {
        adb_shell(&adb, &serial, &["wm", "density", &d.to_string()])?;
    }
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn confirm_temp_resolution(serial: String, app: AppHandle) -> Result<(), String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    adb_shell(&adb, &serial, &["rm", "-f", GUARDA_HB_PATH, GUARDA_SCRIPT_PATH])?;
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn reset_temp_resolution(serial: String, app: AppHandle) -> Result<(), String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let _ = adb_shell(&adb, &serial, &["rm", "-f", GUARDA_HB_PATH, GUARDA_SCRIPT_PATH]);
    adb_shell(&adb, &serial, &["wm", "size", "reset"])?;
    adb_shell(&adb, &serial, &["wm", "density", "reset"])?;
    Ok(())
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_android_package_names() {
        assert!(is_valid_package_name("com.dts.freefiremax"));
        assert!(is_valid_package_name("com.example.my_app"));
        assert!(!is_valid_package_name("badpkg"));
        assert!(!is_valid_package_name("com.bad;rm -rf /"));
        assert!(!is_valid_package_name(".leading.dot"));
    }

    #[test]
    fn parses_android_15_game_modes_output() {
        let out = "com.dts.freefireth current mode: standard, available game modes: [standard,custom]";
        assert_eq!(parse_game_mode(out).as_deref(), Some("standard"));
        assert_eq!(parse_game_mode("unexpected"), None);
    }

    #[test]
    fn normalizes_standby_buckets_and_appops() {
        assert_eq!(normalize_standby_bucket("10"), "active");
        assert_eq!(normalize_standby_bucket("20"), "working_set");
        assert_eq!(normalize_standby_bucket("40"), "rare");
        assert_eq!(parse_appops_mode("RUN_ANY_IN_BACKGROUND: ignore"), "ignore");
        assert_eq!(parse_appops_mode("RUN_ANY_IN_BACKGROUND: deny"), "deny");
        assert_eq!(parse_appops_mode("No operations."), "default");
    }
}
