//! Native keymapper profile schema, persistence, default Free Fire layout,
//! and BlueStacks `.cfg` importer.

use crate::errors;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum BindingKind {
    Tap,
    Hold,
    Joystick,
    Aim,
    Swipe,
    Repeat,
    Zoom,
    Rotate,
    Scroll,
    Radial,
    Script,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MacroStep {
    /// "tap" | "down" | "move" | "up" | "wait" | "lockmouse" | "unlockmouse"
    pub(crate) op: String,
    #[serde(default)]
    pub(crate) x: Option<f32>,
    #[serde(default)]
    pub(crate) y: Option<f32>,
    #[serde(default)]
    pub(crate) wait_ms: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct KeyBinding {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) kind: BindingKind,
    /// Primary key name (e.g. "Space", "MouseLeft", "Alt").
    pub(crate) key: String,
    /// Normalized screen X coordinate (0.0..=1.0).
    pub(crate) x: f32,
    /// Normalized screen Y coordinate (0.0..=1.0).
    pub(crate) y: f32,
    #[serde(default)]
    pub(crate) x2: Option<f32>,
    #[serde(default)]
    pub(crate) y2: Option<f32>,
    #[serde(default)]
    pub(crate) radius: Option<f32>,
    #[serde(default)]
    pub(crate) key_up: Option<String>,
    #[serde(default)]
    pub(crate) key_down: Option<String>,
    #[serde(default)]
    pub(crate) key_left: Option<String>,
    #[serde(default)]
    pub(crate) key_right: Option<String>,
    #[serde(default)]
    pub(crate) interval_ms: Option<u32>,
    #[serde(default)]
    pub(crate) duration_ms: Option<u32>,
    #[serde(default)]
    pub(crate) macro_steps: Option<Vec<MacroStep>>,
}

/// Default 12-segment ballistic mouse acceleration curve (slow=precise, fast=flick).
pub(crate) const DEFAULT_BALLISTIC_CURVE: [f32; 12] = [
    0.55, 0.65, 0.78, 0.90, 1.00, 1.12, 1.25, 1.40, 1.56, 1.72, 1.88, 2.05,
];

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapperProfile {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) game_package: String,
    pub(crate) sensitivity_x: f32,
    pub(crate) sensitivity_y: f32,
    pub(crate) poll_hz: u32,
    #[serde(default)]
    pub(crate) ballistic_curve: Option<[f32; 12]>,
    pub(crate) bindings: Vec<KeyBinding>,
}

pub(crate) fn sanitize_profile_id(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "custom-profile".into()
    } else {
        trimmed.chars().take(48).collect()
    }
}

