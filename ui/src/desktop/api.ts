import { useQuery } from "@tanstack/react-query";
import { ApiError } from "../api/client";
import type { ConnectionTest } from "../api/generated/ConnectionTest";
import type { ConnectionTestRequest } from "../api/generated/ConnectionTestRequest";
import type { DesktopState } from "../api/generated/DesktopState";
import type { NvidiaCheck } from "../api/generated/NvidiaCheck";
import type { Pick } from "../api/generated/Pick";
import type { Picked } from "../api/generated/Picked";
import type { SaveSettings } from "../api/generated/SaveSettings";

/** The Windows app's window. Its `/desktop` calls are answered by the app itself, never by a server. */
export function isDesktop(): boolean {
  return "__TAURI_INTERNALS__" in window;
}

async function call(method: string, path: string, body?: unknown): Promise<unknown> {
  const init: RequestInit = { method, headers: { Accept: "application/json" } };
  if (body !== undefined) {
    init.headers = { Accept: "application/json", "Content-Type": "application/json" };
    init.body = JSON.stringify(body);
  }
  const response = await fetch(path, init);
  const answer: unknown = await response.json().catch(() => null);
  if (!response.ok) {
    const message =
      typeof answer === "object" && answer !== null && "error" in answer
        ? String(answer.error)
        : `${String(response.status)} ${response.statusText}`.trim();
    throw new ApiError(response.status, message);
  }
  return answer;
}

export async function fetchDesktopState(): Promise<DesktopState> {
  return (await call("GET", "/desktop/state")) as DesktopState;
}

export async function saveSettings(save: SaveSettings): Promise<DesktopState> {
  return (await call("PUT", "/desktop/settings", save)) as DesktopState;
}

export async function testConnection(request: ConnectionTestRequest): Promise<ConnectionTest> {
  return (await call("POST", "/desktop/connection-test", request)) as ConnectionTest;
}

export async function checkNvidia(): Promise<NvidiaCheck> {
  return (await call("GET", "/desktop/nvidia")) as NvidiaCheck;
}

/** Opens the OS file dialog. `null` when the user cancels. */
export async function pickPath(what: Pick): Promise<string | null> {
  return ((await call("POST", "/desktop/pick", { what })) as Picked).path;
}

export const DESKTOP_STATE = ["desktop", "state"] as const;

export function useDesktopState(enabled: boolean) {
  return useQuery({ queryKey: DESKTOP_STATE, queryFn: fetchDesktopState, enabled });
}
