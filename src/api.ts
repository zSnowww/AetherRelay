import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  ActivationResult,
  Device,
  DeviceMemoryStats,
  EnvironmentStatus,
  GameBoostResult,
  MapperProfile,
  MdnsDevice,
  MirrorOptions,
  MirrorState,
  NativeMapperStatus,
  PhoneProcessInfo,
  ScrcpyLogEntry,
  SessionDiagnostics,
  SessionSample,
  StutterBookmark,
  SurfaceFlingerFps,
  SystemStats,
  TuningState,
  UsbHealthStatus,
  VideoEncoderInfo,
} from "./types";

function invokeDesktop<T>(command: string, args?: Record<string, unknown>) {
  if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) {
    return Promise.reject(new Error("Esta función está disponible al abrir Aether Relay como aplicación de escritorio."));
  }
  return invoke<T>(command, args);
}

export const desktopApi = {
  environment: () => invokeDesktop<EnvironmentStatus>("check_environment"),
  devices: () => invokeDesktop<Device[]>("list_devices"),
  deviceMemory: (serial: string) => invokeDesktop<DeviceMemoryStats>("device_memory", { serial }),
  boostPhoneMemory: (serial: string, packages: string[]) => invokeDesktop<GameBoostResult>("boost_phone_memory", { serial, packages }),
  killPhoneApps: (serial: string, packages: string[], force = true) => invokeDesktop<DeviceMemoryStats>("kill_phone_apps", { serial, packages, force }),
  listPresetApps: (serial: string) => invokeDesktop<import("./types").PresetAppInfo[]>("list_preset_apps", { serial }),
  listPhoneProcesses: (serial: string) => invokeDesktop<PhoneProcessInfo[]>("list_phone_processes", { serial }),
  activateApps: (serial: string, targetApp?: string) => invokeDesktop<ActivationResult>("activate_apps", { serial, targetApp: targetApp || null }),
  deactivateApps: (serial: string) => invokeDesktop<string>("deactivate_apps", { serial }),
  checkKeymapperStatus: (serial: string) => invokeDesktop<boolean>("check_keymapper_status", { serial }),
  start: (options: MirrorOptions) => invokeDesktop<MirrorState>("start_mirror", { options }),
  stop: () => invokeDesktop<MirrorState>("stop_mirror"),
  state: () => invokeDesktop<MirrorState>("mirror_state"),
  fps: () => invokeDesktop<number | null>("mirror_fps"),
  listVideoEncoders: (serial: string) => invokeDesktop<VideoEncoderInfo[]>("list_video_encoders", { serial }),
  systemStats: () => invokeDesktop<SystemStats>("system_stats"),
  terminateProcess: (pid: number) => invokeDesktop<void>("terminate_process", { pid }),

  // ── Wireless ADB & Server Maintenance ─────────────────────────────────────
  listMdnsServices: () => invokeDesktop<MdnsDevice[]>("adb_list_mdns_services"),
  adbPair: (endpoint: string, code: string) => invokeDesktop<string>("adb_pair", { endpoint, code }),
  adbConnect: (endpoint: string) => invokeDesktop<string>("adb_connect", { endpoint }),
  adbDisconnect: (endpoint: string) => invokeDesktop<string>("adb_disconnect", { endpoint }),
  adbEnableTcpip: (serial: string, port = 5555) => invokeDesktop<string>("adb_enable_tcpip", { serial, port }),
  adbRestartServer: () => invokeDesktop<void>("adb_restart_server"),
  adbReconnectDevices: () => invokeDesktop<void>("adb_reconnect_devices"),

  // ── Reversible Android Tuning ─────────────────────────────────────────────
  getTuningState: (serial: string) => invokeDesktop<TuningState>("get_tuning_state", { serial }),
  setAnimationsDisabled: (serial: string, disabled: boolean) =>
    invokeDesktop<TuningState>("set_animations_disabled", { serial, disabled }),
  setCachedFreezerEnabled: (serial: string, enabled: boolean) =>
    invokeDesktop<TuningState>("set_cached_freezer_enabled", { serial, enabled }),
  applyGameTuning: (serial: string, pkg: string) =>
    invokeDesktop<TuningState>("apply_game_tuning", { serial, package: pkg }),
  compileGameAot: (serial: string, pkg: string) =>
    invokeDesktop<TuningState>("compile_game_aot", { serial, package: pkg }),
  setBackgroundRestricted: (serial: string, pkg: string, restricted: boolean) =>
    invokeDesktop<TuningState>("set_background_restricted", { serial, package: pkg, restricted }),
  revertAllTuning: (serial: string) => invokeDesktop<TuningState>("revert_all_tuning", { serial }),

  // ── Session Diagnostics & Stutter Toolkit ─────────────────────────────────
  sessionDiagnostics: () => invokeDesktop<SessionDiagnostics | null>("get_session_diagnostics"),
  sessionSamples: (limit?: number) => invokeDesktop<SessionSample[]>("get_session_samples", { limit }),
  markStutter: () => invokeDesktop<StutterBookmark | null>("mark_stutter"),
  stutterBookmarks: () => invokeDesktop<StutterBookmark[]>("get_stutter_bookmarks"),
  exportDiagnostics: (logs: ScrcpyLogEntry[]) => invokeDesktop<string>("export_diagnostics_json", { logs }),
  scrcpyLogs: (limit?: number) => invokeDesktop<ScrcpyLogEntry[]>("get_scrcpy_logs", { limit }),
  clearScrcpyLogs: () => invokeDesktop<void>("clear_scrcpy_logs"),
  setDiagnosticsProbes: (enabled: boolean) => invokeDesktop<void>("set_diagnostics_probes", { enabled }),

  // ── Native PC Keymapper (Phase 3) ─────────────────────────────────────────
  mapperStatus: (serial?: string) => invokeDesktop<NativeMapperStatus>("mapper_status", { serial: serial || null }),
  mapperListProfiles: () => invokeDesktop<MapperProfile[]>("mapper_list_profiles"),
  mapperSaveProfile: (profile: MapperProfile) => invokeDesktop<MapperProfile>("mapper_save_profile", { profile }),
  mapperDeleteProfile: (id: string) => invokeDesktop<void>("mapper_delete_profile", { id }),
  mapperImportBluestacks: (rawJson: string, name?: string) =>
    invokeDesktop<MapperProfile>("mapper_import_bluestacks", { rawJson, name: name || null }),
  startNativeMapper: (serial: string, profileId: string, grabInput = false) =>
    invokeDesktop<NativeMapperStatus>("start_native_mapper", { serial, profileId, grabInput }),
  stopNativeMapper: () => invokeDesktop<NativeMapperStatus>("stop_native_mapper"),
  openMapperOverlay: () => invokeDesktop<void>("open_mapper_overlay"),
  closeMapperOverlay: () => invokeDesktop<void>("close_mapper_overlay"),
  diagnoseUsbCable: () => invokeDesktop<UsbHealthStatus>("diagnose_usb_cable"),
  listForeignAdbDevices: (port = 5037) => invokeDesktop<string[]>("adb_list_foreign_devices", { port }),
  claimFromForeignAdb: (foreignPort = 5037) => invokeDesktop<void>("adb_claim_from_foreign_server", { foreignPort }),
  setTempResolution: (serial: string, width: number, height: number, density?: number) =>
    invokeDesktop<void>("set_temp_resolution", { serial, width, height, density: density ?? null }),
  confirmTempResolution: (serial: string) => invokeDesktop<void>("confirm_temp_resolution", { serial }),
  resetTempResolution: (serial: string) => invokeDesktop<void>("reset_temp_resolution", { serial }),
  probeSurfaceFlingerFps: (serial: string) => invokeDesktop<SurfaceFlingerFps | null>("probe_surfaceflinger_fps", { serial }),
};

export function onStutterMarked(callback: () => void): Promise<UnlistenFn> {
  if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) {
    return Promise.resolve(() => {});
  }
  return listen("stutter-marked", () => {
    callback();
  });
}

/** Fires when adb reports a device connected, disconnected or changing state. */
export function onDevicesChanged(callback: () => void): Promise<UnlistenFn> {
  if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) {
    return Promise.resolve(() => {});
  }
  return listen("devices-changed", () => {
    callback();
  });
}
