import type { Arrow } from "./api/generated/Arrow";
import type { ArrowKind } from "./api/generated/ArrowKind";
import type { Group } from "./api/generated/Group";
import type { GroupSize } from "./api/generated/GroupSize";
import type { TacticalDiagram } from "./api/generated/TacticalDiagram";
import type { Zone } from "./api/generated/Zone";

/** The map is a square of this many units, as the coordinates of a diagram are percents of it. */
export const MAP = 100;
/** A frame is never smaller than this share of the map, so a lone group is not zoomed to a dot. */
export const MIN_SPAN = 30;
/** The empty band around what a diagram draws, as a share of the area it uses. */
const MARGIN = 0.15;

/** The visible square of the map, in map units. */
export interface Frame {
  x: number;
  y: number;
  size: number;
}

export const FULL_MAP: Frame = { x: 0, y: 0, size: MAP };

/** What the diagram is drawn into: the part of the map shown, and how many pixels it spans on screen. */
export interface View {
  frame: Frame;
  widthPx: number;
}

/** The rendered width until the real one is measured. */
export const DEFAULT_WIDTH_PX = 360;

/** Text, strokes and discs are sized in screen pixels, so zooming on a part of the map never shrinks them. */
export const FONT_PX = 12;
const LINE_HEIGHT_PX = 15;
const LABEL_PAD_PX = 4;
/** An average glyph is narrower than this share of the font size, so the box is never too small. */
const CHAR_WIDTH_PX = 0.6 * FONT_PX;
const WRAP_CHARS = 14;
/** Half a cap height of Inter, in font sizes: what puts the baseline below the middle of a line. */
const CAP_OFFSET = 0.36;
const EDGE_PX = 3;
/** What a label keeps clear of: a disc, another label. */
const CLEARANCE_PX = 3;
const GAPS_PX = [3, 10, 20, 34];

export const DISC_PX: Record<GroupSize, number> = { small: 7, medium: 10, large: 14 };

interface ArrowStyle {
  /** Stroke width in pixels. */
  stroke: number;
  /** Dash and gap lengths in pixels, empty for a solid line. */
  dash: number[];
  headLength: number;
  headHalfWidth: number;
}

/** Move is thin with a small head, retreat dashed, attack thick with a large head. */
export const ARROW_STYLE: Record<ArrowKind, ArrowStyle> = {
  move: { stroke: 1.5, dash: [], headLength: 7, headHalfWidth: 3 },
  retreat: { stroke: 2, dash: [6, 4], headLength: 9, headHalfWidth: 4 },
  attack: { stroke: 4, dash: [], headLength: 17, headHalfWidth: 7.5 },
};

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Point {
  x: number;
  y: number;
}

export interface PlacedLabel extends Rect {
  lines: string[];
  /** Baseline of each line, in the units of the frame. */
  baselines: number[];
  font: number;
  pad: number;
  /** False when no candidate position was free of every arrow, disc and label. */
  clear: boolean;
}

export interface LaidGroup {
  group: Group;
  r: number;
  label: PlacedLabel;
}

export interface LaidArrow {
  arrow: Arrow;
  /** Where the shaft ends: the base of the head. */
  shaftEnd: Point;
  head: [Point, Point, Point];
  stroke: number;
  /** Dash and gap lengths, empty for a solid line. */
  dash: number[];
}

export interface LaidZone {
  zone: Zone;
  label: PlacedLabel;
}

export interface Layout {
  zones: LaidZone[];
  arrows: LaidArrow[];
  groups: LaidGroup[];
}

const round = (n: number) => Math.round(n * 100) / 100;

/**
 * The square of the map a diagram needs: the box of its zones, groups and arrows, a margin around it, never
 * below `MIN_SPAN`, and moved to stay inside the map.
 */
