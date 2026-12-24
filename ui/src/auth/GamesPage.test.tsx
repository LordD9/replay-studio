import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  json,
  renderApp,
  serverPreferences,
  sharedPreferences,
  storedPreferences,
  stubApi,
} from "../test/api";
import { WIN } from "../test/fixtures";

const BOX = { left: 0.02, top: 0.6, width: 0.3, height: 0.4 };

afterEach(() => {
  vi.restoreAllMocks();
});

async function openGames() {
  await userEvent.click(await screen.findByRole("button", { name: "taurine (account)" }));
  await userEvent.click(screen.getByRole("link", { name: "Games" }));
  return await screen.findByRole("heading", { name: "Games" });
}

describe("games page", () => {
  it("enables World of Warcraft from the account menu and the game switcher shows it", async () => {
    stubApi(() => json([WIN]));
    serverPreferences({ minimap: BOX });
    renderApp("/");
    expect(screen.queryByRole("combobox", { name: "Game" })).toBeNull();

    await openGames();
    expect(await screen.findByRole("checkbox", { name: /Dawn of War IV/ })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: /World of Warcraft/ })).not.toBeChecked();
    await userEvent.click(screen.getByRole("checkbox", { name: /World of Warcraft/ }));
    await userEvent.click(screen.getByRole("button", { name: "Save the games" }));

    expect(await screen.findByText("Games saved.")).toBeVisible();
    expect(storedPreferences).toMatchObject({ minimap: BOX, games: ["dow4", "wow"] });
    const switcher = await screen.findByRole("combobox", { name: "Game" });
    expect(within(switcher).getByRole("option", { name: "World of Warcraft" })).toBeVisible();
  });

  it("shows pink for every game until one is chosen", async () => {
    stubApi(() => json([WIN]));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/account/games");

    expect(await screen.findByRole("radio", { name: "Pink, Dawn of War IV" })).toBeChecked();
    expect(screen.getByRole("radio", { name: "Pink, World of Warcraft" })).toBeChecked();
  });

  it("sets the accent of one game when it is picked, keeping the rest of the preferences", async () => {
    stubApi(() => json([WIN]));
    serverPreferences({ games: ["dow4", "wow"], minimap: BOX });
    renderApp("/account/games");

    await userEvent.click(await screen.findByRole("radio", { name: "Gold, World of Warcraft" }));

    expect(await screen.findByText("Colour saved.")).toBeVisible();
    expect(storedPreferences).toMatchObject({
      minimap: BOX,
      games: ["dow4", "wow"],
      accents: { wow: "gold" },
    });
    expect(screen.getByRole("radio", { name: "Gold, World of Warcraft" })).toBeChecked();
    expect(screen.getByRole("radio", { name: "Pink, Dawn of War IV" })).toBeChecked();
  });

  it("answers a failed save in place and keeps the colour that was saved", async () => {
    stubApi(() => json([WIN]));
    serverPreferences({ games: ["dow4", "wow"], accents: { wow: "blue" } });
    renderApp("/account/games");
    await screen.findByRole("radio", { name: "Blue, World of Warcraft" });
    vi.stubGlobal("fetch", () => Promise.resolve(json({ error: "disk full" }, 500)));

    await userEvent.click(screen.getByRole("radio", { name: "Red, World of Warcraft" }));

    expect(await screen.findByRole("alert")).toBeVisible();
    expect(screen.getByRole("radio", { name: "Blue, World of Warcraft" })).toBeChecked();
  });

  it("turns a game off and keeps the others", async () => {
    stubApi(() => json([WIN]));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/account/games");

    await userEvent.click(await screen.findByRole("checkbox", { name: /Dawn of War IV/ }));
    await userEvent.click(screen.getByRole("button", { name: "Save the games" }));

    await waitFor(() => {
      expect(storedPreferences.games).toEqual(["wow"]);
    });
  });

  it("asks for at least one game and sends nothing without one", async () => {
    stubApi(() => json([WIN]));
    renderApp("/account/games");

    await userEvent.click(await screen.findByRole("checkbox", { name: /Dawn of War IV/ }));
    sharedPreferences.length = 0;
    await userEvent.click(screen.getByRole("button", { name: "Save the games" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("Pick at least one game.");
    expect(sharedPreferences).toEqual([]);
  });
});
