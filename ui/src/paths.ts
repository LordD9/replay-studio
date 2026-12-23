import type { Game } from "./api/generated/Game";

/** The query parameter that carries the current game when the server shows several. */
export const GAME_PARAM = "game";

/** Every place in the app. Routes, links and redirects read it, so a place has one address. */
export const paths = {
  matches: "/",
  match: (game: Game, id: string) => `/matches/${game}/${encodeURIComponent(id)}`,
  matchRoute: "/matches/:game/:id",
  media: "/media",
  ai: "/ai",
  storage: "/media?tab=storage",
  oldStorage: "/storage",
  password: "/account/password",
  devices: "/account/devices",
  games: "/account/games",
  login: "/login",
  setup: "/setup",
  settings: "/settings",
  uploads: "/uploads",
  notFound: "*",
  /** The same place in a game. A `null` game leaves the address as it is. */
  inGame: (path: string, game: Game | null) =>
    game === null ? path : `${path}${path.includes("?") ? "&" : "?"}${GAME_PARAM}=${game}`,
} as const;