export function frameOf(diagram: TacticalDiagram): Frame {
  const xs = [
    ...diagram.zones.flatMap((z) => [z.x, z.x + z.w]),
    ...diagram.groups.map((g) => g.x),
    ...diagram.arrows.flatMap((a) => [a.from.x, a.to.x]),
  ];
  const ys = [
    ...diagram.zones.flatMap((z) => [z.y, z.y + z.h]),
    ...diagram.groups.map((g) => g.y),
    ...diagram.arrows.flatMap((a) => [a.from.y, a.to.y]),
  ];
  if (xs.length === 0) {
    return FULL_MAP;
  }
  const [x0, x1] = [Math.min(...xs), Math.max(...xs)];
  const [y0, y1] = [Math.min(...ys), Math.max(...ys)];
  const span = Math.max(x1 - x0, y1 - y0);
  const size = Math.min(MAP, Math.max(MIN_SPAN, span * (1 + 2 * MARGIN)));
  const place = (low: number, high: number) =>
    round(Math.min(Math.max((low + high) / 2 - size / 2, 0), MAP - size));
  return { x: place(x0, x1), y: place(y0, y1), size: round(size) };
}

/** Breaks a label into lines of at most `max` characters, at spaces where it can. */
export function wrap(text: string, max = WRAP_CHARS): string[] {
  const lines: string[] = [];
  let line = "";
  for (const word of text.trim().split(/\s+/)) {
    for (let rest = word; rest !== ""; rest = rest.slice(max)) {
      const piece = rest.slice(0, max);
      if (line === "") {
        line = piece;
      } else if (line.length + 1 + piece.length <= max) {
        line = `${line} ${piece}`;
      } else {
        lines.push(line);
        line = piece;
      }
    }
  }
  return line === "" ? lines : [...lines, line];
}

/** Everything a layout measures, in the units of the frame: one pixel is `unit`. */
interface Metrics {
  unit: number;
  frame: Frame;
  font: number;
  pad: number;
  lineHeight: number;
  charWidth: number;
  edge: number;
  clearance: number;
  gaps: number[];
}

function metricsOf({ frame, widthPx }: View): Metrics {
  const unit = frame.size / Math.max(widthPx, 1);
  return {
    unit,
    frame,
    font: FONT_PX * unit,
    pad: LABEL_PAD_PX * unit,
    lineHeight: LINE_HEIGHT_PX * unit,
    charWidth: CHAR_WIDTH_PX * unit,
    edge: EDGE_PX * unit,
    clearance: CLEARANCE_PX * unit,
    gaps: GAPS_PX.map((g) => g * unit),
  };
}

function box(lines: string[], k: Metrics): { w: number; h: number } {
  const chars = Math.max(...lines.map((l) => l.length), 1);
  return { w: chars * k.charWidth + 2 * k.pad, h: lines.length * k.lineHeight + 2 * k.pad };
}

/** Two positions that differ by less than this are the same: a label exactly one clearance away does not collide. */
const EPSILON = 1e-6;

function overlaps(a: Rect, b: Rect, gap: number): boolean {
  const pad = gap - EPSILON;
  return (
    a.x < b.x + b.w + pad && b.x < a.x + a.w + pad && a.y < b.y + b.h + pad && b.y < a.y + a.h + pad
  );
}

function hitsDisc(r: Rect, cx: number, cy: number, radius: number): boolean {
  const nx = Math.min(Math.max(cx, r.x), r.x + r.w);
  const ny = Math.min(Math.max(cy, r.y), r.y + r.h);
  return (nx - cx) ** 2 + (ny - cy) ** 2 < (radius - EPSILON) ** 2;
}

