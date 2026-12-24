import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { MatchSummary } from "../api/generated/MatchSummary";
import { json, recordBaselines, renderApp, serverPreferences, stubApi } from "../test/api";
import { LOSS, WIN } from "../test/fixtures";

const UNFINISHED: MatchSummary = {
  ...LOSS,
  id: "S3",
  started_at: "2026-11-30T08:00:00",
  outcome: "incomplete",
  duration_s: 40,
};

function firstCells() {
  return screen
    .getAllByRole("row")
    .slice(1)
    .map((row) => within(row).getAllByRole("cell")[0]?.textContent);
}

describe("MatchListPage", () => {
  it("lists the matches with their key facts", async () => {
    stubApi(() => json([LOSS, WIN]));
    renderApp("/");

    const rows = await screen.findAllByRole("row");
    const win = within(rows[2] ?? document.body);
    expect(win.getByRole("link", { name: "Dec 1, 2026 10:05 AM" })).toHaveAttribute(
      "href",
      "/matches/dow4/S1",
    );
    expect(screen.queryByRole("columnheader", { name: "Game" })).toBeNull();
    expect(rows[2]).not.toHaveTextContent("Dawn of War IV");
    expect(rows[2]).toHaveTextContent("Tarsis UltraAnnihilation");
    expect(rows[2]).toHaveTextContent("Space MarinesYou");
    expect(rows[2]).toHaveTextContent("vsOrks");
    expect(win.getByText("Win")).toBeInTheDocument();
    expect(rows[2]).toHaveTextContent("22:05");
    expect(win.getAllByRole("cell").at(-1)).toHaveTextContent("2");

    expect(rows[1]).toHaveTextContent("Unknown map");
    expect(rows[1]).not.toHaveTextContent("Unknown mapUnknown");
    expect(rows[1]).toHaveTextContent("Loss");
    expect(rows[1]).toHaveTextContent("01:01");
  });

  it("has no game filter while the server shows one game", async () => {
    stubApi(() => json([LOSS, WIN]));
    renderApp("/");
    await screen.findAllByRole("row");
    expect(screen.queryByLabelText("Game")).toBeNull();
  });

  it("has no game filter of its own, the header's switcher picks the game", async () => {
    stubApi(() => json([LOSS, WIN]));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/");

    const switcher = await screen.findByLabelText("Game");
    expect(switcher.closest("header")).not.toBeNull();
    expect(screen.getAllByLabelText("Game")).toHaveLength(1);
    expect(
      within(switcher)
        .getAllByRole("option")
        .map((o) => o.textContent),
    ).toEqual(["Dawn of War IV", "World of Warcraft"]);
    expect(switcher).toHaveValue("dow4");
  });

  it("asks for the game picked in the header, and keeps it in the address", async () => {
    const calls = stubApi(() => json([WIN]));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/?result=win");

    await userEvent.selectOptions(await screen.findByLabelText("Game"), "World of Warcraft");

    await vi.waitFor(() => {
      expect(calls.map((c) => c.url)).toContain("/api/v1/matches?limit=200&game=wow");
    });
    expect(screen.getByRole("link", { name: "Media" })).toHaveAttribute("href", "/media?game=wow");
    expect(screen.getByRole("link", { name: "Replays" })).toHaveAttribute("href", "/?game=wow");
    expect(screen.getByLabelText("Result")).toHaveValue("");

    expect(document.documentElement.dataset.accent).toBe("pink");

    await userEvent.selectOptions(screen.getByLabelText("Game"), "Dawn of War IV");
    expect(await screen.findByLabelText("Result")).toHaveValue("win");
  });

  it("opens on the game in the address, so a reload or a shared link keeps it", async () => {
    const calls = stubApi(() => json([WIN]));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/?game=wow");

    expect(await screen.findByLabelText("Game")).toHaveValue("wow");
    expect(calls.map((c) => c.url)).toContain("/api/v1/matches?limit=200&game=wow");
    expect(document.documentElement.dataset.accent).toBe("pink");
  });

  it("wears the accent the player chose for each game, and pink where they chose none", async () => {
    stubApi(() => json([WIN]));
    serverPreferences({ games: ["dow4", "wow"], accents: { wow: "gold" } });
    renderApp("/?game=dow4");

    const switcher = await screen.findByLabelText("Game");
    expect(document.documentElement.dataset.accent).toBe("pink");
    await userEvent.selectOptions(switcher, "World of Warcraft");
    await vi.waitFor(() => {
      expect(document.documentElement.dataset.accent).toBe("gold");
    });
    await userEvent.selectOptions(switcher, "Dawn of War IV");
    await vi.waitFor(() => {
      expect(document.documentElement.dataset.accent).toBe("pink");
    });
  });

  it("keeps a record baseline per game", async () => {
    stubApi(({ url }) => (url.startsWith("/api/v1/matches") ? json([WIN, LOSS]) : json([])));
    serverPreferences({ games: ["dow4", "wow"] });
    recordBaselines.set("wow", { wins: 10, losses: 15, since: null });
    renderApp("/?game=wow");

    const stats = await screen.findByRole("region", { name: "Your record" });
    expect(await within(stats).findByText("Over 27 keys")).toBeVisible();
  });

  it("shows no switcher and leaves links alone while the server shows one game", async () => {
    stubApi(() => json([WIN]));
    renderApp("/");

    await screen.findByText("Tarsis Ultra");
    expect(screen.queryByLabelText("Game")).toBeNull();
    expect(screen.getByRole("link", { name: "Replays" })).toHaveAttribute("href", "/");
    expect(screen.getByRole("link", { name: "Media" })).toHaveAttribute("href", "/media");
    expect(document.documentElement.dataset.accent).toBe("pink");
  });

  it("scopes the record to the one game the server shows, whichever it is", async () => {
    stubApi(({ url }) => (url.startsWith("/api/v1/matches") ? json([WIN, LOSS]) : json([])));
    serverPreferences({ games: ["wow"] });
    recordBaselines.set("wow", { wins: 10, losses: 15, since: null });
    renderApp("/");

    const stats = await screen.findByRole("region", { name: "Your record" });
    expect(await within(stats).findByText("Over 27 keys")).toBeVisible();
    expect(screen.queryByLabelText("Game")).toBeNull();
  });

  it("shows a dash, not 0 fights, for an unfinished match", async () => {
    stubApi(() => json([UNFINISHED]));
    renderApp("/");
    const rows = await screen.findAllByRole("row");
    expect(
      within(rows[1] ?? document.body)
        .getAllByRole("cell")
        .at(-1),
    ).toHaveTextContent("–");
  });

  it("sorts by a column and filters by result", async () => {
    stubApi(() => json([LOSS, WIN, UNFINISHED]));
    renderApp("/");
    await screen.findByText("Tarsis Ultra");
    expect(screen.getByRole("columnheader", { name: /Date/ })).toHaveAttribute(
      "aria-sort",
      "descending",
    );

    await userEvent.click(screen.getByRole("button", { name: /Duration/ }));
    expect(screen.getByRole("columnheader", { name: /Duration/ })).toHaveAttribute(
      "aria-sort",
      "descending",
    );
    expect(firstCells()).toEqual([
      "Dec 1, 2026 10:05 AM",
      "Dec 2, 2026 9:30 PM",
      "Nov 30, 2026 8:00 AM",
    ]);
    await userEvent.click(screen.getByRole("button", { name: /Duration/ }));
    expect(firstCells()).toEqual([
      "Nov 30, 2026 8:00 AM",
      "Dec 2, 2026 9:30 PM",
      "Dec 1, 2026 10:05 AM",
    ]);

    await userEvent.selectOptions(screen.getByLabelText("Result"), "loss");
    expect(firstCells()).toEqual(["Dec 2, 2026 9:30 PM"]);
    await userEvent.selectOptions(screen.getByLabelText("Result"), "");
    expect(firstCells()).toHaveLength(3);
  });

  it("offers to show every result when a filter leaves nothing", async () => {
    stubApi(() => json([WIN]));
    renderApp("/?result=loss");

    expect(await screen.findByRole("heading", { name: "No match with this result" })).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Show every result" }));
    expect(await screen.findByText("Tarsis Ultra")).toBeVisible();
  });

  it("asks the server for the game in the address", async () => {
    const calls = stubApi(() => json([WIN]));
    renderApp("/?game=dow4");
    await screen.findByText("Tarsis Ultra");
    expect(calls.map((c) => c.url)).toEqual([
      "/api/v1/auth/state",
      "/api/v1/matches?limit=200&game=dow4",
    ]);
  });

  it("explains how to send a Player.log when there is no match", async () => {
    stubApi(() => json([]));
    renderApp("/");

    expect(await screen.findByRole("heading", { name: "No matches yet" })).toBeInTheDocument();
    expect(screen.queryByLabelText("Result")).toBeNull();
    expect(screen.getByText(/--data-binary @Player\.log/)).toHaveTextContent(
      /^curl -H "Authorization: Bearer \$TOKEN" .*\/api\/v1\/logs\/dow4$/,
    );
    expect(screen.getByRole("link", { name: "Add a device" })).toHaveAttribute(
      "href",
      "/account/devices",
    );
  });

  it("shows the server error message on other failures", async () => {
    stubApi(() => json({ error: "storage error" }, 500));
    renderApp("/");
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("The server could not answer. It said:storage error");
  });

  it("says the server does not answer, and tries again on request", async () => {
    let up = false;
    stubApi(() => json([WIN]));
    const answer = vi.mocked(fetch);
    vi.stubGlobal(
      "fetch",
      vi.fn((url: string, init?: RequestInit) =>
        up || url === "/api/v1/auth/state"
          ? answer(url, init)
          : Promise.reject(new TypeError("Failed to fetch")),
      ),
    );
    renderApp("/");

    expect(
      await screen.findByRole("heading", { name: "The server does not answer" }, { timeout: 5000 }),
    ).toBeVisible();
    expect(screen.queryByText("Failed to fetch")).toBeNull();
    up = true;
    await userEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(await screen.findByText("Tarsis Ultra")).toBeVisible();
  }, 10_000);
});

