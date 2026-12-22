import { MonitorPlay, Smartphone, Activity, Layers, Stethoscope, Settings, PanelLeft } from "lucide-react";
import type { Translator } from "../i18n";
export const sections = [
  ["mirror", "sessions", MonitorPlay],
  ["devices", "deviceNav", Smartphone],
  ["performance", "tabPerformance", Activity],
  ["profiles", "streams", Layers],
  ["diagnostics", "tabDiagnostics", Stethoscope],
  ["preferences", "tabPreferences", Settings],
] as const;
export type View = (typeof sections)[number][0];
export function Sidebar({
  view,
  go,
  t,
  compact,
  toggle,
}: {
  view: View;
  go: (v: View) => void;
  t: Translator;
  compact: boolean;
  toggle: () => void;
}) {
  return (
    <nav className={"rail " + (compact ? "compact" : "")} aria-label={t("mainNavAria")}>
      <div>
        <strong>Vexel</strong>
        <button title={t("compactNav")} aria-pressed={compact} onClick={toggle}>
          <PanelLeft size={18} />
        </button>
      </div>
      {sections.map(([id, label, Icon]) => (
        <button
          key={id}
          title={t(label)}
          aria-label={t(label)}
          aria-current={id === view ? "page" : undefined}
          onClick={() => go(id)}
        >
          <Icon size={18} />
          <span>{t(label)}</span>
        </button>
      ))}
    </nav>
  );
}
