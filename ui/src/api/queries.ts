import { QueryClient, useQuery } from "@tanstack/react-query";
import {
  ApiError,
  fetchAgent,
  fetchAnalysis,
  fetchAuthState,
  fetchDevices,
  fetchMatch,
  fetchMatches,
  fetchPreferences,
  fetchProcessing,
  fetchReceptions,
  fetchRecordBaselines,
  fetchGlobalStorage,
  fetchStorage,
} from "./client";
import { accentOf } from "../accents";
import { themeOf } from "../themes";
import type { Account } from "./generated/Account";
import type { Accent } from "./generated/Accent";
import type { Theme } from "./generated/Theme";
import type { AuthState } from "./generated/AuthState";
import type { Game } from "./generated/Game";

export function createQueryClient(): QueryClient {
  return new QueryClient({
    defaultOptions: {
      queries: {
        retry: (failures, error) => !(error instanceof ApiError) && failures < 2,
        refetchOnWindowFocus: false,
      },
    },
  });
}

export function useMatches(game: Game | undefined) {
  return useQuery({ queryKey: ["matches", game ?? "all"], queryFn: () => fetchMatches(game) });
}

export function matchKey(game: Game, id: string) {
  return ["match", game, id] as const;
}

export function useMatch(game: Game, id: string) {
  return useQuery({ queryKey: matchKey(game, id), queryFn: () => fetchMatch(game, id) });
}

export const STORAGE = ["storage"] as const;

export function useStorage() {
  return useQuery({ queryKey: STORAGE, queryFn: fetchStorage });
}

export const GLOBAL_STORAGE = [...STORAGE, "global"] as const;

export function useGlobalStorage() {
  return useQuery({ queryKey: GLOBAL_STORAGE, queryFn: fetchGlobalStorage });
}

/** While a transfer or a step runs, the page follows it every 2 s. */
const BUSY_POLL_MS = 2000;
const IDLE_POLL_MS = 10_000;

export function useReceptions() {
  return useQuery({
    queryKey: ["media", "receptions"],
    queryFn: fetchReceptions,
    refetchInterval: (query) =>
      query.state.data?.some((r) => r.state.state === "receiving") === true
        ? BUSY_POLL_MS
        : IDLE_POLL_MS,
  });
}

export function useProcessing() {
  return useQuery({
    queryKey: ["media", "processing"],
    queryFn: fetchProcessing,
    refetchInterval: (query) => (query.state.data?.running != null ? BUSY_POLL_MS : IDLE_POLL_MS),
  });
}

export const AUTH_STATE = ["auth", "state"] as const;

/** Changes only through this UI (setup, login, logout) or a `401`, which all write it here. */
export function useAuthState() {
  return useQuery({ queryKey: AUTH_STATE, queryFn: fetchAuthState, staleTime: Infinity });
}

/**
 * Both forget what was loaded under the old credentials: a cached `401` would otherwise show
 * again, and log the new session out.
 */
function switchTo(queryClient: QueryClient, state: AuthState, ended: boolean): void {
  queryClient.setQueryData<AuthState>(AUTH_STATE, state);
  queryClient.setQueryData<boolean>(SESSION_ENDED, ended);
  queryClient.removeQueries({ predicate: (query) => query.queryKey[0] !== AUTH_STATE[0] });
}

const SESSION_ENDED = ["auth", "ended"] as const;

/** The player logged out from the menu, or the server stopped knowing the session. */
export type SignOut = "chosen" | "ended";

export function signedIn(queryClient: QueryClient, account: Account): void {
  switchTo(queryClient, { state: "logged_in", account }, false);
}

export function signedOut(queryClient: QueryClient, why: SignOut): void {
  switchTo(queryClient, { state: "logged_out" }, why === "ended");
}

/** True when the last sign out was not the player's choice, so the login page says why. */
export function sessionEnded(queryClient: QueryClient): boolean {
  return queryClient.getQueryData<boolean>(SESSION_ENDED) === true;
}

export const PREFERENCES = ["preferences"] as const;

export function usePreferences() {
  return useQuery({ queryKey: PREFERENCES, queryFn: fetchPreferences });
}

/** What every server answered before games were a setting, used until the server answers. */
const DEFAULT_GAMES: readonly Game[] = ["dow4"];

/** The games the server shows, from its preferences. */
export function useEnabledGames(): readonly Game[] {
  return usePreferences().data?.games ?? DEFAULT_GAMES;
}

/** The accent colour `game` wears, from the server's preferences. */
export function useAccent(game: Game): Accent {
  return accentOf(game, usePreferences().data);
}

/** The theme of the whole UI, from the server's preferences. */
export function useTheme(): Theme {
  return themeOf(usePreferences().data);
}

export const DEVICES = ["devices"] as const;

export function useDevices() {
  return useQuery({ queryKey: DEVICES, queryFn: fetchDevices });
}

export const AGENT = ["agent"] as const;

export function useAgent() {
  return useQuery({ queryKey: AGENT, queryFn: fetchAgent });
}

const ANALYSIS_POLL_MS = 5000;

export function analysisKey(game: Game, id: string) {
  return ["analysis", game, id] as const;
}

/** While the agent works on the match, the page asks again every 5 s. */
export function useAnalysis(game: Game, id: string) {
  return useQuery({
    queryKey: analysisKey(game, id),
    queryFn: () => fetchAnalysis(game, id),
    refetchInterval: (query) => (query.state.data?.state === "running" ? ANALYSIS_POLL_MS : false),
  });
}

export const RECORD_BASELINES = ["record-baselines"] as const;

/** One starting record per scope, shared by every browser and the Windows app through the server. */
export function useRecordBaselines() {
  return useQuery({ queryKey: RECORD_BASELINES, queryFn: fetchRecordBaselines });
}
