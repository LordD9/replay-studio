import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { json, renderApp, stubApi } from "../test/api";
import { REVIEWED, SVG_WITH_SCRIPT, WIN } from "../test/fixtures";

describe("MatchPage", () => {
  it("shows the header, the players by team and the recording placeholder", async () => {
    const calls = stubApi(() => json({ ...REVIEWED, coaching: [] }));
    renderApp("/matches/dow4/S1");

    expect(await screen.findByRole("heading", { name: "Tarsis Ultra" })).toBeInTheDocument();
    expect(calls.map((c) => c.url)).toEqual(["/api/v1/matches/dow4/S1"]);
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
    expect(screen.getByRole("region", { name: "Recording" })).toHaveTextContent(
      "No recording yet.",
    );
    expect(screen.getAllByText(/Decisive clash/)).not.toHaveLength(0);
  });

  it("explains how a review gets here when there is none", async () => {
    stubApi(() => json({ ...REVIEWED, coaching: [] }));
    renderApp("/matches/dow4/S1");
    const coaching = await screen.findByRole("region", { name: "Coaching" });
    expect(within(coaching).getByRole("heading", { name: "No review yet" })).toBeVisible();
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

  it("asks for the token on 401", async () => {
    stubApi(() => json({ error: "missing or wrong bearer token" }, 401));
    renderApp("/matches/dow4/S1");
    expect(await screen.findByRole("heading", { name: "Access token needed" })).toBeInTheDocument();
  });

  it("reports a match the server does not know", async () => {
    stubApi(() => json({ error: "no dow4 match `nope`" }, 404));
    renderApp("/matches/dow4/nope");
    expect(await screen.findByRole("alert")).toHaveTextContent("no dow4 match `nope`");
  });

  it("rejects an unknown game without calling the server", () => {
    const calls = stubApi(() => json(WIN));
    renderApp("/matches/chess/1");
    expect(screen.getByRole("alert")).toHaveTextContent("Unknown game or match.");
    expect(calls).toEqual([]);
  });
});
