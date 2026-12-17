import { describe, expect, it } from "vitest";
import type { MatchSummary } from "./api/generated/MatchSummary";
import { shown, sortedBy, viewFrom, withView } from "./listing";
import { LOSS, WIN } from "./test/fixtures";

const UNFINISHED: MatchSummary = {
  ...LOSS,
  id: "S3",
  started_at: null,
  outcome: "incomplete",
  duration_s: 40,
};
const LONG_WIN: MatchSummary = {
  ...WIN,
  id: "S4",
  started_at: "2026-11-20T18:00:00",
  duration_s: 2400,
  markers: [],
};
const ALL = [LOSS, WIN, UNFINISHED, LONG_WIN];
const ids = (matches: MatchSummary[]) => matches.map((m) => m.id);

describe("match list view", () => {
  it("reads the address, and falls back to the newest first for anything else", () => {
    expect(viewFrom(new URLSearchParams("result=loss&sort=duration&order=asc"))).toEqual({
      outcome: "loss",
      sort: "duration",
      order: "asc",
    });
    expect(viewFrom(new URLSearchParams("result=draw&sort=map&order=up"))).toEqual({
      outcome: null,
      sort: "date",
      order: "desc",
    });
  });

  it("writes only what differs from the default, and keeps the other parameters", () => {
    const params = new URLSearchParams("game=dow4&sort=fights");
    expect(withView(params, { outcome: "win", sort: "date", order: "desc" }).toString()).toBe(
      "game=dow4&result=win",
    );
  });

  it("flips the order of the sorted column, and sorts another one from the top", () => {
    const byDate = viewFrom(new URLSearchParams());
    expect(sortedBy(byDate, "date")).toEqual({ outcome: null, sort: "date", order: "asc" });
    expect(sortedBy(byDate, "duration")).toEqual({
      outcome: null,
      sort: "duration",
      order: "desc",
    });
  });

  it("sorts by date, duration or fights, an unfinished match last", () => {
    expect(ids(shown(ALL, { outcome: null, sort: "date", order: "desc" }))).toEqual([
      "S2",
      "S1",
      "S4",
      "S3",
    ]);
    expect(ids(shown(ALL, { outcome: null, sort: "duration", order: "desc" }))).toEqual([
      "S4",
      "S1",
      "S2",
      "S3",
    ]);
    expect(ids(shown(ALL, { outcome: null, sort: "fights", order: "desc" }))).toEqual([
      "S1",
      "S2",
      "S4",
      "S3",
    ]);
  });

  it("keeps one result only", () => {
    expect(ids(shown(ALL, { outcome: "win", sort: "date", order: "desc" }))).toEqual(["S1", "S4"]);
  });
});
