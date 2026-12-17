import type { DesktopState } from "../api/generated/DesktopState";
import type { SaveSettings } from "../api/generated/SaveSettings";

/** The settings form as the player edits it. */
export interface Draft {
  mode: "all_in_one" | "remote";
  url: string;
  /** Typed under "Advanced". Empty keeps the stored token. */
  token: string;
  /** A token is stored already, or "Connect" just got one. */
  hasToken: boolean;
  gallery: string;
  playerLog: string;
  recording: boolean;
  launchAtLogin: boolean;
}

/** What the player still has to fill in. The UI words it in their language. */
export type Problem = "server_url" | "sign_in" | "gallery" | "player_log";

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
      playerLog: state.detected.player_log ?? "",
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
    playerLog: saved.player_log,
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

/** What each wizard step asks for, in step order. */
const STEP_CHECKS: ((draft: Draft) => Problem | null)[] = [
  serverProblem,
  (draft) => (draft.gallery.trim() === "" ? "gallery" : null),
  (draft) => (draft.playerLog.trim() === "" ? "player_log" : null),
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
      player_log: draft.playerLog.trim(),
      launch_at_login: draft.launchAtLogin,
      recording: draft.recording,
    },
  };
  if (draft.mode === "remote" && draft.token.trim() !== "") {
    save.token = draft.token.trim();
  }
  return save;
}
