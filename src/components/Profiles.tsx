import { StreamFields } from "./SettingsPanel";
import { useEffect, useState } from "react";
import type { MirrorOptions } from "../types";
import type { Translator } from "../i18n";
import { resetOptions } from "../config/profiles";
import { ConfirmModal } from "./ConfirmModal";
type Profile = { purpose?: string; name: string; device?: string; settings: Omit<MirrorOptions, "serial"> };
const key = "vexel.profiles.v1";
export function Profiles({
  options,
  apply,
  t,
}: {
  options: MirrorOptions;
  apply: (o: MirrorOptions) => void;
  t: Translator;
}) {
  const [selected, choose] = useState<string>();
  const [items, set] = useState<Profile[]>([]);
  const [draft, update] = useState(options);
  const [purpose, describe] = useState("");
  const [name, rename] = useState("");
  const [bound, bind] = useState(false);
  const [error, fail] = useState(false);
  const [loaded, ready] = useState(false);
  const [editing, edit] = useState<Profile>();
  const [pending, confirm] = useState<{ title: string; item: Profile; run: () => void }>();
  useEffect(() => {
    try {
      const saved = JSON.parse(localStorage.getItem(key) || "[]");
      if (
        !Array.isArray(saved) ||
        !saved.every(
          (p) =>
            typeof p?.name === "string" &&
            typeof p.settings?.maxSize === "number" &&
            typeof p.settings?.maxFps === "number" &&
            typeof p.settings?.videoBitRateMbps === "number",
        )
      )
        throw Error();
      choose(localStorage.getItem("vexel.selectedProfile") || undefined);
      set(saved);
      ready(true);
    } catch {
      fail(true);
    }
  }, []);
  const { serial, ...settings } = options;
  function save(next: Profile[]) {
    if (
      !loaded ||
      next.some((p) => !p.name.trim()) ||
      new Set(next.map((p) => p.name.toLowerCase())).size !== next.length
    ) {
      fail(true);
      return;
    }
    try {
      localStorage.setItem(key, JSON.stringify(next));
      set(next);
      describe("");
      rename("");
      edit(undefined);
      fail(false);
    } catch {
      fail(true);
    }
  }
  return (
    <div className="profiles stack">
      <p>{t("nextStream")}</p>
      <form
        className="stack"
        onSubmit={(e) => {
          e.preventDefault();
          const { serial: ignored, ...edited } = draft;
          const item = {
            purpose: purpose.trim(),
            name: name.trim(),
            device: bound && serial ? serial : undefined,
            settings: editing ? edited : settings,
          };
          save(editing ? items.map((p) => (p === editing ? item : p)) : [...items, item]);
        }}
      >
        <div className="toolbar">
          <input
            type="text"
            required
            maxLength={64}
            aria-label={t("streamName")}
            placeholder={t("streamName")}
            value={name}
            onChange={(e) => rename(e.target.value)}
          />
          <input
            type="text"
            maxLength={90}
            aria-label={t("purpose")}
            placeholder={t("purpose")}
            value={purpose}
            onChange={(e) => describe(e.target.value)}
          />
          <label>
            <input
              type="checkbox"
              disabled={!serial}
              checked={!!serial && bound}
              onChange={(e) => bind(e.target.checked)}
            />
            {t("bindStream")}
          </label>
          <button className="primary" disabled={!loaded}>
            {t(editing ? "saveChanges" : "saveStream")}
          </button>
          {editing && (
            <button
              type="button"
              className="secondary"
              onClick={() => {
                edit(undefined);
                describe("");
                rename("");
              }}
            >
              {t("cancel")}
            </button>
          )}
        </div>
        {editing && (
          <>
            <StreamFields options={draft} setOptions={update} t={t} />
            <label className="field">
              {t("mappingMode")}
              <select
                value={draft.mappingMode || "external"}
                onChange={(e) => update({ ...draft, mappingMode: e.target.value as MirrorOptions["mappingMode"] })}
              >
                {(["direct", "external", "native"] as const).map((m) => (
                  <option key={m} value={m}>
                    {t(
                      m === "direct"
                        ? "mappingModeDirect"
                        : m === "native"
                          ? "mappingModeNative"
                          : "mappingModeExternal",
                    )}
                  </option>
                ))}
              </select>
            </label>
          </>
        )}
      </form>
      {error && <p role="alert">{t("invalidStream")}</p>}
      {[
        { name: t("defaultsStream"), purpose: "", settings: resetOptions(options), device: undefined },
        ...items,
      ].map((item, index) => {
        const o = item.settings;
        const matches =
          (selected ? selected === item.name : index === 0) &&
          Object.entries({ ...settings, ...o }).every(
            ([k]) => k === "serial" || o[k as keyof typeof settings] === settings[k as keyof typeof settings],
          );
        const available = !item.device || serial === item.device;
        return (
          <article className="profile" key={index}>
            <div className="line">
              <h3>
                {matches && available ? "✓ " : ""}
                {item.name} {item.device && " · " + (available ? t("bindStream") : t("unavailable"))}
              </h3>
              <button
                className="secondary"
                disabled={!available}
                onClick={() => {
                  try {
                    localStorage.setItem("vexel.selectedProfile", index === 0 ? "" : item.name);
                  } catch {}
                  apply({ ...o, serial });
                }}
              >
                {t("useStream")}
              </button>
            </div>
            {item.purpose && <p className="hint">{item.purpose}</p>}
            <details>
              <summary>
                {o.maxSize} px · {o.maxFps} FPS · {o.videoBitRateMbps} Mbps · {o.videoCodec} ·{" "}
                {t(
                  o.mappingMode === "native"
                    ? "mappingModeNative"
                    : o.mappingMode === "direct"
                      ? "mappingModeDirect"
                      : "mappingModeExternal",
                )}
              </summary>
              <dl>
                {Object.entries(o)
                  .filter(([k]) => k !== "serial")
                  .map(([k, v]) => (
                    <div className="line" key={k}>
                      <dt>{k}</dt>
                      <dd>
                        <code>{String(v)}</code>
                      </dd>
                    </div>
                  ))}
              </dl>
            </details>
            <div className="tabs">
              <button
                onClick={() => {
                  let n = 2;
                  while (items.some((p) => p.name === item.name + " " + n)) n++;
                  const { serial: _, ...copy } = { ...item.settings, serial };
                  save([...items, { ...item, settings: copy, name: item.name + " " + n }]);
                }}
              >
                {t("copyStream")}
              </button>
              {index > 0 && (
                <>
                  <button
                    disabled={!available}
                    onClick={() => {
                      edit(item);
                      update({ ...item.settings, serial });
                      describe(item.purpose || "");
                      rename(item.name);
                      bind(!!item.device);
                      document.querySelector<HTMLInputElement>(".profiles input")?.focus();
                    }}
                  >
                    {t("editProfile")}
                  </button>
                  <button
                    disabled={!available}
                    onClick={() =>
                      confirm({
                        item,
                        title: t("updateStream"),
                        run: () => save(items.map((p) => (p === item ? { ...p, settings } : p))),
                      })
                    }
                  >
                    {t("updateStream")}
                  </button>
                  <button
                    onClick={() =>
                      confirm({
                        item,
                        title: t("removeStream"),
                        run: () => save(items.filter((p) => p !== item)),
                      })
                    }
                  >
                    {t("removeStream")}
                  </button>
                </>
              )}
            </div>
          </article>
        );
      })}
      <ConfirmModal
        isOpen={!!pending}
        title={pending?.title ?? ""}
        description={pending?.item.name ?? ""}
        isDanger
        cancelText={t("cancel")}
        confirmText={pending?.title}
        onCancel={() => confirm(undefined)}
        onConfirm={() => {
          pending?.run();
          confirm(undefined);
        }}
      />
    </div>
  );
}
