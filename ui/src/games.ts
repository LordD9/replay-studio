import type { Game } from "./api/generated/Game";
import { humanize } from "./format";
import type { Locale } from "./i18n";
import { dungeonName, keyLevel, wowRole } from "./wow";
import { championName, lolMapName } from "./lol";

/** How a faction looks everywhere. Names stay as the game shows them, in every language. */
export interface Faction {
  name: string;
  /** A colour token of `theme/tokens.css`. */
  color: string;
  /** SVG path data on a 24 x 24 grid, filled with `evenodd`. */
  icon: string;
  /** What tells two players of one faction apart, such as a spec. */
  detail?: string;
}

/**
 * What a game calls one thing it records, in one language. Lowercase, as in the middle of a sentence:
 * the French `feminine` picks the article and the agreement ("Aucun match", "Aucune clé").
 */
export interface Item {
  one: string;
  other: string;
  feminine: boolean;
}

/** A line of the match header. The same id is the same line for every game. */
export type Fact = "mode" | "level" | "duration" | "date" | "game";

/** A column of the replay list. The same id is the same cell for every game. */
export type ListColumn = "date" | "map" | "level" | "players" | "outcome" | "duration" | "fights";

/** A block of the match page. The same id is the same component for every game. */
export type MatchPanel = "scoreboard" | "logNote" | "progression" | "lolDetails" | "recording";

interface GameInfo {
  label: string;
  /** A short label for compact controls, when a game has a common abbreviation. */
  shortLabel?: string;
  /** What the game calls one match, the only place a page learns it. */
  item: Readonly<Record<Locale, Item>>;
  /** The match page's blocks, top to bottom. */
  panels: readonly MatchPanel[];
  /** What the header says under the title, left to right. */
  facts: readonly Fact[];
  /** A team is numbered in DoW4, WoW's one team is the group, and LoL uses blue/red sides. */
  teamNames: "numbered" | "group" | "side";
  /** The replay list's columns, left to right. */
  columns: readonly ListColumn[];
  /** Whether the list can start its win and loss record from the player's in-game one. */
  startingRecord: boolean;
  /** Keyed by the `role` the server sends, for a game whose role is a faction. */
  factions: Readonly<Record<string, Faction>>;
}

const DIAMOND = "M12 2.5 L21.5 12 L12 21.5 L2.5 12 Z M12 7.5 L16.5 12 L12 16.5 L7.5 12 Z";

const GAMES_INFO: Record<Game, GameInfo> = {
  dow4: {
    label: "Dawn of War IV",
    item: {
      en: { one: "match", other: "matches", feminine: false },
      fr: { one: "match", other: "matchs", feminine: false },
    },
    panels: ["scoreboard", "progression", "recording"],
    facts: ["mode", "duration", "date", "game"],
    teamNames: "numbered",
    columns: ["date", "map", "players", "outcome", "duration", "fights"],
    startingRecord: true,
    factions: {
      space_marines: {
        name: "Space Marines",
        color: "var(--dow4-faction-space-marines)",
        icon: "M12 1.5 L20.5 4.5 V11 C20.5 16.5 17 20.5 12 22.5 C7 20.5 3.5 16.5 3.5 11 V4.5 Z M7.5 8.5 L12 12 L16.5 8.5 V12 L12 15.5 L7.5 12 Z",
      },
      orks: {
        name: "Orks",
        color: "var(--dow4-faction-orks)",
        icon: "M3 5 L7.5 3 L12 5 L16.5 3 L21 5 V12.5 L17.5 21 H6.5 L3 12.5 Z M7 13 L9.5 17 L12 13 L14.5 17 L17 13 Z M7 8 H10.5 V10.5 H7 Z M13.5 8 H17 V10.5 H13.5 Z",
      },
      necrons: {
        name: "Necrons",
        color: "var(--dow4-faction-necrons)",
        icon: "M12 1.5 A4.5 4.5 0 1 1 12 10.5 A4.5 4.5 0 1 1 12 1.5 Z M12 4 A2 2 0 1 0 12 8 A2 2 0 1 0 12 4 Z M4 11.5 H20 V14 H13.4 V22.5 H10.6 V14 H4 Z",
      },
      adeptus_mechanicus: {
        name: "Adeptus Mechanicus",
        color: "var(--dow4-faction-adeptus-mechanicus)",
        icon: "M9.60 1.27 L14.40 1.27 L14.36 4.36 L15.73 4.92 L17.89 2.71 L21.29 6.11 L19.08 8.27 L19.64 9.64 L22.73 9.60 L22.73 14.40 L19.64 14.36 L19.08 15.73 L21.29 17.89 L17.89 21.29 L15.73 19.08 L14.36 19.64 L14.40 22.73 L9.60 22.73 L9.64 19.64 L8.27 19.08 L6.11 21.29 L2.71 17.89 L4.92 15.73 L4.36 14.36 L1.27 14.40 L1.27 9.60 L4.36 9.64 L4.92 8.27 L2.71 6.11 L6.11 2.71 L8.27 4.92 L9.64 4.36 Z M12 8.5 A3.5 3.5 0 1 0 12 15.5 A3.5 3.5 0 1 0 12 8.5 Z",
      },
    },
  },
  wow: {
    label: "World of Warcraft",
    item: {
      en: { one: "key", other: "keys", feminine: false },
      fr: { one: "clé", other: "clés", feminine: true },
    },
    panels: ["scoreboard", "logNote", "recording"],
    facts: ["level", "duration", "date", "game"],
    teamNames: "group",
    columns: ["date", "map", "level", "players", "outcome", "duration"],
    startingRecord: false,
    factions: {},
  },
  lol: {
    label: "League of Legends",
    shortLabel: "LoL",
    item: {
      en: { one: "match", other: "matches", feminine: false },
      fr: { one: "partie", other: "parties", feminine: true },
    },
    panels: ["scoreboard", "lolDetails", "recording"],
    facts: ["mode", "duration", "date", "game"],
    teamNames: "side",
    columns: ["date", "map", "players", "outcome", "duration", "fights"],
    startingRecord: false,
    factions: {},
  },
};

