import { useCallback, useEffect, useRef, useState } from "react";
import { AlertTriangle, Play, Plus, Save, Square, Trash2, Upload } from "lucide-react";
import { desktopApi } from "../../api";
import { describeBackendError, type Translator } from "../../i18n";
import type { BindingKind, KeyBinding, MapperProfile, NativeMapperStatus, ToastNotification } from "../../types";

interface NativeMapperPanelProps {
  selectedSerial: string;
  onNotify?: (toast: Omit<ToastNotification, "id">) => void;
  t: Translator;
}

const FALLBACK_PROFILE: MapperProfile = {
  id: "freefire-default",
  name: "Free Fire (Default)",
  gamePackage: "com.dts.freefiremax",
  sensitivityX: 1.0,
  sensitivityY: 0.85,
  pollHz: 500,
  bindings: [
    {
      id: "joy-wasd",
      label: "Move (WASD)",
      kind: "joystick",
      key: "W",
      x: 0.16,
      y: 0.72,
      radius: 0.09,
      keyUp: "W",
      keyDown: "S",
      keyLeft: "A",
      keyRight: "D",
    },
    { id: "aim-cam", label: "Aim / Look", kind: "aim", key: "Alt", x: 0.65, y: 0.5, radius: 0.22 },
    { id: "fire", label: "Fire", kind: "hold", key: "MouseLeft", x: 0.85, y: 0.72 },
    { id: "jump", label: "Jump", kind: "tap", key: "Space", x: 0.94, y: 0.67 },
  ],
};

