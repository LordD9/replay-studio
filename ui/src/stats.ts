import type { Game } from "./api/generated/Game";
import type { MatchSummary } from "./api/generated/MatchSummary";
import type { RecordBaseline } from "./api/generated/RecordBaseline";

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

export function latestFinishedAt(matches: readonly MatchSummary[]): string | null {
  let latest: string | null = null;
  for (const m of matches) {
    if (
      m.outcome !== "incomplete" &&
      m.started_at !== null &&
      (latest === null || m.started_at > latest)
    ) {
      latest = m.started_at;
    }
  }
  return latest;
}

/**
 * `matches` newest first, as the server lists them. With a `baseline`, the finished matches that
 * started after its `since` are added on top of its record.
 */
export function matchStats(
  matches: readonly MatchSummary[],
  baseline: RecordBaseline | null = null,
): MatchStats {
  const finished = matches.filter((m) => m.outcome !== "incomplete");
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
  const averageDurationS =
    finished.length === 0
      ? null
      : finished.reduce((sum, m) => sum + m.duration_s, 0) / finished.length;

  if (baseline === null) {
    const wins = finished.filter((m) => m.outcome === "win").length;
    return {
      wins,
      losses: finished.length - wins,
      winRate: finished.length === 0 ? null : wins / finished.length,
      averageDurationS,
      topFaction,
    };
  }

  const since = baseline.since;
  const added =
    since === null
      ? finished
      : finished.filter((m) => m.started_at !== null && m.started_at > since);
  const addedWins = added.filter((m) => m.outcome === "win").length;
  const wins = baseline.wins + addedWins;
  const losses = baseline.losses + (added.length - addedWins);
  const total = wins + losses;
  return {
    wins,
    losses,
    winRate: total === 0 ? null : wins / total,
    averageDurationS,
    topFaction,
  };
}
