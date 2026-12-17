import { Link, useNavigate, useSearchParams } from "react-router";
import type { Game } from "../api/generated/Game";
import type { MatchSummary } from "../api/generated/MatchSummary";
import { useMatches } from "../api/queries";
import { QueryView } from "../components/QueryView";
import { isDesktop } from "../desktop/api";
import {
  formatDay,
  formatDuration,
  formatPercent,
  formatTime,
  groupByTeam,
  humanize,
} from "../format";
import { factionOf, GAMES, gameLabel, isGame } from "../games";
import { useI18n } from "../i18n";
import { Badge, Card, EmptyState, Loading, Num, Select, Skeleton, Stat } from "../primitives";
import { matchStats } from "../stats";

function NoMatches() {
  const { m } = useI18n();
  if (isDesktop()) {
    return (
      <EmptyState icon="film" title={m.list.empty.title}>
        <p>{m.list.empty.desktop}</p>
      </EmptyState>
    );
  }
  const url = `${window.location.origin}/api/v1/logs/dow4`;
  return (
    <EmptyState icon="film" title={m.list.empty.title}>
      <p>{m.list.empty.server(<code>{"Player.log"}</code>)}</p>
      <pre>
        {`curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" --data-binary @Player.log \\\n  ${url}`}
      </pre>
      <p className="muted">
        {m.list.empty.where(
          <code>{"%USERPROFILE%\\AppData\\LocalLow\\KingArt GmbH\\DawnOfWar4"}</code>,
        )}
      </p>
    </EmptyState>
  );
}

function StatsStrip({ matches }: { matches: readonly MatchSummary[] }) {
  const { m, locale } = useI18n();
  const stats = matchStats(matches);
  const finished = stats.wins + stats.losses;
  const top = stats.topFaction;
  return (
    <Card as="section" className="stats" aria-label={m.list.stats.label}>
      <dl className="stats-grid">
        <Stat
          label={m.list.stats.record}
          value={
            <Num>
              <span className="tone-text-win">{stats.wins}</span>
              <span className="stats-sep">/</span>
              <span className="tone-text-loss">{stats.losses}</span>
            </Num>
          }
          sub={m.list.stats.over(finished)}
        />
        <Stat
          label={m.list.stats.winRate}
          value={
            <Num>
              {stats.winRate === null ? m.common.none : formatPercent(stats.winRate, locale)}
            </Num>
          }
          sub={
            stats.winRate === null ? undefined : (
              <span className="meter" aria-hidden="true">
                <span className="meter-fill" style={{ width: `${String(stats.winRate * 100)}%` }} />
              </span>
            )
          }
        />
        <Stat
          label={m.list.stats.averageDuration}
          value={
            <Num>
              {stats.averageDurationS === null
                ? m.common.none
                : formatDuration(stats.averageDurationS)}
            </Num>
          }
          sub={m.list.stats.over(finished)}
        />
        <Stat
          label={m.list.stats.topFaction}
          value={
            top === null ? (
              <Num>{m.common.none}</Num>
            ) : (
              <Badge kind="faction" faction={factionOf(top.game, top.role)} />
            )
          }
          {...(top === null ? {} : { sub: m.list.stats.played(top.count) })}
        />
      </dl>
    </Card>
  );
}

function MatchRow({ match }: { match: MatchSummary }) {
  const { m, locale } = useI18n();
  const navigate = useNavigate();
  const href = `/matches/${match.game}/${encodeURIComponent(match.id)}`;
  return (
    <tr
      className={`match-row result-${match.outcome}`}
      onClick={(event) => {
        if (!(event.target instanceof HTMLElement && event.target.closest("a"))) {
          void navigate(href);
        }
      }}
    >
      <td>
        {match.started_at === null ? (
          <Link to={href} className="row-link">
            {m.common.unknownDate}
          </Link>
        ) : (
          <Link to={href} className="row-link">
            <Num className="row-day">{formatDay(match.started_at, locale)}</Num>{" "}
            <Num className="row-time">{formatTime(match.started_at, locale)}</Num>
          </Link>
        )}
      </td>
      <td>{gameLabel(match.game)}</td>
      <td className="row-map">{match.map ?? m.common.unknown}</td>
      <td>{match.mode === null ? m.common.unknown : humanize(match.mode)}</td>
      <td>
        <div className="teams-inline">
          {groupByTeam(match.players).map((team, index) => (
            <span key={team.team} className="team-inline">
              {index > 0 && <span className="versus">{m.common.vs}</span>}
              {team.players.map((player) => (
                <Badge
                  key={player.id}
                  kind="faction"
                  faction={factionOf(match.game, player.role)}
                  you={player.is_local}
                  ai={player.is_ai}
                />
              ))}
            </span>
          ))}
        </div>
      </td>
      <td>
        <Badge kind="result" outcome={match.outcome} />
      </td>
      <td className="cell-num">
        <Num>{formatDuration(match.duration_s)}</Num>
      </td>
      <td className="cell-num">
        <Num>{match.markers.length}</Num>
      </td>
    </tr>
  );
}

function MatchTable({ matches }: { matches: readonly MatchSummary[] }) {
  const { m } = useI18n();
  const c = m.list.columns;
  return (
    <div className="table-wrap">
      <table className="match-table">
        <thead>
          <tr>
            <th scope="col">{c.date}</th>
            <th scope="col">{c.game}</th>
            <th scope="col">{c.map}</th>
            <th scope="col">{c.mode}</th>
            <th scope="col">{c.players}</th>
            <th scope="col">{c.outcome}</th>
            <th scope="col" className="cell-num">
              {c.duration}
            </th>
            <th scope="col" className="cell-num">
              {c.fights}
            </th>
          </tr>
        </thead>
        <tbody>
          {matches.map((match) => (
            <MatchRow key={`${match.game}/${match.id}`} match={match} />
          ))}
        </tbody>
      </table>
    </div>
  );
}

function ListSkeleton() {
  return (
    <Loading className="list-loading">
      <Card className="stats">
        <div className="stats-grid">
          {[0, 1, 2, 3].map((i) => (
            <div key={i} className="stat">
              <Skeleton shape="line" width={50} />
              <Skeleton shape="title" width={70} />
            </div>
          ))}
        </div>
      </Card>
      {[0, 1, 2, 3, 4].map((i) => (
        <Skeleton key={i} shape="row" />
      ))}
    </Loading>
  );
}

export function MatchListPage() {
  const { m } = useI18n();
  const [params, setParams] = useSearchParams();
  const requested = params.get("game");
  const game: Game | undefined = requested !== null && isGame(requested) ? requested : undefined;
  const query = useMatches(game);

  return (
    <div className="match-list" {...(game === undefined ? {} : { "data-game": game })}>
      <div className="page-head">
        <h1>{m.list.title}</h1>
        <Select
          label={m.list.game}
          size="sm"
          value={game ?? ""}
          options={[
            { value: "", label: m.list.allGames },
            ...GAMES.map((g) => ({ value: g, label: gameLabel(g) })),
          ]}
          onChange={(value) => {
            setParams(value === "" ? {} : { game: value });
          }}
        />
      </div>
      <QueryView query={query} loading={<ListSkeleton />}>
        {(matches) =>
          matches.length === 0 ? (
            <NoMatches />
          ) : (
            <>
              <StatsStrip matches={matches} />
              <MatchTable matches={matches} />
            </>
          )
        }
      </QueryView>
    </div>
  );
}
