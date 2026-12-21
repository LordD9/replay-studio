import type { Arrow } from "./api/generated/Arrow";
import type { ArrowKind } from "./api/generated/ArrowKind";
import type { Group } from "./api/generated/Group";
import type { GroupSize } from "./api/generated/GroupSize";
import type { TacticalDiagram } from "./api/generated/TacticalDiagram";
import type { Zone } from "./api/generated/Zone";

/** The map is a square of this many units, as the coordinates of a diagram are percents of it. */
export const MAP = 100;
/** Labels keep this far from the edge of the map. */
const EDGE = 0.8;
export const FONT = 2.8;
const LINE_HEIGHT = 3.6;
export const LABEL_PAD = 0.9;
/** An average glyph is narrower than this share of the font size, so the box is never too small. */
const CHAR_WIDTH = 0.6 * FONT;
const WRAP_CHARS = 14;
/** Half a cap height of Inter, in font sizes: what puts the baseline below the middle of a line. */
const CAP_OFFSET = 0.36;
/** What a label keeps clear of: a disc, another label. */
const CLEARANCE = 0.6;
const GAPS = [1, 3];

export const DISC_RADIUS: Record<GroupSize, number> = { small: 2.2, medium: 3.2, large: 4.4 };
/** Stroke width in map units of each kind of arrow. */
export const STROKE: Record<ArrowKind, number> = { move: 0.8, retreat: 0.8, attack: 1.6 };
const HEAD_LENGTH: Record<ArrowKind, number> = { move: 3, retreat: 3, attack: 3.8 };
const HEAD_HALF_WIDTH = 0.45;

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

function box(lines: string[]): { w: number; h: number } {
  const chars = Math.max(...lines.map((l) => l.length), 1);
  return { w: chars * CHAR_WIDTH + 2 * LABEL_PAD, h: lines.length * LINE_HEIGHT + 2 * LABEL_PAD };
}

/** Where the baseline of line `i` of a label sits: its line box centred on the cap height of the font. */
export function baseline(label: Rect, i: number): number {
  return round(label.y + LABEL_PAD + i * LINE_HEIGHT + LINE_HEIGHT / 2 + CAP_OFFSET * FONT);
}

function overlaps(a: Rect, b: Rect, pad: number): boolean {
  return (
    a.x < b.x + b.w + pad && b.x < a.x + a.w + pad && a.y < b.y + b.h + pad && b.y < a.y + a.h + pad
  );
}

