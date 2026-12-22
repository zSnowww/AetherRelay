import { desktopApi } from "../api";
import React from "react";
import { CircleHelp } from "lucide-react";
import { NativeMapperPanel } from "./mapper/NativeMapperPanel";
import type { MirrorOptions, ToastNotification } from "../types";

interface SettingsPanelProps {
  actions?: React.ReactNode;
  profile?: React.ReactNode;
  options: MirrorOptions;
  setOptions: React.Dispatch<React.SetStateAction<MirrorOptions>>;
  onOpenTransparency?: () => void;
  onNotify?: (toast: Omit<ToastNotification, "id">) => void;
  t: (key: any, values?: any) => string;
}

export function SettingsPanel({
  actions,
  profile,
  options,
  setOptions,
  onOpenTransparency,
  onNotify,
  t,
}: SettingsPanelProps) {
  const mode = options.mappingMode ?? "external";
  const isExternalMode = mode === "external";
  const isNativeMode = mode === "native";
  const updateOption = <K extends keyof MirrorOptions>(key: K, value: MirrorOptions[K]) => {
    setOptions((prev) => ({ ...prev, [key]: value }));
  };

  return (
    <>
      <div className="group">
        <div className="stack">
          <h3>{t("mappingMode")}</h3>
          <div className="modes" role="radiogroup" aria-label={t("mappingMode")}>
            {(["direct", "external", "native"] as const).map((id) => (
              <label key={id}>
                <input
                  type="radio"
                  name="control"
                  checked={mode === id}
                  onChange={() => updateOption("mappingMode", id)}
                />
                {t(
                  id === "direct"
                    ? "mappingModeDirect"
                    : id === "external"
                      ? "mappingModeExternal"
                      : "mappingModeNative",
                )}
              </label>
            ))}
          </div>
          <p className="hint">
            {isNativeMode
              ? t("mappingModeNativeDesc")
              : isExternalMode
                ? t("mappingModeExternalDesc")
                : t("mappingModeDirectDesc")}
          </p>
        </div>

        {isExternalMode && (
          <div className="toolbar mapper-actions">
            <label className="field">
              <div className="field-label-row">
                <span>{t("selectKeymapper")}</span>
                {onOpenTransparency && (
                  <button
                    type="button"
                    className="field-inline-link"
                    onClick={(e) => {
                      e.preventDefault();
                      onOpenTransparency();
                    }}
                    title={t("tabTransparency")}
                  >
                    <CircleHelp size={12} aria-hidden="true" />
                    <span>{t("transparencyBadge")}</span>
                  </button>
                )}
              </div>
              <select
                value={options.targetApp ?? "auto"}
                onChange={(e) => updateOption("targetApp", e.target.value)}
              >
                <option value="auto">{t("autoDetect")}</option>
                <option value="GG Mouse Pro">{t("ggMousePro")}</option>
                <option value="Panda Mouse Pro">{t("pandaMousePro")}</option>
                <option value="Panda Gamepad Pro">{t("pandaGamepadPro")}</option>
                <option value="Panda Touch Pro">{t("pandaTouchPro")}</option>
              </select>
            </label>
            {actions}
          </div>
        )}
        {isNativeMode && (
          <details>
            <summary>{t("nativeMapperTitle")}</summary>
            <NativeMapperPanel selectedSerial={options.serial} onNotify={onNotify} t={t} />
          </details>
        )}
      </div>

      <section className="group">
        <div className="line">
          <h3>{t("streamProfile")}</h3>
          {profile}
        </div>
        <StreamFields options={options} setOptions={setOptions} t={t} />
      </section>
    </>
  );
}
export function StreamFields({ options, setOptions, t }: SettingsPanelProps) {
  const [expanded, expand] = React.useState(false);
  const [scanning, scan] = React.useState(false);
  const [encoders, show] = React.useState<{ serial: string; names: string[]; error?: string }>();
  async function detect() {
    scan(true);
    try {
      const result = await desktopApi.listVideoEncoders(options.serial);
      show({ serial: options.serial, names: result.map((e) => e.name) });
    } catch (e) {
      show({ serial: options.serial, names: [], error: String(e) });
    } finally {
      scan(false);
    }
  }
  const found = encoders?.serial === options.serial ? encoders : undefined;
  const isExternalMode = (options.mappingMode ?? "external") === "external";
  const isNativeMode = options.mappingMode === "native";
  function updateOption<K extends keyof MirrorOptions>(key: K, value: MirrorOptions[K]) {
    setOptions((prev) => ({ ...prev, [key]: value }));
  }
  return (
    <>
      <div className="fields">
        <label className="field">
          <span>{t("maxResolution")}</span>
          <select value={options.maxSize} onChange={(e) => updateOption("maxSize", parseInt(e.target.value, 10))}>
            <option value="1280">1280 px</option>
            <option value="1440">1440 px</option>
            <option value="1600">1600 px</option>
            <option value="1920">1920 px</option>
            <option value="2560">2560 px</option>
          </select>
        </label>

        <label className="field">
          <span>{t("videoBitrate")}</span>
          <select
            value={options.videoBitRateMbps}
            onChange={(e) => updateOption("videoBitRateMbps", parseInt(e.target.value, 10))}
          >
            <option value="8">8 Mbps</option>
            <option value="12">12 Mbps ({t("recommended")})</option>
            <option value="24">24 Mbps</option>
            <option value="48">48 Mbps</option>
          </select>
        </label>

        <label className="field">
          <span>{t("maxFps")}</span>
          <select value={options.maxFps} onChange={(e) => updateOption("maxFps", parseInt(e.target.value, 10))}>
            <option value="60">60 FPS ({t("recommended")})</option>
            <option value="90">90 FPS</option>
            <option value="120">120 FPS</option>
          </select>
        </label>
      </div>

      <div className="fields">
        <label className="field">
          <span>{t("videoCodecLabel")}</span>
          <select
            value={options.videoCodec ?? "auto"}
            onChange={(e) => updateOption("videoCodec", e.target.value)}
          >
            {["auto", "h264", "h265", "av1"].map((v) => (
              <option key={v} value={v}>
                {v === "auto" ? t("autoDetect") : v.toUpperCase()}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>{t("audioCodecLabel")}</span>
          <select
            disabled={!options.audio}
            value={options.audioCodec ?? "auto"}
            onChange={(e) => updateOption("audioCodec", e.target.value)}
          >
            {["auto", "raw", "flac"].map((v) => (
              <option value={v} key={v}>
                {v === "auto" ? t("audioCodecAuto") : v.toUpperCase()}
              </option>
            ))}
          </select>
        </label>
        <label className="toggle-row">
          {t("audioForwarding")}
          <input
            type="checkbox"
            checked={options.audio}
            onChange={(e) => updateOption("audio", e.target.checked)}
          />
          <i />
        </label>
      </div>
      <details className="advanced" onToggle={(e) => expand(e.currentTarget.open)}>
        <summary>{t("advancedStream")}</summary>
        {expanded && (
          <div className="stack">
            <div className="split">
              <h4>{t("videoNav")}</h4>
              <button type="button" className="secondary" disabled={scanning || !options.serial} onClick={detect}>
                {t(scanning ? "preparing" : "scanEncodersBtn")}
              </button>
            </div>
            {found && (
              <small role="status">
                {found.error ||
                  t(found.names.length ? "encodersFound" : "encodersEmpty", { count: found.names.length })}
              </small>
            )}
            <div className="fields">
              <label className="field">
                <span>{t("videoEncoderLabel")}</span>
                <select
                  value={options.videoEncoder || "auto"}
                  onChange={(e) => updateOption("videoEncoder", e.target.value)}
                >
                  <option value="auto">{t("encoderAuto")}</option>
                  {[...new Set([options.videoEncoder, ...(found?.names ?? [])])]
                    .filter((v) => v && v !== "auto")
                    .map((v) => (
                      <option key={v}>{v}</option>
                    ))}
                </select>
              </label>
              <label className="field">
                <span>{t("videoBufferOption")}</span>
                <select
                  value={options.videoBufferMs ?? 0}
                  onChange={(e) => updateOption("videoBufferMs", Number(e.target.value))}
                >
                  {Array.from(new Set([0, 10, 20, 50, options.videoBufferMs ?? 0])).map((v) => (
                    <option key={v} value={v}>
                      {v} ms
                    </option>
                  ))}
                </select>
              </label>
            </div>
            <h4>{t("audioNav")}</h4>
            <div className="fields">
              <label className="field">
                <span>{t("audioBufferLabel")}</span>
                <select
                  value={options.audioBufferMs ?? 100}
                  onChange={(e) => updateOption("audioBufferMs", Number(e.target.value))}
                >
                  {Array.from(new Set([50, 100, 200, options.audioBufferMs ?? 100])).map((v) => (
                    <option key={v} value={v}>
                      {v} ms
                    </option>
                  ))}
                </select>
              </label>
            </div>
            <h4>{t("screenNav")}</h4>
            <div className="fields">
              <label className="toggle-row">
                {t("turnScreenOff")}
                <input
                  type="checkbox"
                  checked={options.turnScreenOff}
                  onChange={(e) => updateOption("turnScreenOff", e.target.checked)}
                />
                <i />
              </label>
              <label className="toggle-row">
                {t("stayAwake")}
                <input
                  type="checkbox"
                  checked={options.stayAwake}
                  onChange={(e) => updateOption("stayAwake", e.target.checked)}
                />
                <i />
              </label>
            </div>{" "}
            <label className="experimental">
              <div>
                <strong>{t("virtualDisplayUnavailable")}</strong>
                <p>{t("virtualDisplayDescription")}</p>
              </div>
              <div className="experimental-toggle toggle-row">
                <input
                  type="checkbox"
                  checked={options.virtualDisplay}
                  onChange={(e) => updateOption("virtualDisplay", e.target.checked)}
                />
                <i />
              </div>
            </label>
            {options.virtualDisplay && (
              <div className="virtual-display-extras">
                <label className="field">
                  <span>{t("virtualDisplayPackageLabel")}</span>
                  <input
                    type="text"
                    className="text-input"
                    value={options.launchAppPackage ?? ""}
                    onChange={(e) => updateOption("launchAppPackage", e.target.value)}
                    placeholder={t("virtualDisplayPackagePlaceholder")}
                  />
                </label>
                <label className="field">
                  <span>{t("virtualDisplayDpiLabel")}</span>
                  <select
                    value={String(options.virtualDisplayDpi ?? 0)}
                    onChange={(e) => updateOption("virtualDisplayDpi", Number(e.target.value))}
                  >
                    <option value="0">{t("dpiAuto")}</option>
                    <option value="160">160 DPI</option>
                    <option value="240">240 DPI</option>
                    <option value="320">320 DPI</option>
                  </select>
                </label>
              </div>
            )}
            <h4>{t("windowNav")}</h4>
            <div className="fields">
              <label className="toggle-row">
                {t("alwaysOnTop")}
                <input
                  type="checkbox"
                  checked={options.alwaysOnTop}
                  onChange={(e) => updateOption("alwaysOnTop", e.target.checked)}
                />
                <i />
              </label>
              <label className="toggle-row">
                {t("startFullscreen")}
                <input
                  type="checkbox"
                  checked={options.fullscreen}
                  onChange={(e) => updateOption("fullscreen", e.target.checked)}
                />
                <i />
              </label>
            </div>
            <h4>{t("inputNav")}</h4>
            <div className="fields">
              <label className="toggle-row">
                {t("noKeyRepeatLabel")}
                <input
                  type="checkbox"
                  checked={Boolean(options.noKeyRepeat)}
                  onChange={(e) => updateOption("noKeyRepeat", e.target.checked)}
                />
                <i />
              </label>{" "}
              {isExternalMode && (
                <label className="toggle-row">
                  {t("launchPmp")}
                  <input
                    type="checkbox"
                    checked={options.launchPandaMousePro}
                    onChange={(e) => updateOption("launchPandaMousePro", e.target.checked)}
                  />
                  <i />
                </label>
              )}
              {!isNativeMode && (
                <label className="toggle-row">
                  <span title="--no-control">{t("dualInput")}</span>
                  <input
                    type="checkbox"
                    checked={Boolean(options.dualProcessMode)}
                    onChange={(e) => updateOption("dualProcessMode", e.target.checked)}
                  />
                  <i />
                </label>
              )}
            </div>
            <details className="mirror-guide">
              <summary>
                <CircleHelp size={15} />
                {t("mirrorGuide")}
              </summary>
              <div className="guide-grid">
                <div>
                  <strong>{t("guideResolution")}</strong>
                  <p>{t("guideResolutionDescription")}</p>
                </div>
                <div>
                  <strong>{t("guideBitrate")}</strong>
                  <p>{t("guideBitrateDescription")}</p>
                </div>
                <div>
                  <strong>{t("guideFps")}</strong>
                  <p>{t("guideFpsDescription")}</p>
                </div>
                <div>
                  <strong>{t("guideLatency")}</strong>
                  <p>{t("guideLatencyDescription")}</p>
                </div>
              </div>
            </details>
          </div>
        )}
      </details>
    </>
  );
}
