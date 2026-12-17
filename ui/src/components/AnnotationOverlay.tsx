import { useId } from "react";
import type { Annotation } from "../api/generated/Annotation";
import type { Chapter } from "../api/generated/Chapter";
import type { Point } from "../api/generated/Point";
import { useI18n } from "../i18n";
import type { Box } from "../media";

const LABEL_SIZE = 2.6;
const LABEL_GAP = 1.2;

function Label({ x, y, text }: { x: number; y: number; text: string }) {
  return (
    <text x={x} y={y} fontSize={LABEL_SIZE} className="annotation-label">
      {text}
    </text>
  );
}

function Shape({
  annotation,
  at,
  arrowHead,
}: {
  annotation: Annotation;
  at: (p: Point) => { x: number; y: number };
  arrowHead: string;
}) {
  switch (annotation.shape) {
    case "arrow": {
      const from = at(annotation.from);
      const to = at(annotation.to);
      return (
        <g data-shape="arrow">
          <line x1={from.x} y1={from.y} x2={to.x} y2={to.y} markerEnd={`url(#${arrowHead})`} />
          {annotation.label !== null && (
            <Label x={to.x + LABEL_GAP} y={to.y} text={annotation.label} />
          )}
        </g>
      );
    }
    case "circle": {
      const center = at(annotation.center);
      return (
        <g data-shape="circle">
          <circle cx={center.x} cy={center.y} r={annotation.radius} />
          {annotation.label !== null && (
            <Label
              x={center.x + annotation.radius + LABEL_GAP}
              y={center.y}
              text={annotation.label}
            />
          )}
        </g>
      );
    }
    case "rect": {
      const a = at(annotation.top_left);
      const b = at(annotation.bottom_right);
      return (
        <g data-shape="rect">
          <rect
            x={Math.min(a.x, b.x)}
            y={Math.min(a.y, b.y)}
            width={Math.abs(b.x - a.x)}
            height={Math.abs(b.y - a.y)}
          />
          {annotation.label !== null && (
            <Label
              x={Math.min(a.x, b.x)}
              y={Math.min(a.y, b.y) - LABEL_GAP}
              text={annotation.label}
            />
          )}
        </g>
      );
    }
    case "label": {
      const p = at(annotation.at);
      return (
        <g data-shape="label">
          <Label x={p.x} y={p.y} text={annotation.text} />
        </g>
      );
    }
  }
}

/**
 * The drawings of the chapters playing now, over the frame the video displays.
 * One SVG unit is 1 % of the frame width, so circles stay round: `radius` is in percent of the width.
 */
export function AnnotationOverlay({
  chapters,
  box,
  aspect,
}: {
  chapters: readonly Chapter[];
  box: Box;
  /** Frame height over frame width. */
  aspect: number;
}) {
  const { m } = useI18n();
  const arrowHead = useId();
  const height = 100 * aspect;
  const at = (p: Point) => ({ x: p.x, y: (p.y / 100) * height });
  const drawn = chapters.filter((c) => c.annotations.length > 0);
  if (drawn.length === 0) {
    return null;
  }
  return (
    <svg
      className="annotation-overlay"
      role="img"
      aria-label={m.recording.drawings(drawn.map((c) => c.title).join(", "))}
      viewBox={`0 0 100 ${String(height)}`}
      preserveAspectRatio="none"
      style={{
        left: `${String(box.left)}%`,
        top: `${String(box.top)}%`,
        width: `${String(box.width)}%`,
        height: `${String(box.height)}%`,
      }}
    >
      <defs>
        <marker
          id={arrowHead}
          viewBox="0 0 10 10"
          refX="8"
          refY="5"
          markerWidth="5"
          markerHeight="5"
          orient="auto-start-reverse"
        >
          <path d="M 0 0 L 10 5 L 0 10 z" className="arrow-head" />
        </marker>
      </defs>
      {drawn.map((chapter) => (
        <g key={`${String(chapter.start_s)}-${chapter.title}`} className={`tone-${chapter.tone}`}>
          {chapter.annotations.map((annotation, i) => (
            <Shape key={i} annotation={annotation} at={at} arrowHead={arrowHead} />
          ))}
        </g>
      ))}
    </svg>
  );
}