function hitsDisc(r: Rect, cx: number, cy: number, radius: number): boolean {
  const nx = Math.min(Math.max(cx, r.x), r.x + r.w);
  const ny = Math.min(Math.max(cy, r.y), r.y + r.h);
  return (nx - cx) ** 2 + (ny - cy) ** 2 < radius ** 2;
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
function hitsSegment(r: Rect, a: Point, b: Point, half: number): boolean {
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

function inBounds(r: Rect): boolean {
  return r.x >= EDGE && r.y >= EDGE && r.x + r.w <= MAP - EDGE && r.y + r.h <= MAP - EDGE;
}

function clamped(r: Rect): Rect {
  return {
    ...r,
    x: Math.min(Math.max(r.x, EDGE), Math.max(EDGE, MAP - EDGE - r.w)),
    y: Math.min(Math.max(r.y, EDGE), Math.max(EDGE, MAP - EDGE - r.h)),
  };
}

function laidArrow(arrow: Arrow): LaidArrow {
  const dx = arrow.to.x - arrow.from.x;
  const dy = arrow.to.y - arrow.from.y;
  const length = Math.hypot(dx, dy);
  const ux = length === 0 ? 0 : dx / length;
  const uy = length === 0 ? 0 : dy / length;
  const head = Math.min(HEAD_LENGTH[arrow.kind], length * 0.6);
  const base = { x: arrow.to.x - ux * head, y: arrow.to.y - uy * head };
  const half = head * HEAD_HALF_WIDTH;
  return {
    arrow,
    shaftEnd: { x: round(base.x), y: round(base.y) },
    head: [
      { x: round(arrow.to.x), y: round(arrow.to.y) },
      { x: round(base.x - uy * half), y: round(base.y + ux * half) },
      { x: round(base.x + uy * half), y: round(base.y - ux * half) },
    ],
  };
}

interface Obstacles {
  discs: { x: number; y: number; r: number }[];
  shafts: { a: Point; b: Point; half: number }[];
  labels: Rect[];
}

/** How badly a rectangle collides: each kind of obstacle it touches adds to the score. 0 is clear. */
function collisions(r: Rect, o: Obstacles): number {
  let score = 0;
  for (const d of o.discs) {
    score += hitsDisc(r, d.x, d.y, d.r + CLEARANCE) ? 2 : 0;
  }
  for (const s of o.shafts) {
    score += hitsSegment(r, s.a, s.b, s.half) ? 3 : 0;
  }
  for (const l of o.labels) {
    score += overlaps(r, l, CLEARANCE) ? 3 : 0;
  }
  return score;
}

/** The first candidate that is in the map and touches nothing. Otherwise the least bad one, kept in the map. */
function firstFree(candidates: Rect[], o: Obstacles, lines: string[]): PlacedLabel {
  const free = candidates.find((c) => inBounds(c) && collisions(c, o) === 0);
  if (free !== undefined) {
    return { ...free, lines, clear: true };
  }
  const fitted = candidates.map(clamped);
  let best = fitted[0];
  let bestScore = Infinity;
  for (const c of fitted) {
    const score = collisions(c, o);
    if (score < bestScore) {
      best = c;
      bestScore = score;
    }
  }
  return { ...(best ?? { x: EDGE, y: EDGE, w: 0, h: 0 }), lines, clear: false };
}

/** Eight positions around a disc, at each gap: right, left, below, above, then the diagonals. */
function aroundDisc(cx: number, cy: number, r: number, w: number, h: number): Rect[] {
  return GAPS.flatMap((g) => {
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

/** Four corners inside a zone when the label fits, then above and below its left edge. */
function aroundZone(z: Zone, w: number, h: number): Rect[] {
  const inset = LABEL_PAD;
  const fits = w + 2 * inset <= z.w && h + 2 * inset <= z.h;
  const inside = fits
    ? [
        { x: z.x + inset, y: z.y + inset },
        { x: z.x + z.w - w - inset, y: z.y + inset },
        { x: z.x + inset, y: z.y + z.h - h - inset },
        { x: z.x + z.w - w - inset, y: z.y + z.h - h - inset },
      ]
    : [];
  return [
    ...inside,
    { x: z.x, y: z.y - h - CLEARANCE },
    { x: z.x, y: z.y + z.h + CLEARANCE },
    { x: z.x + z.w - w, y: z.y - h - CLEARANCE },
    { x: z.x + z.w - w, y: z.y + z.h + CLEARANCE },
  ].map((p) => ({ ...p, w, h }));
}

/**
 * Places every label by trying fixed positions in a fixed order and keeping the first that stays in the map and
 * touches no arrow, group or earlier label. Group labels go first, then zone labels.
 */
export function layout(diagram: TacticalDiagram): Layout {
  const arrows = diagram.arrows.map(laidArrow);
  const obstacles: Obstacles = {
    discs: diagram.groups.map((g) => ({ x: g.x, y: g.y, r: DISC_RADIUS[g.size] })),
    shafts: arrows.flatMap((a) => [
      { a: a.arrow.from, b: a.shaftEnd, half: STROKE[a.arrow.kind] / 2 + CLEARANCE },
      { a: a.head[0], b: a.head[1], half: CLEARANCE },
      { a: a.head[0], b: a.head[2], half: CLEARANCE },
      { a: a.head[1], b: a.head[2], half: CLEARANCE },
    ]),
    labels: [],
  };
  const groups = diagram.groups.map((group) => {
    const lines = wrap(group.label);
    const { w, h } = box(lines);
    const r = DISC_RADIUS[group.size];
    const label = firstFree(aroundDisc(group.x, group.y, r, w, h), obstacles, lines);
    obstacles.labels.push(label);
    return { group, r, label };
  });
  const zones = diagram.zones.map((zone) => {
    const lines = wrap(zone.label);
    const { w, h } = box(lines);
    const label = firstFree(aroundZone(zone, w, h), obstacles, lines);
    obstacles.labels.push(label);
    return { zone, label };
  });
  return { zones, arrows, groups };
}
