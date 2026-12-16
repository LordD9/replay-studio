import { Link, useParams } from "react-router";
import type { Game } from "../api/generated/Game";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { useMatch } from "../api/queries";
import { CoachingReview } from "../components/CoachingReview";
import { OutcomeBadge } from "../components/OutcomeBadge";
import { Player } from "../components/Player";
import { PlayerChip } from "../components/PlayerChip";
import { QueryView } from "../components/QueryView";
import { Timeline } from "../components/Timeline";
import { formatDate, formatDuration, groupByTeam, humanize } from "../format";
import { GAME_LABELS, isGame } from "../games";
import { bestMedia, newestChapters } from "../media";

function Header({ match }: { match: StoredMatch }) {
  const { summary } = match;
  return (
    <header className="match-head">
      <div className="title-row">
        <OutcomeBadge outcome={summary.outcome} />
        <h1>{summary.map ?? "Unknown map"}</h1>
      </div>
      <dl className="facts">
        <div>
          <dt>Game</dt>
          <dd>{GAME_LABELS[summary.game]}</dd>
        </div>
        <div>
          <dt>Mode</dt>
          <dd>{summary.mode === null ? "Unknown" : humanize(summary.mode)}</dd>
        </div>
        <div>
          <dt>Date</dt>
          <dd>{formatDate(summary.started_at)}</dd>
        </div>
        <div>
          <dt>Duration</dt>
          <dd>{formatDuration(summary.duration_s)}</dd>
        </div>
      </dl>
      <div className="teams">
        {groupByTeam(summary.players).map((team) => (
          <section key={team.team} aria-label={`Team ${team.team}`}>
            <h3>Team {team.team}</h3>
            <div className="chips">
              {team.players.map((player) => (
                <PlayerChip key={player.id} player={player} />
              ))}
            </div>
          </section>
        ))}
      </div>
    </header>
  );
}

function CoachingSection({ match }: { match: StoredMatch }) {
  const { summary, coaching } = match;
  const newestFirst = [...coaching].reverse();
  return (
    <section aria-labelledby="coaching-title">
      <h2 id="coaching-title">Coaching</h2>
      {newestFirst.length === 0 ? (
        <p className="panel muted">
          No review yet. An agent saves one over MCP with <code>save_coaching</code>, or with{" "}
          <code>
            POST /api/v1/matches/{summary.game}/{summary.id}/coaching
          </code>
          .
        </p>
      ) : (
        newestFirst.map((review) => <CoachingReview key={review.id} review={review} />)
      )}
    </section>
  );
}

function Recording({ match }: { match: StoredMatch }) {
  const media = bestMedia(match.media);
  if (media) {
    return <Player key={media.sha256} match={match} media={media} />;
  }
  return (
    <>
      <section className="video-placeholder" aria-label="Recording">
        <p>No recording yet.</p>
        <p className="muted">
          The video of this match will play here once a recording is uploaded.
        </p>
      </section>
      <Timeline
        durationS={match.summary.duration_s}
        markers={match.summary.markers}
        chapters={newestChapters(match.coaching)}
      />
    </>
  );
}

function MatchView({ game, id }: { game: Game; id: string }) {
  const query = useMatch(game, id);
  return (
    <QueryView query={query}>
      {(match) => (
        <>
          <Header match={match} />
          <Recording match={match} />
          <CoachingSection match={match} />
        </>
      )}
    </QueryView>
  );
}

export function MatchPage() {
  const { game, id } = useParams();
  return (
    <>
      <p>
        <Link to="/">All matches</Link>
      </p>
      {game !== undefined && id !== undefined && isGame(game) ? (
        <MatchView game={game} id={id} />
      ) : (
        <p role="alert" className="error">
          Unknown game or match.
        </p>
      )}
    </>
  );
}
