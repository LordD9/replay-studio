import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { json, renderApp, stubApi } from "../test/api";
import { LOSS, WIN } from "../test/fixtures";

describe("MatchListPage", () => {
  it("lists the matches with their key facts", async () => {
    stubApi(() => json([WIN, LOSS]));
    renderApp("/");

    const rows = await screen.findAllByRole("row");
    const win = within(rows[1] ?? document.body);
    expect(win.getByRole("link", { name: "Dec 1, 2026 10:05 AM" })).toHaveAttribute(
      "href",
      "/matches/dow4/S1",
    );
    expect(rows[1]).toHaveTextContent("Dawn of War IV");
    expect(rows[1]).toHaveTextContent("Tarsis Ultra");
    expect(rows[1]).toHaveTextContent("Annihilation");
    expect(rows[1]).toHaveTextContent("Space MarinesYou");
    expect(rows[1]).toHaveTextContent("vsOrks");
    expect(win.getByText("Win")).toBeInTheDocument();
    expect(rows[1]).toHaveTextContent("22:05");
    expect(win.getAllByRole("cell").at(-1)).toHaveTextContent("2");

    expect(rows[2]).toHaveTextContent("Unknown");
    expect(rows[2]).toHaveTextContent("Loss");
    expect(rows[2]).toHaveTextContent("01:01");
  });

  it("asks the server for the chosen game", async () => {
    const calls = stubApi(() => json([WIN]));
    renderApp("/");
    await screen.findByText("Tarsis Ultra");

    await userEvent.selectOptions(screen.getByLabelText("Game"), "dow4");

    await screen.findByText("Tarsis Ultra");
    expect(calls.map((c) => c.url)).toEqual([
      "/api/v1/auth/state",
      "/api/v1/matches?limit=200",
      "/api/v1/matches?limit=200&game=dow4",
    ]);
  });

  it("explains how to send a Player.log when there is no match", async () => {
    stubApi(() => json([]));
    renderApp("/");

    expect(await screen.findByRole("heading", { name: "No matches yet" })).toBeInTheDocument();
    expect(screen.getByText(/--data-binary @Player\.log/)).toHaveTextContent(
      /\/api\/v1\/logs\/dow4$/,
    );
  });

  it("shows the server error message on other failures", async () => {
    stubApi(() => json({ error: "storage error" }, 500));
    renderApp("/");
    expect(await screen.findByRole("alert")).toHaveTextContent("storage error");
  });
});
