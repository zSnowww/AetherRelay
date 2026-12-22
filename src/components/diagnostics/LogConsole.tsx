import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Check, Copy, Terminal, Trash2 } from "lucide-react";
import type { ScrcpyLogEntry } from "../../types";
import type { Translator } from "../../i18n";

type LogFilter = "all" | "warn" | "encoder";
const PIPELINE_WORDS = ["encoder", "decoder", "renderer", "codec"];

interface LogConsoleProps {
  exportAction: React.ReactNode;
  logs: ScrcpyLogEntry[];
  onClear: () => Promise<void>;
  t: Translator;
}

/** Live scrcpy stdout/stderr with filters, copy and clear. */
export function LogConsole({ exportAction, logs, onClear, t }: LogConsoleProps) {
  const [frozen, pause] = useState<ScrcpyLogEntry[]>();
  const [follow, setFollow] = useState(true);
  const [query, search] = useState("");
  const lines = frozen ?? logs;
  const [logFilter, setLogFilter] = useState<LogFilter>("all");
  const [copiedLogs, setCopiedLogs] = useState(false);
  const logConsoleRef = useRef<HTMLDivElement>(null);

  const filteredLogs = useMemo(
    () =>
      lines.filter((l) => {
        const msg = l.message.toLowerCase();
        if (!msg.includes(query.toLowerCase())) return false;
        if (logFilter === "warn") return l.level === "warn" || l.level === "error";
        return logFilter === "all" || PIPELINE_WORDS.some((word) => msg.includes(word));
      }),
    [lines, query, logFilter],
  );
  useEffect(() => {
    const node = logConsoleRef.current;
    if (node && follow) node.scrollTop = node.scrollHeight;
  }, [filteredLogs, follow]);
  const handleCopyLogs = useCallback(async () => {
    try {
      const text = filteredLogs
        .map((l) => `[${l.elapsedMs}ms][${l.source.toUpperCase()}][${l.level.toUpperCase()}] ${l.message}`)
        .join("\n");
      await navigator.clipboard.writeText(text);
      setCopiedLogs(true);
      setTimeout(() => setCopiedLogs(false), 2000);
    } catch {
      /* clipboard unavailable */
    }
  }, [filteredLogs]);

  return (
    <div className="log-console-container">
      <div className="log-console-header">
        <div className="log-title">
          <Terminal size={15} />
          <span>{t("scrcpyLogsTitle")}</span>
          <span className="log-count">({filteredLogs.length})</span>
        </div>
        {exportAction}
        <div className="log-filters">
          <input
            type="search"
            aria-label={t("findText")}
            placeholder={t("findText")}
            value={query}
            onChange={(e) => search(e.target.value)}
          />
          <label>
            <input type="checkbox" checked={!!frozen} onChange={() => pause(frozen ? undefined : logs)} />
            {t("pauseView")}
          </label>
          <label>
            <input type="checkbox" checked={follow} onChange={() => setFollow(!follow)} />
            {t("followLogs")}
          </label>
          <button
            type="button"
            className={`filter-btn ${logFilter === "all" ? "active" : ""}`}
            onClick={() => setLogFilter("all")}
          >
            {t("filterAll")}
          </button>
          <button
            type="button"
            className={`filter-btn ${logFilter === "warn" ? "active" : ""}`}
            onClick={() => setLogFilter("warn")}
          >
            {t("filterWarnings")}
          </button>
          <button
            type="button"
            className={`filter-btn ${logFilter === "encoder" ? "active" : ""}`}
            onClick={() => setLogFilter("encoder")}
          >
            {t("filterEncoder")}
          </button>
          <button
            type="button"
            className="icon-action-btn"
            onClick={() => void handleCopyLogs()}
            title={t("copyLogs")}
          >
            {copiedLogs ? <Check size={13} color="var(--lime)" /> : <Copy size={13} />}
          </button>
          <button
            type="button"
            className="icon-action-btn"
            onClick={() => {
              pause(undefined);
              void onClear();
            }}
            title={t("clearLogs")}
          >
            <Trash2 size={13} />
          </button>
        </div>
      </div>
      <div className="log-console-body" ref={logConsoleRef}>
        {filteredLogs.length === 0 ? (
          <div className="log-empty">{t("logsEmpty")}</div>
        ) : (
          filteredLogs.map((l, idx) => (
            <div key={idx} className={`log-line ${l.level}`}>
              <span className="log-time">+{l.elapsedMs}ms</span>
              <span className={`log-src ${l.source}`}>[{l.source}]</span>
              <span className={`log-lvl ${l.level}`}>[{l.level.toUpperCase()}]</span>
              <span className="log-msg">{l.message}</span>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