pub(crate) fn default_freefire_profile() -> MapperProfile {
    MapperProfile {
        id: "freefire-default".into(),
        name: "Free Fire (Default)".into(),
        game_package: "com.dts.freefiremax".into(),
        sensitivity_x: 1.0,
        sensitivity_y: 0.85,
        poll_hz: 500,
        ballistic_curve: Some(DEFAULT_BALLISTIC_CURVE),
        bindings: vec![
            KeyBinding {
                id: "joy-wasd".into(),
                label: "Move (WASD)".into(),
                kind: BindingKind::Joystick,
                key: "W".into(),
                x: 0.16,
                y: 0.72,
                x2: None,
                y2: None,
                radius: Some(0.09),
                key_up: Some("W".into()),
                key_down: Some("S".into()),
                key_left: Some("A".into()),
                key_right: Some("D".into()),
                interval_ms: None,
                duration_ms: None,
                macro_steps: None,
            },
            KeyBinding {
                id: "aim-cam".into(),
                label: "Aim / Look".into(),
                kind: BindingKind::Aim,
                key: "Alt".into(),
                x: 0.65,
                y: 0.50,
                x2: None,
                y2: None,
                radius: Some(0.22),
                key_up: None,
                key_down: None,
                key_left: None,
                key_right: None,
                interval_ms: None,
                duration_ms: None,
                macro_steps: None,
            },
            KeyBinding {
                id: "fire".into(),
                label: "Fire".into(),
                kind: BindingKind::Hold,
                key: "MouseLeft".into(),
                x: 0.85,
                y: 0.72,
                x2: None,
                y2: None,
                radius: None,
                key_up: None,
                key_down: None,
                key_left: None,
                key_right: None,
                interval_ms: None,
                duration_ms: None,
                macro_steps: None,
            },
            KeyBinding {
                id: "scope".into(),
                label: "Scope".into(),
                kind: BindingKind::Hold,
                key: "MouseRight".into(),
                x: 0.93,
                y: 0.52,
                x2: None,
                y2: None,
                radius: None,
                key_up: None,
                key_down: None,
                key_left: None,
                key_right: None,
                interval_ms: None,
                duration_ms: None,
                macro_steps: None,
            },
            KeyBinding {
                id: "jump".into(),
                label: "Jump".into(),
                kind: BindingKind::Tap,
                key: "Space".into(),
                x: 0.94,
                y: 0.67,
                x2: None,
                y2: None,
                radius: None,
                key_up: None,
                key_down: None,
                key_left: None,
                key_right: None,
                interval_ms: None,
                duration_ms: None,
                macro_steps: None,
            },
            KeyBinding {
                id: "crouch".into(),
                label: "Crouch".into(),
                kind: BindingKind::Tap,
                key: "C".into(),
                x: 0.89,
                y: 0.85,
                x2: None,
                y2: None,
                radius: None,
                key_up: None,
                key_down: None,
                key_left: None,
                key_right: None,
                interval_ms: None,
                duration_ms: None,
                macro_steps: None,
            },
            KeyBinding {
                id: "reload".into(),
                label: "Reload".into(),
                kind: BindingKind::Tap,
                key: "R".into(),
                x: 0.86,
                y: 0.16,
                x2: None,
                y2: None,
                radius: None,
                key_up: None,
                key_down: None,
                key_left: None,
                key_right: None,
                interval_ms: None,
                duration_ms: None,
                macro_steps: None,
            },
            KeyBinding {
                id: "sprint".into(),
                label: "Sprint".into(),
                kind: BindingKind::Tap,
                key: "Shift".into(),
                x: 0.14,
                y: 0.45,
                x2: None,
                y2: None,
                radius: None,
                key_up: None,
                key_down: None,
                key_left: None,
                key_right: None,
                interval_ms: None,
                duration_ms: None,
                macro_steps: None,
            },
        ],
    }
}

fn profiles_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?
        .join("mapper-profiles");
    fs::create_dir_all(&dir).map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?;
    Ok(dir)
}

pub(crate) fn list_profiles(app: &AppHandle) -> Result<Vec<MapperProfile>, String> {
    let dir = profiles_dir(app)?;
    let mut profiles = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(profile) = serde_json::from_str::<MapperProfile>(&raw) {
                    profiles.push(profile);
                }
            }
        }
    }
    if profiles.is_empty() {
        let default = default_freefire_profile();
        let _ = save_profile(&default, app);
        profiles.push(default);
    }
    profiles.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(profiles)
}

pub(crate) fn load_profile(id: &str, app: &AppHandle) -> Result<MapperProfile, String> {
    let safe = sanitize_profile_id(id);
    let path = profiles_dir(app)?.join(format!("{safe}.json"));
    if path.is_file() {
        let raw = fs::read_to_string(&path).map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?;
        return serde_json::from_str(&raw).map_err(|e| errors::detail(errors::MAPPER_FAILED, e));
    }
    if safe == "freefire-default" {
        return Ok(default_freefire_profile());
    }
    Err(errors::detail(errors::MAPPER_FAILED, format!("Profile not found: {safe}")))
}

pub(crate) fn save_profile(profile: &MapperProfile, app: &AppHandle) -> Result<MapperProfile, String> {
    let mut clean = profile.clone();
    clean.id = sanitize_profile_id(&clean.id);
    clean.poll_hz = match clean.poll_hz {
        125 | 250 | 500 | 1000 => clean.poll_hz,
        _ => 500,
    };
    clean.sensitivity_x = clean.sensitivity_x.clamp(0.05, 10.0);
    clean.sensitivity_y = clean.sensitivity_y.clamp(0.05, 10.0);
    for b in &mut clean.bindings {
        b.x = b.x.clamp(0.0, 1.0);
        b.y = b.y.clamp(0.0, 1.0);
        if let Some(x2) = b.x2 {
            b.x2 = Some(x2.clamp(0.0, 1.0));
        }
        if let Some(y2) = b.y2 {
            b.y2 = Some(y2.clamp(0.0, 1.0));
        }
    }
    let path = profiles_dir(app)?.join(format!("{}.json", clean.id));
    let json = serde_json::to_string_pretty(&clean)
        .map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?;
    fs::write(path, json).map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?;
    Ok(clean)
}

