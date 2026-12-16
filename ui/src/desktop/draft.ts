import type { DesktopState } from "../api/generated/DesktopState";
import type { SaveSettings } from "../api/generated/SaveSettings";

/** The settings form as the player edits it. */
export interface Draft {
  mode: "all_in_one" | "remote";
  url: string;
  /** Empty keeps the stored token. */
  token: string;
  gallery: string;
  playerLog: string;
  recording: boolean;
  launchAtLogin: boolean;
}

export function draftFrom(state: DesktopState): Draft {
  const saved = state.settings;
  if (saved === null) {
    return {
      mode: "all_in_one",
      url: "",
      token: "",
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
    gallery: saved.gallery,
    playerLog: saved.player_log,
    recording: saved.recording,
    launchAtLogin: saved.launch_at_login,
  };
}

export function isServerUrl(url: string): boolean {
  return /^https?:\/\/[^\s/?#@:][^\s/?#@]*(\/[^\s?#]*)?$/.test(url.trim());
}

/** What each wizard step asks for, in step order. */
const STEP_CHECKS: ((draft: Draft) => string | null)[] = [
  (draft) =>
    draft.mode === "remote" && !isServerUrl(draft.url)
      ? "Enter the server address, like http://homeserver:17420."
      : null,
  (draft) =>
    draft.gallery.trim() === "" ? "Choose the folder where NVIDIA App saves recordings." : null,
  (draft) => (draft.playerLog.trim() === "" ? "Choose the Dawn of War IV Player.log." : null),
];

/** What to fix before leaving wizard step `step`, or `null`. */
export function stepProblem(step: number, draft: Draft): string | null {
  return STEP_CHECKS[step]?.(draft) ?? null;
}

/** The first thing to fix before saving, or `null`. */
export function draftProblem(draft: Draft): string | null {
  return STEP_CHECKS.reduce<string | null>((found, check) => found ?? check(draft), null);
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
