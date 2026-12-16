import type { Game } from "./api/generated/Game";

export const GAME_LABELS: Record<Game, string> = { dow4: "Dawn of War IV" };

export function isGame(value: string): value is Game {
  return Object.hasOwn(GAME_LABELS, value);
}

export const GAMES: readonly Game[] = Object.keys(GAME_LABELS).filter(isGame);
