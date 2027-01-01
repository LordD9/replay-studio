import type { Preferences } from "./api/generated/Preferences";
import type { Theme } from "./api/generated/Theme";

export interface ThemeMeta {
  colorScheme: "dark" | "light";
}

/** Every theme the server knows. A new one is a compile error here, then a `[data-theme]` block in `theme/tokens.css`. */
export const THEMES: Record<Theme, ThemeMeta> = {
  glass: { colorScheme: "dark" },
  neon: { colorScheme: "dark" },
  grimdark: { colorScheme: "dark" },
  "high-fantasy": { colorScheme: "light" },
  sakura: { colorScheme: "light" },
};

export const ALL_THEMES = Object.keys(THEMES) as Theme[];

/** What the UI wears until the player chooses: the Studio's own look, and the server's `Theme::default()`. */
export const DEFAULT_THEME: Theme = "neon";

/** The theme the player chose, else the default. Before the server answers it is the default. */
export function themeOf(preferences: Pick<Preferences, "theme"> | undefined): Theme {
  return preferences?.theme ?? DEFAULT_THEME;
}