describe("MatchListPage starting record", () => {
  it("saves a starting in-game record, adds newer matches, and resets back to tracked matches", async () => {
    stubApi(({ url }) => (url.startsWith("/api/v1/matches") ? json([WIN, LOSS]) : json([])));
    const user = userEvent.setup();
    renderApp("/");

    const stats = await screen.findByRole("region", { name: "Your record" });
    expect(within(stats).getByText("50%")).toBeVisible();

    await user.click(within(stats).getByText("Starting record"));

    const winsInput = within(stats).getByLabelText("In-game wins");
    const lossesInput = within(stats).getByLabelText("In-game losses");
    await user.clear(winsInput);
    await user.type(winsInput, "10");
    await user.clear(lossesInput);
    await user.type(lossesInput, "15");
    await user.click(within(stats).getByRole("button", { name: "Save" }));

    expect(await within(stats).findByText("40%")).toBeVisible();
    expect(within(stats).getByText("Over 25 matches")).toBeVisible();
    expect(Object.fromEntries(recordBaselines)).toEqual({
      dow4: { wins: 10, losses: 15, since: "2026-12-02T21:30:00" },
    });

    await user.click(within(stats).getByRole("button", { name: "Reset" }));
    expect(await within(stats).findByText("50%")).toBeVisible();
    expect(within(stats).getAllByText("Over 2 matches")).toHaveLength(2);
    expect(recordBaselines.size).toBe(0);
  });

  it("shows the starting record the server holds", async () => {
    stubApi(({ url }) => (url.startsWith("/api/v1/matches") ? json([WIN, LOSS]) : json([])));
    recordBaselines.set("dow4", { wins: 10, losses: 15, since: null });
    renderApp("/");

    const stats = await screen.findByRole("region", { name: "Your record" });
    expect(await within(stats).findByText("Over 27 matches")).toBeVisible();
  });
});
