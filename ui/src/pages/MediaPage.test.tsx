import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";
import type { Processing } from "../api/generated/Processing";
import type { Reception } from "../api/generated/Reception";
import { json, renderApp, stubApi } from "../test/api";
import { WIN } from "../test/fixtures";

const RECEIVING: Reception = {
  sha256: "a".repeat(64),
  game: "dow4",
  match_ids: ["S1"],
  device: "PC de Taurine",
  size: 13_318_858_635,
  received: 1_200_000_000,
  rate_bps: 187_500,
  started_at: 1_797_550_000,
  last_chunk_at: 1_797_550_400,
  finished_at: null,
  state: { state: "receiving", idle_s: 150, stalled: true },
};

const COMPLETE: Reception = {
  ...RECEIVING,
  sha256: "b".repeat(64),
  match_ids: ["S0"],
  device: null,
  received: 3_600_000_000,
  size: 3_600_000_000,
  rate_bps: null,
  finished_at: 1_797_540_000,
  state: { state: "complete" },
};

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

function mediaApi(receptions: Reception[], processing: Processing) {
  return stubApi((call) => {
    if (call.url === "/api/v1/media/receptions") {
      return json(receptions);
    }
    if (call.url === "/api/v1/media/processing") {
      return json(processing);
    }
    if (call.url.startsWith("/api/v1/matches")) {
      return json([WIN]);
    }
    return json({ error: "not found" }, 404);
  });
}

/** The `n`th item of the list, which the test expects to exist. */
function nth(items: HTMLElement[], n: number): HTMLElement {
  const item = items[n];
  if (item === undefined) {
    throw new Error(`no item ${String(n)} among ${String(items.length)}`);
  }
  return item;
}

afterEach(() => {
  localStorage.clear();
});

describe("MediaPage", () => {
  it("lists the receptions with their device, bytes, rate and a stalled one", async () => {
    const calls = mediaApi([RECEIVING, COMPLETE], PROCESSING);
    renderApp("/media");

    const items = await screen.findAllByRole("listitem");
    const receiving = nth(items, 0);
    const complete = nth(items, 1);
    expect(await within(receiving).findByRole("link", { name: "Tarsis Ultra" })).toHaveAttribute(
      "href",
      "/matches/dow4/S1",
    );
    expect(within(receiving).getByText("From PC de Taurine")).toBeVisible();
    expect(within(receiving).getByText("Stalled")).toBeVisible();
    expect(within(receiving).getByText("1.2 / 13.3 GB")).toBeVisible();
    expect(within(receiving).getByText("1.5 Mb/s")).toBeVisible();
    expect(
      within(receiving).getByRole("progressbar", { name: "Upload of Match S1" }),
    ).toBeVisible();
    expect(within(receiving).getByRole("status")).toHaveTextContent(
      "No chunk for 2 minutes or more. The PC may be off, asleep or in a game, and resumes where it stopped.",
    );
    expect(within(complete).getByText("Complete")).toBeVisible();
    expect(within(complete).getByText("From a browser or the server token")).toBeVisible();
    expect(calls.map((c) => c.url).sort()).toEqual([
      "/api/v1/auth/state",
      "/api/v1/matches?limit=200",
      "/api/v1/media/receptions",
    ]);
  });

  it("shows the step running with its progress and a failed one waiting", async () => {
    mediaApi([], PROCESSING);
    renderApp("/media?tab=processing");

    const running = await screen.findByRole("region", { name: "Running now" });
    expect(within(running).getByText("Compress")).toBeVisible();
    expect(within(running).getByText("42%")).toBeVisible();
    expect(within(running).getByRole("link", { name: "Match S2" })).toBeVisible();
    const waiting = screen.getByRole("region", { name: "Queue" });
    expect(within(waiting).getByText("Cut")).toBeVisible();
    expect(within(waiting).getByRole("alert")).toHaveTextContent(
      "Failed, runs again when the server restarts: ffmpeg not found at `ffmpeg`",
    );
  });

  it("says when the worker waits for the game, in French", async () => {
    localStorage.setItem("replay-studio-locale", "fr");
    mediaApi([], { waiting_for_game: true, running: null, queue: [] });
    renderApp("/media");

    expect(await screen.findByRole("heading", { level: 1, name: "Médias" })).toBeVisible();
    expect(
      await screen.findByRole("heading", { name: "Aucun envoi ces 7 derniers jours" }),
    ).toBeVisible();
    await userEvent.click(screen.getByRole("tab", { name: "Traitement" }));
    expect(await screen.findByRole("status")).toHaveTextContent(
      "Le jeu tourne sur ce PC. Le traitement reprend dès sa fermeture.",
    );
    expect(screen.getByRole("heading", { name: "Rien à traiter" })).toBeVisible();
  });
});
