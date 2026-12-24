import { describe, expect, it } from "vitest";
import {
  factionOf,
  gameLabel,
  gameShortLabel,
  itemOf,
  mapName,
  matchPanels,
  modeLabel,
  pickGame,
} from "./games";
import { listPath, rememberView } from "./listing";
import { championName, lolDetail, lolTeamColor, lolTeamName } from "./lol";
import { wowKey } from "./wow";
import { paths } from "./paths";

describe("the game registry", () => {
  it("keeps the Dawn of War IV match page as it was, Progression included", () => {
    expect(matchPanels("dow4")).toEqual(["scoreboard", "progression", "recording"]);
  });

  it("gives a World of Warcraft key the shared header and video, and says when the log starts mid-key", () => {
    expect(matchPanels("wow")).toEqual(["scoreboard", "logNote", "recording"]);
  });

  it("gives a League of Legends match the scoreboard, LoL breakdown, and recording", () => {
    expect(matchPanels("lol")).toEqual(["scoreboard", "lolDetails", "recording"]);
    expect(gameLabel("lol")).toBe("League of Legends");
    expect(gameShortLabel("lol")).toBe("LoL");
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

describe("what each game calls its items", () => {
  it("names a Dawn of War IV match a match and a World of Warcraft key a key, in both languages", () => {
    expect([itemOf("dow4", "en").one, itemOf("dow4", "en").other]).toEqual(["match", "matches"]);
    expect([itemOf("dow4", "fr").one, itemOf("dow4", "fr").other]).toEqual(["match", "matchs"]);
    expect([itemOf("wow", "en").one, itemOf("wow", "en").other]).toEqual(["key", "keys"]);
    expect(itemOf("wow", "fr")).toEqual({ one: "clé", other: "clés", feminine: true });
  });
});

describe("World of Warcraft names", () => {
  it("names the Season 2 dungeons in both languages, by the slug the server sends", () => {
    expect(mapName("wow", "the_blinding_vale", "en")).toBe("The Blinding Vale");
    expect(mapName("wow", "the_blinding_vale", "fr")).toBe("Le val Aveuglant");
    expect(mapName("wow", "not_in_season_two", "en")).toBe("not_in_season_two");
    expect(mapName("dow4", "Tarsis Ultra", "fr")).toBe("Tarsis Ultra");
  });

  it("reads the key level from the mode", () => {
    expect(modeLabel("wow", "mythic_plus_12")).toBe("+12");
    expect(modeLabel("wow", "pushing")).toBe("Pushing");
    expect(modeLabel("dow4", "annihilation")).toBe("Annihilation");
  });

  it("gives a class its colour and a spec its name, and an unknown role a neutral look", () => {
    expect(factionOf("wow", "shaman_elemental", "fr")).toMatchObject({
      name: "Chaman",
      detail: "Élémentaire",
      color: "var(--wow-class-shaman)",
    });
    expect(factionOf("wow", "death_knight_blood", "en")).toMatchObject({
      name: "Death Knight",
      detail: "Blood",
    });
    expect(factionOf("wow", "unknown", "en")).toMatchObject({
      name: "Unknown",
      color: "var(--faction-unknown)",
    });
    expect(factionOf("wow", "spec_9999", "fr").name).toBe("Inconnu");
  });

  it("tells a log that opened inside the key", () => {
    expect(wowKey({ log_start: { kind: "mid_key", unlogged_ms: 5 }, ended: {} })).toEqual({
      midKey: true,
    });
    expect(wowKey({ log_start: { kind: "key_start" } })).toEqual({ midKey: false });
    expect(wowKey({ session_id: "S1" })).toBeNull();
    expect(wowKey(null)).toBeNull();
  });
});

describe("a list filter", () => {
  it("is kept for each game and comes back with it", () => {
    rememberView("wow", { outcome: "loss", sort: "duration", order: "asc" });
    expect(listPath("wow")).toBe("/?game=wow&result=loss&sort=duration&order=asc");
    expect(listPath("dow4")).toBe("/?game=dow4");
    sessionStorage.clear();
  });
});

describe("League of Legends support", () => {
  it("names a match in English and a feminine partie in French", () => {
    expect([itemOf("lol", "en").one, itemOf("lol", "en").other]).toEqual(["match", "matches"]);
    expect(itemOf("lol", "fr")).toEqual({ one: "partie", other: "parties", feminine: true });
  });

  it("formats champion slugs and maps cleanly", () => {
    expect(championName("lee_sin")).toBe("Lee Sin");
    expect(championName("kaisa")).toBe("Kai'Sa");
    expect(factionOf("lol", "lee_sin")).toMatchObject({
      name: "Lee Sin",
      color: "var(--lol-champion)",
    });
    expect(mapName("lol", "summoners_rift", "en")).toBe("Summoner's Rift");
    expect(mapName("lol", "map11", "fr")).toBe("Faille de l’invocateur");
    expect(lolTeamName("blue", "en")).toBe("Blue team");
    expect(lolTeamName("red", "fr")).toBe("Équipe rouge");
    expect(lolTeamColor("blue")).toBe("var(--lol-team-blue)");
    expect(lolTeamColor("red")).toBe("var(--lol-team-red)");
  });

  it("extracts KPIs, objectives, phase deaths, and item timings from match detail", () => {
    expect(lolDetail(null)).toBeNull();
    expect(lolDetail({})).toBeNull();
    expect(
      lolDetail({
        kpis: {
          kills: 7,
          deaths: 2,
          assists: 9,
          kda_ratio: 8.0,
          creep_score: 210,
          cs_per_min: 7.5,
          cs_at_10: 78,
          cs_at_15: 124,
          cs_at_20: 168,
          ward_score: 28.5,
          kill_participation: 0.64,
          phase_deaths: { early: 1, mid: 1, late: 0 },
          dragons_killed: 3,
          heralds_killed: 1,
          horde_killed: 4,
          barons_killed: 1,
          turrets_killed: 6,
          item_timings: [{ t_s: 690, item_id: 6692, display_name: "Eclipse", price: 2900 }],
        },
        players: [{ champion_slug: "lee_sin", team: "blue" }],
      }),
    ).toEqual({
      kpis: {
        kills: 7,
        deaths: 2,
        assists: 9,
        kda_ratio: 8.0,
        creep_score: 210,
        cs_per_min: 7.5,
        cs_at_10: 78,
        cs_at_15: 124,
        cs_at_20: 168,
        ward_score: 28.5,
        kill_participation: 0.64,
        phase_deaths: { early: 1, mid: 1, late: 0 },
        dragons_killed: 3,
        heralds_killed: 1,
        horde_killed: 4,
        barons_killed: 1,
        turrets_killed: 6,
        item_timings: [{ t_s: 690, item_id: 6692, display_name: "Eclipse", price: 2900 }],
      },
      playerTeams: { lee_sin: "blue" },
    });
  });

  it("picks lol when requested and enabled", () => {
    expect(pickGame(["dow4", "wow", "lol"], "lol")).toBe("lol");
    expect(pickGame(["dow4"], "lol", true)).toBe("lol");
  });
});
