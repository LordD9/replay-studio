import type { Locale } from "./i18n";

/** A World of Warcraft class, as `wow::role_of_spec` spells it before the spec: lowercase, `_` between words. */
interface WowClass {
  names: Record<Locale, string>;
  /** A colour token of `theme/tokens.css`: the class colour the game itself draws. */
  color: string;
}

const CLASSES: Readonly<Record<string, WowClass>> = {
  death_knight: {
    names: { en: "Death Knight", fr: "Chevalier de la mort" },
    color: "var(--wow-class-death-knight)",
  },
  demon_hunter: {
    names: { en: "Demon Hunter", fr: "Chasseur de démons" },
    color: "var(--wow-class-demon-hunter)",
  },
  druid: { names: { en: "Druid", fr: "Druide" }, color: "var(--wow-class-druid)" },
  evoker: { names: { en: "Evoker", fr: "Évocateur" }, color: "var(--wow-class-evoker)" },
  hunter: { names: { en: "Hunter", fr: "Chasseur" }, color: "var(--wow-class-hunter)" },
  mage: { names: { en: "Mage", fr: "Mage" }, color: "var(--wow-class-mage)" },
  monk: { names: { en: "Monk", fr: "Moine" }, color: "var(--wow-class-monk)" },
  paladin: { names: { en: "Paladin", fr: "Paladin" }, color: "var(--wow-class-paladin)" },
  priest: { names: { en: "Priest", fr: "Prêtre" }, color: "var(--wow-class-priest)" },
  rogue: { names: { en: "Rogue", fr: "Voleur" }, color: "var(--wow-class-rogue)" },
  shaman: { names: { en: "Shaman", fr: "Chaman" }, color: "var(--wow-class-shaman)" },
  warlock: { names: { en: "Warlock", fr: "Démoniste" }, color: "var(--wow-class-warlock)" },
  warrior: { names: { en: "Warrior", fr: "Guerrier" }, color: "var(--wow-class-warrior)" },
};

/** Keyed by `class_spec`, the `role` the server sends for a player. */
const SPECS: Readonly<Record<string, Record<Locale, string>>> = {
  death_knight_blood: { en: "Blood", fr: "Sang" },
  death_knight_frost: { en: "Frost", fr: "Givre" },
  death_knight_unholy: { en: "Unholy", fr: "Impie" },
  demon_hunter_havoc: { en: "Havoc", fr: "Dévastation" },
  demon_hunter_vengeance: { en: "Vengeance", fr: "Vengeance" },
  demon_hunter_devourer: { en: "Devourer", fr: "Dévoreur" },
  druid_balance: { en: "Balance", fr: "Équilibre" },
  druid_feral: { en: "Feral", fr: "Farouche" },
  druid_guardian: { en: "Guardian", fr: "Gardien" },
  druid_restoration: { en: "Restoration", fr: "Restauration" },
  evoker_devastation: { en: "Devastation", fr: "Dévastation" },
  evoker_preservation: { en: "Preservation", fr: "Préservation" },
  evoker_augmentation: { en: "Augmentation", fr: "Augmentation" },
  hunter_beast_mastery: { en: "Beast Mastery", fr: "Maîtrise des bêtes" },
  hunter_marksmanship: { en: "Marksmanship", fr: "Précision" },
  hunter_survival: { en: "Survival", fr: "Survie" },
  mage_arcane: { en: "Arcane", fr: "Arcanes" },
  mage_fire: { en: "Fire", fr: "Feu" },
  mage_frost: { en: "Frost", fr: "Givre" },
  monk_brewmaster: { en: "Brewmaster", fr: "Maître brasseur" },
  monk_mistweaver: { en: "Mistweaver", fr: "Tisse-brume" },
  monk_windwalker: { en: "Windwalker", fr: "Marche-vent" },
  paladin_holy: { en: "Holy", fr: "Sacré" },
  paladin_protection: { en: "Protection", fr: "Protection" },
  paladin_retribution: { en: "Retribution", fr: "Vindicte" },
  priest_discipline: { en: "Discipline", fr: "Discipline" },
  priest_holy: { en: "Holy", fr: "Sacré" },
  priest_shadow: { en: "Shadow", fr: "Ombre" },
  rogue_assassination: { en: "Assassination", fr: "Assassinat" },
  rogue_outlaw: { en: "Outlaw", fr: "Hors-la-loi" },
  rogue_subtlety: { en: "Subtlety", fr: "Finesse" },
  shaman_elemental: { en: "Elemental", fr: "Élémentaire" },
  shaman_enhancement: { en: "Enhancement", fr: "Amélioration" },
  shaman_restoration: { en: "Restoration", fr: "Restauration" },
  warlock_affliction: { en: "Affliction", fr: "Affliction" },
  warlock_demonology: { en: "Demonology", fr: "Démonologie" },
  warlock_destruction: { en: "Destruction", fr: "Destruction" },
  warrior_arms: { en: "Arms", fr: "Armes" },
  warrior_fury: { en: "Fury", fr: "Fureur" },
  warrior_protection: { en: "Protection", fr: "Protection" },
};

