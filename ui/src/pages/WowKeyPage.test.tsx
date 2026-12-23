import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { json, renderApp, serverPreferences, stubApi } from "../test/api";
import { recording, WIN, WOW_KEY, WOW_KEY_STORED } from "../test/fixtures";

const KEY_URL = "/matches/wow/2026-08-19T20:00:50-584";

describe("a World of Warcraft key page", () => {
  it("shows the dungeon, the level, the result and the time, the group and the timeline", async () => {
    stubApi(({ url }) =>
      url.startsWith("/api/v1/matches/wow/") ? json(WOW_KEY_STORED) : json([]),
    );
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp(KEY_URL);

    expect(await screen.findByRole("heading", { name: "The Blinding Vale" })).toBeVisible();
    expect(screen.getByText("Depleted")).toBeVisible();
    expect(screen.getByText("+10")).toBeVisible();
    expect(screen.getByText("42:31")).toBeVisible();
    expect(screen.getByText("Aug 19, 2026, 8:00 PM")).toBeVisible();

    const group = screen.getByRole("region", { name: "Group" });
    expect(within(group).getAllByRole("listitem")).toHaveLength(5);
    const you = within(group).getByText("Shaman").closest("li");
    expect(you).toHaveClass("is-you");
    expect(you).toHaveTextContent("ElementalYou");
    expect(within(group).getByText("Death Knight")).toBeVisible();
    expect(within(group).getByText("Unknown")).toBeVisible();

    expect(screen.getByRole("list", { name: "Bosses" })).toHaveTextContent(
      "encounter 3201, killed",
    );
    expect(screen.getByRole("list", { name: "Findings" })).toHaveTextContent("missed interrupt");
    expect(screen.getByText("The log starts in the middle of the key.")).toBeVisible();
  });

  it("says nothing of a log that started with the key", async () => {
    stubApi(() =>
      json({
        ...WOW_KEY_STORED,
        detail: { log_start: { kind: "key_start" }, ended: { kind: "abandoned", at_ms: 1 } },
      }),
    );
    renderApp(KEY_URL);
    await screen.findByRole("heading", { name: "The Blinding Vale" });
    expect(screen.queryByText(/middle of the key/)).toBeNull();
  });

  it("names the key a key everywhere the page names a match, in both languages", async () => {
    localStorage.setItem("replay-studio-locale", "fr");
    stubApi(() => json({ ...WOW_KEY_STORED, media: [] }));
    renderApp(KEY_URL);

    expect(await screen.findByRole("heading", { name: "Le val Aveuglant" })).toBeVisible();
    expect(screen.getByText("Épuisée")).toBeVisible();
    expect(screen.getByRole("region", { name: "Groupe" })).toBeVisible();
    expect(screen.getByText("Chaman")).toBeVisible();
    expect(screen.getByText("Inconnu")).toBeVisible();
    expect(screen.getByText("Élémentaire")).toBeVisible();
    expect(screen.getByRole("button", { name: "Épingler la clé" })).toBeVisible();
    expect(screen.getByText(/La vidéo de cette clé s’affichera ici/)).toBeVisible();
    expect(screen.getByRole("link", { name: /Tous les replays/ })).toBeVisible();
  });

  it("seeks nothing on its own: chapters of the review sit on the same timeline as the markers", async () => {
    stubApi(() =>
      json({
        ...WOW_KEY_STORED,
        media: [recording("b".repeat(64), { stage: "compressed" })],
      }),
    );
    renderApp(KEY_URL);
    await screen.findByRole("heading", { name: "The Blinding Vale" });
    expect(await screen.findAllByText("Death on the first boss")).not.toHaveLength(0);
  });

  it("is not found with the key's own word", async () => {
    stubApi(() => json({ error: "not found" }, 404));
    renderApp(KEY_URL);
    expect(await screen.findByRole("heading", { name: "Key not found" })).toBeVisible();
  });
});

describe("the list of a World of Warcraft key", () => {
  it("shows the dungeon, the level, the result, the time and the date, and the group by class", async () => {
    stubApi(() => json([WOW_KEY]));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/?game=wow");

    await screen.findByRole("columnheader", { name: "Dungeon" });
    const headers = screen.getAllByRole("columnheader");
    expect(headers.map((h) => h.textContent.replace(/[▲▼]/, ""))).toEqual([
      "Date",
      "Dungeon",
      "Level",
      "Players",
      "Result",
      "Duration",
    ]);
    const row = screen.getAllByRole("row")[1];
    expect(row).toHaveTextContent("The Blinding Vale");
    expect(row).toHaveTextContent("+10");
    expect(row).toHaveTextContent("Depleted");
    expect(row).toHaveTextContent("42:31");
    expect(row).toHaveTextContent("ShamanYou");
    expect(screen.getByRole("heading", { name: "Replays" })).toBeVisible();
    expect(await screen.findByRole("region", { name: "Your record" })).toHaveTextContent("1 key");
    expect(screen.queryByText("Starting record")).toBeNull();
  });

  it("filters by what a key can end as, and says so with the key's word", async () => {
    stubApi(() => json([WOW_KEY]));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/?game=wow&result=win");

    expect(await screen.findByText("No key with this result")).toBeVisible();
    const options = within(screen.getByLabelText("Result")).getAllByRole("option");
    expect(options.map((o) => o.textContent)).toEqual([
      "All results",
      "In time",
      "Depleted",
      "Abandoned",
    ]);
  });

  it("tells how keys arrive when there is none, not how a Dawn of War IV match does", async () => {
    stubApi(() => json([]));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/?game=wow");

    expect(await screen.findByRole("heading", { name: "No keys yet" })).toBeVisible();
    expect(screen.getByText(/advanced combat logging/)).toBeVisible();
    expect(within(screen.getByRole("main")).queryByText(/Dawn of War IV/)).toBeNull();
  });

  it("keeps each game's filter while the player goes back and forth", async () => {
    stubApi(({ url }) => (url.includes("game=wow") ? json([WOW_KEY]) : json([WIN])));
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/?game=dow4");

    await userEvent.selectOptions(await screen.findByLabelText("Result"), "Wins");
    await userEvent.selectOptions(screen.getByLabelText("Game"), "World of Warcraft");
    await screen.findByText("The Blinding Vale");
    expect(screen.getByLabelText("Result")).toHaveValue("");

    await userEvent.selectOptions(screen.getByLabelText("Result"), "Depleted");
    await userEvent.selectOptions(screen.getByLabelText("Game"), "Dawn of War IV");
    expect(await screen.findByLabelText("Result")).toHaveValue("win");

    await userEvent.selectOptions(screen.getByLabelText("Game"), "World of Warcraft");
    expect(await screen.findByLabelText("Result")).toHaveValue("loss");
  });
});
