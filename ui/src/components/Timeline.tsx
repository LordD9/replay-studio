import type { Marker } from "../api/generated/Marker";
import { formatDuration, formatRange } from "../format";

const TICK_STEPS_S = [60, 120, 300, 600, 1200, 1800];
const MAX_TICKS = 10;
const MIN_MARKER_WIDTH_PCT = 0.6;

function ticks(durationS: number): number[] {
  const step = TICK_STEPS_S.find((s) => durationS / s <= MAX_TICKS) ?? 3600;
  return Array.from({ length: Math.floor(durationS / step) + 1 }, (_, i) => i * step);
}

export function Timeline({ durationS, markers }: { durationS: number; markers: Marker[] }) {
  const total = Math.max(durationS, 1);
  const pct = (seconds: number) => Math.min(100, Math.max(0, (seconds / total) * 100));

  return (
    <section className="timeline" aria-label="Match timeline">
      <ol className="timeline-track" aria-label="Fights">
        {markers.map((marker) => (
          <li
            key={`${String(marker.start_s)}-${String(marker.end_s)}`}
            className={`marker importance-${marker.importance}`}
            data-importance={marker.importance}
            title={`${marker.label}, ${formatRange(marker.start_s, marker.end_s)}`}
            style={{
              left: `${String(pct(marker.start_s))}%`,
              width: `${String(Math.max(pct(marker.end_s) - pct(marker.start_s), MIN_MARKER_WIDTH_PCT))}%`,
            }}
          >
            <span className="sr-only">
              {marker.label}, {formatRange(marker.start_s, marker.end_s)}, {marker.importance}{" "}
              importance
            </span>
          </li>
        ))}
      </ol>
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
