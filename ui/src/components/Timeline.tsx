import type { MouseEvent } from "react";
import type { Chapter } from "../api/generated/Chapter";
import type { Game } from "../api/generated/Game";
import type { Importance } from "../api/generated/Importance";
import type { Marker } from "../api/generated/Marker";
import type { Span } from "../api/generated/Span";
import { formatDuration } from "../format";
import { itemOf } from "../games";
import { useI18n } from "../i18n";
import { Pressable, Tooltip, type TooltipAlign } from "../primitives";

const TICK_STEPS_S = [60, 120, 300, 600, 1200, 1800];
const MAX_TICKS = 8;
const MIN_MARKER_WIDTH_PCT = 0.6;
/** A tooltip centred on a span in the outer third of the track would leave the screen of a phone. */
const EDGE_THIRD_PCT = 100 / 3;
const IMPORTANCES: readonly Importance[] = ["low", "medium", "high"];

function ticks(durationS: number): number[] {
  const step = TICK_STEPS_S.find((s) => durationS / s <= MAX_TICKS) ?? 3600;
  return Array.from({ length: Math.floor(durationS / step) + 1 }, (_, i) => i * step);
}

/** Only a match with a video can seek. */
export interface Playback {
  /** Match second under the playhead. */
  playheadS: number;
  onSeek: (matchS: number) => void;
  /** Seeks like `onSeek`, then plays and brings the video into view. */
  onWatch: (matchS: number) => void;
}

export function Timeline({
  game,
  durationS,
  markers,
  chapters = [],
  pins = [],
  playback,
}: {
  game: Game;
  durationS: number;
  markers: readonly Marker[];
  chapters?: readonly Chapter[];
  pins?: readonly Span[];
  playback?: Playback;
}) {
  const { m, locale } = useI18n();
  const fights = markers.filter((marker) => marker.kind === "fight");
  const findings = markers.filter((marker) => marker.kind === "finding");
  const total = Math.max(durationS, 1);
  const pct = (seconds: number) => Math.min(100, Math.max(0, (seconds / total) * 100));
  const span = (startS: number, endS: number) => ({
    left: `${String(pct(startS))}%`,
    width: `${String(Math.max(pct(endS) - pct(startS), MIN_MARKER_WIDTH_PCT))}%`,
  });
  const align = (startS: number, endS: number): TooltipAlign => {
    const middle = (pct(startS) + pct(endS)) / 2;
    return middle < EDGE_THIRD_PCT ? "start" : middle > 100 - EDGE_THIRD_PCT ? "end" : "center";
  };
  const range = (startS: number, endS: number) =>
    m.time.range(formatDuration(startS), formatDuration(endS));
  const playing = (chapter: Chapter) =>
    playback !== undefined &&
    chapter.start_s <= playback.playheadS &&
    playback.playheadS < chapter.end_s;

  const markerTrack = (list: readonly Marker[], label: string) => (
    <ol className="timeline-track fight-track" aria-label={label}>
      {list.map((marker) => (
        <li
          key={`${String(marker.start_s)}-${String(marker.end_s)}`}
          className={`marker importance-${marker.importance}`}
          data-importance={marker.importance}
          style={span(marker.start_s, marker.end_s)}
        >
          <Tooltip
            align={align(marker.start_s, marker.end_s)}
            content={
              <>
                <strong>{marker.label}</strong>
                <span className="num">{range(marker.start_s, marker.end_s)}</span>
              </>
            }
          >
            <span className="span-hit">
              <span className="sr-only">
                {m.importance.described(
                  marker.label,
                  range(marker.start_s, marker.end_s),
                  m.importance.spoken[marker.importance],
                )}
              </span>
              {seekButton(marker.start_s, marker.label)}
            </span>
          </Tooltip>
        </li>
      ))}
    </ol>
  );

  const seekAtClick = (event: MouseEvent<HTMLElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    if (playback && rect.width > 0) {
      playback.onSeek(((event.clientX - rect.left) / rect.width) * total);
    }
  };

  const seekButton = (startS: number, label: string) =>
    playback && (
      <Pressable
        className="span-button"
        aria-label={m.timeline.play(label, formatDuration(startS))}
        onClick={(event) => {
          event.stopPropagation();
          playback.onSeek(startS);
        }}
      />
    );

  if (chapters.length === 0 && markers.length === 0 && pins.length === 0) {
    return null;
  }

  return (
    <section
      className={playback ? "timeline seekable" : "timeline"}
      aria-label={m.timeline.label(itemOf(game, locale))}
    >
      <div className="timeline-labels" aria-hidden="true">
        {chapters.length > 0 && <span className="chapter-label">{m.timeline.chaptersRow}</span>}
        {fights.length > 0 && <span className="fight-label">{m.timeline.fights[game]}</span>}
        {findings.length > 0 && <span className="fight-label">{m.timeline.findings}</span>}
        {pins.length > 0 && <span className="pin-label">{m.timeline.pinned}</span>}
      </div>
      <div className="timeline-tracks" onClick={seekAtClick} data-touch-equivalent="tap the track">
        {chapters.length > 0 && (
          <ol className="timeline-track chapter-track" aria-label={m.timeline.chapters}>
            {chapters.map((chapter) => (
              <li
                key={`${String(chapter.start_s)}-${chapter.title}`}
                className={`chapter-span tone-${chapter.tone}`}
                aria-current={playing(chapter) ? "true" : undefined}
                style={span(chapter.start_s, chapter.end_s)}
              >
                <Tooltip
                  align={align(chapter.start_s, chapter.end_s)}
                  content={
                    <>
                      <strong>{chapter.title}</strong>
                      <span className="num">{range(chapter.start_s, chapter.end_s)}</span>
                    </>
                  }
                >
                  <span className="span-hit">
                    <span className="sr-only">
                      {chapter.title}, {range(chapter.start_s, chapter.end_s)}
                    </span>
                    {seekButton(chapter.start_s, chapter.title)}
                  </span>
                </Tooltip>
              </li>
            ))}
          </ol>
        )}
        {fights.length > 0 && markerTrack(fights, m.timeline.fights[game])}
        {findings.length > 0 && markerTrack(findings, m.timeline.findings)}
        {pins.length > 0 && (
          <ol className="timeline-track pin-track" aria-label={m.timeline.pinned}>
            {pins.map((pin) => (
              <li
                key={`${String(pin.start_s)}-${String(pin.end_s)}`}
                className="pin-span"
                style={span(pin.start_s, pin.end_s)}
              >
                <span className="span-hit">
                  <span className="sr-only">{range(pin.start_s, pin.end_s)}</span>
                  {seekButton(pin.start_s, m.timeline.pinned)}
                </span>
              </li>
            ))}
          </ol>
        )}
        {playback && (
          <div
            className="playhead"
            data-testid="playhead"
            style={{ left: `${String(pct(playback.playheadS))}%` }}
          />
        )}
      </div>
      <div className="timeline-axis num" aria-hidden="true">
        {ticks(durationS).map((seconds) => (
          <span key={seconds} style={{ left: `${String(pct(seconds))}%` }}>
            {formatDuration(seconds)}
          </span>
        ))}
      </div>
      {markers.length > 0 && (
        <ul className="legend">
          {IMPORTANCES.map((importance) => (
            <li key={importance} className={`importance-${importance}`}>
              {m.importance.legend[game][importance]}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
