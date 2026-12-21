import { describe, expect, it } from "vitest";
import type { Arrow } from "./api/generated/Arrow";
import type { Group } from "./api/generated/Group";
import type { TacticalDiagram } from "./api/generated/TacticalDiagram";
import { type Point, type Rect, layout, wrap } from "./diagram";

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

/** Points along a segment, dense enough that none can step over a label box. */
function along(a: Point, b: Point): Point[] {
  return Array.from({ length: 401 }, (_, i) => ({
    x: a.x + ((b.x - a.x) * i) / 400,
    y: a.y + ((b.y - a.y) * i) / 400,
  }));
}

const inside = (r: Rect, p: Point) =>
  p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h;

describe("wrap", () => {
  it("breaks a label at spaces into lines of at most 14 characters", () => {
    expect(wrap("Heavy Dreadnought squad Alpha")).toEqual(["Heavy", "Dreadnought", "squad Alpha"]);
  });

  it("cuts a word longer than a line", () => {
    expect(wrap("Supercalifragilistic")).toEqual(["Supercalifragi", "listic"]);
  });
});

describe("layout", () => {
  it("puts a label beside its group, to the right first", () => {
    const [placed] = layout(diagram([group("Army", 50, 50)])).groups;

    expect(placed?.label.x).toBeCloseTo(54.2, 5);
    expect(placed?.label.y).toBeCloseTo(47.3, 5);
    expect(placed?.label.lines).toEqual(["Army"]);
    expect(placed?.label.clear).toBe(true);
  });

  it("moves a label that the first free position would have laid across an arrow", () => {
    const from = { x: 53, y: 50 };
    const to = { x: 90, y: 50 };
    const [placed] = layout(diagram([group("Army", 50, 50)], [arrow(from, to)])).groups;

    expect(placed?.label.x).toBeCloseTo(37.28, 5);
    expect(placed?.label.y).toBeCloseTo(47.3, 5);
    expect(placed?.label.clear).toBe(true);
    expect(along(from, to).some((p) => (placed ? inside(placed.label, p) : true))).toBe(false);
  });

  it("keeps a label inside the map when its group sits on the edge", () => {
    const edges: [number, number][] = [
      [99, 50],
      [1, 50],
      [50, 1],
      [50, 99],
      [99, 99],
      [0, 0],
    ];
    for (const [x, y] of edges) {
      const [placed] = layout(diagram([group("Dreadnought squad", x, y)])).groups;
      const label = placed?.label;
      expect(label?.x).toBeGreaterThanOrEqual(0);
      expect(label?.y).toBeGreaterThanOrEqual(0);
      expect((label?.x ?? 0) + (label?.w ?? 0)).toBeLessThanOrEqual(100);
      expect((label?.y ?? 0) + (label?.h ?? 0)).toBeLessThanOrEqual(100);
    }
  });

  it("never lets two labels overlap", () => {
    const { groups } = layout(
      diagram([group("Alpha squad", 50, 50), group("Bravo squad", 52, 51)]),
    );
    const [a, b] = groups.map((g) => g.label);

    const apart =
      (a?.x ?? 0) + (a?.w ?? 0) <= (b?.x ?? 0) ||
      (b?.x ?? 0) + (b?.w ?? 0) <= (a?.x ?? 0) ||
      (a?.y ?? 0) + (a?.h ?? 0) <= (b?.y ?? 0) ||
      (b?.y ?? 0) + (b?.h ?? 0) <= (a?.y ?? 0);
    expect(apart).toBe(true);
    expect(groups.every((g) => g.label.clear)).toBe(true);
  });

  it("places a zone label inside its zone when it fits, and outside when it does not", () => {
    const big = layout({
      ...diagram([group("Army", 10, 90)]),
      zones: [{ label: "Matrix", x: 60, y: 10, w: 30, h: 30 }],
    }).zones[0];
    const small = layout({
      ...diagram([group("Army", 10, 90)]),
      zones: [{ label: "Enemy matrix", x: 60, y: 30, w: 8, h: 4 }],
    }).zones[0];

    expect(big?.label.x).toBeCloseTo(60.9, 5);
    expect(big?.label.y).toBeCloseTo(10.9, 5);
    expect(small?.label.y).toBeLessThan(30);
    expect(small?.label.clear).toBe(true);
  });

  it("ends the shaft at the base of the head, on the arrow's own line", () => {
    const [laid] = layout(
      diagram([group("A", 5, 5)], [arrow({ x: 10, y: 10 }, { x: 40, y: 10 })]),
    ).arrows;

    expect(laid?.shaftEnd).toEqual({ x: 37, y: 10 });
    expect(laid?.head).toEqual([
      { x: 40, y: 10 },
      { x: 37, y: 11.35 },
      { x: 37, y: 8.65 },
    ]);
  });

  it("flags a label that no position can place without a collision, and still keeps it in the map", () => {
    const crowd = Array.from({ length: 16 }, (_, i) =>
      group("Crowded squad name", 10 + (i % 4) * 25, 10 + Math.floor(i / 4) * 25),
    );
    const { groups } = layout(
      diagram(
        crowd,
        crowd.map((g, i) => arrow(g, crowd[(i + 5) % 16] ?? g)),
      ),
    );

    for (const { label } of groups) {
      expect(label.x).toBeGreaterThanOrEqual(0);
      expect(label.x + label.w).toBeLessThanOrEqual(100);
      expect(label.y).toBeGreaterThanOrEqual(0);
      expect(label.y + label.h).toBeLessThanOrEqual(100);
    }
    expect(groups.filter((g) => g.label.clear).length).toBeLessThan(16);
  });
});
