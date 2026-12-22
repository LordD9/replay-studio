import { Fragment, type ReactNode } from "react";
import { Link, useParams } from "react-router";
import type { Game } from "../api/generated/Game";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { useMatch } from "../api/queries";
import { AnalyseButton } from "../components/AnalyseButton";
import { CoachingPanel } from "../components/CoachingPanel";
import { PinMatchButton, PinnedMoments } from "../components/Pins";
import { MatchLayout, Player } from "../components/Player";
import { Progression } from "../components/Progression";
import { QueryView } from "../components/QueryView";
import { Scoreboard } from "../components/Scoreboard";
import { Shots } from "../components/Shots";
import { Timeline } from "../components/Timeline";
import { AttachVideo, ReplaceVideo } from "../desktop/AttachVideo";
import { useCurrentGame } from "../currentGame";
import { isGame, type MatchPanel, matchPanels } from "../games";
import { useI18n } from "../i18n";
import { bestMedia, newestChapters, pinnedSpans } from "../media";
import { ButtonLink, Card, EmptyState, Loading, Skeleton } from "../primitives";
import { paths } from "../paths";

function Recording({ match }: { match: StoredMatch }) {
  const { m } = useI18n();
  const media = bestMedia(match.media);
  if (media) {
    return <Player key={media.sha256} match={match} media={media} />;
  }
  const dropped = match.media.length > 0;
  return (
    <MatchLayout
      main={
        <>
          <section className="video-placeholder" aria-label={m.recording.region}>
            <EmptyState
              icon="film"
              title={dropped ? m.thinning.droppedTitle : m.recording.none}
              action={dropped ? undefined : <AttachVideo match={match} />}
            >
              <p>{dropped ? m.thinning.dropped : m.recording.noneHint}</p>
            </EmptyState>
          </section>
          <Timeline
            durationS={match.summary.duration_s}
            markers={match.summary.markers}
            chapters={newestChapters(match.coaching)}
            pins={pinnedSpans(match)}
          />
          <PinnedMoments match={match} />
          <Shots media={match.media} />
        </>
      }
      side={<CoachingPanel match={match} />}
    />
  );
}

function MatchSkeleton() {
  return (
    <Loading className="match-loading">
      <Card className="scoreboard-skeleton">
        <Skeleton shape="badge" />
        <Skeleton shape="title" width={40} />
        <Skeleton shape="line" width={60} />
      </Card>
      <MatchLayout
        main={
          <>
            <Skeleton shape="video" />
            <Skeleton shape="row" />
          </>
        }
        side={
          <Card>
            <Skeleton shape="title" width={50} />
            <Skeleton shape="line" />
            <Skeleton shape="line" width={80} />
            <Skeleton shape="block" />
          </Card>
        }
      />
    </Loading>
  );
}

function MatchNotFound() {
  const { m } = useI18n();
  return (
    <EmptyState
      icon="compass"
      headingLevel={1}
      title={m.match.notFoundTitle}
      action={
        <ButtonLink variant="primary" to={paths.matches}>
          {m.match.back}
        </ButtonLink>
      }
    >
      <p>{m.match.notFound}</p>
    </EmptyState>
  );
}

/** What each panel id of `games.ts` draws. A game's registry entry picks and orders them. */
const PANELS: Record<MatchPanel, (match: StoredMatch) => ReactNode> = {
  scoreboard: (match) => (
    <Scoreboard
      summary={match.summary}
      action={
        <>
          <PinMatchButton match={match} />
          <AnalyseButton game={match.summary.game} id={match.summary.id} />
          <ReplaceVideo match={match} />
        </>
      }
    />
  ),
  progression: (match) => (
    <Progression progression={match.summary.game === "dow4" ? match.summary.progression : null} />
  ),
  recording: (match) => <Recording match={match} />,
};

function MatchView({ game, id }: { game: Game; id: string }) {
  const query = useMatch(game, id);
  return (
    <QueryView query={query} loading={<MatchSkeleton />} notFound={<MatchNotFound />}>
      {(match) => (
        <div className="match" data-game={match.summary.game}>
          {matchPanels(match.summary.game).map((panel) => (
            <Fragment key={panel}>{PANELS[panel](match)}</Fragment>
          ))}
        </div>
      )}
    </QueryView>
  );
}

export function MatchPage() {
  const { m } = useI18n();
  const { game, id } = useParams();
  const { linkGame } = useCurrentGame();
  return (
    <>
      <nav className="breadcrumb">
        <Link to={paths.inGame(paths.matches, linkGame)}>
          <span aria-hidden="true">‹ </span>
          {m.match.back}
        </Link>
      </nav>
      {game !== undefined && id !== undefined && isGame(game) ? (
        <MatchView game={game} id={id} />
      ) : (
        <MatchNotFound />
      )}
    </>
  );
}
