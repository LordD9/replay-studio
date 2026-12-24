import type { Accent } from "./api/generated/Accent";
import type { Game } from "./api/generated/Game";
import type { Preferences } from "./api/generated/Preferences";

/** Every accent the server knows. A new one is a compile error here, then a palette in `theme/tokens.css`. */
const ACCENTS: Record<Accent, true> = {
  pink: true,
  gold: true,
  blue: true,
  green: true,
  red: true,
  violet: true,
};

export const ALL_ACCENTS = Object.keys(ACCENTS) as Accent[];

/** What every game wears until the player chooses: the colour the Studio started with. */
export const DEFAULT_ACCENT: Accent = "pink";

/** The accent the player chose for `game`, else the default. Before the server answers it is the default. */
export function accentOf(
  game: Game,
  preferences: Pick<Preferences, "accents"> | undefined,
): Accent {
  return preferences?.accents[game] ?? DEFAULT_ACCENT;
}
