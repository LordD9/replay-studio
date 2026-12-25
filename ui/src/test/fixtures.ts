import type { MatchSummary } from "../api/generated/MatchSummary";
import type { MediaInfo } from "../api/generated/MediaInfo";
import type { MediaState } from "../api/generated/MediaState";
import type { StoredMatch } from "../api/generated/StoredMatch";
import type { TacticalDiagram } from "../api/generated/TacticalDiagram";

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
  progression: {
    kind: "milestones",
    built: [
      { t_s: 57.75, building: "chapel_barracks" },
      { t_s: 306.1875, building: "researchcenter" },
      { t_s: 414.9375, building: "sanctum" },
    ],
  },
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
  progression: null,
};

export const SVG_WITH_SCRIPT =
  '<svg viewBox="0 0 800 460" xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script><circle cx="10" cy="10" r="5"/></svg>';

export const TACTICAL: TacticalDiagram = {
  title: "Retreat from the matrix",
  zones: [{ label: "Enemy matrix", x: 60, y: 10, w: 30, h: 30 }],
  groups: [
    { side: "you", label: "Your army", x: 30, y: 60, size: "large" },
    { side: "ally", label: "Ally", x: 80, y: 80, size: "medium" },
    { side: "enemy", label: "Dreadnoughts", x: 70, y: 30, size: "medium" },
  ],
  arrows: [
    { side: "you", from: { x: 30, y: 60 }, to: { x: 10, y: 80 }, kind: "retreat" },
    { side: "ally", from: { x: 80, y: 80 }, to: { x: 50, y: 65 }, kind: "move" },
    { side: "enemy", from: { x: 70, y: 30 }, to: { x: 40, y: 55 }, kind: "attack" },
  ],
  notes: ["Fall back before the matrix fires."],
};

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
          annotations: [
            { shape: "arrow", from: { x: 10, y: 20 }, to: { x: 30, y: 40 }, label: "Retreat" },
            { shape: "circle", center: { x: 50, y: 50 }, radius: 8, label: null },
            {
              shape: "rect",
              top_left: { x: 60, y: 10 },
              bottom_right: { x: 90, y: 30 },
              label: "Relic",
            },
            { shape: "label", at: { x: 5, y: 90 }, text: "<b>not markup</b>" },
          ],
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
      diagrams: [
        { kind: "svg", title: "Opening positions", svg: SVG_WITH_SCRIPT },
        { kind: "tactical", ...TACTICAL },
      ],
    },
  ],
  media: [],
  pins: [],
};

/**
 * The shape of the +10 The Blinding Vale of `crates/wow/tests/fixtures/the-blinding-vale-10.txt.gz`: its group, its
 * two bosses and its timer. The log opens inside the key. The findings and the review are **synthetic**, written
 * by hand for #154 to give the key page every kind of marker. Real data: #155, #157, #161.
 */
export const WOW_KEY: MatchSummary = {
  game: "wow",
  id: "2026-08-19T20:00:50-584",
  started_at: "2026-08-19T20:00:50",
  duration_s: 2551.34,
  outcome: "loss",
  mode: "mythic_plus_10",
  map: "the_blinding_vale",
  players: [
    {
      id: "Player-1390-0D72A411",
      team: "party",
      role: "shaman_elemental",
      is_local: true,
      is_ai: false,
    },
    {
      id: "Player-0000-00000001",
      team: "party",
      role: "druid_balance",
      is_local: false,
      is_ai: false,
    },
    {
      id: "Player-0000-00000002",
      team: "party",
      role: "death_knight_blood",
      is_local: false,
      is_ai: false,
    },
    { id: "Player-0000-00000003", team: "party", role: "unknown", is_local: false, is_ai: false },
    {
      id: "Player-0000-00000004",
      team: "party",
      role: "priest_holy",
      is_local: false,
      is_ai: false,
    },
  ],
  markers: [
    {
      start_s: 230.379,
      end_s: 453.066,
      kind: "fight",
      importance: "high",
      label: "encounter 3201, killed",
    },
    {
      start_s: 301.2,
      end_s: 309.8,
      kind: "finding",
      importance: "high",
      label: "death by spell 1217354, 8.4 s lost",
    },
    {
      start_s: 540.5,
      end_s: 540.5,
      kind: "finding",
      importance: "medium",
      label: "missed interrupt on spell 1219482",
    },
    {
      start_s: 922.127,
      end_s: 1237.11,
      kind: "fight",
      importance: "high",
      label: "encounter 3202, killed",
    },
    {
      start_s: 1010.4,
      end_s: 1032.0,
      kind: "finding",
      importance: "low",
      label: "not casting in a fight, 21.6 s",
    },
  ],
};

/** The same key as the server stores it: `detail` is `wow::Run`, of which the page reads `log_start`. */
export const WOW_KEY_STORED: StoredMatch = {
  summary: WOW_KEY,
  detail: {
    level: 10,
    affixes: [162, 10, 9],
    log_start: { kind: "mid_key", unlogged_ms: 1_313_849 },
    ended: { kind: "completed", duration_ms: 2_551_340, in_time: false },
  },
  coaching: [
    {
      id: 7,
      created_at: "2026-08-20 09:00:00",
      summary: "Two deaths cost the timer. Interrupt the second boss's add.",
      chapters: [
        {
          start_s: 295,
          end_s: 320,
          title: "Death on the first boss",
          tone: "critical",
          note: "Step out of the circle before it lands.",
          annotations: [],
        },
        {
          start_s: 1000,
          end_s: 1040,
          title: "Idle between casts",
          tone: "warn",
          note: "Keep your rotation going while you move.",
          annotations: [],
        },
      ],
      diagrams: [],
    },
  ],
  media: [],
  pins: [],
};

