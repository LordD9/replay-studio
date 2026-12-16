import type { MatchSummary } from "../api/generated/MatchSummary";
import type { StoredMatch } from "../api/generated/StoredMatch";

export const WIN: MatchSummary = {
  game: "dow4",
  id: "S1",
  started_at: "2026-12-01T10:05:09",
  duration_s: 1325,
  outcome: "win",
  mode: "annihilation",
  map: "Tarsis Ultra",
  players: [
    { id: "u-local", team: "1", role: "space_marines", is_local: true, is_ai: false },
    { id: "u-ally", team: "1", role: "necrons", is_local: false, is_ai: true },
    { id: "u-foe", team: "2", role: "orks", is_local: false, is_ai: false },
  ],
  markers: [
    { start_s: 300, end_s: 360, kind: "fight", importance: "low", label: "Skirmish at the relic" },
    { start_s: 900, end_s: 1010, kind: "fight", importance: "high", label: "Decisive clash" },
  ],
};

export const LOSS: MatchSummary = {
  game: "dow4",
  id: "S2",
  started_at: "2026-12-02T21:30:00",
  duration_s: 61,
  outcome: "loss",
  mode: null,
  map: null,
  players: [{ id: "u-local", team: "1", role: "orks", is_local: true, is_ai: false }],
  markers: [],
};

export const SVG_WITH_SCRIPT =
  '<svg viewBox="0 0 800 460" xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script><circle cx="10" cy="10" r="5"/></svg>';

export const REVIEWED: StoredMatch = {
  summary: WIN,
  detail: { session_id: "S1" },
  coaching: [
    {
      id: 1,
      created_at: "2026-12-03 08:00:00",
      summary: "First review.",
      chapters: [],
      diagrams: [],
    },
    {
      id: 2,
      created_at: "2026-12-04 09:30:00",
      summary: "You won the late fights but lost the early map control.",
      chapters: [
        {
          start_s: 125,
          end_s: 165,
          title: "Overextended on the relic",
          tone: "warn",
          note: "Pull back after the first trade.",
          annotations: [],
        },
        {
          start_s: 900,
          end_s: 1010,
          title: "Clean engage",
          tone: "good",
          note: "Focus fire decided it.",
          annotations: [],
        },
      ],
      diagrams: [{ title: "Opening positions", svg: SVG_WITH_SCRIPT }],
    },
  ],
  media: [],
};
