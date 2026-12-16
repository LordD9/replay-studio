import type { MouseEvent } from "react";
import type { Chapter } from "../api/generated/Chapter";
import type { Marker } from "../api/generated/Marker";
import { formatDuration, formatRange } from "../format";

const TICK_STEPS_S = [60, 120, 300, 600, 1200, 1800];
const MAX_TICKS = 10;
const MIN_MARKER_WIDTH_PCT = 0.6;

function ticks(durationS: number): number[] {
  const step = TICK_STEPS_S.find((s) => durationS / s <= MAX_TICKS) ?? 3600;
  return Array.from({ length: Math.floor(durationS / step) + 1 }, (_, i) => i * step);
}

/** Only a match with a video can seek. */
export interface Playback {
  /** Match second under the playhead. */
  playheadS: number;
  onSeek: (matchS: number) => void;
}

export function Timeline({
  durationS,
  markers,
  chapters = [],
  playback,
}: {
  durationS: number;
  markers: readonly Marker[];
  chapters?: readonly Chapter[];
  playback?: Playback;
}) {
  const total = Math.max(durationS, 1);
  const pct = (seconds: number) => Math.min(100, Math.max(0, (seconds / total) * 100));
  const span = (startS: number, endS: number) => ({
    left: `${String(pct(startS))}%`,
    width: `${String(Math.max(pct(endS) - pct(startS), MIN_MARKER_WIDTH_PCT))}%`,
  });

  const seekAtClick = (event: MouseEvent<HTMLElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    if (playback && rect.width > 0) {
      playback.onSeek(((event.clientX - rect.left) / rect.width) * total);
    }
  };

  const seekButton = (startS: number, label: string) =>
    playback && (
      <button
        type="button"
        className="span-button"
        aria-label={`Play ${label} from ${formatDuration(startS)}`}
        onClick={(event) => {
          event.stopPropagation();
          playback.onSeek(startS);
        }}
      />
    );

  return (
    <section className={playback ? "timeline seekable" : "timeline"} aria-label="Match timeline">
      <div className="timeline-tracks" onClick={seekAtClick}>
        {chapters.length > 0 && (
          <ol className="timeline-track chapter-track" aria-label="Coaching chapters">
            {chapters.map((chapter) => (
              <li
                key={`${String(chapter.start_s)}-${chapter.title}`}
                className={`chapter-span tone-span-${chapter.tone}`}
                title={`${chapter.title}, ${formatRange(chapter.start_s, chapter.end_s)}`}
                style={span(chapter.start_s, chapter.end_s)}
              >
                <span className="sr-only">
                  {chapter.title}, {formatRange(chapter.start_s, chapter.end_s)}
                </span>
                {seekButton(chapter.start_s, chapter.title)}
              </li>
            ))}
          </ol>
        )}
        <ol className="timeline-track" aria-label="Fights">
          {markers.map((marker) => (
            <li
              key={`${String(marker.start_s)}-${String(marker.end_s)}`}
              className={`marker importance-${marker.importance}`}
              data-importance={marker.importance}
              title={`${marker.label}, ${formatRange(marker.start_s, marker.end_s)}`}
              style={span(marker.start_s, marker.end_s)}
            >
              <span className="sr-only">
                {marker.label}, {formatRange(marker.start_s, marker.end_s)}, {marker.importance}{" "}
                importance
              </span>
              {seekButton(marker.start_s, marker.label)}
            </li>
          ))}
        </ol>
        {playback && (
          <div
            className="playhead"
            data-testid="playhead"
            style={{ left: `${String(pct(playback.playheadS))}%` }}
          />
        )}
      </div>
      <div className="timeline-axis" aria-hidden="true">
        {ticks(durationS).map((seconds) => (
          <span key={seconds} style={{ left: `${String(pct(seconds))}%` }}>
            {formatDuration(seconds)}
          </span>
        ))}
      </div>
      <ul className="legend">
        <li className="importance-low">Minor fight</li>
        <li className="importance-medium">Fight</li>
        <li className="importance-high">Major fight</li>
      </ul>
    </section>
  );
}
