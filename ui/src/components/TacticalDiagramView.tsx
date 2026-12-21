import type { CSSProperties } from "react";
import type { ArrowKind } from "../api/generated/ArrowKind";
import type { DiagramSide } from "../api/generated/DiagramSide";
import type { MinimapColours } from "../api/generated/MinimapColours";
import type { TacticalDiagram } from "../api/generated/TacticalDiagram";
import { FONT, LABEL_PAD, MAP, baseline, layout, type PlacedLabel } from "../diagram";
import { useI18n } from "../i18n";

const SIDES: DiagramSide[] = ["you", "ally", "enemy"];
const KINDS: ArrowKind[] = ["move", "retreat", "attack"];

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

function Label({ label, className }: { label: PlacedLabel; className: string }) {
  return (
    <g className={className} data-clear={label.clear}>
      <rect
        x={label.x}
        y={label.y}
        width={label.w}
        height={label.h}
        rx={LABEL_PAD}
        data-testid="label-box"
      />
      <text fontSize={FONT}>
        {label.lines.map((line, i) => (
          <tspan key={line} x={label.x + LABEL_PAD} y={baseline(label, i)}>
            {line}
          </tspan>
        ))}
      </text>
    </g>
  );
}

function LegendLine({ kind }: { kind: ArrowKind }) {
  return (
    <svg className="tactical-legend-line" viewBox="0 0 10 4" aria-hidden="true">
      <g className="tactical-arrow" data-kind={kind}>
        <line x1={0} y1={2} x2={10} y2={2} />
      </g>
    </svg>
  );
}

/** A fight drawn from data with the Studio's own tokens, on the player's minimap colours when they set them. */
export function TacticalDiagramView({
  diagram,
  colours,
}: {
  diagram: TacticalDiagram;
  colours: MinimapColours | null;
}) {
  const { m } = useI18n();
  const laid = layout(diagram);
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
  return (
    <div className="tactical-diagram" style={sideColours(colours)}>
      <svg
        className="tactical-map"
        viewBox={`0 0 ${String(MAP)} ${String(MAP)}`}
        role="img"
        aria-label={summary}
      >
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
        {laid.arrows.map(({ arrow, shaftEnd, head }, i) => (
          <g key={i} className="tactical-arrow" data-side={arrow.side} data-kind={arrow.kind}>
            <line x1={arrow.from.x} y1={arrow.from.y} x2={shaftEnd.x} y2={shaftEnd.y} />
            <polygon points={head.map((p) => `${String(p.x)},${String(p.y)}`).join(" ")} />
          </g>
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
