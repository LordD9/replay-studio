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

/**
 * Starting career record entered from the in-game profile for matches played before Replay Studio
 * tracked them. Finished matches started after `since` are added on top.
 */
export interface RecordBaseline {
  wins: number;
  losses: number;
  since: string | null;
}

const BASELINE_KEY = "replay-studio-record-baseline";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isBaseline(value: unknown): value is RecordBaseline {
  if (!isRecord(value)) return false;
  return (
    typeof value.wins === "number" &&
    Number.isInteger(value.wins) &&
    value.wins >= 0 &&
    typeof value.losses === "number" &&
    Number.isInteger(value.losses) &&
    value.losses >= 0 &&
    (value.since === null || typeof value.since === "string")
  );
}

function readAllBaselines(): Record<string, RecordBaseline> {
  try {
    const raw = localStorage.getItem(BASELINE_KEY);
    if (raw === null) return {};
    const parsed: unknown = JSON.parse(raw);
    if (!isRecord(parsed)) return {};
    const out: Record<string, RecordBaseline> = {};
    for (const [k, v] of Object.entries(parsed)) {
      if (isBaseline(v)) out[k] = v;
    }
    return out;
  } catch {
    return {};
  }
}

export function loadBaseline(scope: Game | "all"): RecordBaseline | null {
  return readAllBaselines()[scope] ?? null;
}

export function saveBaseline(scope: Game | "all", baseline: RecordBaseline | null): void {
  const all = readAllBaselines();
  if (baseline === null) {
    const entries = Object.entries(all).filter(([k]) => k !== scope);
    if (entries.length === 0) {
      localStorage.removeItem(BASELINE_KEY);
    } else {
      localStorage.setItem(BASELINE_KEY, JSON.stringify(Object.fromEntries(entries)));
    }
  } else {
    localStorage.setItem(BASELINE_KEY, JSON.stringify({ ...all, [scope]: baseline }));
  }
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

/** `matches` newest first, as the server lists them. */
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
