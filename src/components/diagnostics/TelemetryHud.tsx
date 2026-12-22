import type { SessionDiagnostics, ThermalStatus } from "../../types";
import { Sparkline } from "./Sparkline";
import type { Translator } from "../../i18n";

interface TelemetryHudProps {
  session: SessionDiagnostics | null;

  latencyHistory: number[];
  stutterMarkIndices: number[];
  t: Translator;
}

function formatThermalStatus(status?: ThermalStatus | null) {
  if (!status) return "N/A";
  if (typeof status === "string") return status.toUpperCase();
  return `STATUS ${status.unknown}`;
}

/** Session readings: adb latency, capture FPS, battery temperature, USB link. */
export function TelemetryHud({
  session,

  latencyHistory,
  stutterMarkIndices,
  t,
}: TelemetryHudProps) {
  const baselineLatency = session?.transport.latencyBaselineMs;
  const currentLatency = session?.transport.adbCommandLatencyMs;
  const latencyDelta = currentLatency != null && baselineLatency != null ? currentLatency - baselineLatency : null;

  return (
    <div className="metrics">
      {/* 1. ADB Command Latency */}
      <div className="reading">
        <div className="reading-name">
          <span className="hud-label">{t("adbLatencyTitle")}</span>
          <small>{session?.transport.adbLatencyStatus}</small>
        </div>
        <div className="hud-main-metric">
          <span className="metric-value">
            {session?.transport.adbCommandLatencyMs !== null &&
            session?.transport.adbCommandLatencyMs !== undefined
              ? `${session.transport.adbCommandLatencyMs} ms`
              : "--"}
          </span>
          {latencyDelta != null && (
            <span className={`metric-delta ${latencyDelta > 20 ? "bad" : "good"}`}>
              {latencyDelta > 0 ? `+${latencyDelta} ms` : `${latencyDelta} ms`}
            </span>
          )}
        </div>
        <div className="hud-sub-metric">
          <span>
            {t("baselineLatency")}: {baselineLatency != null ? `${baselineLatency} ms` : "--"}
          </span>
          <div className="hud-sparkline">
            <Sparkline
              data={latencyHistory}
              color="var(--lime)"
              marks={stutterMarkIndices}
              height={24}
              width={110}
            />
          </div>
        </div>
        <small className="hud-footnote">{t("adbLatencySubtitle")}</small>
      </div>

      {/* 2. Capture Frame Rate */}
      <div className="reading">
        <div className="reading-name">
          <span className="hud-label">{t("captureFpsTitle")}</span>
        </div>
        <div className="hud-main-metric">
          <span className="metric-value">
            {session?.scrcpy.captureFps !== null && session?.scrcpy.captureFps !== undefined
              ? `${session.scrcpy.captureFps} FPS`
              : "--"}
          </span>
          {session?.scrcpy.fpsP1 !== null && session?.scrcpy.fpsP1 !== undefined && (
            <span className="usb-port-pill" title="1% / 5% low FPS">
              P1 {session.scrcpy.fpsP1} / P5 {session.scrcpy.fpsP5 ?? "--"}
            </span>
          )}
        </div>
        <div className="hud-sub-metric">
          <span>
            {t("sessionLabel")}:{" "}
            {session?.metadata.sessionId ? `#${session.metadata.sessionId.slice(-6)}` : t("inactiveLabel")}
          </span>
          <span className="hud-fps-counters">
            {session?.scrcpy.skippedFrames ? (
              <span className="badge-warning">
                {session.scrcpy.skippedFrames} {t("skippedLabel")}
              </span>
            ) : null}
            {session?.scrcpy.observedDroppedFrames !== null &&
              session?.scrcpy.observedDroppedFrames !== undefined && (
                <span className="badge-warning">
                  {session.scrcpy.observedDroppedFrames} {t("dropsLabel")}
                </span>
              )}
          </span>
        </div>
        <small className="hud-footnote">{t("captureFpsSubtitle")}</small>
      </div>

      {/* 3. Battery Temperature & Thermal Pressure */}
      <div className="reading">
        <div className="reading-name">
          <span className="hud-label">{t("batteryTempTitle")}</span>
          <small>{session?.device.batteryTempStatus}</small>
        </div>
        <div className="hud-main-metric">
          <span className="metric-value">
            {session?.device.batteryTempC !== null && session?.device.batteryTempC !== undefined
              ? `${session.device.batteryTempC.toFixed(1)} °C`
              : "--"}
          </span>
        </div>
        <div className="hud-sub-metric">
          <span>{t("thermalStatusTitle")}</span>
          <span>
            {session?.device.thermalStatusStatus === "ok" && session.device.thermalStatus
              ? session.device.thermalStatus === "none"
                ? t("thermalNormal")
                : formatThermalStatus(session.device.thermalStatus)
              : "—"}
          </span>
        </div>
        <small className="hud-footnote">Android dumpsys battery / thermalservice</small>
      </div>

      {/* 4. USB Link Speed & Negotiation */}
      <div className="reading">
        <div className="reading-name">
          <span className="hud-label">{t("usbLinkSpeedTitle")}</span>
          <small>{session?.transport.usbSpeedStatus}</small>
        </div>
        <div className="hud-main-metric">
          <span
            className={`metric-value ${
              session?.transport.usbSpeedMbps && session.transport.usbSpeedMbps < 400 ? "bad" : ""
            }`}
          >
            {session?.transport.usbSpeedMbps ? `${session.transport.usbSpeedMbps} Mbps` : "--"}
          </span>
          {session?.transport.usbPath && <span className="usb-port-pill">{session.transport.usbPath}</span>}
        </div>
        <div className="hud-sub-metric">
          <span>{t("reconnectCountTitle")}</span>
          <span>{session?.transport.reconnectCount ?? "—"}</span>
        </div>
        <small className="hud-footnote">{t("usbLinkSubtitle")}</small>
      </div>
    </div>
  );
}
