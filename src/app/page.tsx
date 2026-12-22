"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { CircleStop, Smartphone, ChevronRight, MonitorPlay, Zap, ZapOff } from "lucide-react";
import { desktopApi } from "../api";
import { describeBackendError } from "../i18n";
import { useActivation, type Notice } from "../hooks/useActivation";
import { useDevices } from "../hooks/useDevices";
import { useLocale } from "../hooks/useLocale";
import { useMirror } from "../hooks/useMirror";
import { useOptions } from "../hooks/useOptions";
import { useStutterShortcuts } from "../hooks/useStutterShortcuts";
import { useTheme } from "../hooks/useTheme";
import { useToasts } from "../hooks/useToasts";

import { DeviceDetail } from "../components/DeviceDetail";
import { Profiles } from "../components/Profiles";
import { DeviceList } from "../components/DeviceList";
import { SettingsPanel } from "../components/SettingsPanel";
import { ShortcutsPanel } from "../components/ShortcutsPanel";
import { PerformancePanel } from "../components/PerformancePanel";
import { PreferencesPanel } from "../components/PreferencesPanel";
import { DiagnosticsPanel } from "../components/DiagnosticsPanel";
import { FpsHud } from "../components/FpsHud";
import { ActivationModal } from "../components/ActivationModal";
import { WirelessAdbModal } from "../components/WirelessAdbModal";
import { ToastContainer } from "../components/ToastContainer";
import { Sidebar, sections, type View } from "../components/Sidebar";
import type { MirrorOptions, EnvironmentStatus } from "../types";

