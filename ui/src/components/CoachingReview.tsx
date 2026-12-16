import type { StoredCoaching } from "../api/generated/StoredCoaching";
import type { Tone } from "../api/generated/Tone";
import { formatRange } from "../format";
import { DiagramImage } from "./DiagramImage";

const TONE_LABELS: Record<Tone, string> = {
  good: "Good",
  info: "Note",
  warn: "Warning",
  critical: "Critical",
};

export function CoachingReview({ review }: { review: StoredCoaching }) {
  return (
    <article className="panel review">
      <p className="muted">Review saved {review.created_at} UTC</p>
      <p className="summary">{review.summary}</p>
      {review.chapters.length > 0 && (
        <ol className="chapters">
          {review.chapters.map((chapter) => (
            <li
              key={`${String(chapter.start_s)}-${chapter.title}`}
              className={`tone-${chapter.tone}`}
            >
              <div className="chapter-head">
                <span className={`badge tone-badge-${chapter.tone}`}>
                  {TONE_LABELS[chapter.tone]}
                </span>
                <time>{formatRange(chapter.start_s, chapter.end_s)}</time>
                <h4>{chapter.title}</h4>
              </div>
              <p>{chapter.note}</p>
            </li>
          ))}
        </ol>
      )}
      {review.diagrams.map((diagram) => (
        <figure key={diagram.title}>
          <DiagramImage diagram={diagram} />
          <figcaption>{diagram.title}</figcaption>
        </figure>
      ))}
    </article>
  );
}
