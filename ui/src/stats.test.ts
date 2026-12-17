import { describe, expect, it } from "vitest";
import type { MatchSummary } from "./api/generated/MatchSummary";
import { matchStats } from "./stats";
import { LOSS, WIN } from "./test/fixtures";

const INCOMPLETE: MatchSummary = { ...LOSS, id: "S3", outcome: "incomplete", duration_s: 40 };
const NECRON_WIN: MatchSummary = {
  ...WIN,
  id: "S4",
  duration_s: 1000,
  players: [{ id: "u-local", team: "1", role: "necrons", is_local: true, is_ai: false }],
};

describe("matchStats", () => {
  it("counts finished matches only for the record, the rate and the average", () => {
    expect(matchStats([WIN, LOSS, INCOMPLETE, NECRON_WIN])).toEqual({
      wins: 2,
      losses: 1,
      winRate: 2 / 3,
      averageDurationS: (1325 + 61 + 1000) / 3,
      topFaction: { game: "dow4", role: "orks", count: 2 },
    });
  });

  it("picks the faction played most, the most recent one on a tie", () => {
    expect(matchStats([NECRON_WIN, WIN, { ...NECRON_WIN, id: "S5" }]).topFaction).toEqual({
      game: "dow4",
      role: "necrons",
      count: 2,
    });
    expect(matchStats([LOSS, WIN]).topFaction?.role).toBe("orks");
  });

  it("has nothing to say before the first finished match", () => {
    expect(matchStats([INCOMPLETE])).toEqual({
      wins: 0,
      losses: 0,
      winRate: null,
      averageDurationS: null,
      topFaction: { game: "dow4", role: "orks", count: 1 },
    });
  });
});
