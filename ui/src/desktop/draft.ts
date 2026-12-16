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

/** The first thing to fix before saving, or `null`. */
export function draftProblem(draft: Draft): string | null {
  if (draft.mode === "remote" && !isServerUrl(draft.url)) {
    return "Enter the server address, like http://homeserver:17420.";
  }
  if (draft.gallery.trim() === "") {
    return "Choose the folder where NVIDIA App saves recordings.";
  }
  if (draft.playerLog.trim() === "") {
    return "Choose the Dawn of War IV Player.log.";
  }
  return null;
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