pub(crate) fn delete_profile(id: &str, app: &AppHandle) -> Result<(), String> {
    let safe = sanitize_profile_id(id);
    let path = profiles_dir(app)?.join(format!("{safe}.json"));
    if path.is_file() {
        fs::remove_file(path).map_err(|e| errors::detail(errors::MAPPER_FAILED, e))?;
    }
    Ok(())
}

fn normalize_bluestacks_key(raw: &str) -> String {
    match raw.trim() {
        "MouseLButton" => "MouseLeft".into(),
        "MouseRButton" => "MouseRight".into(),
        "MouseMButton" => "MouseMiddle".into(),
        "LeftAlt" | "Alt" => "Alt".into(),
        "LeftShift" | "Shift" => "Shift".into(),
        "LeftControl" | "Ctrl" => "Ctrl".into(),
        "Space" => "Space".into(),
        other => other.to_string(),
    }
}

fn normalize_coord(v: Option<f64>) -> f32 {
    let raw = v.unwrap_or(50.0) as f32;
    if raw > 1.0 {
        (raw / 100.0).clamp(0.0, 1.0)
    } else {
        raw.clamp(0.0, 1.0)
    }
}

/// Import a BlueStacks `.cfg` JSON scheme (`ControlSchemes` / `GameControls`).
pub(crate) fn parse_bluestacks_cfg(raw_json: &str, name: Option<&str>) -> Result<MapperProfile, String> {
    let root: Value = serde_json::from_str(raw_json)
        .map_err(|e| errors::detail(errors::INVALID_INPUT, format!("BlueStacks JSON: {e}")))?;

    let scheme = root
        .get("ControlSchemes")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.iter().find(|s| s.get("Selected").and_then(|b| b.as_bool()) == Some(true)).or_else(|| arr.first()))
        .ok_or_else(|| errors::detail(errors::INVALID_INPUT, "Missing ControlSchemes"))?;

    let controls = scheme
        .get("GameControls")
        .and_then(|v| v.as_array())
        .ok_or_else(|| errors::detail(errors::INVALID_INPUT, "Missing GameControls"))?;

    let scheme_name = name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| scheme.get("Name").and_then(|v| v.as_str()).map(str::to_string))
        .unwrap_or_else(|| "BlueStacks Import".into());

    let mut bindings = Vec::new();
    let mut sens_x = 1.0f32;
    let mut sens_y = 0.85f32;

    for (idx, ctrl) in controls.iter().enumerate() {
        let ctrl_type = ctrl.get("Type").and_then(|v| v.as_str()).unwrap_or("");
        let x = normalize_coord(ctrl.get("X").and_then(|v| v.as_f64()));
        let y = normalize_coord(ctrl.get("Y").and_then(|v| v.as_f64()));

        match ctrl_type {
            "Tap" | "TapRepeat" => {
                let Some(key_raw) = ctrl.get("Key").and_then(|v| v.as_str()) else {
                    continue;
                };
                if key_raw.is_empty() {
                    continue;
                }
                let kind = if ctrl_type == "TapRepeat" {
                    BindingKind::Repeat
                } else {
                    BindingKind::Tap
                };
                bindings.push(KeyBinding {
                    id: format!("bs-tap-{idx}"),
                    label: key_raw.to_string(),
                    kind,
                    key: normalize_bluestacks_key(key_raw),
                    x,
                    y,
                    x2: None,
                    y2: None,
                    radius: None,
                    key_up: None,
                    key_down: None,
                    key_left: None,
                    key_right: None,
                    interval_ms: if ctrl_type == "TapRepeat" { Some(80) } else { None },
                    duration_ms: None,
                    macro_steps: None,
                });
            }
            "Dpad" => {
                let r = ctrl
                    .get("XRadius")
                    .and_then(|v| v.as_f64())
                    .map(|v| (if v > 1.0 { v / 100.0 } else { v }) as f32)
                    .unwrap_or(0.08)
                    .clamp(0.02, 0.3);
                bindings.push(KeyBinding {
                    id: format!("bs-dpad-{idx}"),
                    label: "D-Pad".into(),
                    kind: BindingKind::Joystick,
                    key: normalize_bluestacks_key(ctrl.get("KeyUp").and_then(|v| v.as_str()).unwrap_or("W")),
                    x,
                    y,
                    x2: None,
                    y2: None,
                    radius: Some(r),
                    key_up: Some(normalize_bluestacks_key(ctrl.get("KeyUp").and_then(|v| v.as_str()).unwrap_or("W"))),
                    key_down: Some(normalize_bluestacks_key(ctrl.get("KeyDown").and_then(|v| v.as_str()).unwrap_or("S"))),
                    key_left: Some(normalize_bluestacks_key(ctrl.get("KeyLeft").and_then(|v| v.as_str()).unwrap_or("A"))),
                    key_right: Some(normalize_bluestacks_key(ctrl.get("KeyRight").and_then(|v| v.as_str()).unwrap_or("D"))),
                    interval_ms: None,
                    duration_ms: None,
                    macro_steps: None,
                });
            }
            "Pan" => {
                let toggle = ctrl
                    .get("KeyStartStop")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Alt");
                if let Some(sx) = ctrl.get("Sensitivity").and_then(|v| v.as_f64()) {
                    sens_x = (sx as f32).clamp(0.1, 8.0);
                }
                if let Some(ratio) = ctrl.get("SensitivityRatioY").and_then(|v| v.as_f64()) {
                    sens_y = (sens_x * ratio as f32).clamp(0.1, 8.0);
                }
                bindings.push(KeyBinding {
                    id: format!("bs-aim-{idx}"),
                    label: "Aim".into(),
                    kind: BindingKind::Aim,
                    key: normalize_bluestacks_key(toggle),
                    x,
                    y,
                    x2: None,
                    y2: None,
                    radius: Some(0.22),
                    key_up: None,
                    key_down: None,
                    key_left: None,
                    key_right: None,
                    interval_ms: None,
                    duration_ms: None,
                    macro_steps: None,
                });
            }
            _ => {}
        }
    }

    if bindings.is_empty() {
        return Err(errors::detail(
            errors::INVALID_INPUT,
            "No supported bindings found in BlueStacks config",
        ));
    }

    Ok(MapperProfile {
        id: sanitize_profile_id(&scheme_name),
        name: scheme_name,
        game_package: "com.dts.freefiremax".into(),
        sensitivity_x: sens_x,
        sensitivity_y: sens_y,
        poll_hz: 500,
        ballistic_curve: Some(DEFAULT_BALLISTIC_CURVE),
        bindings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bluestacks_cfg_controls() {
        let sample = r#"{
            "ControlSchemes": [{
                "Name": "Standard",
                "Selected": true,
                "GameControls": [
                    { "Type": "Tap", "Key": "Space", "X": 90.0, "Y": 70.0 },
                    { "Type": "Dpad", "KeyUp": "W", "KeyDown": "S", "KeyLeft": "A", "KeyRight": "D", "X": 15.0, "Y": 75.0, "XRadius": 8.0 },
                    { "Type": "Pan", "KeyStartStop": "LeftAlt", "X": 65.0, "Y": 50.0, "Sensitivity": 1.2, "SensitivityRatioY": 0.8 }
                ]
            }]
        }"#;
        let profile = parse_bluestacks_cfg(sample, Some("My FreeFire")).unwrap();
        assert_eq!(profile.id, "my-freefire");
        assert_eq!(profile.bindings.len(), 3);
        assert_eq!(profile.bindings[0].kind, BindingKind::Tap);
        assert!((profile.bindings[0].x - 0.9).abs() < 0.01);
        assert_eq!(profile.bindings[1].kind, BindingKind::Joystick);
        assert_eq!(profile.bindings[2].kind, BindingKind::Aim);
        assert_eq!(profile.bindings[2].key, "Alt");
        assert!((profile.sensitivity_x - 1.2).abs() < 0.01);
    }

    #[test]
    fn default_freefire_profile_contains_core_bindings() {
        let p = default_freefire_profile();
        assert!(p.bindings.iter().any(|b| b.kind == BindingKind::Joystick));
        assert!(p.bindings.iter().any(|b| b.kind == BindingKind::Aim));
        assert!(p.bindings.iter().any(|b| b.key == "MouseLeft"));
    }
}
