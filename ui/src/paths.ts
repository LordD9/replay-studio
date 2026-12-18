import type { Game } from "./api/generated/Game";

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
  login: "/login",
  setup: "/setup",
  settings: "/settings",
  uploads: "/uploads",
  notFound: "*",
} as const;
