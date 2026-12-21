import {
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type RefObject,
} from "react";
import type { ArrowKind } from "../api/generated/ArrowKind";
import type { DiagramSide } from "../api/generated/DiagramSide";
import type { MinimapColours } from "../api/generated/MinimapColours";
import type { TacticalDiagram } from "../api/generated/TacticalDiagram";
import {
  DEFAULT_WIDTH_PX,
  MAP,
  frameOf,
  laidArrow,
  layout,
  type Frame,
  type LaidArrow,
  type PlacedLabel,
} from "../diagram";
import { useI18n } from "../i18n";

const SIDES: DiagramSide[] = ["you", "ally", "enemy"];
const KINDS: ArrowKind[] = ["move", "retreat", "attack"];

/** The legend's samples are drawn in this box of pixels, with the styles of the map at one unit per pixel. */
const SAMPLE = { width: 28, height: 16 };

/** The player's minimap colours for each side, when set. The first ally and the first enemy stand for all. */
function sideColours(colours: MinimapColours | null): CSSProperties {
  if (colours === null) {
    return {};
  }
  return {
    "--side-you": colours.you,
    "--side-ally": colours.allies[0],
    "--side-enemy": colours.enemies[0],
  } as CSSProperties;
}

/** The width the map is drawn at, in pixels, kept up to date as the page resizes. */
function useWidth(): [RefObject<SVGSVGElement | null>, number] {
  const ref = useRef<SVGSVGElement | null>(null);
  const [width, setWidth] = useState(DEFAULT_WIDTH_PX);
  useLayoutEffect(() => {
    const map = ref.current;
    if (map === null) {
      return undefined;
    }
    const read = () => {
      const measured = Math.round(map.getBoundingClientRect().width);
      if (measured > 0) {
        setWidth(measured);
      }
    };
    read();
    if (!("ResizeObserver" in window)) {
      return undefined;
    }
    const observer = new ResizeObserver(read);
    observer.observe(map);
    return () => {
      observer.disconnect();
    };
  }, []);
  return [ref, width];
}

function Label({ label, className }: { label: PlacedLabel; className: string }) {
  return (
    <g className={className} data-clear={label.clear}>
      <rect
        x={label.x}
        y={label.y}
        width={label.w}
        height={label.h}
        rx={label.pad}
        data-testid="label-box"
      />
      <text fontSize={label.font}>
        {label.lines.map((line, i) => (
          <tspan key={line} x={label.x + label.pad} y={label.baselines[i]}>
            {line}
          </tspan>
        ))}
      </text>
    </g>
  );
}

/** A shaft and a head in the style of the arrow's kind, which the map and the legend both draw. */
function ArrowShape({ laid, neutral = false }: { laid: LaidArrow; neutral?: boolean }) {
  const { arrow, shaftEnd, head } = laid;
  return (
    <g
      className="tactical-arrow"
      data-side={neutral ? undefined : arrow.side}
      data-kind={arrow.kind}
    >
      <line
        x1={arrow.from.x}
        y1={arrow.from.y}
        x2={shaftEnd.x}
        y2={shaftEnd.y}
        strokeWidth={laid.stroke}
        strokeDasharray={laid.dash.length === 0 ? undefined : laid.dash.join(" ")}
      />
      <polygon points={head.map((p) => `${String(p.x)},${String(p.y)}`).join(" ")} />
    </g>
  );
}

function LegendLine({ kind }: { kind: ArrowKind }) {
  const middle = SAMPLE.height / 2;
  const sample = laidArrow(
    { side: "you", kind, from: { x: 1, y: middle }, to: { x: SAMPLE.width - 1, y: middle } },
    1,
  );
  return (
    <svg
      className="tactical-legend-line"
      viewBox={`0 0 ${String(SAMPLE.width)} ${String(SAMPLE.height)}`}
      aria-hidden="true"
    >
      <ArrowShape laid={sample} neutral />
    </svg>
  );
}

/** A small square of the whole map with the part shown outlined. */
function Locator({ frame, label }: { frame: Frame; label: string }) {
  return (
    <svg
      className="tactical-locator"
      viewBox={`0 0 ${String(MAP)} ${String(MAP)}`}
      role="img"
      aria-label={label}
    >
      <rect
        className="tactical-locator-frame"
        x={frame.x}
        y={frame.y}
        width={frame.size}
        height={frame.size}
      />
    </svg>
  );
}

/**
 * A fight drawn from data with the Studio's own tokens, on the player's minimap colours when they set them. It
 * shows the part of the map the diagram uses, and a small map telling which part that is.
 */
export function TacticalDiagramView({
  diagram,
  colours,
}: {
  diagram: TacticalDiagram;
  colours: MinimapColours | null;
}) {
  const { m } = useI18n();
  const [ref, widthPx] = useWidth();
  const frame = useMemo(() => frameOf(diagram), [diagram]);
  const laid = useMemo(() => layout(diagram, { frame, widthPx }), [diagram, frame, widthPx]);
  const sides = SIDES.filter(
    (side) =>
      diagram.groups.some((g) => g.side === side) || diagram.arrows.some((a) => a.side === side),
  );
  const kinds = KINDS.filter((kind) => diagram.arrows.some((a) => a.kind === kind));
  const groups = diagram.groups
    .map((g) => m.coaching.diagram.groupOf(g.label, m.coaching.diagram[g.side]))
    .join(", ");
  const summary = m.coaching.diagram.summary(
    diagram.title,
    groups,
    diagram.arrows.length,
    diagram.zones.length,
  );
  const viewBox = [frame.x, frame.y, frame.size, frame.size].map(String).join(" ");
  return (
    <div className="tactical-diagram" style={sideColours(colours)}>
      <svg ref={ref} className="tactical-map" viewBox={viewBox} role="img" aria-label={summary}>
        <title>{diagram.title}</title>
        {laid.zones.map(({ zone }, i) => (
          <rect
            key={i}
            className="tactical-zone"
            x={zone.x}
            y={zone.y}
            width={zone.w}
            height={zone.h}
          />
        ))}
        {laid.arrows.map((arrow, i) => (
          <ArrowShape key={i} laid={arrow} />
        ))}
        {laid.groups.map(({ group, r }, i) => (
          <circle
            key={i}
            className="tactical-group"
            data-side={group.side}
            data-size={group.size}
            cx={group.x}
            cy={group.y}
            r={r}
          />
        ))}
        {laid.zones.map(({ label }, i) => (
          <Label key={i} label={label} className="tactical-label tactical-zone-label" />
        ))}
        {laid.groups.map(({ label }, i) => (
          <Label key={i} label={label} className="tactical-label tactical-group-label" />
        ))}
      </svg>
      <div className="tactical-footer">
        <ul className="tactical-legend" aria-label={m.coaching.diagram.legend}>
          {sides.map((side) => (
            <li key={side} data-side={side}>
              <span className="tactical-swatch" aria-hidden="true" />
              {m.coaching.diagram[side]}
            </li>
          ))}
          {kinds.map((kind) => (
            <li key={kind}>
              <LegendLine kind={kind} />
              {m.coaching.diagram[kind]}
            </li>
          ))}
        </ul>
        {frame.size < MAP && <Locator frame={frame} label={m.coaching.diagram.locator} />}
      </div>
      {diagram.notes.length > 0 && (
        <ul className="tactical-notes">
          {diagram.notes.map((note) => (
            <li key={note}>{note}</li>
          ))}
        </ul>
      )}
    </div>
  );
}
