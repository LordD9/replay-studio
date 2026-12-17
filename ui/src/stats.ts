import type { Game } from "./api/generated/Game";
import type { MatchSummary } from "./api/generated/MatchSummary";

export interface MatchStats {
  wins: number;
  losses: number;
  /** Over finished matches. `null` before the first one. */
  winRate: number | null;
  /** Over finished matches, in seconds. */
  averageDurationS: number | null;
  /** The faction the local player picked most, the most recent on a tie. */
  topFaction: { game: Game; role: string; count: number } | null;
}

/** `matches` newest first, as the server lists them. */
export function matchStats(matches: readonly MatchSummary[]): MatchStats {
  const finished = matches.filter((m) => m.outcome !== "incomplete");
  const wins = finished.filter((m) => m.outcome === "win").length;
  const picks = new Map<string, { game: Game; role: string; count: number }>();
  for (const match of matches) {
    const local = match.players.find((p) => p.is_local);
    if (local) {
      const key = `${match.game}/${local.role}`;
      const pick = picks.get(key) ?? { game: match.game, role: local.role, count: 0 };
      pick.count += 1;
      picks.set(key, pick);
    }
  }
  const topFaction = [...picks.values()].reduce<MatchStats["topFaction"]>(
    (best, pick) => (best === null || pick.count > best.count ? pick : best),
    null,
  );
  return {
    wins,
    losses: finished.length - wins,
    winRate: finished.length === 0 ? null : wins / finished.length,
    averageDurationS:
      finished.length === 0
        ? null
        : finished.reduce((sum, m) => sum + m.duration_s, 0) / finished.length,
    topFaction,
  };
}
