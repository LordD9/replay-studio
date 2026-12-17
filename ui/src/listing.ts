import type { MatchSummary } from "./api/generated/MatchSummary";
import type { Outcome } from "./api/generated/Outcome";

export const SORT_KEYS = ["date", "duration", "fights"] as const;
export type SortKey = (typeof SORT_KEYS)[number];
export type SortOrder = "asc" | "desc";

export const OUTCOMES: readonly Outcome[] = ["win", "loss", "incomplete"];

/** What the match list shows, kept in the address so a reload or a shared link keeps it. */
export interface ListView {
  outcome: Outcome | null;
  sort: SortKey;
  order: SortOrder;
}

const DEFAULT: ListView = { outcome: null, sort: "date", order: "desc" };

function oneOf<T extends string>(value: string | null, allowed: readonly T[]): T | null {
  return allowed.find((v) => v === value) ?? null;
}

export function viewFrom(params: URLSearchParams): ListView {
  return {
    outcome: oneOf(params.get("result"), OUTCOMES),
    sort: oneOf(params.get("sort"), SORT_KEYS) ?? DEFAULT.sort,
    order: oneOf(params.get("order"), ["asc", "desc"] as const) ?? DEFAULT.order,
  };
}

/** Writes `view` over `params`, leaving out what is the default. */
export function withView(params: URLSearchParams, view: ListView): URLSearchParams {
  const next = new URLSearchParams(params);
  const set = (key: string, value: string | null, fallback: string | null) => {
    if (value === null || value === fallback) {
      next.delete(key);
    } else {
      next.set(key, value);
    }
  };
  set("result", view.outcome, DEFAULT.outcome);
  set("sort", view.sort, DEFAULT.sort);
  set("order", view.order, DEFAULT.order);
  return next;
}

/** A click on the sorted column flips its order, a click on another sorts it from the top. */
export function sortedBy(view: ListView, key: SortKey): ListView {
  return view.sort === key
    ? { ...view, order: view.order === "desc" ? "asc" : "desc" }
    : { ...view, sort: key, order: "desc" };
}

const VALUE: Record<SortKey, (m: MatchSummary) => number> = {
  date: (m) => (m.started_at === null ? Number.NEGATIVE_INFINITY : Date.parse(m.started_at)),
  duration: (m) => m.duration_s,
  fights: (m) => (m.outcome === "incomplete" ? Number.NEGATIVE_INFINITY : m.markers.length),
};

/** Ties keep the server's order, newest first. */
export function shown(matches: readonly MatchSummary[], view: ListView): MatchSummary[] {
  const value = VALUE[view.sort];
  const sign = view.order === "desc" ? -1 : 1;
  return matches
    .filter((m) => view.outcome === null || m.outcome === view.outcome)
    .map((match, index) => ({ match, index }))
    .sort((a, b) => sign * (value(a.match) - value(b.match)) || a.index - b.index)
    .map(({ match }) => match);
}
