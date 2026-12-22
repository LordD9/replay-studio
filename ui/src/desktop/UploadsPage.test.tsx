import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { DesktopState } from "../api/generated/DesktopState";
import type { Uploads } from "../api/generated/Uploads";
import { json, renderApp, stubApi } from "../test/api";
import { WIN } from "../test/fixtures";

const STATE: DesktopState = {
  settings: {
    mode: { kind: "remote", url: "http://homeserver:17420" },
    gallery: "C:\\Users\\player\\Videos",
    games: { dow4: "C:\\Users\\player\\Player.log" },
    launch_at_login: true,
    recording: true,
  },
  settings_error: null,
  token: "credential_store",
  detected: { gallery: null, logs: { dow4: { path: null, exists: true } } },
  error: null,
  failures: [],
  version: "0.3.0",
  pickup_miss: null,
  suggestions: [],
};

const UPLOADING = "a".repeat(64);
const FAILED = "b".repeat(64);

const UPLOADS: Uploads = {
  paused: false,
  jobs: [
    {
      id: UPLOADING,
      game: "dow4",
      match_id: "S1",
      file: "C:\\Users\\player\\Videos\\NVIDIA\\Dawn of War IV\\DoW4 2026.12.01.mp4",
      size: 13_318_858_635,
      sent: 12_200_000_000,
      state: { state: "uploading", rate_bps: 11_875_000, eta_s: 225 },
    },
    {
      id: FAILED,
      game: "dow4",
      match_id: "S9",
      file: "C:\\Users\\player\\Videos\\late.mp4",
      size: 3_600_000_000,
      sent: 0,
      state: { state: "failed", reason: "server answered 507: disk full" },
    },
  ],
};

/** Answers like the desktop app, keeping the uploads it changed. */
function desktopApi(uploads: Uploads = UPLOADS) {
  let current = uploads;
  return stubApi((call) => {
    if (call.url === "/desktop/state") {
      return json(STATE);
    }
    if (call.url === "/desktop/uploads/paused") {
      const { paused } = JSON.parse(call.body ?? "{}") as { paused: boolean };
      current = { ...current, paused };
      return json(current);
    }
    if (call.url === `/desktop/uploads/${FAILED}/retry`) {
      current = {
        ...current,
        jobs: current.jobs.map((job) =>
          job.id === FAILED ? { ...job, state: { state: "queued" } } : job,
        ),
      };
      return json(current);
    }
    if (call.url.startsWith("/desktop/uploads/") && call.method === "DELETE") {
      current = { ...current, jobs: current.jobs.filter((job) => !call.url.endsWith(job.id)) };
      return json(current);
    }
    if (call.url === "/desktop/uploads") {
      return json(current);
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

beforeEach(() => {
  vi.stubGlobal("__TAURI_INTERNALS__", {});
});

afterEach(() => {
  localStorage.clear();
});

describe("UploadsPage", () => {
  it("shows the upload in flight with its match, bytes, rate and time left, and the failed one", async () => {
    desktopApi();
    renderApp("/uploads");

    expect(await screen.findByText("Upload 1/2 — 12.2 / 13.3 GB — 4 min")).toBeVisible();
    const items = screen.getAllByRole("listitem");
    const uploading = nth(items, 0);
    const failed = nth(items, 1);
    expect(await within(uploading).findByRole("link", { name: "Tarsis Ultra" })).toHaveAttribute(
      "href",
      "/matches/dow4/S1",
    );
    expect(within(uploading).getByText("DoW4 2026.12.01.mp4")).toBeVisible();
    expect(within(uploading).getByText("Uploading")).toBeVisible();
    expect(within(uploading).getByText("95 Mb/s")).toBeVisible();
    expect(within(uploading).getByText("4 min")).toBeVisible();
    expect(
      within(uploading).getByRole("progressbar", { name: "Upload of DoW4 2026.12.01.mp4" }),
    ).toHaveAttribute("value", "12200000000");

    expect(within(failed).getByRole("link", { name: "Match S9" })).toBeVisible();
    expect(within(failed).getByRole("alert")).toHaveTextContent(
      "Failed, retrying on its own: server answered 507: disk full",
    );
  });

  it("pauses everything, retries the failed upload and removes one after asking", async () => {
    const calls = desktopApi();
    renderApp("/uploads");
    const user = userEvent.setup();

    await user.click(await screen.findByRole("button", { name: "Pause all" }));
    expect(await screen.findByText("Uploads paused.")).toBeVisible();
    expect(screen.getByRole("button", { name: "Resume all" })).toBeVisible();

    const failed = nth(screen.getAllByRole("listitem"), 1);
    await user.click(within(failed).getByRole("button", { name: "Retry now" }));
    expect(await screen.findByText("Retrying.")).toBeVisible();

    await user.click(screen.getByRole("button", { name: "Remove late.mp4" }));
    const confirm = screen.getByRole("group", { name: "Remove late.mp4" });
    expect(confirm).toHaveTextContent(
      "Remove late.mp4 from the uploads? The server will not get it. The video stays on this PC.",
    );
    await user.click(within(confirm).getByRole("button", { name: "Remove from the uploads" }));
    expect(await screen.findByText("late.mp4 removed from the uploads.")).toBeVisible();
    expect(screen.getAllByRole("listitem")).toHaveLength(1);

    const changes = calls.filter((c) => c.method !== "GET").map((c) => [c.method, c.url, c.body]);
    expect(changes).toEqual([
      ["PUT", "/desktop/uploads/paused", '{"paused":true}'],
      ["POST", `/desktop/uploads/${FAILED}/retry`, null],
      ["DELETE", `/desktop/uploads/${FAILED}`, null],
    ]);
  });

  it("speaks French and says when nothing waits", async () => {
    localStorage.setItem("replay-studio-locale", "fr");
    desktopApi({ paused: false, jobs: [] });
    renderApp("/uploads");

    expect(await screen.findByRole("heading", { level: 1, name: "Envois" })).toBeVisible();
    expect(await screen.findByRole("heading", { name: "Rien à envoyer" })).toBeVisible();
    expect(screen.getByRole("link", { name: "Envois" })).toHaveAttribute("href", "/uploads");
  });
});
