import { Fragment, type ReactNode } from "react";
import { Link, useParams } from "react-router";
import type { Game } from "../api/generated/Game";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { useAccent, useMatch } from "../api/queries";
import { AnalyseButton } from "../components/AnalyseButton";
import { CoachingPanel } from "../components/CoachingPanel";
import { LolDetails } from "../components/LolDetails";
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
import { useI18n, useItem } from "../i18n";
import { bestMedia, newestChapters, pinnedSpans } from "../media";
import { ButtonLink, Card, EmptyState, Loading, Message, Skeleton } from "../primitives";
import { listLink } from "../listing";
import { paths } from "../paths";
import { lolDetail } from "../lol";
import { wowKey } from "../wow";

function Recording({ match }: { match: StoredMatch }) {
  const { m } = useI18n();
  const item = useItem(match.summary.game);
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
              <p>{dropped ? m.thinning.dropped : m.recording.noneHint(item)}</p>
            </EmptyState>
          </section>
          <Timeline
            game={match.summary.game}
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
  const item = useItem(useCurrentGame().game);
  return (
    <EmptyState
      icon="compass"
      headingLevel={1}
      title={m.match.notFoundTitle(item)}
      action={
        <ButtonLink variant="primary" to={paths.matches}>
          {m.match.back}
        </ButtonLink>
      }
    >
      <p>{m.match.notFound(item)}</p>
    </EmptyState>
  );
}

/** A key whose log opened inside the key: what the key page shows is partial, and says so. */
function LogNote({ match }: { match: StoredMatch }) {
  const { m } = useI18n();
  return wowKey(match.detail)?.midKey === true ? (
    <Message tone="warn" role="status">
      <strong>{m.key.midKeyTitle}.</strong> {m.key.midKey}
    </Message>
  ) : null;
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
  logNote: (match) => <LogNote match={match} />,
  progression: (match) => (
    <Progression progression={match.summary.game === "dow4" ? match.summary.progression : null} />
  ),
  lolDetails: (match) => (
    <LolDetails detail={match.summary.game === "lol" ? lolDetail(match.detail) : null} />
  ),
  recording: (match) => <Recording match={match} />,
};

function MatchView({ game, id }: { game: Game; id: string }) {
  const query = useMatch(game, id);
  const accent = useAccent(game);
  return (
    <QueryView query={query} loading={<MatchSkeleton />} notFound={<MatchNotFound />}>
      {(match) => (
        <div className="match" data-accent={accent}>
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
        <Link to={listLink(linkGame)}>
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
