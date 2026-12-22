import { screen, waitFor } from "@testing-library/react";
import axe from "axe-core";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuthState } from "./api/generated/AuthState";
import type { DesktopState } from "./api/generated/DesktopState";
import type { MediaInfo } from "./api/generated/MediaInfo";
import type { GlobalStorageReport } from "./api/generated/GlobalStorageReport";
import type { StorageReport } from "./api/generated/StorageReport";
import type { StoredMatch } from "./api/generated/StoredMatch";
import { type Call, json, renderApp, stubApi } from "./test/api";
import { LOSS, REVIEWED, recording, WIN } from "./test/fixtures";

type Locale = "en" | "fr";

interface Page {
  name: string;
  route: string;
  auth?: AuthState;
  desktop?: DesktopState;
  answer: (call: Call) => Response;
}

const DESKTOP: DesktopState = {
  settings: {
    mode: { kind: "remote", url: "http://homeserver:17420" },
    gallery: "D:\\Clips",
    games: { dow4: "C:\\Player.log" },
    launch_at_login: true,
    recording: true,
  },
  settings_error: null,
  token: "credential_store",
  detected: { gallery: null, logs: { dow4: { path: null, exists: false } } },
  error: null,
  failures: [],
  version: "0.3.0",
  pickup_miss: null,
  suggestions: [],
};

const DEVICES = [
  {
    id: 3,
    name: "Gaming PC",
    created_at: "2026-12-01 09:00:00",
    last_used_at: null,
    revoked_at: null,
  },
  {
    id: 4,
    name: "Old laptop",
    created_at: "2026-11-01 09:00:00",
    last_used_at: null,
    revoked_at: "2026-11-20 12:00:00",
  },
];

const noReview = { ...REVIEWED, coaching: [] };

const THINNED: MediaInfo = {
  ...recording("tt", { stage: "thinned" }),
  kept: [{ start_s: 900, end_s: 1010 }],
  thumbnails: [{ match_s: 330, sha256: "f2" }],
};

const PINNED: StoredMatch = {
  ...REVIEWED,
  media: [THINNED],
  pins: [
    { id: 1, span: null, created_at: "2026-12-17 10:00:00" },
    { id: 2, span: { start_s: 900, end_s: 1010 }, created_at: "2026-12-17 10:01:00" },
  ],
};

