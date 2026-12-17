import type { MediaInfo } from "../api/generated/MediaInfo";
import { formatDuration } from "../format";
import { useI18n } from "../i18n";
import { thumbnailsOf, thumbnailUrl } from "../media";
import { Num } from "../primitives";

/** One frame of each fight retention removed from the recordings. */
export function Shots({ media }: { media: readonly MediaInfo[] }) {
  const { m } = useI18n();
  const shots = thumbnailsOf(media);
  if (shots.length === 0) {
    return null;
  }
  return (
    <section className="shots" aria-label={m.thinning.shots}>
      <h2 className="shots-title">{m.thinning.shots}</h2>
      <ol className="shot-list">
        {shots.map((shot) => {
          const at = formatDuration(shot.thumbnail.match_s);
          return (
            <li key={shot.thumbnail.sha256} className="shot">
              <img src={thumbnailUrl(shot)} alt={m.thinning.shot(at)} loading="lazy" />
              <Num>{at}</Num>
            </li>
          );
        })}
      </ol>
    </section>
  );
}
