import { screen, within } from "@testing-library/react";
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
    expect(screen.getByText("2026-12-01 10:05")).toBeInTheDocument();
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
    expect(await screen.findByText(/No review yet/)).toHaveTextContent("save_coaching");
  });

  it("shows the newest review first with its chapters and diagrams as images", async () => {
    stubApi(() => json(REVIEWED));
    const { container } = renderApp("/matches/dow4/S1");

    const section = await screen.findByRole("region", { name: "Coaching" });
    const reviews = within(section).getAllByRole("article");
    expect(reviews).toHaveLength(2);
    expect(reviews[0]).toHaveTextContent("You won the late fights but lost the early map control.");
    expect(reviews[1]).toHaveTextContent("First review.");

    const chapters = within(reviews[0] ?? section).getAllByRole("listitem");
    expect(chapters[0]).toHaveTextContent(
      "Warning02:05 to 02:45Overextended on the relicPull back after the first trade.",
    );
    expect(chapters[0]).toHaveClass("tone-warn");
    expect(chapters[1]).toHaveTextContent("Good15:00 to 16:50Clean engage");
    expect(chapters[1]).toHaveClass("tone-good");

    const diagram = within(reviews[0] ?? section).getByRole("img", { name: "Opening positions" });
    expect(diagram.getAttribute("src")).toBe(
      "data:image/svg+xml;utf8," + encodeURIComponent(SVG_WITH_SCRIPT),
    );
    expect(container.querySelector("svg")).toBeNull();
    expect(container.querySelector("script")).toBeNull();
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
