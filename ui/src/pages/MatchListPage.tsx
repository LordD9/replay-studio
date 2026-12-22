import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { Link, useNavigate, useSearchParams } from "react-router";
import type { Game } from "../api/generated/Game";
import type { MatchSummary } from "../api/generated/MatchSummary";
import type { Outcome } from "../api/generated/Outcome";
import { removeRecordBaseline, saveRecordBaseline } from "../api/client";
import type { RecordBaseline } from "../api/generated/RecordBaseline";
import {
  RECORD_BASELINES,
  useAuthState,
  useEnabledGames,
  useMatches,
  useRecordBaselines,
} from "../api/queries";
import { failureText } from "../auth/failure";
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
import { factionOf, gameLabel, isGame } from "../games";
import { useI18n } from "../i18n";
import {
  type ListView,
  OUTCOMES,
  shown,
  type SortKey,
  sortedBy,
  viewFrom,
  withView,
} from "../listing";
import {
  Badge,
  Button,
  ButtonLink,
  Card,
  Disclosure,
  EmptyState,
  Input,
  Loading,
  Num,
  Pressable,
  Select,
  Skeleton,
  Stat,
  useToast,
} from "../primitives";
import { latestFinishedAt, matchStats } from "../stats";
import { paths } from "../paths";

/** Says how matches arrive here, with the button that starts it. */
function NoMatches() {
  const { m } = useI18n();
  const auth = useAuthState();
  if (isDesktop()) {
    return (
      <EmptyState
        icon="film"
        title={m.list.empty.title}
        action={
          <ButtonLink variant="primary" to={paths.settings}>
            {m.list.empty.checkSettings}
          </ButtonLink>
        }
      >
        <p>{m.list.empty.desktop}</p>
      </EmptyState>
    );
  }
  const url = `${window.location.origin}/api/v1/logs/dow4`;
  const withAccount = auth.data?.state === "logged_in";
  return (
    <EmptyState
      icon="film"
      title={m.list.empty.title}
      {...(withAccount
        ? {
            action: (
              <ButtonLink variant="primary" to={paths.devices}>
                {m.devices.add}
              </ButtonLink>
            ),
          }
        : {})}
    >
      <p>
        {withAccount
          ? m.list.empty.withToken(<code>{"Player.log"}</code>)
          : m.list.empty.server(<code>{"Player.log"}</code>)}
      </p>
      <pre>
        {withAccount
          ? `curl -H "Authorization: Bearer $TOKEN" --data-binary @Player.log \\\n  ${url}`
          : `curl --data-binary @Player.log ${url}`}
      </pre>
      <p className="muted">
        {m.list.empty.where(
          <code>{"%USERPROFILE%\\AppData\\LocalLow\\KingArt GmbH\\DawnOfWar4"}</code>,
        )}
      </p>
    </EmptyState>
  );
}

