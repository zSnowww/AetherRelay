import { useCallback, useEffect, useState } from "react";
import { THEME_PALETTES } from "../config/themes";

const STORAGE_KEY = "aether-theme-color";

/** Applies the accent palette as CSS custom properties and remembers the choice. */
export function useTheme() {
  const [themeColor, setThemeColor] = useState("mint");

  const applyTheme = useCallback((themeId: string) => {
    setThemeColor(themeId);
    const palette = THEME_PALETTES.find((p) => p.id === themeId) ?? THEME_PALETTES[0];
    const root = document.documentElement.style;
    root.setProperty("--accent", palette.hex);
    root.setProperty(
      "--accent-hover",
      themeId === "mint" ? "#91e5c2" : "color-mix(in srgb,var(--accent),white 20%)",
    );
    root.setProperty(
      "--accent-pressed",
      themeId === "mint" ? "#5ebc98" : "color-mix(in srgb,var(--accent),black 15%)",
    );
    root.setProperty("--lime-soft", palette.soft);
    try {
      localStorage.setItem(STORAGE_KEY, themeId);
    } catch {
      /* storage unavailable */
    }
  }, []);

  useEffect(() => {
    let saved = "mint";
    try {
      saved = localStorage.getItem(STORAGE_KEY) || "mint";
    } catch {
      /* storage unavailable */
    }
    applyTheme(saved);
  }, [applyTheme]);

  return { themeColor, applyTheme };
}
