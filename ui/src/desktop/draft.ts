import type { DesktopState } from "../api/generated/DesktopState";
import type { Game } from "../api/generated/Game";
import type { SaveSettings } from "../api/generated/SaveSettings";
import { ALL_GAMES } from "../games";

/** The settings form as the player edits it. */
export interface Draft {
  mode: "all_in_one" | "remote";
  url: string;
  /** Typed under "Advanced". Empty keeps the stored token. */
  token: string;
  /** A token is stored already, or "Connect" just got one. */
  hasToken: boolean;
  gallery: string;
  /** The games played on this PC, in the order of `ALL_GAMES`. */
  games: Game[];
  /** Where each game writes its log. A game turned off keeps its path for when it comes back. */
  logs: Record<Game, string>;
  recording: boolean;
  launchAtLogin: boolean;
}

/** What the player still has to fill in. The UI words it in their language. */
export type Problem = "games" | "server_url" | "sign_in" | "gallery" | "player_log" | "wow_logs";

/** What is missing when a game is enabled without its log. */
const LOG_PROBLEM: Partial<Record<Game, Problem>> = { dow4: "player_log", wow: "wow_logs" };

/** The player's log of each game, as the form first shows it. */
function logsFrom(state: DesktopState): Record<Game, string> {
  const saved = state.settings?.games ?? {};
  return Object.fromEntries(
    ALL_GAMES.map((game) => [game, saved[game] ?? state.detected.logs[game]?.path ?? ""]),
  ) as Record<Game, string>;
}

export function draftFrom(state: DesktopState): Draft {
  const saved = state.settings;
  const hasToken = state.token !== "none";
  if (saved === null) {
    return {
      mode: "all_in_one",
      url: "",
      token: "",
      hasToken,
      gallery: state.detected.gallery ?? "",
      games: ["dow4"],
      logs: logsFrom(state),
      recording: true,
      launchAtLogin: true,
    };
  }
  return {
    mode: saved.mode.kind,
    url: saved.mode.kind === "remote" ? saved.mode.url : "",
    token: "",
    hasToken,
    gallery: saved.gallery,
    games: ALL_GAMES.filter((game) => saved.games[game] !== undefined),
    logs: logsFrom(state),
    recording: saved.recording,
    launchAtLogin: saved.launch_at_login,
  };
}

export function isServerUrl(url: string): boolean {
  return /^https?:\/\/[^\s/?#@:][^\s/?#@]*(\/[^\s?#]*)?$/.test(url.trim());
}

function serverProblem(draft: Draft): Problem | null {
  if (draft.mode === "all_in_one") {
    return null;
  }
  if (!isServerUrl(draft.url)) {
    return "server_url";
  }
  return draft.hasToken || draft.token.trim() !== "" ? null : "sign_in";
}

function logsProblem(draft: Draft): Problem | null {
  const missing = draft.games.find(
    (game) => LOG_PROBLEM[game] !== undefined && draft.logs[game].trim() === "",
  );
  return missing === undefined ? null : (LOG_PROBLEM[missing] ?? null);
}

/** What each wizard step asks for, in step order. */
const STEP_CHECKS: ((draft: Draft) => Problem | null)[] = [
  (draft) => (draft.games.length === 0 ? "games" : null),
  serverProblem,
  (draft) => (draft.gallery.trim() === "" ? "gallery" : null),
  logsProblem,
];

/** What to fix before leaving wizard step `step`, or `null`. */
export function stepProblem(step: number, draft: Draft): Problem | null {
  return STEP_CHECKS[step]?.(draft) ?? null;
}

/** The first thing to fix before saving, or `null`. */
export function draftProblem(draft: Draft): Problem | null {
  return STEP_CHECKS.reduce<Problem | null>((found, check) => found ?? check(draft), null);
}

export function toSave(draft: Draft): SaveSettings {
  const save: SaveSettings = {
    settings: {
      mode:
        draft.mode === "remote"
          ? { kind: "remote", url: draft.url.trim() }
          : { kind: "all_in_one" },
      gallery: draft.gallery.trim(),
      games: Object.fromEntries(draft.games.map((game) => [game, draft.logs[game].trim()])),
      launch_at_login: draft.launchAtLogin,
      recording: draft.recording,
    },
  };
  if (draft.mode === "remote" && draft.token.trim() !== "") {
    save.token = draft.token.trim();
  }
  return save;
}
