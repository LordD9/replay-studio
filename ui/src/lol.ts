import { humanize } from "./format";
import type { Locale } from "./i18n";

/** Display names for champion slugs where simple title-casing misses punctuation or capitalization. */
const CHAMPION_NAMES: Readonly<Record<string, string>> = {
  aurelion_sol: "Aurelion Sol",
  belveth: "Bel'Veth",
  chogath: "Cho'Gath",
  dr_mundo: "Dr. Mundo",
  jarvan_iv: "Jarvan IV",
  kaisa: "Kai'Sa",
  khazix: "Kha'Zix",
  kogmaw: "Kog'Maw",
  ksante: "K'Sante",
  leblanc: "LeBlanc",
  master_yi: "Master Yi",
  miss_fortune: "Miss Fortune",
  nunu_willump: "Nunu & Willump",
  reksai: "Rek'Sai",
  tahm_kench: "Tahm Kench",
  twisted_fate: "Twisted Fate",
  velkoz: "Vel'Koz",
  xin_zhao: "Xin Zhao",
};

const TEAM_NAMES: Readonly<Record<string, Record<Locale, string>>> = {
  blue: { en: "Blue team", fr: "Équipe bleue" },
  red: { en: "Red team", fr: "Équipe rouge" },
};

const TEAM_COLORS: Readonly<Record<string, string>> = {
  blue: "var(--lol-team-blue)",
  red: "var(--lol-team-red)",
};

const MAP_NAMES: Readonly<Record<string, Record<Locale, string>>> = {
  summoners_rift: { en: "Summoner's Rift", fr: "Faille de l’invocateur" },
  howling_abyss: { en: "Howling Abyss", fr: "Abîme hurlant" },
  map11: { en: "Summoner's Rift", fr: "Faille de l’invocateur" },
  map12: { en: "Howling Abyss", fr: "Abîme hurlant" },
};

/** Formats a LoL champion slug such as `lee_sin` -> `Lee Sin`, `kaisa` -> `Kai'Sa`. */
export function championName(slug: string): string {
  const known = CHAMPION_NAMES[slug];
  if (known !== undefined) {
    return known;
  }
  return humanize(slug);
}

/** Localised team side name for `blue` / `red`, or `null` for an unknown team string. */
export function lolTeamName(team: string, locale: Locale): string | null {
  return TEAM_NAMES[team.toLowerCase()]?.[locale] ?? null;
}

/** Colour token for a LoL team side (`blue` / `red`). */
export function lolTeamColor(team: string): string {
  return TEAM_COLORS[team.toLowerCase()] ?? "var(--faction-unknown)";
}

/** Localised map name for known LoL map slugs/ids, or `null`. */
export function lolMapName(map: string, locale: Locale): string | null {
  const key = map
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "");
  return MAP_NAMES[key]?.[locale] ?? null;
}

export interface LolItemTiming {
  t_s: number;
  item_id: number;
  display_name: string;
  price: number;
}

export interface LolPhaseDeaths {
  early: number;
  mid: number;
  late: number;
}

export interface LolKpis {
  kills: number;
  deaths: number;
  assists: number;
  kda_ratio: number;
  creep_score: number;
  cs_per_min: number;
  cs_at_10: number | null;
  cs_at_15: number | null;
  cs_at_20: number | null;
  ward_score: number;
  kill_participation: number | null;
  phase_deaths: LolPhaseDeaths;
  dragons_killed: number;
  heralds_killed: number;
  horde_killed: number;
  barons_killed: number;
  turrets_killed: number;
  item_timings: LolItemTiming[];
}

export interface LolDetail {
  kpis: LolKpis;
  /** Optional champion slug -> team side lookup from `detail.players`. */
  playerTeams: Record<string, string>;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function asNumber(value: unknown, fallback = 0): number {
  return typeof value === "number" && Number.isFinite(value) ? value : fallback;
}

function asOptionalNumber(value: unknown): number | null {
  return typeof value === "number" && Number.isFinite(value) ? value : null;
}

function readItemTimings(value: unknown): LolItemTiming[] {
  if (!Array.isArray(value)) {
    return [];
  }
  const items: LolItemTiming[] = [];
  for (const entry of value) {
    if (!isRecord(entry) || typeof entry.display_name !== "string") {
      continue;
    }
    items.push({
      t_s: asNumber(entry.t_s),
      item_id: asNumber(entry.item_id),
      display_name: entry.display_name,
      price: asNumber(entry.price),
    });
  }
  return items;
}

/** Extracts the KPI and player-team summary that the UI renders from `detail` (`lol::LolMatch`). */
export function lolDetail(detail: unknown): LolDetail | null {
  if (!isRecord(detail) || !isRecord(detail.kpis)) {
    return null;
  }
  const raw = detail.kpis;
  const rawPhase = isRecord(raw.phase_deaths) ? raw.phase_deaths : {};
  const playerTeams: Record<string, string> = {};
  if (Array.isArray(detail.players)) {
    for (const p of detail.players) {
      if (isRecord(p) && typeof p.champion_slug === "string" && typeof p.team === "string") {
        playerTeams[p.champion_slug] = p.team;
      }
    }
  }
  return {
    kpis: {
      kills: asNumber(raw.kills),
      deaths: asNumber(raw.deaths),
      assists: asNumber(raw.assists),
      kda_ratio: asNumber(raw.kda_ratio),
      creep_score: asNumber(raw.creep_score),
      cs_per_min: asNumber(raw.cs_per_min),
      cs_at_10: asOptionalNumber(raw.cs_at_10),
      cs_at_15: asOptionalNumber(raw.cs_at_15),
      cs_at_20: asOptionalNumber(raw.cs_at_20),
      ward_score: asNumber(raw.ward_score),
      kill_participation: asOptionalNumber(raw.kill_participation),
      phase_deaths: {
        early: asNumber(rawPhase.early),
        mid: asNumber(rawPhase.mid),
        late: asNumber(rawPhase.late),
      },
      dragons_killed: asNumber(raw.dragons_killed),
      heralds_killed: asNumber(raw.heralds_killed),
      horde_killed: asNumber(raw.horde_killed),
      barons_killed: asNumber(raw.barons_killed),
      turrets_killed: asNumber(raw.turrets_killed),
      item_timings: readItemTimings(raw.item_timings),
    },
    playerTeams,
  };
}
