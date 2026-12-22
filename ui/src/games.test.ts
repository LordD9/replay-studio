import { describe, expect, it } from "vitest";
import { matchPanels, pickGame } from "./games";
import { paths } from "./paths";

describe("the game registry", () => {
  it("keeps the Dawn of War IV match page as it was, Progression included", () => {
    expect(matchPanels("dow4")).toEqual(["scoreboard", "progression", "recording"]);
  });

  it("gives World of Warcraft the shared panels only, until its parser lands", () => {
    expect(matchPanels("wow")).toEqual(["scoreboard", "recording"]);
  });
});

describe("pickGame", () => {
  it("takes the game asked for when the server shows it", () => {
    expect(pickGame(["dow4", "wow"], "wow")).toBe("wow");
  });

  it("falls back to the first game the server shows", () => {
    expect(pickGame(["dow4", "wow"], null)).toBe("dow4");
    expect(pickGame(["wow"], "dow4")).toBe("wow");
    expect(pickGame(["dow4", "wow"], "diablo")).toBe("dow4");
  });

  it("lets a match page keep its own game when the server no longer shows it", () => {
    expect(pickGame(["dow4"], "wow", true)).toBe("wow");
    expect(pickGame(["dow4"], "diablo", true)).toBe("dow4");
  });
});

describe("paths.inGame", () => {
  it("writes the game after the query already there, or starts one", () => {
    expect(paths.inGame(paths.matches, "wow")).toBe("/?game=wow");
    expect(paths.inGame(paths.storage, "dow4")).toBe("/media?tab=storage&game=dow4");
  });

  it("leaves the address alone without a game", () => {
    expect(paths.inGame(paths.media, null)).toBe("/media");
  });
});
