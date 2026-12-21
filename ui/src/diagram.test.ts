import { describe, expect, it } from "vitest";
import type { Arrow } from "./api/generated/Arrow";
import type { Group } from "./api/generated/Group";
import type { TacticalDiagram } from "./api/generated/TacticalDiagram";
import {
  FONT_PX,
  type Frame,
  type PlacedLabel,
  type Point,
  type Rect,
  frameOf,
  laidArrow,
  layout,
  wrap,
} from "./diagram";
import { REVIEW_15 } from "./test/fixtures";

const diagram = (groups: Group[], arrows: Arrow[] = []): TacticalDiagram => ({
  title: "Fight",
  zones: [],
  groups,
  arrows,
  notes: [],
});

const group = (label: string, x: number, y: number): Group => ({
  side: "you",
  label,
  x,
  y,
  size: "medium",
});

const arrow = (from: Point, to: Point, kind: Arrow["kind"] = "move"): Arrow => ({
  side: "you",
  from,
  to,
  kind,
});

/** 40 map units over 400 px: a pixel is a tenth of a unit. */
const FRAME: Frame = { x: 30, y: 30, size: 40 };
const VIEW = { frame: FRAME, widthPx: 400 };

/** Points along a segment, dense enough that none can step over a label box. */
function along(a: Point, b: Point): Point[] {
  return Array.from({ length: 401 }, (_, i) => ({
    x: a.x + ((b.x - a.x) * i) / 400,
    y: a.y + ((b.y - a.y) * i) / 400,
  }));
}

const inside = (r: Rect, p: Point) =>
  p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h;

const apart = (a: Rect, b: Rect) =>
  a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;

describe("wrap", () => {
  it("breaks a label at spaces into lines of at most 14 characters", () => {
    expect(wrap("Heavy Dreadnought squad Alpha")).toEqual(["Heavy", "Dreadnought", "squad Alpha"]);
  });

  it("cuts a word longer than a line", () => {
    expect(wrap("Supercalifragilistic")).toEqual(["Supercalifragi", "listic"]);
  });
});

describe("frameOf", () => {
  it("frames the area review 15 used, with a margin, as a square", () => {
    expect(frameOf(REVIEW_15)).toEqual({ x: 32.5, y: 25.5, size: 39 });
  });

  it("never goes below 30 % of the map, around the middle of what is drawn", () => {
    expect(frameOf(diagram([group("Alone", 50, 50)]))).toEqual({ x: 35, y: 35, size: 30 });
    expect(frameOf(diagram([group("A", 48, 50), group("B", 52, 51)]))).toEqual({
      x: 35,
      y: 35.5,
      size: 30,
    });
  });

  it("slides back into the map when what is drawn sits on an edge", () => {
    expect(frameOf(diagram([group("Corner", 2, 3)]))).toEqual({ x: 0, y: 0, size: 30 });
    expect(frameOf(diagram([group("Corner", 99, 98)]))).toEqual({ x: 70, y: 70, size: 30 });
  });

  it("is square on the longer side of a wide diagram", () => {
    const wide = diagram(
      [group("West", 20, 40), group("East", 80, 50)],
      [arrow({ x: 20, y: 40 }, { x: 80, y: 50 })],
    );

    expect(frameOf(wide)).toEqual({ x: 11, y: 6, size: 78 });
  });

  it("shows the whole map when the diagram spans it", () => {
    expect(frameOf(diagram([group("NW", 5, 5), group("SE", 95, 90)]))).toEqual({
      x: 0,
      y: 0,
      size: 100,
    });
  });

  it("counts a zone's whole rectangle, not only its corner", () => {
    const zoned: TacticalDiagram = {
      ...diagram([group("Army", 50, 50)]),
      zones: [{ label: "Base", x: 50, y: 50, w: 40, h: 10 }],
    };

    expect(frameOf(zoned)).toEqual({ x: 44, y: 29, size: 52 });
  });
});

