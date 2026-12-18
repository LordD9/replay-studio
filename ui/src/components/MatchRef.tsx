import { Link } from "react-router";
import type { Game } from "../api/generated/Game";
import type { MatchSummary } from "../api/generated/MatchSummary";
import { useMatches } from "../api/queries";
import { formatDateTime } from "../format";
import { gameLabel } from "../games";
import { useI18n } from "../i18n";
import { Num } from "../primitives";

/** The recent matches by game and id, to name a match by its map and date. */
export function useMatchSummaries(): (game: Game, id: string) => MatchSummary | undefined {
  const matches = useMatches(undefined);
  const byKey = new Map((matches.data ?? []).map((s) => [`${s.game}/${s.id}`, s]));
  return (game, id) => byKey.get(`${game}/${id}`);
}

/** A match as the media lists show it: game, map linking to the match, and date. */
export function MatchRef({
  game,
  id,
  summary,
}: {
  game: Game;
  id: string;
  summary: MatchSummary | undefined;
}) {
  const { m, locale } = useI18n();
  const startedAt = summary?.started_at ?? null;
  return (
    <span className="media-item-title">
      <span className="muted">{gameLabel(game)}</span>
      <Link to={`/matches/${game}/${encodeURIComponent(id)}`}>
        {summary?.map ?? m.storage.match(id)}
      </Link>
      {startedAt !== null && <Num className="muted">{formatDateTime(startedAt, locale)}</Num>}
    </span>
  );
}