export default function Page() {
  const { locale, setLocale, t } = useLocale();
  const { themeColor, applyTheme } = useTheme();
  const { toasts, addToast, dismissToast } = useToasts();
  const [saved, persist] = useOptions();
  const [trial, test] = useState<MirrorOptions>();
  const options = trial ? { ...trial, serial: saved.serial } : saved;
  const setOptions: typeof persist = useCallback(
    (action) => {
      if (!trial) {
        persist(action);
        return;
      }
      test((old) => (typeof action === "function" ? action(old ?? saved) : action));
    },
    [trial, saved, persist],
  );
  const testOptions: typeof persist = (action) =>
    test((prev) => (typeof action === "function" ? action(prev ?? saved) : action));
  const { devices, refreshDevices } = useDevices();
  const { mirror, changeMirror, syncMirrorState, hasExitedUnexpectedly, setHasExitedUnexpectedly } = useMirror();

  const [aliases, setAliases] = useState<Record<string, string>>({});
  useEffect(() => {
    try {
      setAliases(JSON.parse(localStorage.getItem("vexel.aliases") || "{}") ?? {});
    } catch {}
  }, []);
  function rename(name: string) {
    const next = { ...aliases, [options.serial]: name };
    localStorage.setItem("vexel.aliases", JSON.stringify(next));
    setAliases(next);
  }
  const [environment, setEnvironment] = useState<EnvironmentStatus | null>(null);
  const [reconnecting, reconnect] = useState(false);
  const [busy, setBusy] = useState(false);
  const [showDeviceHelp, setShowDeviceHelp] = useState(true);
  const [activeView, setActiveView] = useState<View>("mirror");
  const [wirelessOpen, setWirelessOpen] = useState(false);
  const [notice, setNotice] = useState<Notice>({ key: "checkingEnvironment" });

  const activation = useActivation({
    serial: options.serial,
    targetApp: options.targetApp,
    t,
    addToast,
    setNotice,
    setBusy,
  });

  useStutterShortcuts(addToast, t);

  const refresh = useCallback(async () => {
    setBusy(true);
    try {
      const tools = await desktopApi.environment();
      const found = await refreshDevices().finally(() => setEnvironment(tools));
      await syncMirrorState();

      const usable = found.filter((device) => device.state === "device");
      setShowDeviceHelp(usable.length === 0);

      setNotice(usable.length ? { key: "devicesFound", values: { count: usable.length } } : { key: "noDevices" });
    } catch (error) {
      setNotice({ raw: describeBackendError(t, error) });
    } finally {
      setBusy(false);
    }
  }, [t, refreshDevices, syncMirrorState]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  // Keep a usable device selected whenever the device list changes.
  useEffect(() => {
    if (!environment) return;
    const usable = devices.filter((device) => device.state === "device");
    setShowDeviceHelp(usable.length === 0);
    persist((current) => {
      if (usable.some((d) => d.serial === current.serial)) return current;
      const nextSerial = usable[0]?.serial ?? "";
      return nextSerial !== current.serial ? { ...current, serial: nextSerial } : current;
    });
    if (usable.length > 0) {
      setNotice((last) =>
        "key" in last && ["noDevices", "devicesFound", "checkingEnvironment"].includes(last.key)
          ? { key: "devicesFound", values: { count: usable.length } }
          : last,
      );
    }
  }, [devices, persist, environment]);

  useEffect(() => {
    if (hasExitedUnexpectedly) {
      setNotice({ raw: t("mirrorWindowExited") });
      setHasExitedUnexpectedly(false);
    }
  }, [hasExitedUnexpectedly, setHasExitedUnexpectedly, t]);

  const handleReconnectAdb = useCallback(async () => {
    setBusy(true);
    try {
      reconnect(true);
      await desktopApi.adbReconnectDevices();
      addToast({ type: "info", tag: "ADB", message: t("adbReconnected") });
      await refresh();
    } catch (error) {
      addToast({ type: "error", tag: "ADB", message: describeBackendError(t, error) });
    } finally {
      reconnect(false);
      setBusy(false);
    }
  }, [addToast, refresh, t]);

  const handleRestartAdb = useCallback(async () => {
    setBusy(true);
    try {
      await desktopApi.adbRestartServer();
      addToast({ type: "info", tag: "ADB", message: t("adbServerRestarted") });
      await refresh();
    } catch (error) {
      addToast({ type: "error", tag: "ADB", message: describeBackendError(t, error) });
    } finally {
      reconnect(false);
      setBusy(false);
    }
  }, [addToast, refresh, t]);

  const selected = useMemo(
    () => devices.find((device) => device.serial === options.serial),
    [devices, options.serial],
  );
  const ready = Boolean(
    environment?.adb.available && environment?.scrcpy.available && selected?.state === "device",
  );
  const mode = options.mappingMode ?? "external";
  const isExternalMode = mode === "external";
  const canActivateApps = Boolean(isExternalMode && environment?.adb.available && selected?.state === "device");
  const isActivated = activation.isActivated;
  // Mirroring stays unblocked in both modes once ADB, scrcpy and the device are ready.
  const canStartMirror = ready;

  async function toggleMirror() {
    setBusy(true);
    try {
      const state = await changeMirror(mirror.running ? desktopApi.stop : () => desktopApi.start(options));
      const isStart = state.running;
      setNotice(isStart ? { key: "mirrorStarted", values: { pid: state.pid ?? "--" } } : { key: "mirrorStopped" });
      addToast({
        type: isStart ? "success" : "info",
        tag: "MIRROR",
        title: t("appTitle"),
        message: isStart ? t("mirrorStarted", { pid: state.pid ?? "--" }) : t("mirrorStopped"),
      });
    } catch (error) {
      const err = describeBackendError(t, error);
      setNotice({ raw: err });
      addToast({ type: "error", tag: "ERROR", message: err });
    } finally {
      setBusy(false);
    }
  }

  const [dense, setDense] = useState(false);
  useEffect(() => {
    setDense(localStorage.getItem("vexel.dense") === "true");
  }, []);
  const [compact, setCompact] = useState(false);
  useEffect(() => {
    setCompact(localStorage.getItem("vexel.compact") === "true");
  }, []);
  const message = "raw" in notice ? notice.raw : t(notice.key, notice.values);
  const detected = devices[0]?.state;
  const status = reconnecting
    ? t("reconnecting")
    : mirror.running
      ? t("liveSession")
      : busy
        ? t("preparing")
        : "raw" in notice
          ? t("failedState")
          : ready
            ? t("connected")
            : !environment
              ? t("unavailable")
              : !environment.adb.available
                ? "ADB · " + t("unavailable")
                : !environment.scrcpy.available
                  ? "scrcpy · " + t("unavailable")
                  : detected === "unauthorized"
                    ? t("unauthorized")
                    : detected === "offline"
                      ? t("deviceOffline")
                      : detected || t("waitingDevice");
  return (
    <div className="app-shell" data-dense={dense}>
      <Sidebar
        view={activeView}
        go={setActiveView}
        t={t}
        compact={compact}
        toggle={() => {
          setCompact(!compact);
          localStorage.setItem("vexel.compact", String(!compact));
        }}
      />
      <header className="context">
        <FpsHud active={mirror.running} title={t("fpsHudTitle")} />
        <h1>{t(sections.find(([id]) => id === activeView)![1])}</h1>
        <button
          className={
            "connection-state " + (mirror.running ? "ready" : "raw" in notice ? "error" : ready ? "ready" : "")
          }
          onClick={() => setActiveView(mirror.running ? "mirror" : "devices")}
          aria-live="polite"
        >
          <i />
          {status}
        </button>
      </header>
      <main key={activeView}>
        {trial && (
          <div className="trial line">
            <details>
              <summary>
                {t("trial")} · {t("nextStream")}
              </summary>
              {(Object.keys(trial) as (keyof MirrorOptions)[])
                .filter((k) => k !== "serial" && saved[k] !== trial[k])
                .map((k) => (
                  <p key={k}>
                    <code>
                      {k} · {String(saved[k] ?? "—")} → {String(trial[k])}
                    </code>
                  </p>
                ))}
            </details>
            <button className="secondary" onClick={() => test(undefined)}>
              {t("restoreTrial")}
            </button>
          </div>
        )}
        {activeView === "devices" && (
          <section className="devices-panel stack">
            <DeviceList
              aliases={aliases}
              devices={devices}
              selectedSerial={options.serial}
              onSelect={(serial) => persist((o) => ({ ...o, serial }))}
              onRefresh={refresh}
              onOpenWireless={() => setWirelessOpen(true)}
              onReconnectAdb={() => void handleReconnectAdb()}
              onRestartAdb={() => void handleRestartAdb()}
              busy={busy}
              showHelp={showDeviceHelp}
              t={t}
            />
            {selected && (
              <DeviceDetail
                key={selected.serial}
                device={selected}
                t={t}
                alias={aliases[selected.serial] || ""}
                rename={rename}
              />
            )}
            <dl className="tool-status">
              {(["adb", "scrcpy"] as const).map((name) => {
                const tool = environment?.[name];
                return (
                  <div key={name}>
                    <dt>{name === "adb" ? "ADB" : name}</dt>
                    <dd>
                      {tool?.available ? (
                        <details>
                          <summary>{tool.version || t("available")}</summary>
                          <code>{tool.path || "—"}</code>
                        </details>
                      ) : busy ? (
                        t("checkingEnvironment")
                      ) : !environment ? (
                        t("failedState")
                      ) : (
                        t("unavailable")
                      )}
                    </dd>
                  </div>
                );
              })}
            </dl>
            {!environment && "raw" in notice && <p role="alert">{notice.raw}</p>}
          </section>
        )}
        {activeView === "profiles" && (
          <Profiles
            key={options.serial}
            options={options}
            apply={(o) => {
              setOptions(o);
              setActiveView("mirror");
            }}
            t={t}
          />
        )}
        {activeView === "mirror" && (
          <>
            {mirror.running && (
              <div className="trial line">
                <strong>
                  {devices.find((d) => d.serial === mirror.serial)?.model || t("liveSession")} · PID{" "}
                  {mirror.pid ?? "—"}
                </strong>
                {t("nextStream")}
                <button className="secondary" onClick={() => setActiveView("diagnostics")}>
                  {t("tabDiagnostics")}
                </button>
              </div>
            )}
            <section className="settings-panel stack">
              <button className="device-entry group" onClick={() => setActiveView("devices")}>
                <Smartphone size={22} />
                <span>
                  <strong>
                    {aliases[options.serial] || selected?.model || selected?.product || t("selectDevice")}
                  </strong>
                  <small>
                    {selected ? selected.connection + " · " + t("connected") : t("enableUsbDebugging")}
                  </small>
                </span>
                <span>{t("changeDevice")}</span>
                <ChevronRight size={18} />
              </button>
              <SettingsPanel
                actions={
                  <div className="footer-actions">
                    <button
                      type="button"
                      className={`keymapper-status-pill ${isActivated ? "active" : ""}`}
                      onClick={activation.modal.open}
                      title={t("viewActivationLogs")}
                    >
                      <i />
                      <span>{t(isActivated ? "keymapperActiveBadge" : "keymapperInactiveBadge")}</span>
                    </button>

                    {isActivated ? (
                      <button
                        type="button"
                        className="secondary danger-action"
                        onClick={() => void activation.deactivate()}
                        disabled={busy || !canActivateApps}
                        title={t("deactivateApps")}
                      >
                        <ZapOff size={16} aria-hidden="true" />
                        {t("deactivateApps")}
                      </button>
                    ) : (
                      <button
                        type="button"
                        className="secondary"
                        onClick={() => void activation.activate()}
                        disabled={busy || !canActivateApps}
                      >
                        <Zap size={16} aria-hidden="true" />
                        {t("activateApps")}
                      </button>
                    )}
                  </div>
                }
                profile={
                  <button className="secondary" onClick={() => setActiveView("profiles")}>
                    {t("streams")} <ChevronRight size={16} />
                  </button>
                }
                options={options}
                setOptions={setOptions}
                onOpenTransparency={activation.modal.open}
                onNotify={addToast}
                t={t}
              />
            </section>
            <details className="keys">
              <summary>{t("shortcuts")}</summary>
              <ShortcutsPanel mod={options.shortcutMod} t={t} />
            </details>
          </>
        )}
        {activeView === "performance" && (
          <PerformancePanel
            key={options.serial}
            t={t}
            selectedSerial={options.serial}
            selectedDeviceName={selected?.model || selected?.product || options.serial}
            onNotify={addToast}
          />
        )}
        {activeView === "preferences" && (
          <PreferencesPanel
            compact={compact}
            toggleCompact={() => {
              setCompact(!compact);
              localStorage.setItem("vexel.compact", String(!compact));
            }}
            dense={dense}
            toggleDense={() => {
              setDense(!dense);
              localStorage.setItem("vexel.dense", String(!dense));
            }}
            options={options}
            setOptions={setOptions}
            selectedSerial={options.serial}
            locale={locale}
            setLocale={setLocale}
            currentTheme={themeColor}
            onThemeChange={applyTheme}
            onNotify={addToast}
            t={t}
          />
        )}
        {activeView === "diagnostics" && (
          <DiagnosticsPanel
            key={mirror.serial || options.serial}
            t={t}
            selectedSerial={mirror.serial || options.serial}
            options={options}
            setOptions={testOptions}
            mirrorRunning={mirror.running}
            onNotify={addToast}
          />
        )}
      </main>
      {activeView === "mirror" && (
        <footer>
          <div className="footer-message">
            <i className={ready ? "ok" : ""} />
            <span title={message}>
              {"raw" in notice || busy || ("key" in notice && notice.key === "mirrorStopped")
                ? message
                : mirror.running
                  ? t("liveSession")
                  : selected?.model || status}
            </span>
          </div>
          <div className="footer-actions">
            <button
              type="button"
              className={`primary ${mirror.running ? "danger" : ""}`}
              onClick={() => void toggleMirror()}
              disabled={busy || (!mirror.running && !canStartMirror)}
            >
              {mirror.running ? (
                <CircleStop size={17} aria-hidden="true" />
              ) : (
                <MonitorPlay size={17} aria-hidden="true" />
              )}
              {mirror.running
                ? t("stopMirror")
                : t(options.virtualDisplay ? "startIndependentDisplay" : "startMirror")}
            </button>
          </div>
        </footer>
      )}

      {/* Activation Preview and Transparency Modal */}
      <ActivationModal
        isOpen={activation.modal.isOpen}
        onClose={activation.modal.close}
        appName={
          activation.modal.targetName ||
          (options.targetApp === "auto" ? "Keymapper" : options.targetApp || "Keymapper")
        }
        serial={options.serial}
        status={activation.modal.status}
        currentStepIndex={activation.modal.stepIndex}
        logs={activation.modal.logs}
        errorDetail={activation.modal.error}
        onRetry={() => void activation.activate()}
        onStartMirror={canStartMirror && !mirror.running ? () => void toggleMirror() : undefined}
        t={t}
      />

      <WirelessAdbModal
        isOpen={wirelessOpen}
        onClose={() => setWirelessOpen(false)}
        devices={devices}
        selectedSerial={options.serial}
        onRefreshDevices={refresh}
        onNotify={addToast}
        t={t}
      />

      {/* Toast notifications */}
      <ToastContainer
        toasts={toasts}
        onDismiss={dismissToast}
        ariaLabel={t("notificationsAria")}
        dismissLabel={t("dismissToast")}
      />
    </div>
  );
}
