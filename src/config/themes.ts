import type { MessageKey } from "../i18n";

/** Accent palettes applied as CSS custom properties by useTheme. */
export const THEME_PALETTES = [
  { id: "mint", nameKey: "mint" as MessageKey, hex: "#78D8B1", soft: "#293A33" },
  {
    id: "lime",
    nameKey: "themeLime" as MessageKey,
    hex: "#c5f015",
    soft: "rgba(197, 240, 21, .14)",
  },
  {
    id: "cyan",
    nameKey: "themeCyan" as MessageKey,
    hex: "#38bdf8",
    soft: "rgba(56, 189, 248, .14)",
  },
  {
    id: "violet",
    nameKey: "themeViolet" as MessageKey,
    hex: "#c59aff",
    soft: "rgba(168, 85, 247, .14)",
  },
  {
    id: "pink",
    nameKey: "themePink" as MessageKey,
    hex: "#f472b6",
    soft: "rgba(244, 114, 182, .14)",
  },
  {
    id: "amber",
    nameKey: "themeAmber" as MessageKey,
    hex: "#f59e0b",
    soft: "rgba(245, 158, 11, .14)",
  },
];
