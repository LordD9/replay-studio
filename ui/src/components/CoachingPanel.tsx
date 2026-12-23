import type { Chapter } from "../api/generated/Chapter";
import type { MatchSummary } from "../api/generated/MatchSummary";
import type { StoredCoaching } from "../api/generated/StoredCoaching";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { usePreferences } from "../api/queries";
import { formatDuration, formatSavedAt } from "../format";
import { gameLabel } from "../games";
import { useI18n, useItem } from "../i18n";
import {
  Badge,
  Button,
  Card,
  Disclosure,
  EmptyState,
  Num,
  Pressable,
  Tabs,
  useToast,
} from "../primitives";
import { DiagramFrame } from "./DiagramFrame";
import { DiagramImage } from "./DiagramImage";
import { TacticalDiagramView } from "./TacticalDiagramView";
import type { Playback } from "./Timeline";

function ChapterItem({ chapter, playback }: { chapter: Chapter; playback?: Playback }) {
  const { m } = useI18n();
  const current =
    playback !== undefined &&
    chapter.start_s <= playback.playheadS &&
    playback.playheadS < chapter.end_s;
  const head = (
    <span className="chapter-head">
      <Badge kind="tier" tone={chapter.tone} />
      <Num className="chapter-time">
        {m.time.range(formatDuration(chapter.start_s), formatDuration(chapter.end_s))}
      </Num>
      <strong className="chapter-title">{chapter.title}</strong>
    </span>
  );
  return (
    <li className={`chapter tone-${chapter.tone}`} aria-current={current ? "true" : undefined}>
      {playback ? (
        <Pressable
          className="chapter-seek"
          onClick={() => {
            playback.onSeek(chapter.start_s);
          }}
        >
          {head}
          <span className="chapter-note">{chapter.note}</span>
        </Pressable>
      ) : (
        <div className="chapter-static">
          {head}
          <span className="chapter-note">{chapter.note}</span>
        </div>
      )}
    </li>
  );
}

function Review({ review, playback }: { review: StoredCoaching; playback?: Playback }) {
  const { m, locale } = useI18n();
  return (
    <article className="review">
      <p className="review-date">{m.coaching.saved(formatSavedAt(review.created_at, locale))}</p>
      <p className="review-summary">{review.summary}</p>
      {review.chapters.length === 0 ? (
        <p className="muted">{m.coaching.noChapters}</p>
      ) : (
        <ol className="chapters">
          {review.chapters.map((chapter) => (
            <ChapterItem
              key={`${String(chapter.start_s)}-${chapter.title}`}
              chapter={chapter}
              {...(playback === undefined ? {} : { playback })}
            />
          ))}
        </ol>
      )}
    </article>
  );
}

function Diagrams({
  review,
  match,
  playback,
}: {
  review: StoredCoaching;
  match: MatchSummary;
  playback?: Playback;
}) {
  const { m } = useI18n();
  const colours = usePreferences().data?.minimap_colours ?? null;
  if (review.diagrams.length === 0) {
    return <p className="muted">{m.coaching.noDiagrams}</p>;
  }
  return (
    <div className="diagrams">
      {review.diagrams.map((diagram, i) => (
        <figure key={`${String(i)}-${diagram.title}`} className="diagram-figure">
          {diagram.kind === "tactical" && playback && diagram.at_s !== undefined && (
            <DiagramFrame
              game={match.game}
              matchId={match.id}
              atS={diagram.at_s}
              onWatch={playback.onWatch}
            />
          )}
          {diagram.kind === "tactical" ? (
            <TacticalDiagramView diagram={diagram} colours={colours} />
          ) : (
            <DiagramImage diagram={diagram} />
          )}
          <figcaption>{diagram.title}</figcaption>
        </figure>
      ))}
    </div>
  );
}

function NoReview({ summary }: { summary: MatchSummary }) {
  const { m } = useI18n();
  const toast = useToast();
  const item = useItem(summary.game);
  const request = m.coaching.request(gameLabel(summary.game), summary.id, item);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(request);
      toast(m.coaching.copied);
    } catch {
      toast(m.coaching.copyFailed, "critical");
    }
  };
  return (
    <EmptyState
      icon="list"
      headingLevel={3}
      title={m.coaching.noneTitle}
      action={
        <Button
          onClick={() => {
            void copy();
          }}
        >
          {m.coaching.copyRequest}
        </Button>
      }
    >
      <p>{m.coaching.none(item)}</p>
      <blockquote className="coaching-request">{request}</blockquote>
      <Disclosure summary={m.coaching.developers}>
        <p>
          {m.coaching.api(
            <code>{"save_coaching"}</code>,
            <code>{`POST /api/v1/matches/${summary.game}/${summary.id}/coaching`}</code>,
          )}
        </p>
      </Disclosure>
    </EmptyState>
  );
}

/** The newest review with its chapters, its diagrams and the older reviews, in tabs. */
export function CoachingPanel({ match, playback }: { match: StoredMatch; playback?: Playback }) {
  const { m } = useI18n();
  const { summary, coaching } = match;
  const newest = coaching.at(-1);
  const older = coaching.slice(0, -1).reverse();
  return (
    <Card className="coaching" aria-labelledby="coaching-title">
      <h2 id="coaching-title" className="panel-title">
        {m.coaching.title}
      </h2>
      {newest === undefined ? (
        <NoReview summary={summary} />
      ) : (
        <Tabs
          label={m.coaching.tabs}
          tabs={[
            {
              id: "chapters",
              label: m.coaching.chapters,
              extra: <Num>{newest.chapters.length}</Num>,
              panel: <Review review={newest} {...(playback === undefined ? {} : { playback })} />,
            },
            {
              id: "diagrams",
              label: m.coaching.diagrams,
              extra: <Num>{newest.diagrams.length}</Num>,
              panel: (
                <Diagrams
                  review={newest}
                  match={summary}
                  {...(playback === undefined ? {} : { playback })}
                />
              ),
            },
            {
              id: "history",
              label: m.coaching.history,
              extra: <Num>{older.length}</Num>,
              panel:
                older.length === 0 ? (
                  <p className="muted">{m.coaching.noHistory}</p>
                ) : (
                  <div className="history">
                    {older.map((review) => (
                      <Review key={review.id} review={review} />
                    ))}
                  </div>
                ),
            },
          ]}
        />
      )}
    </Card>
  );
}