describe("layout", () => {
  it("puts a label beside its group, to the right first", () => {
    const [placed] = layout(diagram([group("Army", 50, 50)]), VIEW).groups;

    expect(placed?.label.x).toBeCloseTo(51.3, 5);
    expect(placed?.label.y).toBeCloseTo(48.85, 5);
    expect(placed?.label.lines).toEqual(["Army"]);
    expect(placed?.label.clear).toBe(true);
  });

  it("moves a label that the first free position would have laid across an arrow", () => {
    const from = { x: 52, y: 50 };
    const to = { x: 68, y: 50 };
    const [placed] = layout(diagram([group("Army", 50, 50)], [arrow(from, to)]), VIEW).groups;

    expect(placed?.label.x).toBeCloseTo(45.02, 5);
    expect(placed?.label.y).toBeCloseTo(48.85, 5);
    expect(placed?.label.clear).toBe(true);
    expect(along(from, to).some((p) => (placed ? inside(placed.label, p) : true))).toBe(false);
  });

  it("keeps a label inside the frame when its group sits on the edge", () => {
    const edges: [number, number][] = [
      [69, 50],
      [31, 50],
      [50, 31],
      [50, 69],
      [69, 69],
      [30, 30],
    ];
    for (const [x, y] of edges) {
      const label = layout(diagram([group("Dreadnought squad", x, y)]), VIEW).groups[0]?.label;
      expect(label?.x).toBeGreaterThanOrEqual(30);
      expect(label?.y).toBeGreaterThanOrEqual(30);
      expect((label?.x ?? 0) + (label?.w ?? 0)).toBeLessThanOrEqual(70);
      expect((label?.y ?? 0) + (label?.h ?? 0)).toBeLessThanOrEqual(70);
    }
  });

  it("never lets two labels overlap", () => {
    const { groups } = layout(
      diagram([group("Alpha squad", 50, 50), group("Bravo squad", 52, 51)]),
      VIEW,
    );
    const [a, b] = groups.map((g) => g.label);

    expect(a && b && apart(a, b)).toBe(true);
    expect(groups.every((g) => g.label.clear)).toBe(true);
  });

  it("places a zone label inside its zone when it fits, and outside when it does not", () => {
    const big = layout(
      {
        ...diagram([group("Army", 31, 69)]),
        zones: [{ label: "Matrix", x: 40, y: 32, w: 28, h: 20 }],
      },
      VIEW,
    ).zones[0];
    const small = layout(
      {
        ...diagram([group("Army", 31, 69)]),
        zones: [{ label: "Enemy matrix", x: 50, y: 50, w: 4, h: 2 }],
      },
      VIEW,
    ).zones[0];

    expect(big?.label.x).toBeCloseTo(40.4, 5);
    expect(big?.label.y).toBeCloseTo(32.4, 5);
    expect(small?.label.y).toBeLessThan(50);
    expect(small?.label.clear).toBe(true);
  });

  it("lays zone labels before group labels, so a group label gives way to a zone's", () => {
    const crowded: TacticalDiagram = {
      ...diagram([group("Army", 50, 40)]),
      zones: [{ label: "Base", x: 50.9, y: 38.45, w: 10, h: 6 }],
    };

    const { zones, groups } = layout(crowded, VIEW);

    expect(zones[0]?.label.x).toBeCloseTo(51.3, 5);
    expect(zones[0]?.label.y).toBeCloseTo(38.85, 5);
    expect(zones[0]?.label.clear).toBe(true);
    expect(groups[0]?.label.clear).toBe(true);
    expect(groups[0] && zones[0] && apart(groups[0].label, zones[0].label)).toBe(true);
  });

  it("flags a label that no position can place without a collision, and still keeps it in the frame", () => {
    const crowd = Array.from({ length: 16 }, (_, i) =>
      group("Crowded squad name", 32 + (i % 4) * 12, 32 + Math.floor(i / 4) * 12),
    );
    const { groups } = layout(
      diagram(
        crowd,
        crowd.map((g, i) => arrow(g, crowd[(i + 5) % 16] ?? g)),
      ),
      VIEW,
    );

    for (const { label } of groups) {
      expect(label.x).toBeGreaterThanOrEqual(30);
      expect(label.x + label.w).toBeLessThanOrEqual(70);
      expect(label.y).toBeGreaterThanOrEqual(30);
      expect(label.y + label.h).toBeLessThanOrEqual(70);
    }
    expect(groups.filter((g) => g.label.clear).length).toBeLessThan(16);
  });
});