function StatsStrip({
  matches,
  scope,
  baseline,
}: {
  matches: readonly MatchSummary[];
  scope: Game | "all";
  baseline: RecordBaseline | null;
}) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [busy, setBusy] = useState(false);
  const stats = matchStats(matches, baseline);
  const [winsInput, setWinsInput] = useState(() => String(stats.wins));
  const [lossesInput, setLossesInput] = useState(() => String(stats.losses));
  const totalRecord = stats.wins + stats.losses;
  const trackedFinished = matches.filter((x) => x.outcome !== "incomplete").length;
  const top = stats.topFaction;

  /** Changes the baseline on the server, then reloads it and says how it went. */
  async function change(update: () => Promise<unknown>, done: string, then?: () => void) {
    setBusy(true);
    try {
      await update();
      await queryClient.invalidateQueries({ queryKey: RECORD_BASELINES });
      then?.();
      toast(done);
    } catch (failure) {
      toast(failureText(failure, m, locale), "critical");
    } finally {
      setBusy(false);
    }
  }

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
          sub={m.list.stats.over(totalRecord)}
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
          sub={m.list.stats.over(trackedFinished)}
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
      <Disclosure className="stats-baseline" summary={m.list.stats.baseline.toggle}>
        <p className="muted">{m.list.stats.baseline.hint}</p>
        <form
          className="stats-baseline-form"
          onSubmit={(event) => {
            event.preventDefault();
            const nextWins = Number.parseInt(winsInput, 10);
            const nextLosses = Number.parseInt(lossesInput, 10);
            if (
              !Number.isFinite(nextWins) ||
              nextWins < 0 ||
              !Number.isFinite(nextLosses) ||
              nextLosses < 0
            ) {
              return;
            }
            const next: RecordBaseline = {
              wins: nextWins,
              losses: nextLosses,
              since: latestFinishedAt(matches),
            };
            void change(() => saveRecordBaseline(scope, next), m.list.stats.baseline.saved);
          }}
        >
          <Input
            label={m.list.stats.baseline.wins}
            type="number"
            min={0}
            step={1}
            inputMode="numeric"
            value={winsInput}
            onChange={(e) => {
              setWinsInput(e.target.value);
            }}
          />
          <Input
            label={m.list.stats.baseline.losses}
            type="number"
            min={0}
            step={1}
            inputMode="numeric"
            value={lossesInput}
            onChange={(e) => {
              setLossesInput(e.target.value);
            }}
          />
          <div className="stats-baseline-actions">
            <Button type="submit" variant="secondary" size="sm" disabled={busy}>
              {m.list.stats.baseline.save}
            </Button>
            {baseline !== null && (
              <Button
                variant="ghost"
                size="sm"
                disabled={busy}
                onClick={() => {
                  void change(
                    () => removeRecordBaseline(scope),
                    m.list.stats.baseline.cleared,
                    () => {
                      const resetStats = matchStats(matches);
                      setWinsInput(String(resetStats.wins));
                      setLossesInput(String(resetStats.losses));
                    },
                  );
                }}
              >
                {m.list.stats.baseline.reset}
              </Button>
            )}
          </div>
        </form>
      </Disclosure>
    </Card>
  );
}

function MatchRow({ match, showGame }: { match: MatchSummary; showGame: boolean }) {
  const { m, locale } = useI18n();
  const navigate = useNavigate();
  const href = paths.match(match.game, match.id);
  return (
    <tr
      className={`match-row result-${match.outcome}`}
      onClick={(event) => {
        if (!(event.target instanceof HTMLElement && event.target.closest("a"))) {
          void navigate(href);
        }
      }}
    >
      <td className="row-date">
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
      {showGame && <td className="row-game">{gameLabel(match.game)}</td>}
      <td className="row-map">
        <div className="map-cell">
          {match.map === null ? (
            <span className="row-unknown">{m.match.unknownMap}</span>
          ) : (
            <strong>{match.map}</strong>
          )}
          {match.mode !== null && <span className="row-mode">{humanize(match.mode)}</span>}
        </div>
      </td>
      <td className="row-players">
        <div className="teams">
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
      <td className="row-outcome">
        <Badge kind="result" outcome={match.outcome} />
      </td>
      <td className="cell-num row-duration" data-label={m.list.columns.duration}>
        <Num>{formatDuration(match.duration_s)}</Num>
      </td>
      <td className="cell-num row-fights" data-label={m.list.columns.fights}>
        {match.outcome === "incomplete" ? (
          <span className="row-unknown">{m.common.none}</span>
        ) : (
          <Num>{match.markers.length}</Num>
        )}
      </td>
    </tr>
  );
}

function SortHeader({
  column,
  label,
  view,
  onView,
}: {
  column: SortKey;
  label: string;
  view: ListView;
  onView: (view: ListView) => void;
}) {
  const sorted = view.sort === column;
  return (
    <th
      scope="col"
      className={column === "date" ? undefined : "cell-num"}
      aria-sort={sorted ? (view.order === "desc" ? "descending" : "ascending") : undefined}
    >
      <Pressable
        className={sorted ? "sort-button is-sorted" : "sort-button"}
        onClick={() => {
          onView(sortedBy(view, column));
        }}
      >
        {label}
        <span className="sort-arrow" aria-hidden="true">
          {sorted && view.order === "asc" ? "▲" : "▼"}
        </span>
      </Pressable>
    </th>
  );
}

