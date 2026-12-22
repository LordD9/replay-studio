import { Fragment, type ReactNode } from "react";
import type { MatchSummary } from "../api/generated/MatchSummary";
import { formatDateTime, formatDuration, groupByTeam, humanize, type Team } from "../format";
import { factionOf, gameLabel } from "../games";
import { useI18n } from "../i18n";
import { Badge, Card, cssVars, FactionIcon, Num, Tooltip } from "../primitives";

function TeamColumn({
  game,
  team,
  side,
}: {
  game: MatchSummary["game"];
  team: Team;
  side: "left" | "right";
}) {
  const { m } = useI18n();
  return (
    <section className={`team team-${side}`} aria-label={m.match.team(team.team)}>
      <h3 className="team-name">{m.match.team(team.team)}</h3>
      <ul className="team-players">
        {team.players.map((player) => {
          const faction = factionOf(game, player.role);
          return (
            <li
              key={player.id}
              className={player.is_local ? "team-player is-you" : "team-player"}
              style={cssVars({ "--faction": faction.color })}
            >
              <FactionIcon faction={faction} size="lg" />
              <Tooltip content={<span className="num">{player.id}</span>}>
                <span className="team-player-name">{faction.name}</span>
              </Tooltip>
              {player.is_local && <small className="badge-tag">{m.common.you}</small>}
              {player.is_ai && <small className="badge-tag">{m.common.ai}</small>}
            </li>
          );
        })}
      </ul>
    </section>
  );
}

/** DoW4 names a map by its scenario id, words joined by underscores: a line may break after each. */
function MapName({ id }: { id: string }) {
  return id.split("_").map((word, i) => (
    <Fragment key={i}>
      {i > 0 && (
        <>
          _<wbr />
        </>
      )}
      {word}
    </Fragment>
  ));
}

/** Both teams face to face around the result, the map and the clock. */
export function Scoreboard({ summary, action }: { summary: MatchSummary; action?: ReactNode }) {
  const { m, locale } = useI18n();
  const [first, ...others] = groupByTeam(summary.players);
  return (
    <Card as="header" className={`scoreboard result-${summary.outcome}`}>
      {first && <TeamColumn game={summary.game} team={first} side="left" />}
      <div className="scoreboard-center">
        <Badge kind="result" outcome={summary.outcome} large />
        <h1 className={summary.map === null ? "scoreboard-map muted" : "scoreboard-map"}>
          {summary.map === null ? m.match.unknownMap : <MapName id={summary.map} />}
        </h1>
        <dl className="scoreboard-facts">
          <div>
            <dt>{m.match.mode}</dt>
            {summary.mode === null ? (
              <dd className="muted">{m.common.unknown}</dd>
            ) : (
              <dd>{humanize(summary.mode)}</dd>
            )}
          </div>
          <div>
            <dt>{m.match.duration}</dt>
            <dd>
              <Num>{formatDuration(summary.duration_s)}</Num>
            </dd>
          </div>
          <div>
            <dt>{m.match.date}</dt>
            <dd>
              <Num>
                {summary.started_at === null
                  ? m.common.unknownDate
                  : formatDateTime(summary.started_at, locale)}
              </Num>
            </dd>
          </div>
          <div>
            <dt>{m.match.game}</dt>
            <dd>{gameLabel(summary.game)}</dd>
          </div>
        </dl>
        {action}
      </div>
      {others.length > 0 && (
        <div className="scoreboard-others">
          {others.map((team) => (
            <TeamColumn key={team.team} game={summary.game} team={team} side="right" />
          ))}
        </div>
      )}
    </Card>
  );
}