function cross(o: Point, a: Point, b: Point): number {
  return (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
}

function segmentsCross(a: Point, b: Point, c: Point, d: Point): boolean {
  const d1 = cross(c, d, a);
  const d2 = cross(c, d, b);
  const d3 = cross(a, b, c);
  const d4 = cross(a, b, d);
  return d1 * d2 < 0 && d3 * d4 < 0;
}

/** Whether a segment of thickness `2 * half` touches the rectangle. */
function hitsSegment(r: Rect, a: Point, b: Point, thickness: number): boolean {
  const half = thickness - EPSILON;
  const grown = { x: r.x - half, y: r.y - half, w: r.w + 2 * half, h: r.h + 2 * half };
  const inside = (p: Point) =>
    p.x > grown.x && p.x < grown.x + grown.w && p.y > grown.y && p.y < grown.y + grown.h;
  if (inside(a) || inside(b)) {
    return true;
  }
  const corners: Point[] = [
    { x: grown.x, y: grown.y },
    { x: grown.x + grown.w, y: grown.y },
    { x: grown.x + grown.w, y: grown.y + grown.h },
    { x: grown.x, y: grown.y + grown.h },
  ];
  return corners.some((corner, i) =>
    segmentsCross(a, b, corner, corners[(i + 1) % corners.length] ?? corner),
  );
}

function inBounds(r: Rect, k: Metrics): boolean {
  const { x, y, size } = k.frame;
  return (
    r.x >= x + k.edge &&
    r.y >= y + k.edge &&
    r.x + r.w <= x + size - k.edge &&
    r.y + r.h <= y + size - k.edge
  );
}

function clamped(r: Rect, k: Metrics): Rect {
  const { x, y, size } = k.frame;
  return {
    ...r,
    x: Math.min(Math.max(r.x, x + k.edge), Math.max(x + k.edge, x + size - k.edge - r.w)),
    y: Math.min(Math.max(r.y, y + k.edge), Math.max(y + k.edge, y + size - k.edge - r.h)),
  };
}

/** An arrow with its head sized for `unit` map units per pixel. */
export function laidArrow(arrow: Arrow, unit: number): LaidArrow {
  const style = ARROW_STYLE[arrow.kind];
  const dx = arrow.to.x - arrow.from.x;
  const dy = arrow.to.y - arrow.from.y;
  const length = Math.hypot(dx, dy);
  const ux = length === 0 ? 0 : dx / length;
  const uy = length === 0 ? 0 : dy / length;
  const full = style.headLength * unit;
  const head = Math.min(full, length * 0.6);
  const base = { x: arrow.to.x - ux * head, y: arrow.to.y - uy * head };
  const half = (head / full) * style.headHalfWidth * unit;
  return {
    arrow,
    shaftEnd: { x: round(base.x), y: round(base.y) },
    head: [
      { x: round(arrow.to.x), y: round(arrow.to.y) },
      { x: round(base.x - uy * half), y: round(base.y + ux * half) },
      { x: round(base.x + uy * half), y: round(base.y - ux * half) },
    ],
    stroke: round(style.stroke * unit),
    dash: style.dash.map((d) => round(d * unit)),
  };
}

interface Obstacles {
  discs: { x: number; y: number; r: number }[];
  shafts: { a: Point; b: Point; half: number }[];
  labels: Rect[];
}

/** How badly a rectangle collides: each kind of obstacle it touches adds to the score. 0 is clear. */
function collisions(r: Rect, o: Obstacles, k: Metrics): number {
  let score = 0;
  for (const d of o.discs) {
    score += hitsDisc(r, d.x, d.y, d.r + k.clearance) ? 2 : 0;
  }
  for (const s of o.shafts) {
    score += hitsSegment(r, s.a, s.b, s.half) ? 3 : 0;
  }
  for (const l of o.labels) {
    score += overlaps(r, l, k.clearance) ? 3 : 0;
  }
  return score;
}

function placed(r: Rect, lines: string[], clear: boolean, k: Metrics): PlacedLabel {
  const baselines = lines.map((_, i) =>
    round(r.y + k.pad + i * k.lineHeight + k.lineHeight / 2 + CAP_OFFSET * k.font),
  );
  return { ...r, lines, baselines, font: round(k.font), pad: round(k.pad), clear };
}

/** The first candidate that is in the frame and touches nothing. Otherwise the least bad one, kept in it. */
function firstFree(candidates: Rect[], o: Obstacles, lines: string[], k: Metrics): PlacedLabel {
  const free = candidates.find((c) => inBounds(c, k) && collisions(c, o, k) === 0);
  if (free !== undefined) {
    return placed(free, lines, true, k);
  }
  const fitted = candidates.map((c) => clamped(c, k));
  let best = fitted[0];
  let bestScore = Infinity;
  for (const c of fitted) {
    const score = collisions(c, o, k);
    if (score < bestScore) {
      best = c;
      bestScore = score;
    }
  }
  const origin = { x: k.frame.x + k.edge, y: k.frame.y + k.edge, w: 0, h: 0 };
  return placed(best ?? origin, lines, false, k);
}

/** Eight positions around a disc, at each gap: right, left, below, above, then the diagonals. */
function aroundDisc(cx: number, cy: number, r: number, w: number, h: number, k: Metrics): Rect[] {
  return k.gaps.flatMap((g) => {
    const near = r * 0.7 + g;
    return [
      { x: cx + r + g, y: cy - h / 2 },
      { x: cx - r - g - w, y: cy - h / 2 },
      { x: cx - w / 2, y: cy + r + g },
      { x: cx - w / 2, y: cy - r - g - h },
      { x: cx + near, y: cy + near },
      { x: cx - near - w, y: cy + near },
      { x: cx + near, y: cy - near - h },
      { x: cx - near - w, y: cy - near - h },
    ].map((p) => ({ ...p, w, h }));
  });
}

/** Four corners inside a zone when the label fits, then above and below its left and right edges. */
function aroundZone(z: Zone, w: number, h: number, k: Metrics): Rect[] {
  const inset = k.pad;
  const fits = w + 2 * inset <= z.w && h + 2 * inset <= z.h;
  const inside = fits
    ? [
        { x: z.x + inset, y: z.y + inset },
        { x: z.x + z.w - w - inset, y: z.y + inset },
        { x: z.x + inset, y: z.y + z.h - h - inset },
        { x: z.x + z.w - w - inset, y: z.y + z.h - h - inset },
      ]
    : [];
  const outside = k.gaps.flatMap((g) => [
    { x: z.x, y: z.y - h - g },
    { x: z.x, y: z.y + z.h + g },
    { x: z.x + z.w - w, y: z.y - h - g },
    { x: z.x + z.w - w, y: z.y + z.h + g },
  ]);
  return [...inside, ...outside].map((p) => ({ ...p, w, h }));
}

/**
 * Places every label by trying fixed positions in a fixed order and keeping the first that stays in the frame
 * and touches no arrow, disc or earlier label. Zone labels go first, since a zone is fixed and its label has
 * few positions, then group labels, which have eight positions around their disc at four distances.
 */
export function layout(
  diagram: TacticalDiagram,
  view: View = { frame: FULL_MAP, widthPx: DEFAULT_WIDTH_PX },
): Layout {
  const k = metricsOf(view);
  const arrows = diagram.arrows.map((a) => laidArrow(a, k.unit));
  const radius = (g: Group) => DISC_PX[g.size] * k.unit;
  const obstacles: Obstacles = {
    discs: diagram.groups.map((g) => ({ x: g.x, y: g.y, r: radius(g) })),
    shafts: arrows.flatMap((a) => [
      { a: a.arrow.from, b: a.shaftEnd, half: a.stroke / 2 + k.clearance },
      { a: a.head[0], b: a.head[1], half: k.clearance },
      { a: a.head[0], b: a.head[2], half: k.clearance },
      { a: a.head[1], b: a.head[2], half: k.clearance },
    ]),
    labels: [],
  };
  const zones = diagram.zones.map((zone) => {
    const lines = wrap(zone.label);
    const { w, h } = box(lines, k);
    const label = firstFree(aroundZone(zone, w, h, k), obstacles, lines, k);
    obstacles.labels.push(label);
    return { zone, label };
  });
  const groups = diagram.groups.map((group) => {
    const lines = wrap(group.label);
    const { w, h } = box(lines, k);
    const r = radius(group);
    const label = firstFree(aroundDisc(group.x, group.y, r, w, h, k), obstacles, lines, k);
    obstacles.labels.push(label);
    return { group, r, label };
  });
  return { zones, arrows, groups };
}
