import type { MirrorOptions } from "../../types";
import type { Translator } from "../../i18n";

interface TuningCardProps {
  options: MirrorOptions;
  setOptions: React.Dispatch<React.SetStateAction<MirrorOptions>>;
  onApplyBaseline: () => void;
  t: Translator;
}

/** Controlled baseline preset, forced Wayland, and jitter buffer for A/B testing. */
export function TuningCard({ options, setOptions, onApplyBaseline, t }: TuningCardProps) {
  return (
    <div className="group">
      <div className="tuning-header split">
        <div>
          <h4>{t("baselinePresetTitle")}</h4>
          <p>{t("baselinePresetDesc")}</p>
        </div>
        <button type="button" className="secondary" onClick={onApplyBaseline}>
          {t("applyBaselineButton")}
        </button>
      </div>
      <div className="fields tuning-fields">
        {/* Wayland Toggle */}
        <div className="stack">
          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={Boolean(options.forceWayland)}
              onChange={(e) => setOptions((o) => ({ ...o, forceWayland: e.target.checked }))}
            />
            <span>{t("forceWaylandOption")}</span>
          </label>
          <small>{t("forceWaylandDesc")}</small>
        </div>

        {/* Explicit Verbose Debug Logs Toggle */}
        <div className="stack">
          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={Boolean(options.verboseLogs)}
              onChange={(e) => setOptions((o) => ({ ...o, verboseLogs: e.target.checked }))}
            />
            <span>{t("verboseLogsLabel")}</span>
          </label>
          <small>{t("verboseLogsDesc")}</small>
        </div>

        {/* Video Jitter Buffer Selector */}
        <div className="stack">
          <label>
            <span>{t("videoBufferOption")}: </span>
            <strong>{options.videoBufferMs ?? 0} ms</strong>
          </label>
          <div className="buffer-selector-pills">
            {[0, 10, 20].map((ms) => (
              <button
                title={t(ms === 0 ? "bufferZeroShort" : "bufferJitterShort")}
                key={ms}
                type="button"
                aria-pressed={options.videoBufferMs === ms}
                className={`pill-btn ${options.videoBufferMs === ms || (!options.videoBufferMs && ms === 0) ? "active" : ""}`}
                onClick={() => setOptions((o) => ({ ...o, videoBufferMs: ms }))}
              >
                {ms} ms
              </button>
            ))}
          </div>
          <small>{t("videoBufferJitterDesc")}</small>
        </div>
      </div>
    </div>
  );
}
