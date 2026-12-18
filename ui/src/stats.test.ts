import { describe, expect, it } from "vitest";
import type { MatchSummary } from "./api/generated/MatchSummary";
import { latestFinishedAt, matchStats } from "./stats";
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

  it("adds only matches finished after the starting record without double-counting", () => {
    const olderWin: MatchSummary = { ...WIN, id: "O1", started_at: "2026-12-10T10:00:00" };
    const cutoffLoss: MatchSummary = { ...LOSS, id: "O2", started_at: "2026-12-14T18:00:00" };
    const newerWin: MatchSummary = { ...WIN, id: "N1", started_at: "2026-12-18T12:00:00" };
    const newerLoss: MatchSummary = { ...LOSS, id: "N2", started_at: "2026-12-18T13:00:00" };
    const newerIncomplete: MatchSummary = {
      ...INCOMPLETE,
      id: "N3",
      started_at: "2026-12-18T14:00:00",
    };

    expect(latestFinishedAt([newerIncomplete, newerLoss, newerWin, cutoffLoss, olderWin])).toBe(
      "2026-12-18T13:00:00",
    );

    expect(
      matchStats([newerIncomplete, newerLoss, newerWin, cutoffLoss, olderWin], {
        wins: 10,
        losses: 15,
        since: "2026-12-14T18:00:00",
      }),
    ).toMatchObject({
      wins: 11,
      losses: 16,
      winRate: 11 / 27,
    });
  });
});
