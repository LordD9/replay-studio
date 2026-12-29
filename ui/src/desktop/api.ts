import { useQuery } from "@tanstack/react-query";
import { ApiError, enableGames, send, Unreachable, withLanguage } from "../api/client";
import type { Attached } from "../api/generated/Attached";
import type { AttachVideo } from "../api/generated/AttachVideo";
import type { ConnectionTest } from "../api/generated/ConnectionTest";
import type { ConnectionTestRequest } from "../api/generated/ConnectionTestRequest";
import type { DesktopState } from "../api/generated/DesktopState";
import type { DismissSuggestion } from "../api/generated/DismissSuggestion";
import type { Game } from "../api/generated/Game";
import type { Language } from "../api/generated/Language";
import type { LogCheck } from "../api/generated/LogCheck";
import type { PauseUploads } from "../api/generated/PauseUploads";
import type { Preferences } from "../api/generated/Preferences";
import type { Uploads } from "../api/generated/Uploads";
import type { NvidiaCheck } from "../api/generated/NvidiaCheck";
import type { Pairing } from "../api/generated/Pairing";
import type { PairRequest } from "../api/generated/PairRequest";
import type { Pick } from "../api/generated/Pick";
import type { Picked } from "../api/generated/Picked";
import type { SaveSettings } from "../api/generated/SaveSettings";

/** The Windows app's window. Its `/desktop` calls are answered by the app itself, never by a server. */
export function isDesktop(): boolean {
  return "__TAURI_INTERNALS__" in window;
}

export async function fetchDesktopState(): Promise<DesktopState> {
  return (await send("GET", "/desktop/state")) as DesktopState;
}

export async function saveSettings(save: SaveSettings): Promise<DesktopState> {
  return (await send("PUT", "/desktop/settings", { body: save })) as DesktopState;
}

export async function testConnection(request: ConnectionTestRequest): Promise<ConnectionTest> {
  return (await send("POST", "/desktop/connection-test", { body: request })) as ConnectionTest;
}

/** Signs in to the server and keeps a new device token for this PC. The token stays in Rust. */
export async function pair(request: PairRequest): Promise<Pairing> {
  return (await send("POST", "/desktop/pair", { body: request })) as Pairing;
}

export async function checkNvidia(): Promise<NvidiaCheck> {
  return (await send("GET", "/desktop/nvidia")) as NvidiaCheck;
}

/** Opens the OS file dialog. `null` when the user cancels. */
export async function pickPath(what: Pick): Promise<string | null> {
  return ((await send("POST", "/desktop/pick", { body: { what } })) as Picked).path;
}

/** Whether the game's log is at `path`, the one in the field and not the detected one. */
export async function checkLog(path: string): Promise<LogCheck> {
  return (await send("POST", "/desktop/log-check", { body: { path } })) as LogCheck;
}

/** Queues a video for the match. Without `file`, opens the OS file dialog first. */
export async function attachVideo(request: AttachVideo): Promise<Attached> {
  return (await send("POST", "/desktop/attach", { body: request })) as Attached;
}

export async function dismissSuggestion(request: DismissSuggestion): Promise<void> {
  await send("POST", "/desktop/suggestions/dismiss", { body: request });
}

export async function fetchUploads(): Promise<Uploads> {
  return (await send("GET", "/desktop/uploads")) as Uploads;
}

export async function pauseUploads(request: PauseUploads): Promise<Uploads> {
  return (await send("PUT", "/desktop/uploads/paused", { body: request })) as Uploads;
}

/** Tries a failed upload at once instead of waiting for the next retry. */
export async function retryUpload(id: string): Promise<Uploads> {
  return (await send("POST", `/desktop/uploads/${id}/retry`)) as Uploads;
}

/** Takes the recording out of the queue. The video stays on the PC. */
export async function removeUpload(id: string): Promise<Uploads> {
  return (await send("DELETE", `/desktop/uploads/${id}`)) as Uploads;
}

/** The tray writes in the window's language. */
export async function shareTrayLanguage(language: Language): Promise<void> {
  const preferences: Preferences = await withLanguage(language);
  await send("PUT", "/desktop/language", { body: preferences });
}

/** The server of this PC starts after the settings are saved, so a first answer may be a 502. */
const SERVER_STARTS_WITHIN_MS = 5000;
const SERVER_POLL_MS = 250;

/**
 * Tells the server which games this PC plays: the server adds them to its own and keeps the others.
 * Waits for the local server to come up, which saving the settings just started.
 */
export async function shareGames(games: readonly Game[]): Promise<Preferences> {
  for (let waited = 0; ; waited += SERVER_POLL_MS) {
    try {
      return await enableGames(games);
    } catch (error) {
      const starting =
        error instanceof Unreachable || (error instanceof ApiError && error.status === 502);
      if (!starting || waited >= SERVER_STARTS_WITHIN_MS) {
        throw error;
      }
      await new Promise((resolve) => setTimeout(resolve, SERVER_POLL_MS));
    }
  }
}

export const UPLOADS = ["desktop", "uploads"] as const;

/** Every 2 s while a recording uploads. */
export function useUploads() {
  return useQuery({
    queryKey: UPLOADS,
    queryFn: fetchUploads,
    refetchInterval: (query) =>
      query.state.data?.jobs.some((job) => job.state.state === "uploading") === true ? 2000 : 5000,
  });
}

export function useLogExists(path: string): boolean {
  const trimmed = path.trim();
  const { data } = useQuery({
    queryKey: ["desktop", "log-check", trimmed],
    queryFn: () => checkLog(trimmed),
    enabled: trimmed !== "",
  });
  return trimmed !== "" && data?.exists === true;
}

export const DESKTOP_STATE = ["desktop", "state"] as const;

/** Removes `REPLAY_STUDIO_TOKEN` for the Windows user, typed in PowerShell. */
export const UNSET_TOKEN_COMMAND =
  '[Environment]::SetEnvironmentVariable("REPLAY_STUDIO_TOKEN", $null, "User")';

/** Refetched every few seconds, so a failure the tray shows also shows in the window. */
export function useDesktopState(enabled: boolean) {
  return useQuery({
    queryKey: DESKTOP_STATE,
    queryFn: fetchDesktopState,
    enabled,
    refetchInterval: 5000,
  });
}