export function isGame(value: string): value is Game {
  return Object.hasOwn(GAMES_INFO, value);
}

/** Every game the Studio knows, enabled or not. The ones a player sees come from the server's preferences. */
export const ALL_GAMES: readonly Game[] = Object.keys(GAMES_INFO).filter(isGame);

export function gameLabel(game: Game): string {
  return GAMES_INFO[game].label;
}

export function gameShortLabel(game: Game): string {
  return GAMES_INFO[game].shortLabel ?? GAMES_INFO[game].label;
}

export function matchPanels(game: Game): readonly MatchPanel[] {
  return GAMES_INFO[game].panels;
}

export function listColumns(game: Game): readonly ListColumn[] {
  return GAMES_INFO[game].columns;
}

export function headerFacts(game: Game): readonly Fact[] {
  return GAMES_INFO[game].facts;
}

export function teamNames(game: Game): GameInfo["teamNames"] {
  return GAMES_INFO[game].teamNames;
}

export function hasStartingRecord(game: Game): boolean {
  return GAMES_INFO[game].startingRecord;
}

/** What `game` calls one match in `locale`. */
export function itemOf(game: Game, locale: Locale): Item {
  return GAMES_INFO[game].item[locale];
}

/** DoW4 names a map by its scenario id. WoW sends the dungeon's slug, and LoL sends the map id/slug. */
export function mapName(game: Game, map: string, locale: Locale): string {
  if (game === "wow") {
    return dungeonName(map, locale) ?? map;
  }
  if (game === "lol") {
    return lolMapName(map, locale) ?? map;
  }
  return map;
}

/** DoW4 sends the mode as a word. WoW sends `mythic_plus_12`, which is the key level, `+12`. */
export function modeLabel(game: Game, mode: string): string {
  const level = game === "wow" ? keyLevel(mode) : null;
  return level === null ? humanize(mode) : `+${String(level)}`;
}

/**
 * The game the app shows: the one asked for when the server shows it, else the first the server
 * shows. A match page asks for its own game whichever the server shows, since the match exists.
 */
export function pickGame(
  enabled: readonly Game[],
  requested: string | null,
  ownMatch = false,
): Game {
  if (requested !== null && isGame(requested) && (ownMatch || enabled.includes(requested))) {
    return requested;
  }
  return enabled[0] ?? "dow4";
}

/** A role the game data does not know yet still gets a name, a neutral colour and a mark. */
export function factionOf(game: Game, role: string, locale: Locale = "en"): Faction {
  if (game === "wow") {
    const { wowClass, spec } = wowRole(role, locale);
    return { ...wowClass, icon: DIAMOND, ...(spec === null ? {} : { detail: spec }) };
  }
  if (game === "lol") {
    return {
      name: championName(role),
      color: "var(--lol-champion)",
      icon: DIAMOND,
    };
  }
  return (
    GAMES_INFO[game].factions[role] ?? {
      name: humanize(role),
      color: "var(--faction-unknown)",
      icon: DIAMOND,
    }
  );
}
