import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AgentConfig } from "../api/generated/AgentConfig";
import type { DesktopState } from "../api/generated/DesktopState";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { ADMIN, json, LOGGED_IN, renderApp, serverPreferences, stubApi } from "../test/api";
import { REVIEWED, recording, SVG_WITH_SCRIPT, WIN } from "../test/fixtures";

describe("MatchPage", () => {
  it("shows the header, the players by team and the recording placeholder", async () => {
    const calls = stubApi(() => json({ ...REVIEWED, coaching: [] }));
    renderApp("/matches/dow4/S1");

    expect(await screen.findByRole("heading", { name: "Tarsis Ultra" })).toBeInTheDocument();
    expect(calls.map((c) => c.url)).toEqual([
      "/api/v1/auth/state",
      "/api/v1/matches/dow4/S1",
      "/api/v1/agent",
    ]);
    expect(screen.getByText("Win")).toBeInTheDocument();
    expect(screen.getByText("Annihilation")).toBeInTheDocument();
    expect(screen.getByText("Dec 1, 2026, 10:05 AM")).toBeInTheDocument();
    expect(screen.getByText("22:05")).toBeInTheDocument();
    const team1 = screen.getByRole("region", { name: "Team 1" });
    expect(within(team1).getByText("Space Marines")).toBeInTheDocument();
    expect(within(team1).getByText("Necrons")).toBeInTheDocument();
    expect(
      within(screen.getByRole("region", { name: "Team 2" })).getByText("Orks"),
    ).toBeInTheDocument();
    expect(screen.getByRole("region", { name: "Recording" })).toHaveTextContent("No recording yet");
    expect(screen.getAllByText(/Decisive clash/)).not.toHaveLength(0);
  });

  it("shows a match in its own game's accent while another game's list is current", async () => {
    stubApi(() => json({ ...REVIEWED, coaching: [] }));
    serverPreferences({ games: ["dow4", "wow"], accents: { dow4: "blue", wow: "gold" } });
    const { container } = renderApp("/matches/dow4/S1?game=wow");

    await screen.findByRole("heading", { name: "Tarsis Ultra" });
    expect(container.querySelector(".match")).toHaveAttribute("data-accent", "blue");
  });

  it("lays the Dawn of War IV panels out in the order of the registry", async () => {
    stubApi(() => json({ ...REVIEWED, coaching: [] }));
    renderApp("/matches/dow4/S1");
    await screen.findByRole("region", { name: "Build milestones" });

    const order = screen
      .getAllByRole("region")
      .map((region) => region.getAttribute("aria-label"))
      .filter((name) => ["Team 1", "Build milestones", "Recording"].includes(name ?? ""));
    expect(order).toEqual(["Team 1", "Build milestones", "Recording"]);
  });

  it("keeps the match's own game on the page, and the switcher leads to the other game's list", async () => {
    stubApi(({ url }) =>
      url.startsWith("/api/v1/matches?") ? json([WIN]) : json({ ...REVIEWED, coaching: [] }),
    );
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/matches/dow4/S1");

    const switcher = await screen.findByLabelText("Game");
    expect(switcher).toHaveValue("dow4");
    expect(screen.getByRole("link", { name: "All replays" })).toHaveAttribute(
      "href",
      "/?game=dow4",
    );
    await userEvent.selectOptions(switcher, "World of Warcraft");
    expect(await screen.findByRole("heading", { name: "Replays" })).toBeVisible();
    expect(screen.getByLabelText("Game")).toHaveValue("wow");
  });

  it("shows build milestones in build order, not tiers, for a faction without tiers", async () => {
    stubApi(() => json({ ...REVIEWED, coaching: [] }));
    renderApp("/matches/dow4/S1");
    const milestones = await screen.findByRole("region", { name: "Build milestones" });
    expect(
      within(milestones)
        .getAllByRole("listitem")
        .map((li) => li.textContent),
    ).toEqual(["00:58 Chapel Barracks", "05:06 Research center", "06:55 Sanctum"]);
    expect(screen.queryByText(/Tier/)).not.toBeInTheDocument();
  });

  it("shows the tiers reached for a faction with tiers, in French too", async () => {
    const necrons = {
      ...WIN,
      progression: { kind: "tiers", reached: [{ tier: 2, t_s: 200 }] },
    };
    stubApi(() => json({ ...REVIEWED, summary: necrons, coaching: [] }));
    localStorage.setItem("replay-studio-locale", "fr");
    renderApp("/matches/dow4/S1");
    const tiers = await screen.findByRole("region", { name: "Tiers" });
    expect(within(tiers).getByRole("listitem")).toHaveTextContent("03:20 Tier 2");
    expect(screen.queryByText("Étapes de build")).not.toBeInTheDocument();
  });

  it("names the Armoury and the Chapel Barracks in French and keeps the stem of a building it cannot name", async () => {
    const built = [
      { t_s: 60, building: "chapel_barracks" },
      { t_s: 400, building: "sanctum" },
      { t_s: 700, building: "armoury" },
      { t_s: 800, building: "production2" },
    ];
    stubApi(() =>
      json({
        ...REVIEWED,
        summary: { ...WIN, progression: { kind: "milestones", built } },
        coaching: [],
      }),
    );
    localStorage.setItem("replay-studio-locale", "fr");
    renderApp("/matches/dow4/S1");
    const milestones = await screen.findByRole("region", { name: "Étapes de build" });
    expect(
      within(milestones)
        .getAllByRole("listitem")
        .map((li) => li.textContent),
    ).toEqual(["01:00 Chapelle-caserne", "06:40 Sanctum", "11:40 Arsenal", "13:20 Production 2"]);
  });

  it("explains how a review gets here when there is none", async () => {
    stubApi(() => json({ ...REVIEWED, coaching: [] }));
    renderApp("/matches/dow4/S1");
    const coaching = await screen.findByRole("region", { name: "Coaching" });
    expect(within(coaching).getByRole("heading", { name: "No review yet" })).toBeVisible();
    const user = userEvent.setup();
    await user.click(within(coaching).getByRole("button", { name: "Copy the request" }));
    expect(await navigator.clipboard.readText()).toBe(
      "Review the Dawn of War IV match S1 in Replay Studio and save your coaching.",
    );
    expect(await screen.findByText("Request copied. Paste it to your agent.")).toBeInTheDocument();
    expect(coaching).toHaveTextContent("save_coaching");
    expect(coaching).toHaveTextContent("POST /api/v1/matches/dow4/S1/coaching");
  });

  it("shows the newest review first with its chapters, svg diagrams as images, tactical diagrams drawn and older reviews", async () => {
    stubApi(() => json(REVIEWED));
    const { container } = renderApp("/matches/dow4/S1");

    const section = await screen.findByRole("region", { name: "Coaching" });
    const newest = within(section).getByRole("article");
    expect(newest).toHaveTextContent("You won the late fights but lost the early map control.");
    expect(within(section).getByRole("tab", { name: "Chapters 2" })).toHaveAttribute(
      "aria-selected",
      "true",
    );

    const chapters = within(newest).getAllByRole("listitem");
    expect(chapters[0]).toHaveTextContent(
      "Warning02:05 to 02:45Overextended on the relicPull back after the first trade.",
    );
    expect(chapters[0]).toHaveClass("tone-warn");
    expect(chapters[1]).toHaveTextContent("Good15:00 to 16:50Clean engage");
    expect(chapters[1]).toHaveClass("tone-good");

    await userEvent.click(within(section).getByRole("tab", { name: "Diagrams 2" }));
    const diagram = within(section).getByRole("img", { name: "Opening positions" });
    expect(diagram.getAttribute("src")).toBe(
      "data:image/svg+xml;utf8," + encodeURIComponent(SVG_WITH_SCRIPT),
    );
    expect(container.querySelector('svg[viewBox="0 0 800 460"]')).toBeNull();
    expect(container.querySelector("script")).toBeNull();

    const tactical = within(section).getByRole("img", { name: /^Retreat from the matrix\./ });
    expect(tactical.tagName.toLowerCase()).toBe("svg");
    expect(tactical.querySelectorAll("circle.tactical-group")).toHaveLength(3);

    await userEvent.click(within(section).getByRole("tab", { name: "History 1" }));
    expect(within(section).getByRole("article")).toHaveTextContent("First review.");
  });

  it("sends an ended session to the login page, then back to the match", async () => {
    let session = false;
    stubApi(({ url }) => {
      if (url === "/api/v1/auth/login") {
        session = true;
        return json(ADMIN);
      }
      return session
        ? json(REVIEWED)
        : json({ error: "log in, or send a valid bearer token" }, 401);
    });
    renderApp("/matches/dow4/S1");

    expect(await screen.findByRole("heading", { name: "Log in" })).toBeVisible();
    await userEvent.type(screen.getByLabelText("Username"), "taurine");
    await userEvent.type(screen.getByLabelText("Password"), "correct horse");
    await userEvent.click(screen.getByRole("button", { name: "Log in" }));

    expect(await screen.findByRole("heading", { name: "Tarsis Ultra" })).toBeVisible();
  });

  it("reports a match the server does not know", async () => {
    stubApi(() => json({ error: "no dow4 match `nope`" }, 404));
    renderApp("/matches/dow4/nope");
    expect(await screen.findByRole("heading", { name: "Match not found" })).toBeVisible();
    expect(screen.queryByText(/no dow4 match/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Try again" })).toBeNull();
  });

  it("rejects an unknown game without calling the server", async () => {
    const calls = stubApi(() => json(WIN));
    renderApp("/matches/chess/1");
    expect(await screen.findByRole("heading", { name: "Match not found" })).toBeVisible();
    expect(calls.map((c) => c.url)).toEqual(["/api/v1/auth/state"]);
  });
});

const WINDOWS: DesktopState = {
  settings: {
    mode: { kind: "all_in_one" },
    gallery: "D:\\Clips",
    games: { dow4: "C:\\Player.log" },
    launch_at_login: true,
    recording: true,
  },
  settings_error: null,
  token: "none",
  detected: { gallery: null, logs: { dow4: { path: null, exists: false } } },
  error: null,
  failures: [],
  version: "0.3.0",
  pickup_miss: null,
  suggestions: [],
};

/** The Windows app with `desktop` as its state and `match` on its server. */
function windowsApp(desktop: DesktopState, match: StoredMatch = { ...REVIEWED, coaching: [] }) {
  vi.stubGlobal("__TAURI_INTERNALS__", {});
  return stubApi(({ url }) => {
    if (url === "/desktop/state") {
      return json(desktop);
    }
    if (url === "/desktop/attach") {
      return json({ file: "D:\\Clips\\picked.mp4" });
    }
    if (url === "/desktop/suggestions/dismiss") {
      return new Response(null, { status: 204 });
    }
    return json(match);
  });
}

describe("Attaching a video in the Windows app", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("picks a file for a match without video and queues it", async () => {
    const calls = windowsApp(WINDOWS);
    renderApp("/matches/dow4/S1");

    const recordingRegion = await screen.findByRole("region", { name: "Recording" });
    await userEvent.click(
      await within(recordingRegion).findByRole("button", { name: "Attach a video" }),
    );

    expect(
      await screen.findByText("Video queued. It uploads once the game is closed."),
    ).toBeVisible();
    const attach = calls.find((c) => c.url === "/desktop/attach");
    expect(JSON.parse(attach?.body ?? "null")).toEqual({
      game: "dow4",
      match_id: "S1",
      started_at: "2026-12-01T10:05:09",
      replace: false,
    });
  });

  it("offers the video the agent found, attaches it, or lets it go", async () => {
    const found = "D:\\Videos\\Dawn of War IV\\match.mp4";
    const calls = windowsApp({
      ...WINDOWS,
      suggestions: [{ game: "dow4", match_id: "S1", file: found }],
    });
    renderApp("/matches/dow4/S1");

    const offer = await screen.findByRole("group", { name: "Attach a video" });
    expect(offer).toHaveTextContent(
      "A video fits this match in D:\\Videos\\Dawn of War IV. Attach it?",
    );
    await userEvent.click(screen.getByRole("button", { name: "Attach" }));
    expect(
      await screen.findByText("Video queued. It uploads once the game is closed."),
    ).toBeVisible();
    const attach = calls.find((c) => c.url === "/desktop/attach");
    expect(JSON.parse(attach?.body ?? "null")).toMatchObject({ file: found, replace: false });

    await userEvent.click(screen.getByRole("button", { name: "Ignore" }));
    const dismiss = calls.find((c) => c.url === "/desktop/suggestions/dismiss");
    expect(JSON.parse(dismiss?.body ?? "null")).toEqual({ match_id: "S1" });
  });

  it("replaces a video only after a confirmation", async () => {
    const calls = windowsApp(WINDOWS, {
      ...REVIEWED,
      media: [recording("a".repeat(64), { stage: "compressed" })],
    });
    renderApp("/matches/dow4/S1");

    await userEvent.click(await screen.findByRole("button", { name: "Replace the video" }));
    expect(
      screen.getByText("The current video is deleted once the new one is uploaded."),
    ).toBeVisible();
    expect(calls.some((c) => c.url === "/desktop/attach")).toBe(false);
    await userEvent.click(screen.getByRole("button", { name: "Pick the new video" }));

    expect(
      await screen.findByText("Video queued. It uploads once the game is closed."),
    ).toBeVisible();
    const attach = calls.find((c) => c.url === "/desktop/attach");
    expect(JSON.parse(attach?.body ?? "null")).toMatchObject({ replace: true });
  });

  it("has no attach action in a browser", async () => {
    const calls = stubApi(() => json({ ...REVIEWED, coaching: [] }));
    renderApp("/matches/dow4/S1");
    expect(await screen.findByText("No recording yet")).toBeVisible();
    expect(screen.queryByRole("button", { name: "Attach a video" })).toBeNull();
    expect(calls.some((c) => c.url.startsWith("/desktop"))).toBe(false);
  });
});

describe("MatchPage analysis", () => {
  const AGENT: AgentConfig = {
    url: "http://friday:8642/v1",
    model: "hermes-agent",
    token_set: true,
  };
  const ANALYSIS = "/api/v1/matches/dow4/S1/analysis";
  const BUTTON = { name: "Analyse with the review model" };
  const match = { ...REVIEWED, coaching: [] };

  afterEach(() => {
    vi.useRealTimers();
  });

  it("offers no analysis while no agent is set up", async () => {
    const calls = stubApi(() => json(match));
    renderApp("/matches/dow4/S1");

    expect(await screen.findByText("No recording yet")).toBeVisible();
    expect(screen.queryByRole("button", BUTTON)).toBeNull();
    expect(calls.some((c) => c.url === ANALYSIS)).toBe(false);
  });

  it("follows the analysis every 5 s, then loads the new review", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    let asked = false;
    const calls = stubApi(
      ({ url, method }) => {
        if (url !== ANALYSIS) {
          return json(match);
        }
        if (method === "POST") {
          asked = true;
          return json({ state: "running", started_at: 1_000 }, 202);
        }
        return json(
          asked
            ? {
                state: "done",
                finished_at: 1_030,
                usage: { prompt_tokens: 52_300, completion_tokens: 1_800 },
              }
            : { state: "idle" },
        );
      },
      LOGGED_IN,
      AGENT,
    );
    renderApp("/matches/dow4/S1");
    const user = userEvent.setup({ advanceTimers: (ms) => vi.advanceTimersByTime(ms) });

    await user.click(await screen.findByRole("button", BUTTON));

    const busy = await screen.findByRole("button", { name: "Analysis in progress…" });
    expect(busy).toBeDisabled();
    const matchCalls = () => calls.filter((c) => c.url === "/api/v1/matches/dow4/S1").length;
    expect(matchCalls()).toBe(1);
    expect(calls.filter((c) => c.url === ANALYSIS && c.method === "GET")).toHaveLength(1);

    await vi.advanceTimersByTimeAsync(5000);

    expect(await screen.findByText("The review is saved.")).toBeVisible();
    expect(screen.getByText("52,300 tokens sent, 1,800 received.")).toBeVisible();
    expect(screen.getByRole("button", BUTTON)).toBeEnabled();
    await waitFor(() => {
      expect(matchCalls()).toBe(2);
    });
  });

  it("shows why the agent failed", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    stubApi(
      ({ url, method }) =>
        url !== ANALYSIS
          ? json(match)
          : method === "POST"
            ? json({ state: "running", started_at: 1_000 }, 202)
            : json({
                state: "failed",
                finished_at: 1_030,
                reason: "HTTP 500: model exploded",
                usage: { prompt_tokens: 0, completion_tokens: 0 },
              }),
      LOGGED_IN,
      AGENT,
    );
    renderApp("/matches/dow4/S1");
    const user = userEvent.setup({ advanceTimers: (ms) => vi.advanceTimersByTime(ms) });

    await user.click(await screen.findByRole("button", BUTTON));
    await vi.advanceTimersByTimeAsync(5000);

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The model could not review this match: HTTP 500: model exploded",
    );
  });

  it("says when the server has no agent after all", async () => {
    stubApi(
      ({ url, method }) =>
        url === ANALYSIS && method === "POST"
          ? json({ error: "no analysis agent is configured" }, 409)
          : url === ANALYSIS
            ? json({ state: "idle" })
            : json(match),
      LOGGED_IN,
      AGENT,
    );
    renderApp("/matches/dow4/S1");

    await userEvent.click(await screen.findByRole("button", BUTTON));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "No review model is set up. Add one on the AI assistant page.",
    );
  });

  it("is in French too, and absent from the Windows app", async () => {
    localStorage.setItem("replay-studio-locale", "fr");
    stubApi(() => json(match), LOGGED_IN, AGENT);
    const browser = renderApp("/matches/dow4/S1");
    expect(
      await screen.findByRole("button", { name: "Analyser avec le modèle d’analyse" }),
    ).toBeVisible();
    browser.unmount();

    vi.stubGlobal("__TAURI_INTERNALS__", {});
    const calls = stubApi(
      ({ url }) => (url === "/desktop/state" ? json(WINDOWS) : json(match)),
      LOGGED_IN,
      AGENT,
    );
    renderApp("/matches/dow4/S1");
    expect(await screen.findByText("Pas encore d’enregistrement")).toBeVisible();
    expect(screen.queryByRole("button", { name: "Analyser avec le modèle d’analyse" })).toBeNull();
    expect(calls.some((c) => c.url === ANALYSIS)).toBe(false);
  });
});
