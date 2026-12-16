import { describe, expect, it } from "vitest";
import { formatDate, formatDuration, formatRange, groupByTeam, humanize } from "./format";

describe("formatDuration", () => {
  it("pads minutes and seconds", () => {
    expect(formatDuration(0)).toBe("00:00");
    expect(formatDuration(61)).toBe("01:01");
    expect(formatDuration(1325.4)).toBe("22:05");
  });

  it("keeps counting minutes past one hour", () => {
    expect(formatDuration(4500)).toBe("75:00");
  });

  it("never goes negative", () => {
    expect(formatDuration(-5)).toBe("00:00");
  });
});

describe("formatRange", () => {
  it("joins two times", () => {
    expect(formatRange(125, 165)).toBe("02:05 to 02:45");
  });
});

describe("formatDate", () => {
  it("shows the local date and minutes as written", () => {
    expect(formatDate("2026-12-01T10:05:09")).toBe("2026-12-01 10:05");
  });

  it("names a missing date", () => {
    expect(formatDate(null)).toBe("Unknown date");
  });
});

describe("humanize", () => {
  it("turns snake case into words", () => {
    expect(humanize("adeptus_mechanicus")).toBe("Adeptus Mechanicus");
    expect(humanize("orks")).toBe("Orks");
  });
});

describe("groupByTeam", () => {
  it("puts the team of the local player first", () => {
    const player = (id: string, team: string, isLocal: boolean) => ({
      id,
      team,
      role: "orks",
      is_local: isLocal,
      is_ai: false,
    });
    const teams = groupByTeam([
      player("a", "2", false),
      player("b", "1", true),
      player("c", "2", false),
    ]);
    expect(teams.map((t) => [t.team, t.players.map((p) => p.id)])).toEqual([
      ["1", ["b"]],
      ["2", ["a", "c"]],
    ]);
  });
});