export function NativeMapperPanel({ selectedSerial, onNotify, t }: NativeMapperPanelProps) {
  const [status, setStatus] = useState<NativeMapperStatus | null>(null);
  const [profiles, setProfiles] = useState<MapperProfile[]>([FALLBACK_PROFILE]);
  const [selectedId, setSelectedId] = useState<string>("freefire-default");
  const [draft, setDraft] = useState<MapperProfile>(FALLBACK_PROFILE);
  const [grabInput, setGrabInput] = useState(false);
  const [busy, setBusy] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);

  const loadAll = useCallback(async () => {
    try {
      const [st, list] = await Promise.all([
        desktopApi.mapperStatus(selectedSerial || undefined),
        desktopApi.mapperListProfiles(),
      ]);
      setStatus(st);
      if (list.length > 0) {
        setProfiles(list);
        const match = list.find((p) => p.id === selectedId) ?? list[0];
        setSelectedId(match.id);
        setDraft(match);
      }
    } catch {
      // Desktop API unavailable outside Tauri shell; keep fallback UI preview.
    }
  }, [selectedSerial, selectedId]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  function selectProfile(id: string) {
    setSelectedId(id);
    const found = profiles.find((p) => p.id === id);
    if (found) setDraft(found);
  }

  async function handleSave() {
    setBusy(true);
    try {
      const saved = await desktopApi.mapperSaveProfile(draft);
      setProfiles((prev) => {
        const rest = prev.filter((p) => p.id !== saved.id);
        return [...rest, saved].sort((a, b) => a.name.localeCompare(b.name));
      });
      setDraft(saved);
      setSelectedId(saved.id);
      onNotify?.({ type: "success", tag: "MAPPER", message: t("nativeProfileSaved", { name: saved.name }) });
    } catch (err) {
      onNotify?.({ type: "error", tag: "MAPPER", message: describeBackendError(t, err) });
    } finally {
      setBusy(false);
    }
  }

  async function handleToggleRun() {
    setBusy(true);
    try {
      if (status?.running) {
        setStatus(await desktopApi.stopNativeMapper());
      } else {
        await desktopApi.mapperSaveProfile(draft);
        const next = await desktopApi.startNativeMapper(selectedSerial, draft.id, grabInput);
        setStatus(next);
      }
    } catch (err) {
      onNotify?.({ type: "error", tag: "MAPPER", message: describeBackendError(t, err) });
    } finally {
      setBusy(false);
    }
  }

  async function handleImportFile(e: React.ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0];
    if (!file) return;
    setBusy(true);
    try {
      const text = await file.text();
      const imported = await desktopApi.mapperImportBluestacks(text, file.name.replace(/\.(cfg|json)$/i, ""));
      setProfiles((prev) =>
        [...prev.filter((p) => p.id !== imported.id), imported].sort((a, b) => a.name.localeCompare(b.name)),
      );
      setSelectedId(imported.id);
      setDraft(imported);
      onNotify?.({ type: "success", tag: "IMPORT", message: t("nativeImportSuccess", { name: imported.name }) });
    } catch (err) {
      onNotify?.({ type: "error", tag: "IMPORT", message: describeBackendError(t, err) });
    } finally {
      setBusy(false);
      if (fileRef.current) fileRef.current.value = "";
    }
  }

  function addBinding() {
    const next: KeyBinding = {
      id: `bind-${Date.now()}`,
      label: "Action",
      kind: "tap",
      key: "F",
      x: 0.5,
      y: 0.5,
    };
    setDraft((prev) => ({ ...prev, bindings: [...prev.bindings, next] }));
  }

  function updateBinding(id: string, patch: Partial<KeyBinding>) {
    setDraft((prev) => ({
      ...prev,
      bindings: prev.bindings.map((b) => (b.id === id ? { ...b, ...patch } : b)),
    }));
  }

  function removeBinding(id: string) {
    setDraft((prev) => ({
      ...prev,
      bindings: prev.bindings.filter((b) => b.id !== id),
    }));
  }

  return (
    <section className="stack" aria-label={t("nativeMapperTitle")}>
      <div className="line">
        <div>
          <span className="native-mapper-meta">
            {status?.running
              ? `${t("nativeMapperRunning")} (${status.screenWidth}x${status.screenHeight}, ${status.pollHz} Hz)`
              : status?.evdevAvailable
                ? t("nativeEvdevOk", { count: status.readableInputDevices })
                : status
                  ? t("nativeMapperStopped")
                  : t("unavailable")}
            {status && (status.subpixelScale === 16 ? " (1/16 px)" : " (1 px)")}
          </span>
        </div>
        <div className="toolbar">
          <button
            type="button"
            className="secondary"
            disabled={busy}
            onClick={() =>
              void desktopApi
                .openMapperOverlay()
                .catch((err) =>
                  onNotify?.({ type: "error", tag: "OVERLAY", message: describeBackendError(t, err) }),
                )
            }
          >
            {t("overlayEdit")}
          </button>
          <input ref={fileRef} type="file" accept=".cfg,.json" hidden onChange={(e) => void handleImportFile(e)} />
          <button type="button" className="secondary" disabled={busy} onClick={() => fileRef.current?.click()}>
            <Upload size={14} aria-hidden="true" />
            {t("nativeImportBluestacks")}
          </button>
          <button type="button" className="secondary" disabled={busy} onClick={() => void handleSave()}>
            <Save size={14} aria-hidden="true" />
            {t("nativeSaveProfile")}
          </button>
          <button
            type="button"
            className={`primary ${status?.running ? "danger" : ""}`}
            disabled={busy || (!status?.running && !selectedSerial)}
            onClick={() => void handleToggleRun()}
          >
            {status?.running ? <Square size={14} aria-hidden="true" /> : <Play size={14} aria-hidden="true" />}
            {status?.running ? t("nativeMapperStop") : t("nativeMapperStart")}
          </button>
        </div>
      </div>

      {status?.permissionHint && (
        <div className="native-mapper-warning" role="status">
          <AlertTriangle size={14} aria-hidden="true" />
          <span>{status.permissionHint}</span>
        </div>
      )}

      {status?.miuiInputWarning && (
        <div className="native-mapper-warning" role="status">
          <AlertTriangle size={14} aria-hidden="true" />
          <span>{t("nativeMiuiWarning")}</span>
        </div>
      )}

      <div className="native-mapper-controls">
        <label className="field">
          <span>{t("nativeProfileLabel")}</span>
          <select value={selectedId} onChange={(e) => selectProfile(e.target.value)}>
            {profiles.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>{t("nativePollHzLabel")}</span>
          <select
            value={String(draft.pollHz)}
            onChange={(e) => setDraft((prev) => ({ ...prev, pollHz: Number(e.target.value) }))}
          >
            <option value="125">125 Hz</option>
            <option value="250">250 Hz</option>
            <option value="500">500 Hz</option>
            <option value="1000">1000 Hz</option>
          </select>
        </label>
        <label className="field">
          <span>{t("nativeSensXLabel")}</span>
          <input
            type="number"
            step="0.05"
            min="0.05"
            max="10"
            className="text-input"
            value={draft.sensitivityX}
            onChange={(e) => setDraft((prev) => ({ ...prev, sensitivityX: Number(e.target.value) || 1 }))}
          />
        </label>
        <label className="field">
          <span>{t("nativeSensYLabel")}</span>
          <input
            type="number"
            step="0.05"
            min="0.05"
            max="10"
            className="text-input"
            value={draft.sensitivityY}
            onChange={(e) => setDraft((prev) => ({ ...prev, sensitivityY: Number(e.target.value) || 1 }))}
          />
        </label>
      </div>

      <label className="toggle-row" style={{ marginTop: 8 }}>
        <span>{t("nativeGrabInputLabel")}</span>
        <input type="checkbox" checked={grabInput} onChange={(e) => setGrabInput(e.target.checked)} />
        <i />
      </label>

      <div className="line">
        <span>{t("nativeBindingsCount", { count: draft.bindings.length })}</span>
        <button type="button" className="secondary" onClick={addBinding}>
          <Plus size={13} aria-hidden="true" />
          {t("nativeAddBinding")}
        </button>
      </div>

      <table className="bindings">
        <thead>
          <tr>
            <th>{t("bindingKind")}</th>
            <th>{t("bindingKey")}</th>
            <th>X</th>
            <th>Y</th>
            <th aria-label={t("phoneProcessActionsColumn")} />
          </tr>
        </thead>
        <tbody>
          {draft.bindings.map((b) => (
            <tr key={b.id}>
              <td>
                <select
                  value={b.kind}
                  aria-label={t("bindingKind")}
                  onChange={(e) => updateBinding(b.id, { kind: e.target.value as BindingKind })}
                >
                  <option value="tap">tap</option>
                  <option value="hold">hold</option>
                  <option value="joystick">joystick</option>
                  <option value="aim">aim</option>
                  <option value="swipe">swipe</option>
                  <option value="repeat">repeat</option>
                  <option value="zoom">zoom</option>
                  <option value="rotate">rotate</option>
                  <option value="scroll">scroll</option>
                  <option value="radial">radial</option>
                  <option value="script">script</option>
                </select>
              </td>
              <td>
                <input
                  type="text"
                  className="text-input"
                  value={b.key}
                  aria-label={t("bindingKey")}
                  onChange={(e) => updateBinding(b.id, { key: e.target.value })}
                />
              </td>
              <td>
                <input
                  type="number"
                  className="text-input"
                  step="0.01"
                  min="0"
                  max="1"
                  value={b.x}
                  aria-label="X"
                  onChange={(e) => updateBinding(b.id, { x: Number(e.target.value) || 0 })}
                />
              </td>
              <td>
                <input
                  type="number"
                  className="text-input"
                  step="0.01"
                  min="0"
                  max="1"
                  value={b.y}
                  aria-label="Y"
                  onChange={(e) => updateBinding(b.id, { y: Number(e.target.value) || 0 })}
                />
              </td>
              <td>
                <button
                  type="button"
                  className="process-close"
                  aria-label={t("removeStream")}
                  onClick={() => removeBinding(b.id)}
                >
                  <Trash2 size={13} aria-hidden="true" />
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
