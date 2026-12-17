import { QueryClient, useQuery } from "@tanstack/react-query";
import { ApiError, fetchAuthState, fetchDevices, fetchMatch, fetchMatches } from "./client";
import type { Account } from "./generated/Account";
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

export function useMatch(game: Game, id: string) {
  return useQuery({ queryKey: ["match", game, id], queryFn: () => fetchMatch(game, id) });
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
function switchTo(queryClient: QueryClient, state: AuthState): void {
  queryClient.setQueryData<AuthState>(AUTH_STATE, state);
  queryClient.removeQueries({ predicate: (query) => query.queryKey[0] !== AUTH_STATE[0] });
}

export function signedIn(queryClient: QueryClient, account: Account): void {
  switchTo(queryClient, { state: "logged_in", account });
}

export function signedOut(queryClient: QueryClient): void {
  switchTo(queryClient, { state: "logged_out" });
}

export const DEVICES = ["devices"] as const;

export function useDevices() {
  return useQuery({ queryKey: DEVICES, queryFn: fetchDevices });
}
