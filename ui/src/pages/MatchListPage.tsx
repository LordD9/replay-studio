import { Link, useSearchParams } from "react-router";
import type { MatchSummary } from "../api/generated/MatchSummary";
import { useMatches } from "../api/queries";
import { OutcomeBadge } from "../components/OutcomeBadge";
import { PlayerChip } from "../components/PlayerChip";
import { QueryView } from "../components/QueryView";
import { isDesktop } from "../desktop/api";
import { formatDate, formatDuration, groupByTeam, humanize } from "../format";
import { GAME_LABELS, GAMES, isGame } from "../games";

function EmptyState() {
  if (isDesktop()) {
    return (
      <section className="panel empty">
        <h2>No matches yet</h2>
        <p>
          Play a multiplayer match of Dawn of War IV. Replay Studio uploads it when it ends, and its
          recording once the game is closed.
        </p>
      </section>
    );
  }
  const url = `${window.location.origin}/api/v1/logs/dow4`;
  return (
    <section className="panel empty">
      <h2>No matches yet</h2>
      <p>
        Send the <code>Player.log</code> of Dawn of War IV to the server. The server parses it and
        the matches show up here.
      </p>
      <pre>
        {`curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" --data-binary @Player.log \\\n  ${url}`}
      </pre>
      <p className="muted">
        On Windows the log is in <code>%USERPROFILE%\AppData\LocalLow\KingArt GmbH\DawnOfWar4</code>
        . The game overwrites it at each launch, so send it after the match.
      </p>
    </section>
  );
}

function MatchRow({ match }: { match: MatchSummary }) {
  return (
    <tr>
      <td>
        <Link to={`/matches/${match.game}/${encodeURIComponent(match.id)}`}>
          {formatDate(match.started_at)}
        </Link>
      </td>
      <td>{GAME_LABELS[match.game]}</td>
      <td>{match.map ?? "Unknown"}</td>
      <td>{match.mode === null ? "Unknown" : humanize(match.mode)}</td>
      <td>
        <div className="teams-inline">
          {groupByTeam(match.players).map((team, index) => (
            <span key={team.team} className="team-inline">
              {index > 0 && <span className="muted">vs</span>}
              {team.players.map((player) => (
                <PlayerChip key={player.id} player={player} />
              ))}
            </span>
          ))}
        </div>
      </td>
      <td>
        <OutcomeBadge outcome={match.outcome} />
      </td>
      <td className="num">{formatDuration(match.duration_s)}</td>
      <td className="num">{match.markers.length}</td>
    </tr>
  );
}

export function MatchListPage() {
  const [params, setParams] = useSearchParams();
  const requested = params.get("game");
  const game = requested !== null && isGame(requested) ? requested : undefined;
  const query = useMatches(game);

  return (
    <>
      <div className="page-head">
        <h1>Matches</h1>
        <label className="filter">
          Game
          <select
            value={game ?? ""}
            onChange={(event) => {
              setParams(event.target.value === "" ? {} : { game: event.target.value });
            }}
          >
            <option value="">All games</option>
            {GAMES.map((g) => (
              <option key={g} value={g}>
                {GAME_LABELS[g]}
              </option>
            ))}
          </select>
        </label>
      </div>
      <QueryView query={query}>
        {(matches) =>
          matches.length === 0 ? (
            <EmptyState />
          ) : (
            <div className="table-wrap">
              <table>
                <thead>
                  <tr>
                    <th>Date</th>
                    <th>Game</th>
                    <th>Map</th>
                    <th>Mode</th>
                    <th>Players</th>
                    <th>Outcome</th>
                    <th className="num">Duration</th>
                    <th className="num">Fights</th>
                  </tr>
                </thead>
                <tbody>
                  {matches.map((match) => (
                    <MatchRow key={`${match.game}/${match.id}`} match={match} />
                  ))}
                </tbody>
              </table>
            </div>
          )
        }
      </QueryView>
    </>
  );
}
