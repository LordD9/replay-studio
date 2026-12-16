import { QueryClient, useQuery } from "@tanstack/react-query";
import { ApiError, fetchMatch, fetchMatches } from "./client";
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
