import React from "react";

interface ShortcutsPanelProps {
  mod?: string;
  t: (key: any, values?: any) => string;
}

export function ShortcutsPanel({ mod = "lalt,lsuper", t }: ShortcutsPanelProps) {
  return (
    <section className="stack" aria-label={t("shortcuts")}>
      <div className="shortcut-grid">
        <div className="shortcut">
          <kbd>{mod.replaceAll(",", " / ")} + F</kbd>
          <span>{t("toggleFullscreen")}</span>
        </div>
        <div className="shortcut">
          <kbd>{mod.replaceAll(",", " / ")} + O</kbd>
          <span>{t("togglePhoneScreen")}</span>
        </div>
        <div className="shortcut">
          <kbd>{mod.replaceAll(",", " / ")} + Shift + O</kbd>
          <span>{t("togglePhoneScreen")}</span>
        </div>
        <div className="shortcut">
          <kbd>{mod.replaceAll(",", " / ")} + ↑</kbd>
          <span>{t("adjustVolume")}</span>
        </div>
        <div className="shortcut">
          <kbd>{mod.replaceAll(",", " / ")} + ↓</kbd>
          <span>{t("adjustVolume")}</span>
        </div>
        <div className="shortcut">
          <kbd>{mod.replaceAll(",", " / ")} + I</kbd>
          <span>{t("toggleFps")}</span>
        </div>
      </div>
      <div className="shortcut-note">{t("shortcutNote")}</div>
    </section>
  );
}