describe("arrows", () => {
  const across = (kind: Arrow["kind"]) =>
    laidArrow(arrow({ x: 0, y: 0 }, { x: 100, y: 0 }, kind), 1);

  it("draws a move thin and solid with a small head", () => {
    const move = across("move");

    expect(move.stroke).toBe(1.5);
    expect(move.dash).toEqual([]);
    expect(move.shaftEnd).toEqual({ x: 93, y: 0 });
    expect(move.head).toEqual([
      { x: 100, y: 0 },
      { x: 93, y: 3 },
      { x: 93, y: -3 },
    ]);
  });

  it("draws a retreat dashed", () => {
    const retreat = across("retreat");

    expect(retreat.stroke).toBe(2);
    expect(retreat.dash).toEqual([6, 4]);
    expect(retreat.shaftEnd).toEqual({ x: 91, y: 0 });
  });

  it("draws an attack thick with a large head", () => {
    const attack = across("attack");

    expect(attack.stroke).toBe(4);
    expect(attack.dash).toEqual([]);
    expect(attack.shaftEnd).toEqual({ x: 83, y: 0 });
    expect(attack.head).toEqual([
      { x: 100, y: 0 },
      { x: 83, y: 7.5 },
      { x: 83, y: -7.5 },
    ]);
  });

  it("scales the shaft's thickness and head with the unit, so they keep their size on screen", () => {
    const move = laidArrow(arrow({ x: 10, y: 10 }, { x: 40, y: 10 }), 0.1);

    expect(move.stroke).toBe(0.15);
    expect(move.shaftEnd).toEqual({ x: 39.3, y: 10 });
    expect(move.head).toEqual([
      { x: 40, y: 10 },
      { x: 39.3, y: 10.3 },
      { x: 39.3, y: 9.7 },
    ]);
  });
});

describe("review 15 framed", () => {
  const frame = frameOf(REVIEW_15);
  const labelsOf = (widthPx: number): PlacedLabel[] => {
    const laid = layout(REVIEW_15, { frame, widthPx });
    return [...laid.zones.map((z) => z.label), ...laid.groups.map((g) => g.label)];
  };

  it.each([340, 370, 400, 640])("keeps every label apart from the others at %i px", (widthPx) => {
    const labels = labelsOf(widthPx);

    expect(labels).toHaveLength(6);
    for (const [i, a] of labels.entries()) {
      for (const b of labels.slice(i + 1)) {
        expect(apart(a, b), `${a.lines.join(" ")} / ${b.lines.join(" ")}`).toBe(true);
      }
    }
    expect(labels.every((l) => l.clear)).toBe(true);
  });

  it.each([340, 370, 400, 640])("keeps every label off every group's disc at %i px", (widthPx) => {
    const laid = layout(REVIEW_15, { frame, widthPx });
    const labels = [...laid.zones.map((z) => z.label), ...laid.groups.map((g) => g.label)];

    for (const { group, r } of laid.groups) {
      for (const label of labels) {
        const nx = Math.min(Math.max(group.x, label.x), label.x + label.w);
        const ny = Math.min(Math.max(group.y, label.y), label.y + label.h);
        const distance = Math.hypot(nx - group.x, ny - group.y);
        expect(distance, `${label.lines.join(" ")} on ${group.label}`).toBeGreaterThanOrEqual(r);
      }
    }
  });

  it.each([340, 400])("keeps every label inside the frame at %i px", (widthPx) => {
    for (const label of labelsOf(widthPx)) {
      expect(label.x).toBeGreaterThanOrEqual(frame.x);
      expect(label.y).toBeGreaterThanOrEqual(frame.y);
      expect(label.x + label.w).toBeLessThanOrEqual(frame.x + frame.size);
      expect(label.y + label.h).toBeLessThanOrEqual(frame.y + frame.size);
    }
  });

  it.each([340, 400, 640])(
    "writes every label at %i px as large as the small text, 12 px",
    (widthPx) => {
      for (const label of labelsOf(widthPx)) {
        expect((label.font * widthPx) / frame.size).toBeCloseTo(FONT_PX, 1);
      }
    },
  );
});
