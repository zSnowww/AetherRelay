//! Native desktop keymapper module (Phase 3), coexisting alongside external
//! Android mappers (Panda / GG Mouse Pro / Shizuku) and direct mirroring.

mod engine;
mod evdev;
mod profile;
mod protocol;

pub(crate) use engine::{NativeMapperState, NativeMapperStatus};
use profile::MapperProfile;
use tauri::{AppHandle, Manager, State};

pub(crate) fn stop_mapper_on_exit(app: &AppHandle) {
    if let Some(state) = app.try_state::<NativeMapperState>() {
        if let Ok(mut guard) = state.0.lock() {
            if let Some(mut running) = guard.take() {
                running.shutdown();
            }
        }
    }
}

#[tauri::command(async)]
pub(crate) fn mapper_status(
    serial: Option<String>,
    state: State<'_, NativeMapperState>,
    app: AppHandle,
) -> NativeMapperStatus {
    engine::status_snapshot(serial.as_deref(), &state, &app)
}

#[tauri::command(async)]
pub(crate) fn mapper_list_profiles(app: AppHandle) -> Result<Vec<MapperProfile>, String> {
    profile::list_profiles(&app)
}

#[tauri::command(async)]
pub(crate) fn mapper_save_profile(
    profile: MapperProfile,
    app: AppHandle,
) -> Result<MapperProfile, String> {
    profile::save_profile(&profile, &app)
}

#[tauri::command(async)]
pub(crate) fn mapper_delete_profile(id: String, app: AppHandle) -> Result<(), String> {
    profile::delete_profile(&id, &app)
}

#[tauri::command(async)]
pub(crate) fn mapper_import_bluestacks(
    raw_json: String,
    name: Option<String>,
    app: AppHandle,
) -> Result<MapperProfile, String> {
    let imported = profile::parse_bluestacks_cfg(&raw_json, name.as_deref())?;
    profile::save_profile(&imported, &app)
}

#[tauri::command(async)]
pub(crate) fn start_native_mapper(
    serial: String,
    profile_id: String,
    grab_input: Option<bool>,
    state: State<'_, NativeMapperState>,
    app: AppHandle,
) -> Result<NativeMapperStatus, String> {
    let loaded = profile::load_profile(&profile_id, &app)?;
    engine::start_session(serial, loaded, grab_input.unwrap_or(false), &state, &app)
}

#[tauri::command(async)]
pub(crate) fn stop_native_mapper(
    state: State<'_, NativeMapperState>,
    app: AppHandle,
) -> NativeMapperStatus {
    if let Ok(mut guard) = state.0.lock() {
        if let Some(mut running) = guard.take() {
            running.shutdown();
        }
    }
    engine::status_snapshot(None, &state, &app)
}

#[tauri::command(async)]
pub(crate) fn open_mapper_overlay(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("mapper-overlay") {
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(
        &app,
        "mapper-overlay",
        tauri::WebviewUrl::App("/overlay.html".into()),
    )
    .title("Aether Mapper Overlay")
    .transparent(true)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .inner_size(1280.0, 720.0)
    .center()
    .build()
    .map_err(|e| crate::errors::detail(crate::errors::MAPPER_FAILED, e))?;
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn close_mapper_overlay(app: AppHandle) {
    if let Some(win) = app.get_webview_window("mapper-overlay") {
        let _ = win.close();
    }
}
