import { Fragment, type ReactNode } from "react";
import type { MatchSummary } from "../api/generated/MatchSummary";
import { formatDateTime, formatDuration, groupByTeam, type Team } from "../format";
import {
  type Fact,
  factionOf,
  gameLabel,
  headerFacts,
  mapName,
  modeLabel,
  teamNames,
} from "../games";
import { useI18n } from "../i18n";
import { Badge, Card, cssVars, FactionIcon, Num, Tooltip } from "../primitives";
import { keyLevel } from "../wow";
import { lolTeamColor, lolTeamName } from "../lol";

function TeamColumn({
  game,
  team,
  side,
}: {
  game: MatchSummary["game"];
  team: Team;
  side: "left" | "right";
}) {
  const { m, locale } = useI18n();
  const teamMode = teamNames(game);
  const name =
    teamMode === "group"
      ? m.key.group
      : teamMode === "side"
        ? (lolTeamName(team.team, locale) ?? m.match.team(team.team))
        : m.match.team(team.team);
  return (
    <section className={`team team-${side}`} aria-label={name}>
      <h3 className="team-name">{name}</h3>
      <ul className="team-players">
        {team.players.map((player) => {
          const base = factionOf(game, player.role, locale);
          const faction =
            game === "lol" ? { ...base, color: lolTeamColor(player.team) } : base;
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
              {faction.detail !== undefined && <small className="muted">{faction.detail}</small>}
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
  const place = summary.map === null ? null : mapName(summary.game, summary.map, locale);
  const fact = (id: Fact): { label: string; value: ReactNode } => {
    switch (id) {
      case "mode": {
        return {
          label: m.match.mode,
          value:
            summary.mode === null ? (
              <span className="muted">{m.common.unknown}</span>
            ) : (
              modeLabel(summary.game, summary.mode)
            ),
        };
      }
      case "level": {
        const level = keyLevel(summary.mode);
        return {
          label: m.key.level,
          value:
            level === null ? (
              <span className="muted">{m.common.unknown}</span>
            ) : (
              <Num>{`+${String(level)}`}</Num>
            ),
        };
      }
      case "duration":
        return { label: m.match.duration, value: <Num>{formatDuration(summary.duration_s)}</Num> };
      case "date":
        return {
          label: m.match.date,
          value: (
            <Num>
              {summary.started_at === null
                ? m.common.unknownDate
                : formatDateTime(summary.started_at, locale)}
            </Num>
          ),
        };
      case "game":
        return { label: m.match.game, value: gameLabel(summary.game) };
    }
  };
  return (
    <Card as="header" className={`scoreboard result-${summary.outcome}`}>
      {first && <TeamColumn game={summary.game} team={first} side="left" />}
      <div className="scoreboard-center">
        <Badge kind="result" game={summary.game} outcome={summary.outcome} large />
        <h1 className={place === null ? "scoreboard-map muted" : "scoreboard-map"}>
          {place === null ? (
            m.match.unknownMap[summary.game]
          ) : place === summary.map ? (
            <MapName id={place} />
          ) : (
            place
          )}
        </h1>
        <dl className="scoreboard-facts">
          {headerFacts(summary.game).map((id) => {
            const { label, value } = fact(id);
            return (
              <div key={id}>
                <dt>{label}</dt>
                <dd>{value}</dd>
              </div>
            );
          })}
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
