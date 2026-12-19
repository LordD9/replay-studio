import { describe, expect, it } from "vitest";
import {
  formatBytes,
  formatDateTime,
  formatCount,
  formatDay,
  formatDuration,
  formatPercent,
  formatSavedAt,
  formatTime,
  groupByTeam,
  humanize,
} from "./format";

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

describe("formatBytes", () => {
  it("counts in decimal units, like the quota setting", () => {
    expect(formatBytes(1_500_000_000, "en")).toBe("1.5 GB");
    expect(formatBytes(250_000_000, "en")).toBe("250 MB");
    expect(formatBytes(12_345, "en")).toBe("12.3 kB");
    expect(formatBytes(0, "en")).toBe("0 byte");
    expect(formatBytes(1_500_000_000, "fr")).toBe("1,5\u202fGo");
  });
});

describe("formatDateTime", () => {
  it("shows the local date and minutes as written, in the reader's language", () => {
    expect(formatDateTime("2026-12-01T10:05:09", "en")).toBe("Dec 1, 2026, 10:05 AM");
    expect(formatDateTime("2026-12-01T10:05:09", "fr")).toBe("1 déc. 2026, 10:05");
  });

  it("splits the day and the clock for the match list", () => {
    expect(formatDay("2026-12-16T21:42:10", "fr")).toBe("16 déc. 2026");
    expect(formatTime("2026-12-16T21:42:10", "en")).toBe("9:42 PM");
    expect(formatTime("2026-12-16T21:42:10", "fr")).toBe("21:42");
  });
});

describe("formatSavedAt", () => {
  it("reads the UTC save time and shows it in the given zone", () => {
    expect(formatSavedAt("2026-12-04 09:30:00", "fr", "Europe/Paris")).toBe("4 déc. 2026, 10:30");
  });
});

describe("formatCount", () => {
  it("groups thousands with the language's separator", () => {
    expect(formatCount(52_300, "en")).toBe("52,300");
    expect(formatCount(52_300, "fr")).toBe("52\u202f300");
  });
});

describe("formatPercent", () => {
  it("rounds to a whole percent with the language's spacing", () => {
    expect(formatPercent(2 / 3, "en")).toBe("67%");
    expect(formatPercent(2 / 3, "fr")).toBe("67\u00a0%");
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