export function recording(sha256: string, state: MediaState): MediaInfo {
  return {
    sha256,
    kind: "recording",
    state,
    size: 1000,
    duration_s: 1330,
    match_start_offset_s: 0,
    video: null,
    kept: null,
    thumbnails: [],
  };
}

/** The diagram review 15 gave for a fight in the middle of the map (#139): everything sits within x 39 to 65 and y 30 to 60. */
export const REVIEW_15: TacticalDiagram = {
  title: "Combat final : attaque du nœud central-nord et repli conseillé",
  zones: [
    { label: "HQ / nœud central-nord", x: 46.0, y: 40.0, w: 13.0, h: 14.0 },
    { label: "Approche nord", x: 39.0, y: 30.0, w: 14.0, h: 12.0 },
    { label: "Repli hors du nœud", x: 55.0, y: 51.0, w: 10.0, h: 9.0 },
  ],
  groups: [
    { side: "enemy", label: "Colonne adverse visible", x: 45.0, y: 38.0, size: "small" },
    { side: "you", label: "Défense SM au HQ", x: 52.0, y: 46.0, size: "small" },
    { side: "ally", label: "Alliés visibles au nord", x: 47.0, y: 33.0, size: "small" },
  ],
  arrows: [
    { side: "enemy", from: { x: 45.0, y: 38.0 }, to: { x: 51.0, y: 45.0 }, kind: "attack" },
    { side: "ally", from: { x: 47.0, y: 33.0 }, to: { x: 48.0, y: 39.0 }, kind: "move" },
    { side: "you", from: { x: 52.0, y: 46.0 }, to: { x: 58.0, y: 54.0 }, kind: "retreat" },
  ],
  notes: [
    "Attaque et positions d’après les frames ; le repli est la correction recommandée, pas un mouvement observé.",
    "Les points alliés au nord ne forment pas un renfort engagé au contact.",
    "Seul le commander devait se replier ; les Redemptors restaient groupés en écran sur l’approche.",
    "L’engagement devait être coordonné avec l’allié, pas accepté pièce par pièce.",
  ],
};

/** A Summoner's Rift game as the server's `lol` parser stores it. Synthetic: no real Riot ids. */
export const LOL_MATCH: MatchSummary = {
  game: "lol",
  id: "lol-20261224T170000-kayn",
  started_at: "2026-12-24T17:00:00",
  duration_s: 1800,
  outcome: "win",
  mode: "classic",
  map: "summoners_rift",
  players: [
    { id: "Saussette#UWU", team: "blue", role: "kayn", is_local: true, is_ai: false },
    { id: "Ally#EUW", team: "blue", role: "kaisa", is_local: false, is_ai: false },
    { id: "Ally2#EUW", team: "blue", role: "nunu_willump", is_local: false, is_ai: false },
    { id: "Foe#EUW", team: "red", role: "lee_sin", is_local: false, is_ai: false },
    { id: "Foe2#EUW", team: "red", role: "aurelion_sol", is_local: false, is_ai: false },
    { id: "Foe3#EUW", team: "red", role: "tahm_kench", is_local: false, is_ai: true },
  ],
  markers: [
    {
      start_s: 410,
      end_s: 430,
      kind: "finding",
      importance: "high",
      label: "Died to the enemy jungler",
    },
    { start_s: 505, end_s: 515, kind: "fight", importance: "medium", label: "Fire dragon secured" },
    {
      start_s: 594,
      end_s: 600,
      kind: "finding",
      importance: "medium",
      label: "Walked into an unwarded river bush while the enemy jungler was missing from the map",
    },
    {
      start_s: 1188,
      end_s: 1194,
      kind: "finding",
      importance: "high",
      label: "Started Baron with the enemy mid laner alive and close, which handed them the fight",
    },
    {
      start_s: 1435,
      end_s: 1445,
      kind: "fight",
      importance: "high",
      label: "Baron Nashor secured",
    },
  ],
};

export const LOL_MATCH_STORED: StoredMatch = {
  summary: LOL_MATCH,
  detail: {
    players: LOL_MATCH.players.map((p) => ({ champion_slug: p.role, team: p.team })),
    kpis: {
      kills: 8,
      deaths: 3,
      assists: 7,
      kda_ratio: 5,
      creep_score: 180,
      cs_per_min: 6,
      cs_at_10: 62,
      cs_at_15: 95,
      cs_at_20: null,
      ward_score: 22.5,
      kill_participation: 0.62,
      phase_deaths: { early: 1, mid: 1, late: 1 },
      dragons_killed: 2,
      heralds_killed: 1,
      horde_killed: 3,
      barons_killed: 1,
      turrets_killed: 2,
      item_timings: [
        { t_s: 612, item_id: 6692, display_name: "Eclipse", price: 2900 },
        { t_s: 1088, item_id: 3071, display_name: "Black Cleaver", price: 3000 },
        { t_s: 1490, item_id: 3814, display_name: "Edge of Night", price: 2800 },
      ],
    },
  },
  coaching: [],
  media: [],
  pins: [],
};
