import { useCallback, useEffect, useState } from "react";
import { RotateCcw, Sliders } from "lucide-react";
import { desktopApi } from "../../api";
import { describeBackendError, type Translator } from "../../i18n";
import type { ToastNotification, TuningState } from "../../types";

interface AndroidTuningCardProps {
  selectedSerial?: string;
  onNotify?: (toast: Omit<ToastNotification, "id">) => void;
  t: Translator;
}

const KNOWN_GAME_PACKAGES = [
  "com.dts.freefiremax",
  "com.dts.freefireth",
  "com.activision.callofduty.shooter",
  "com.tencent.ig",
  "com.supercell.brawlstars",
  "com.miHoYo.GenshinImpact",
];

export function AndroidTuningCard({ selectedSerial, onNotify, t }: AndroidTuningCardProps) {
  const [state, setState] = useState<TuningState | null>(null);
  const [gamePackage, setGamePackage] = useState("");
  const [loadError, fail] = useState("");
  const [busy, setBusy] = useState(false);

  const loadState = useCallback(
    async (serial?: string) => {
      if (!serial) {
        setState(null);
        return;
      }
      fail("");
      try {
        const next = await desktopApi.getTuningState(serial);
        setState(next);
        if (next.gamePackage) setGamePackage(next.gamePackage);
      } catch (reason) {
        fail(describeBackendError(t, reason));
        setState(null);
      }
    },
    [t],
  );

  useEffect(() => {
    void loadState(selectedSerial);
  }, [selectedSerial, loadState]);

  async function runAction(action: () => Promise<TuningState>, successMsg: string) {
    setBusy(true);
    try {
      const next = await action();
      setState(next);
      onNotify?.({ type: "success", tag: "TUNING", message: successMsg });
    } catch (reason) {
      onNotify?.({ type: "error", tag: "ERROR", message: describeBackendError(t, reason) });
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="stack">
      <div className="split">
        <h3>{t("tuningTitle")}</h3>{" "}
        {selectedSerial && (
          <button
            type="button"
            className="secondary danger-action"
            disabled={busy || !state?.hasRevertibleChanges}
            onClick={() => void runAction(() => desktopApi.revertAllTuning(selectedSerial), t("tuningReverted"))}
          >
            <RotateCcw size={14} aria-hidden="true" />
            {t("tuningRevertAll")}
          </button>
        )}
      </div>

      <p className="process-note tuning-panel-note">{t("tuningSubtitle")}</p>

      {!selectedSerial ? (
        <div className="memory-status-box empty">
          <span>{t("tuningNoDevice")}</span>
        </div>
      ) : !state ? (
        <div role="status">
          {loadError || t("preparing")}{" "}
          {loadError && (
            <button className="secondary" onClick={() => loadState(selectedSerial)}>
              {t("refresh")}
            </button>
          )}
        </div>
      ) : (
        <div className="stack">
          <label className="setting-line">
            <div>
              <strong>{t("tuningAnimationsLabel")}</strong>
              <small>{t("tuningAnimationsDesc")}</small>
            </div>
            <div className="toggle-row">
              <input
                type="checkbox"
                checked={Boolean(state?.animationsOff)}
                disabled={busy}
                onChange={(e) =>
                  void runAction(
                    () => desktopApi.setAnimationsDisabled(selectedSerial, e.target.checked),
                    t("preferencesSavedNotice"),
                  )
                }
              />
              <i />
            </div>
          </label>

          <label className="setting-line">
            <div>
              <strong>{t("tuningFreezerLabel")}</strong>
              <small>{t("tuningFreezerDesc")}</small>
            </div>
            <div className="toggle-row">
              <input
                type="checkbox"
                checked={Boolean(state?.cachedAppsFreezer)}
                disabled={busy}
                onChange={(e) =>
                  void runAction(
                    () => desktopApi.setCachedFreezerEnabled(selectedSerial, e.target.checked),
                    t("preferencesSavedNotice"),
                  )
                }
              />
              <i />
            </div>
          </label>

          <div className="toolbar">
            <label className="field" style={{ flex: 1 }}>
              <span>{t("tuningGamePkgLabel")}</span>
              <input
                className="text-input"
                list="aether-known-games"
                value={gamePackage}
                onChange={(e) => setGamePackage(e.target.value)}
                placeholder="com.dts.freefiremax"
              />
              <datalist id="aether-known-games">
                {KNOWN_GAME_PACKAGES.map((pkg) => (
                  <option key={pkg} value={pkg} />
                ))}
              </datalist>
            </label>
            <div className="toolbar">
              <button
                type="button"
                className="secondary"
                disabled={busy || !gamePackage.trim()}
                onClick={() =>
                  void runAction(
                    () => desktopApi.applyGameTuning(selectedSerial, gamePackage.trim()),
                    t("tuningGameApplied", { pkg: gamePackage.trim() }),
                  )
                }
              >
                {t("tuningApplyGameBtn")}
                {(state?.gameModeActive || state?.standbyActive) && (
                  <span className="hint">{t("tuningActiveBadge")}</span>
                )}
              </button>
              <button
                type="button"
                className="secondary"
                disabled={busy || !gamePackage.trim()}
                onClick={() =>
                  void runAction(
                    () => desktopApi.compileGameAot(selectedSerial, gamePackage.trim()),
                    t("tuningAotDone", { pkg: gamePackage.trim() }),
                  )
                }
              >
                {t("tuningCompileAotBtn")}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