function MatchTable({
  matches,
  view,
  onView,
}: {
  matches: readonly MatchSummary[];
  view: ListView;
  onView: (view: ListView) => void;
}) {
  const { m } = useI18n();
  const c = m.list.columns;
  const showGame = new Set(matches.map((match) => match.game)).size > 1;
  return (
    <div className="table-wrap">
      <table className="match-table">
        <thead>
          <tr>
            <SortHeader column="date" label={c.date} view={view} onView={onView} />
            {showGame && <th scope="col">{c.game}</th>}
            <th scope="col">{c.map}</th>
            <th scope="col">{c.players}</th>
            <th scope="col">{c.outcome}</th>
            <SortHeader column="duration" label={c.duration} view={view} onView={onView} />
            <SortHeader column="fights" label={c.fights} view={view} onView={onView} />
          </tr>
        </thead>
        <tbody>
          {matches.map((match) => (
            <MatchRow key={`${match.game}/${match.id}`} match={match} showGame={showGame} />
          ))}
        </tbody>
      </table>
    </div>
  );
}

function StatsSkeleton() {
  return (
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
  );
}

function ListSkeleton() {
  return (
    <Loading className="list-loading">
      <StatsSkeleton />
      {[0, 1, 2, 3, 4].map((i) => (
        <Skeleton key={i} shape="row" />
      ))}
    </Loading>
  );
}

function Matches({
  matches,
  scope,
  view,
  onView,
}: {
  matches: readonly MatchSummary[];
  scope: Game | "all";
  view: ListView;
  onView: (view: ListView) => void;
}) {
  const { m } = useI18n();
  const rows = shown(matches, view);
  const baselines = useRecordBaselines();
  return (
    <>
      <QueryView query={baselines} loading={<StatsSkeleton />}>
        {(all) => (
          <StatsStrip key={scope} matches={matches} scope={scope} baseline={all[scope] ?? null} />
        )}
      </QueryView>
      {rows.length === 0 ? (
        <EmptyState
          icon="list"
          title={m.list.filteredEmpty}
          action={
            <Button
              onClick={() => {
                onView({ ...view, outcome: null });
              }}
            >
              {m.list.showAll}
            </Button>
          }
        />
      ) : (
        <MatchTable matches={rows} view={view} onView={onView} />
      )}
    </>
  );
}

export function MatchListPage() {
  const { m } = useI18n();
  const [params, setParams] = useSearchParams();
  const requested = params.get("game");
  const game: Game | undefined = requested !== null && isGame(requested) ? requested : undefined;
  const games = useEnabledGames();
  const scope: Game | "all" =
    game ?? (games.length === 1 && games[0] !== undefined ? games[0] : "all");
  const view = viewFrom(params);
  const query = useMatches(game);
  const showView = (next: ListView) => {
    setParams(withView(params, next));
  };
  const hasMatches = (query.data?.length ?? 0) > 0 || game !== undefined;

  return (
    <div className="match-list" {...(game === undefined ? {} : { "data-game": game })}>
      <div className="page-head">
        <h1>{m.list.title}</h1>
        {hasMatches && (
          <div className="filters">
            {games.length > 1 && (
              <Select<Game | "">
                label={m.list.game}
                size="sm"
                value={game ?? ""}
                options={[
                  { value: "", label: m.list.allGames },
                  ...games.map((g) => ({ value: g, label: gameLabel(g) })),
                ]}
                onChange={(value) => {
                  const next = new URLSearchParams(params);
                  if (value === "") {
                    next.delete("game");
                  } else {
                    next.set("game", value);
                  }
                  setParams(next);
                }}
              />
            )}
            <Select<Outcome | "">
              label={m.list.result}
              size="sm"
              value={view.outcome ?? ""}
              options={[
                { value: "", label: m.list.allResults },
                ...OUTCOMES.map((o) => ({ value: o, label: m.list.results[o] })),
              ]}
              onChange={(value) => {
                showView({ ...view, outcome: value === "" ? null : value });
              }}
            />
          </div>
        )}
      </div>
      <QueryView query={query} loading={<ListSkeleton />}>
        {(matches) =>
          matches.length === 0 ? (
            <NoMatches />
          ) : (
            <Matches matches={matches} scope={scope} view={view} onView={showView} />
          )
        }
      </QueryView>
    </div>
  );
}
