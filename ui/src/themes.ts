import type { Preferences } from "./api/generated/Preferences";
import type { Theme } from "./api/generated/Theme";

/** Every theme the server knows. A new one is a compile error here, then a `[data-theme]` block in `theme/tokens.css`. */
const THEMES: Record<Theme, true> = {
  neon: true,
};

export const ALL_THEMES = Object.keys(THEMES) as Theme[];

/** What the UI wears until the player chooses: the look the Studio started with. */
export const DEFAULT_THEME: Theme = "neon";

/** The theme the player chose, else the default. Before the server answers it is the default. */
export function themeOf(preferences: Pick<Preferences, "theme"> | undefined): Theme {
  return preferences?.theme ?? DEFAULT_THEME;
}