const UNKNOWN_PLAYER: Record<Locale, string> = { en: "Unknown", fr: "Inconnu" };

export interface WowRole {
  /** The class name and colour. A player the log gave no spec is "Unknown", in the neutral colour. */
  wowClass: { name: string; color: string };
  /** The spec name, or `null` when the parser does not know it. */
  spec: string | null;
}

/** `shaman_elemental` is the Elemental spec of the Shaman class. A spec id the parser cannot name has no class. */
export function wowRole(role: string, locale: Locale): WowRole {
  const slug = Object.keys(CLASSES).find((c) => role.startsWith(`${c}_`));
  const wowClass = slug === undefined ? undefined : CLASSES[slug];
  return {
    wowClass:
      wowClass === undefined
        ? { name: UNKNOWN_PLAYER[locale], color: "var(--faction-unknown)" }
        : { name: wowClass.names[locale], color: wowClass.color },
    spec: SPECS[role]?.[locale] ?? null,
  };
}

/** The 8 dungeons of Season 2, by the slug the server sends as `map`. */
const DUNGEONS: Readonly<Record<string, Record<Locale, string>>> = {
  kings_rest: { en: "King's Rest", fr: "Repos des rois" },
  temple_of_sethraliss: { en: "Temple of Sethraliss", fr: "Temple de Sephraliss" },
  ruby_life_pools: { en: "Ruby Life Pools", fr: "Bassins de l’Essence rubis" },
  the_blinding_vale: { en: "The Blinding Vale", fr: "Le val Aveuglant" },
  voidscar_arena: { en: "Voidscar Arena", fr: "Arène de la Cicatrice du Vide" },
  den_of_nalorakk: { en: "Den of Nalorakk", fr: "Antre de Nalorakk" },
  murder_row: { en: "Murder Row", fr: "Allée du meurtre" },
  altar_of_fangs: { en: "Altar of Fangs", fr: "Autel des crochets" },
};

/** The dungeon's name in `locale`, or `null` for a slug outside Season 2. */
export function dungeonName(slug: string, locale: Locale): string | null {
  return DUNGEONS[slug]?.[locale] ?? null;
}

/** `mythic_plus_12` is a key of level 12. */
export function keyLevel(mode: string | null): number | null {
  const level = /^mythic_plus_(\d+)$/.exec(mode ?? "")?.[1];
  return level === undefined ? null : Number(level);
}

/** What the page reads of `wow::Run`, the `detail` the server keeps. Nothing else of it crosses to the UI. */
export interface WowKey {
  /** The log opened inside a key already running: the bosses before it are missing. */
  midKey: boolean;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/** `null` for a detail that is not a run: a key stored by an older server. */
export function wowKey(detail: unknown): WowKey | null {
  if (!isRecord(detail) || !isRecord(detail.log_start)) {
    return null;
  }
  return { midKey: detail.log_start.kind === "mid_key" };
}
