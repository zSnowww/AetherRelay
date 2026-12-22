import type { Translator } from "../../i18n";
import { formatMemory } from "./format";

export function MemoryIndicator({
  title,
  device,
  reading,
  fallback,
  t,
}: {
  title: string;
  device?: string;
  reading?: { used: number; total: number; available: number };
  fallback: string;
  t: Translator;
}) {
  const percent = reading && reading.total > 0 ? Math.round((100 * reading.used) / reading.total) : null;
  return (
    <section className="stack">
      <div className="split">
        <h3>{title}</h3>
        {device && <small>{device}</small>}
      </div>
      {reading && percent !== null ? (
        <>
          <div className="split">
            <output>
              {formatMemory(reading.used)} <small>/ {formatMemory(reading.total)}</small>
            </output>
            <output>{percent}%</output>
          </div>
          <progress aria-label={title} max={reading.total} value={reading.used} />
          <small>{t("freeMemory", { free: formatMemory(reading.available) })}</small>
        </>
      ) : (
        <p className="hint" role="status">
          {fallback}
        </p>
      )}
    </section>
  );
}
