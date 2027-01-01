import type { Page, Route } from "@playwright/test";
import type { Accent } from "../src/api/generated/Accent";
import type { Theme } from "../src/api/generated/Theme";
import type { AuthState } from "../src/api/generated/AuthState";
import type { Device } from "../src/api/generated/Device";
import type { MatchSummary } from "../src/api/generated/MatchSummary";
import type { Processing } from "../src/api/generated/Processing";
import type { Reception } from "../src/api/generated/Reception";
import type { Game } from "../src/api/generated/Game";
import type { GlobalStorageReport } from "../src/api/generated/GlobalStorageReport";
import type { StorageReport } from "../src/api/generated/StorageReport";
import type { StoredMatch } from "../src/api/generated/StoredMatch";
import {
  LOL_MATCH,
  LOL_MATCH_STORED,
  LOSS,
  recording,
  REVIEWED,
  WIN,
  WOW_KEY,
  WOW_KEY_STORED,
} from "../src/test/fixtures";

export const LOGGED_IN: AuthState = {
  state: "logged_in",
  account: { id: 1, username: "taurine", role: "admin", created_at: "2026-12-01 09:00:00" },
};

const LONG_NAMES: MatchSummary = {
  ...WIN,
  id: "S3",
  started_at: "2026-12-03T18:12:00",
  outcome: "incomplete",
  // DoW4 sends scenario ids as one unbroken string.
  map: "HIGHLANDS_PRISMSITE_DOMINATION_3V3",
  players: [
    { id: "u-local", team: "1", role: "adeptus_mechanicus", is_local: true, is_ai: false },
    { id: "u-a", team: "1", role: "space_marines", is_local: false, is_ai: false },
    { id: "u-b", team: "1", role: "necrons", is_local: false, is_ai: true },
    { id: "u-c", team: "2", role: "orks", is_local: false, is_ai: false },
    { id: "u-d", team: "2", role: "adeptus_mechanicus", is_local: false, is_ai: false },
    { id: "u-e", team: "2", role: "orks", is_local: false, is_ai: true },
  ],
};

const MATCHES = [WIN, LOSS, LONG_NAMES];

const MATCH: StoredMatch = {
  ...REVIEWED,
  // DoW4 names the map by its scenario id: one word as wide as a phone.
  summary: { ...REVIEWED.summary, map: "HIGHLANDS_PRISMSITE_DOMINATION_3V3" },
  media: [recording("a".repeat(64), { stage: "compressed" })],
};

/** The Blinding Vale key of the fixtures, with a recording: its player, timeline and review show. */
const WOW_MATCH: StoredMatch = {
  ...WOW_KEY_STORED,
  media: [recording("b".repeat(64), { stage: "compressed" })],
};

const DEVICES: Device[] = [
  {
    id: 3,
    name: "PC de Taurine",
    created_at: "2026-12-01 09:00:00",
    last_used_at: "2026-12-16 21:30:00",
    revoked_at: null,
  },
  {
    id: 1,
    name: "Old laptop",
    created_at: "2026-11-01 08:00:00",
    last_used_at: "2026-11-02 08:00:00",
    revoked_at: "2026-11-20 12:00:00",
  },
];

const STORAGE: StorageReport[] = [
  {
    game: "dow4",
    policy: {
      full_days: 7,
      spans_days: 90,
      spans_importance: "medium",
      late_importance: null,
      quota_bytes: 50e9,
    },
    usage_bytes: 12_400_000_000,
    next_pass: [
      {
        sha256: "aa",
        match_id: "S1",
        action: "thin",
        reason: { rule: "age", days: 8 },
        frees_bytes: 700_000_000,
      },
    ],
    frees_bytes: 700_000_000,
    over_quota: false,
    uploaded_bytes: 20_000_000_000,
    recordings_bytes: 8_000_000_000,
  },
];

const GLOBAL_STORAGE: GlobalStorageReport = {
  policy: { quota_bytes: 100e9 },
  usage_bytes: 12_400_000_000,
  frees_bytes: 0,
  over_quota: false,
};

const RECEPTIONS: Reception[] = [
  {
    sha256: "a".repeat(64),
    game: "dow4",
    match_ids: ["S1", "S2", "S3"],
    device: "PC de Taurine",
    size: 13_318_858_635,
    received: 1_200_000_000,
    rate_bps: 187_500,
    started_at: 1_797_550_000,
    last_chunk_at: 1_797_550_400,
    finished_at: null,
    state: { state: "receiving", idle_s: 150, stalled: true },
  },
];

const PROCESSING: Processing = {
  waiting_for_game: false,
  running: {
    sha256: "c".repeat(64),
    game: "dow4",
    match_id: "S2",
    step: "compress",
    started_at: 1_797_550_000,
    progress: 0.42,
  },
  queue: [
    {
      sha256: "d".repeat(64),
      game: "dow4",
      match_id: "S3",
      step: "cut",
      failure: "ffmpeg not found at `ffmpeg`",
    },
  ],
};

const fulfil = (route: Route, body: unknown, status = 200) =>
  route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });

/** Answers every call the browser UI makes with the same data the unit tests use. */
export async function mockApi(
  page: Page,
  auth: AuthState = LOGGED_IN,
  games: readonly Game[] = ["dow4"],
  accents: Partial<Record<Game, Accent>> = {},
  theme: Theme = "glass",
): Promise<void> {
  let preferences = {
    language: "en",
    minimap: null,
    minimap_colours: null,
    games,
    accents,
    theme,
  };
  await page.route(/\/api\/v1\//, (route) => {
    const url = new URL(route.request().url());
    const path = url.pathname;
    const method = route.request().method();
    if (path === "/api/v1/preferences" && method === "PUT") {
      preferences = route.request().postDataJSON() as typeof preferences;
      return fulfil(route, preferences);
    }
    if (method !== "GET") {
      return route.fulfill({ status: 204 });
    }
    if (path === "/api/v1/auth/state") return fulfil(route, auth);
    if (path === "/api/v1/preferences") return fulfil(route, preferences);
    if (path === "/api/v1/record-baselines") return fulfil(route, {});
    if (path === "/api/v1/matches") {
      const game = url.searchParams.get("game");
      return fulfil(route, game === "wow" ? [WOW_KEY] : game === "lol" ? [LOL_MATCH] : MATCHES);
    }
    if (path.startsWith("/api/v1/matches/wow/")) return fulfil(route, WOW_MATCH);
    if (path.startsWith("/api/v1/matches/lol/")) return fulfil(route, LOL_MATCH_STORED);
    if (path.startsWith("/api/v1/matches/")) return fulfil(route, MATCH);
    if (path === "/api/v1/auth/devices") return fulfil(route, DEVICES);
    if (path === "/api/v1/storage") return fulfil(route, STORAGE);
    if (path === "/api/v1/storage/global") return fulfil(route, GLOBAL_STORAGE);
    if (path === "/api/v1/media/receptions") return fulfil(route, RECEPTIONS);
    if (path === "/api/v1/media/processing") return fulfil(route, PROCESSING);
    if (path.endsWith("/content")) return route.fulfill({ status: 404 });
    return fulfil(route, { error: "not found" }, 404);
  });
}
