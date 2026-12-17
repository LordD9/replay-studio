import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { ADMIN, json, renderApp, stubApi } from "../test/api";
import { REVIEWED, SVG_WITH_SCRIPT, WIN } from "../test/fixtures";

describe("MatchPage", () => {
  it("shows the header, the players by team and the recording placeholder", async () => {
    const calls = stubApi(() => json({ ...REVIEWED, coaching: [] }));
    renderApp("/matches/dow4/S1");

    expect(await screen.findByRole("heading", { name: "Tarsis Ultra" })).toBeInTheDocument();
    expect(calls.map((c) => c.url)).toEqual(["/api/v1/auth/state", "/api/v1/matches/dow4/S1"]);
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

  it("shows the newest review first with its chapters, diagrams as images and older reviews", async () => {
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

    await userEvent.click(within(section).getByRole("tab", { name: "Diagrams 1" }));
    const diagram = within(section).getByRole("img", { name: "Opening positions" });
    expect(diagram.getAttribute("src")).toBe(
      "data:image/svg+xml;utf8," + encodeURIComponent(SVG_WITH_SCRIPT),
    );
    expect(container.querySelector('svg[viewBox="0 0 800 460"]')).toBeNull();
    expect(container.querySelector("script")).toBeNull();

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