const STORAGE: StorageReport = {
  game: "dow4",
  policy: {
    full_days: 7,
    spans_days: 90,
    spans_importance: "medium",
    late_importance: null,
    quota_bytes: null,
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
};

const GLOBAL_STORAGE: GlobalStorageReport = {
  policy: { quota_bytes: 30e9 },
  usage_bytes: 12_400_000_000,
  frees_bytes: 0,
  over_quota: false,
};

/** The route of `GET /api/v1/storage/global`, which answers apart from the per-game reports. */
function storage(reports: StorageReport[], global: GlobalStorageReport = GLOBAL_STORAGE) {
  return ({ url }: Call) => json(url === "/api/v1/storage/global" ? global : reports);
}

const PAGES: Page[] = [
  { name: "match list", route: "/", answer: () => json([WIN, LOSS]) },
  { name: "empty match list", route: "/", answer: () => json([]) },
  { name: "match", route: "/matches/dow4/S1", answer: () => json(REVIEWED) },
  { name: "match without review", route: "/matches/dow4/S1", answer: () => json(noReview) },
  {
    name: "unknown match",
    route: "/matches/dow4/S9",
    answer: () => json({ error: "no such match" }, 404),
  },
  { name: "change password", route: "/account/password", answer: () => json(null) },
  { name: "devices", route: "/account/devices", answer: () => json(DEVICES) },
  {
    name: "login",
    route: "/login",
    auth: { state: "logged_out" },
    answer: () => json(null),
  },
  {
    name: "first account",
    route: "/setup",
    auth: { state: "setup_required" },
    answer: () => json(null),
  },
  {
    name: "pinned match with a thinned recording",
    route: "/matches/dow4/S1",
    answer: () => json(PINNED),
  },
  {
    name: "match whose recording was removed",
    route: "/matches/dow4/S1",
    answer: () =>
      json({
        ...REVIEWED,
        media: [{ ...THINNED, state: { stage: "dropped" }, kept: [] }],
      }),
  },
  { name: "storage", route: "/storage", answer: storage([STORAGE]) },
  {
    name: "storage over its quota",
    route: "/storage",
    answer: storage(
      [{ ...STORAGE, policy: { ...STORAGE.policy, quota_bytes: 1e9 }, over_quota: true }],
      { ...GLOBAL_STORAGE, policy: { quota_bytes: 10e9 }, over_quota: true },
    ),
  },
  { name: "missing page", route: "/nowhere", answer: () => json([]) },
  {
    name: "Windows first run",
    route: "/setup",
    desktop: { ...DESKTOP, settings: null, token: "none" },
    answer: () => json([]),
  },
  { name: "Windows settings", route: "/settings", desktop: DESKTOP, answer: () => json([]) },
  {
    name: "Windows settings after a missed recording",
    route: "/settings",
    desktop: {
      ...DESKTOP,
      pickup_miss: { match_id: "S1", gallery: "C:\\Users\\player\\Videos", at: 1797000000 },
    },
    answer: () => json([]),
  },
  {
    name: "Windows settings while an upload retries",
    route: "/settings",
    desktop: {
      ...DESKTOP,
      failures: [{ part: "queue", error: "server answered 503 Service Unavailable: disk full" }],
    },
    answer: () => json([]),
  },
  {
    name: "Windows match with a suggested video",
    route: "/matches/dow4/S1",
    desktop: {
      ...DESKTOP,
      suggestions: [
        { game: "dow4", match_id: "S1", file: "D:\\Videos\\Dawn of War IV\\match.mp4" },
      ],
    },
    answer: () => json({ ...REVIEWED, coaching: [] }),
  },
];

function open(page: Page, locale: Locale) {
  localStorage.setItem("replay-studio-locale", locale);
  if (page.desktop !== undefined) {
    vi.stubGlobal("__TAURI_INTERNALS__", {});
  }
  const desktop = page.desktop;
  stubApi(
    (call) =>
      desktop !== undefined && call.url === "/desktop/state" ? json(desktop) : page.answer(call),
    page.auth,
  );
  return renderApp(page.route);
}

async function settled() {
  await screen.findByRole("heading", { level: 1 });
  await waitFor(() => {
    expect(document.querySelector('[aria-busy="true"]')).toBeNull();
  });
}

/** Text the reader sees, without commands, keyboard keys and numbers. */
function visibleText(root: HTMLElement): string {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const parts: string[] = [];
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node.parentElement?.closest("code, pre, kbd, .num") === null) {
      parts.push(node.textContent ?? "");
    }
  }
  return parts.join("\n");
}

afterEach(() => {
  localStorage.clear();
  vi.unstubAllGlobals();
});

describe.each<Locale>(["en", "fr"])("every page in %s", (locale) => {
  it.each(PAGES.map((page) => [page.name, page] as const))(
    "%s has one primary action at most and no serious axe violation",
    async (_, page) => {
      const { container } = open(page, locale);
      await settled();

      expect(container.querySelectorAll(".btn-primary").length).toBeLessThanOrEqual(1);
      const results = await axe.run(container, { rules: { "color-contrast": { enabled: false } } });
      const serious = results.violations
        .filter((v) => v.impact === "serious" || v.impact === "critical")
        .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`);
      expect(serious).toEqual([]);
    },
  );
});

describe("French pages", () => {
  it.each(PAGES.map((page) => [page.name, page] as const))(
    "%s puts a non-breaking space before : ; ! ? and uses typographic quotes",
    async (_, page) => {
      const { container } = open(page, "fr");
      await settled();

      const text = visibleText(container);
      expect(text.match(/[^\s\u00a0\u202f][;!?]|[^\s\u00a0](?::(?![/\d]))|['"]/gu) ?? []).toEqual(
        [],
      );
    },
  );
});
