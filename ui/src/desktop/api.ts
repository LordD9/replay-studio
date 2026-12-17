import { useQuery } from "@tanstack/react-query";
import { send } from "../api/client";
import type { Attached } from "../api/generated/Attached";
import type { AttachVideo } from "../api/generated/AttachVideo";
import type { ConnectionTest } from "../api/generated/ConnectionTest";
import type { ConnectionTestRequest } from "../api/generated/ConnectionTestRequest";
import type { DesktopState } from "../api/generated/DesktopState";
import type { DismissSuggestion } from "../api/generated/DismissSuggestion";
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

/** Queues a video for the match. Without `file`, opens the OS file dialog first. */
export async function attachVideo(request: AttachVideo): Promise<Attached> {
  return (await send("POST", "/desktop/attach", { body: request })) as Attached;
}

export async function dismissSuggestion(request: DismissSuggestion): Promise<void> {
  await send("POST", "/desktop/suggestions/dismiss", { body: request });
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
