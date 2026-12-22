import { useState } from "react";
import { X } from "lucide-react";
import type { Translator } from "../../i18n";
import type { SystemProcess, PhoneProcessInfo } from "../../types";
import { formatMemory } from "./format";
type Entry = SystemProcess | PhoneProcessInfo;
export function ProcessTable<T extends Entry>({
  actions,
  rows,
  t,
  onClose,
  selected,
  toggle,
}: {
  actions?: React.ReactNode;
  rows: T[];
  t: Translator;
  onClose: (entry: T) => void;
  selected?: Set<string>;
  toggle?: (id: string) => void;
}) {
  const [query, search] = useState("");
  const [order, sort] = useState("memory");
  const [filter, restrict] = useState(false);
  const visible = rows
    .filter(
      (r) =>
        (!filter || !("protected" in r) || !r.protected) &&
        [r.name, r.pid, "package" in r ? r.package : ""]
          .join(" ")
          .toLowerCase()
          .includes(query.trim().toLowerCase()),
    )
    .sort((a, b) =>
      order === "memory"
        ? b.memoryBytes - a.memoryBytes
        : order === "pid"
          ? (a.pid ?? 0) - (b.pid ?? 0)
          : a.name.localeCompare(b.name),
    );
  return (
    <>
      <div className="toolbar">
        <input
          type="search"
          placeholder={t("findText")}
          aria-label={t("findText")}
          value={query}
          onChange={(e) => search(e.target.value)}
        />
        <select aria-label={t("processesByMemory")} value={order} onChange={(e) => sort(e.target.value)}>
          <option value="memory">{t("phoneProcessMemoryColumn")} ↓</option>
          <option value="name">{t("phoneProcessAppColumn")} A–Z</option>
          <option value="pid">PID ↑</option>
        </select>
        {selected ? (
          <label>
            <input type="checkbox" checked={filter} onChange={(e) => restrict(e.target.checked)} />
            {t("phoneProcessSelect")}
          </label>
        ) : (
          <small>{t("rssNote")}</small>
        )}
        {actions}
        <output>
          {visible.length} / {rows.length}
        </output>
      </div>
      <table className="processes">
        <thead>
          <tr>
            {[
              "phoneProcessAppColumn",
              "phoneProcessMemoryColumn",
              "phoneProcessStatusColumn",
              "phoneProcessActionsColumn",
            ].map((k) => (
              <th key={k}>{t(k as Parameters<Translator>[0])}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {visible.map((r) => {
            const phone = "package" in r;
            const locked = phone
              ? r.protected
              : /^(systemd|dbus|pipewire|wireplumber|gnome-shell|kwin|plasmashell|hyprland|sway|Xorg|Xwayland|adb|scrcpy|WebKit|aether-relay|vexel)/i.test(
                  r.name,
                );
            return (
              <tr key={phone ? r.package : r.pid}>
                <td>
                  {phone ? (
                    <details>
                      <summary>{r.name}</summary>
                      <code>
                        {r.package} · PID {r.pid ?? "—"}
                      </code>
                    </details>
                  ) : (
                    <>
                      {r.name} <code>PID {r.pid}</code>
                    </>
                  )}
                </td>
                <td>{formatMemory(r.memoryBytes)}</td>
                <td>
                  {phone ? (
                    <span title={r.protectionReason ?? undefined}>
                      {t(locked ? "phoneProcessProtected" : "phoneProcessSelect")}
                    </span>
                  ) : (
                    r.state
                  )}
                </td>
                <td>
                  {phone && (
                    <input
                      type="checkbox"
                      disabled={locked}
                      aria-label={r.name}
                      checked={selected?.has(r.package)}
                      onChange={() => toggle?.(r.package)}
                    />
                  )}
                  <button
                    className="process-close"
                    disabled={locked}
                    title={t("closeProcessTitle", { name: r.name })}
                    onClick={() => onClose(r)}
                  >
                    <X size={15} />
                  </button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </>
  );
}
