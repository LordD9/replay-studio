---
patch: "12.1.7"
season: "Midnight Season 2"
specs: [druid_restoration]
topics: [mythic-plus, healing, ramp, cooldowns, damage, defensives, utility, hero-talents, gear, mistakes]
---

# Restoration Druid in Mythic+

Retail patch 12.1.7, Midnight Season 2. Most advice comes from Voulk, who writes the Wowhead guides and QE Live, and from nance's Dreamgrove compendium. Method's guide (Birra) and Maxroll's guide (Rycn) are cited as guides only. SimulationCraft does not model healing, so it is used for spell data and for the damage rotation only. One video is cited, Vick's 12.1.5 update (a proven player; no 12.1.7 video was found); the Voulk QE Live values are not read here. Tag `P12.1` or `P12.1.5` marks a claim whose newest source predates 12.1.7. Where sources disagree on the same question, both values are written at low confidence.

## Patch and season
<!-- kind: patch -->

- Patch 12.1.7 (Echoes of the Worldcore) is the live retail patch; Blizzard's hotfix post of 21 December 2026 is filed under it. [L1 high | rdr-wow-12-1-7-notes, rdr-wow-hotfixes-2026-12-21]
- The copy of the 12.1.7 notes that was fetched has no Restoration Druid entry. Method says 12.1.7 changed Restoration Druid only through a minor Omnium Folio update. [L1 high | rdr-wow-12-1-7-notes, rdr-method-resto-intro]
- Midnight Season 2 is the current Mythic+ season. Wowhead's Restoration pages were updated on 17 December, Method's on 10 December. [L3 high | rdr-wowhead-resto-mplus, rdr-wowhead-resto-overview, rdr-method-resto-intro]
- The Dreamgrove compendium is dated patch 12.1, updated 23 August 2026, so it predates the 12.1.5 Nature's Bounty redesign and the October and November tuning. [L3 high P12.1 | rdr-dreamgrove-compendium]
- Patch 12.1 redesigned much of the spec; later hotfixes retuned it. Advice from Season 1 or from before 12.1 is out of date. [L1 high P12.1.5 | rdr-wow-12-1-notes, rdr-wow-12-1-5-notes, rdr-wow-hotfixes-12-1, rdr-wow-hotfixes-12-1-5]

## Role in Mythic+
<!-- kind: role -->

- Restoration is a heal-over-time (HoT) healer. It layers HoTs before damage, boosts them with cooldowns and heals the group through sustained damage. It can concentrate HoTs on one ally for strong single-target healing. [L3 high | rdr-wowhead-resto-overview, rdr-method-resto-playstyle]
- Wowhead calls the spec almost famously viable in Mythic+ and Season 2 a particularly good season for it: potent but not best damage, unrivalled healing, and the strongest raid buff in the game. [L3 med | rdr-wowhead-resto-mplus]
- Wowhead strengths in M+: healing that scales to almost any number, a Mastery suited to small groups, high sustained single-target damage and decent AoE damage, and a wide utility kit. Weaknesses: a complex damage rotation with five DoTs, and many maintenance buttons that make the rotation feel full before you have Haste. [L3 high | rdr-wowhead-resto-mplus]
- Wowhead adds that Restoration brings so much healing in M+ that it can heal through more mistakes than most other specs. Unavoidable damage is yours to heal; avoidable damage you do what you can about. [L3 med | rdr-wowhead-resto-rotation]
- On 27 October 2026 Blizzard said Restoration was behind other healers at handling burst damage in dungeons but performing well in raid, and buffed talents favoured in five-player groups. Later guides are written after that tuning. [L1 high P12.1.5 | rdr-wow-hotfixes-12-1-5]
- Healing philosophy in Midnight: more sustained and less burst-driven than before, but Restoration still relies on well-timed windows. Pre-HoTing before major damage beats reacting after it. [L4 med | rdr-method-resto-playstyle]
- The healer in M+ has little free time: Wowhead and Method say damage is secondary to keeping the group alive until you are comfortable. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Maxroll says healers do very little damage in Midnight, so it treats healing as the job and damage as extra. [L4 med P12.1.5 | rdr-maxroll-resto-mplus]

## Changes that old advice misses
<!-- kind: tuning -->

- Patch 12.1.0 added the talents Overgrowth and Flash of Clarity. Overgrowth makes the Regrowth after Nature's Swiftness apply Lifebloom, Rejuvenation and the Wild Growth HoT to an ally. Flash of Clarity makes Omen of Clarity raise Regrowth healing by 40%. [L1 high | rdr-wow-12-1-notes, rdr-method-resto-intro]
- 12.1.0 redesigned Innervate to regenerate 25% of the target's maximum mana over 8 seconds, instead of making spells free. The live Wowhead tooltip on 22 December reads 20%, and Method and Maxroll still copy 25%. Treat 20% as the live value and 25% as the 12.1.0 value. [L4 low | rdr-wow-12-1-notes, rdr-wowhead-spell-tooltips, rdr-method-resto-intro]
- 12.1.0 redesigned Abundance: with at least 5 Rejuvenations active, Regrowth costs less and crits more. The 12.1.0 notes say 50%. The live tooltip and spell data say 60% for both, and Wowhead and Method agree. [L1 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata, rdr-wowhead-resto-overview, rdr-method-resto-intro]
- Tranquility now grows roots at your feet that absorb damage equal to 60% of your health and prevent knockbacks. Incarnation: Tree of Life now casts Regrowth on up to 3 injured nearby allies when you shapeshift. [L1 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata, rdr-wow-12-1-notes]
- Swiftmend's healing rose by 40% of the HoT it consumes, Everbloom's third rank now triggers on Swiftmend (it used to trigger on Soul of the Forest), and Verdant Infusion no longer extends HoTs. [L1 high | rdr-wow-12-1-notes, rdr-method-resto-intro, rdr-wowhead-resto-overview]
- Germination no longer adds 2 seconds to Rejuvenation. Wowhead's ability page still carries the old Germination, Verdant Infusion and Everbloom text, so the official notes win over it. [L1 high | rdr-wow-12-1-notes, rdr-wowhead-resto-abilities]
- 12.1.0 numbers: Mastery: Harmony +15%, all spell and ability healing +6%, Wild Growth healing +20% and mana cost +15%, Verdancy +40%, Rejuvenation mana cost -10%, Regrowth healing -20% and mana cost -10%, Lifebloom mana cost -20%, Passing Seasons now 15 seconds off Nature's Swiftness. [L1 high | rdr-wow-12-1-notes, rdr-method-resto-intro]
- Hotfix 18 August 2026: Restoration healing +4% and damage +20%, because both lagged other healers. [L1 high P12.1 | rdr-wow-hotfixes-12-1]
- Hotfix 25 August 2026: Rejuvenation and Germination healing +15%, Wild Growth +10%, Everbloom heals 5 targets (was 6) for 48% of Lifebloom's final heal (was 40%), the 4-piece set raises Genesis duration by 8 seconds (was 4), Nature's Bounty then copied 10% of Regrowth (was 20%). Blizzard said these target dungeons. [L1 high P12.1 | rdr-wow-hotfixes-12-1]
- Hotfix 27 October 2026: Verdancy healing +60%, Regrowth healing +10%, Improved Swiftmend raises Swiftmend healing by 40% (was 30%). [L1 high P12.1.5 | rdr-wow-hotfixes-12-1-5]
- Patch 12.1.5 redesigned Nature's Bounty: Regrowth heals up to 3 allies with Rejuvenation for 15% of its healing, favouring the lowest health. The live tooltip agrees. [L1 high | rdr-wow-12-1-5-notes, rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata]
- Everbloom on Wowhead's ability page reads 30% splash to 2 targets, while the official hotfix and Method say 5 allies at 48%. Follow the hotfix. [L1 high | rdr-wow-hotfixes-12-1, rdr-method-resto-talents, rdr-wowhead-resto-abilities]

## Healing priorities and ramp
<!-- kind: priority -->

- Keep Efflorescence down all the time in a stacked group. With Lifetreading, which Wowhead's default M+ build takes, keeping Lifebloom up places Efflorescence for you. [L3 high | rdr-wowhead-resto-rotation, rdr-wowhead-resto-overview, rdr-wowhead-resto-abilities]
- Lifebloom needs near 100% uptime. Refresh it in its last 4.5 seconds to get the bloom without letting it drop. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-maxroll-resto-mplus]
- Keep Lifebloom on the target that needs it and will be stacked with the group, so Lifetreading's Efflorescence hits three or more allies. Wowhead names the tank first, Dreamgrove says the one who needs healing, and Method says move it only for spot healing. Place Efflorescence yourself if Lifetreading puts it badly. Vick (12.1.5), one of the top Restoration Druids, keeps Lifebloom on himself most of the time in high keys (66% uptime on himself in a +23 Den of Nalorakk) and moves it to another ally only for spot healing, then back; Wowhead and Dreamgrove put it on the tank or the one who needs healing. The two differ. [L3 low | rdr-wowhead-resto-rotation, rdr-wowhead-resto-abilities, rdr-dreamgrove-compendium, rdr-method-resto-playstyle, rdr-vick-12-1-5-update@2:57, rdr-vick-12-1-5-update@3:50, rdr-vick-12-1-5-update@5:14, rdr-vick-12-1-5-update@6:15]
- Do not move Lifebloom lightly. It resets to one stack on a new target (Wowhead says you lose all 3 stacks). The Apex Everbloom stacks it to 3 by itself every 5 seconds. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-wowhead-resto-abilities]
- Cast Swiftmend on cooldown even if the group is healthy: it brings Power of the Archdruid (two free Rejuvenations), Soul of the Forest, Reforestation, Everbloom and Grove Guardians. Wowhead says even 100% overheal casts are high value. Vick (12.1.5) Swiftmends as much as he can for Soul of the Forest procs, and says the Swiftmend windows are stronger spike heals since the buff to Verdancy (heard "Valency"); with Lifebloom on himself he prefers to Swiftmend another ally first. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-vick-12-1-5-update@2:44, rdr-vick-12-1-5-update@4:10, rdr-vick-12-1-5-update@5:06, rdr-vick-12-1-5-update@5:14]
- Spend the Soul of the Forest proc from Swiftmend on Rejuvenation (or Regrowth), on a target with at least 2 other allies within 20 yards, and before pressing Convoke the Spirits, which can overwrite it. Vick (12.1.5) also Swiftmends right before Convoke or Tranquility, so that the Rejuvenations stay up for Abundance, since Convoke's Regrowths crit under it. [L3 med | rdr-method-resto-playstyle, rdr-method-resto-talents, rdr-vick-12-1-5-update@7:41, rdr-vick-12-1-5-update@8:11]
- Cast Wild Growth in moderate damage or to top the group up after small damage. It is GCD efficient, adds a Mastery stack to everyone, and it is your mana throttle: skip casts in quiet moments if mana is short. Cast it on a target inside the group, not on an isolated player. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-talents]
- Rejuvenation is the ramp spell: keep at least 5 active for Abundance, then alternate Regrowth (the mana-efficient heal, best on a hurt target) and Rejuvenation (slightly higher healing per second, better on a full-health target). Rejuvenation spam without a reason runs you out of mana. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-method-resto-talents]
- Batch Rejuvenation casts. A Swiftmend before Rejuvenation spreads three HoTs instead of one, which keeps Abundance up cheaply. Vick (12.1.5) counts the spread as three Rejuvenations and adds two by hand to get the full 12-second Abundance; the next Swiftmend refreshes Rejuvenations or goes before an AoE Regrowth, which crits under Abundance. Most Soul of the Forest procs go to a Rejuvenation spread, and Regrowths are cast one by one. [L3 med | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-vick-12-1-5-update@4:10, rdr-vick-12-1-5-update@4:23, rdr-vick-12-1-5-update@4:46, rdr-vick-12-1-5-update@4:54]
- With Germination, Rejuvenation can stack twice on a target. Wowhead's raid advice keeps 2 Rejuvenations on the Lifebloom target (yourself); Maxroll's M+ priority list does the same on the Lifebloom target. [L3 med | rdr-wowhead-resto-rotation, rdr-maxroll-resto-mplus]
- Do not waste Omen of Clarity procs (clearcast Regrowth). Maxroll's FAQ puts it next to 100% Lifebloom uptime. [L4 med P12.1.5 | rdr-maxroll-resto-mplus]
- For an emergency, press Nature's Swiftness plus Regrowth, or Swiftmend plus Regrowth. Nature's Swiftness with Overgrowth on yourself also refreshes your HoTs and feeds Photosynthesis for 10 seconds. Vick (12.1.5) calls the Overgrowth Regrowth a quick and dirty way to spot heal; because Lifebloom goes with it to the Nature's Swiftness target, move Lifebloom back afterwards to whoever needs it, himself or another ally. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-vick-12-1-5-update@1:58, rdr-vick-12-1-5-update@6:15]
- Heal in telegraphed burst (such as Alerting Shrill in Ara-Kara) with 5-6 seconds of prep: Efflorescence and Lifebloom down, Rejuvenation on the group (DPS first, tanks are rarely hurt by this), Wild Growth as the cast starts, Swiftmend on one ally while Lifebloom is on another, then Regrowth on the most hurt. You get only 2-3 casts inside the damage window. [L3 med | rdr-wowhead-resto-rotation]
- For a dangerous DoT on one ally: 1-2 Rejuvenations, then Swiftmend as damage ticks, then Regrowth, then Nature's Swiftness if needed. Keep Lifebloom and Efflorescence active the whole pull in such sections. [L3 med | rdr-wowhead-resto-rotation]
- Use Wrath in downtime to regain mana through Master Shapeshifter. With constant damage, wait for Abundance to drop before spamming Wrath, since it is more efficient there than mid-Abundance. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Everbloom synergy: keep Lifebloom, 2 Rejuvenations and a Regrowth HoT on the Lifebloom target, then Swiftmend it on cooldown, because the Apex's bloom scales with the HoTs on that target. Wowhead and Method frame this for raid, with yourself as the target. [L3 med | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Dreamgrove's M+ loop: Lifebloom on a target that will be stacked, spread Rejuvenation with Power of the Archdruid before heavy hits, Regrowth on a non-Lifebloom target for the Rampant Growth cleave, Convoke for big group healing. [L3 med P12.1 | rdr-dreamgrove-compendium]
- Before each pull: Mark of the Wild (lasts 1 hour), Symbiotic Relationship on another player (Method says the tank, Wowhead any squishy DPS), flask and food, and Rejuvenations a few seconds before the fight if there is damage at the start. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-simc-druid-spelldata]

## Cooldowns and when
<!-- kind: cooldowns -->

- Tranquility: 3-minute cooldown, 6-second channel, heals everyone within 40 yards, with Flourish extending all HoTs by 2 seconds per second of channel and roots absorbing 60% of your health. [L1 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata, rdr-method-resto-playstyle]
- In dungeons Tranquility is used for its own healing more than for ramp: press it when the group is in danger. Method says reserve it for big AoE windows but an emergency use is fine; Maxroll calls it strong enough to recover a group with no HoTs out. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-maxroll-resto-mplus]
- To ramp Tranquility (15-20 seconds ahead): Swiftmend, many Rejuvenations, Swiftmend, Rejuvenation, Wild Growth, Tranquility, then as many Regrowths as you need. Flourish extends the HoTs and Nature's Bounty makes the Regrowths smart-heal. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Convoke the Spirits: 2-minute base cooldown and 16 spells over 4 seconds; Cenarius' Guidance halves the cooldown and cuts spells and duration by 25%. Method gives it as a 1-minute cooldown and Wowhead as 12-16 spells. [L3 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata, rdr-method-resto-playstyle, rdr-wowhead-resto-rotation]
- Convoke form in M+: cast it in caster form when you need healing and in Cat Form when you want damage. Method, for damage, casts it right after a first Ferocious Bite to regain 5 combo points; Maxroll prefers healing because healers do little damage. Cast Wild Growth beforehand so Flourish has more HoTs to extend. [L3 med | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-maxroll-resto-mplus]
- Convoke with Keeper of the Grove can summon up to five Grove Guardians, for a 25% healing boost during the window. [L4 med | rdr-method-resto-playstyle]
- Incarnation: Tree of Life: 3-minute base cooldown, 30 seconds, healing +10%, Rejuvenation healing +40% and cost -30%, Wild Growth hits 2 more targets, Wrath +20% and instant, Regrowth instant. With Cenarius' Guidance it can come back about every 1:40. [L3 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata, rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Use Incarnation 10-12 seconds before major damage, before the Rejuvenation casts. Its duration pauses while you channel Tranquility, so combining them is good. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Convoke or Incarnation: Wowhead says Convoke is the burstier default and Incarnation suits movement-heavy fights because Regrowth becomes instant. Do not hold either cooldown just in case. [L3 high | rdr-wowhead-resto-talents, rdr-wowhead-resto-overview, rdr-wowhead-resto-rotation]
- Innervate: 3-minute cooldown, 40 yards. Wowhead says you will usually keep it for yourself and may share it; Method says use it early and often in high-intensity pulls. [L3 high | rdr-wowhead-resto-abilities, rdr-method-resto-playstyle, rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata]
- Nature's Swiftness has a 60-second cooldown; Passing Seasons takes 15 seconds off it. [L3 high | rdr-simc-druid-spelldata, rdr-method-resto-intro, rdr-wowhead-resto-abilities]
- Tier set (Bark of the Enigmatic Dreamwatcher): the 2-piece gives Rejuvenation a 15% chance to grant Genesis (HoTs +15% for 8 seconds); the 4-piece makes Nature's Swiftness, Tranquility, Incarnation or Convoke grant Genesis every time and adds 8 seconds. Wowhead puts it at 10-15% of your healing. Maxroll's text still says 25% and a 4-second extension, so it is out of date there. [L1 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata, rdr-wowhead-resto-bis, rdr-wow-hotfixes-12-1, rdr-maxroll-resto-mplus]

## Damage contribution
<!-- kind: damage -->

- Wowhead says Restoration's damage is potent but not the best, and that Rake and Rip make up much of its damage in M+. Damage is the free-time job: heal first. [L3 med | rdr-wowhead-resto-mplus, rdr-wowhead-resto-abilities, rdr-wowhead-resto-rotation]
- Cat or caster: in 12.0.5 most caster spells were buffed. Wowhead says Cat Form damage is fine single target but far behind in AoE, and recommends the caster rotation in competitive keys. Wowhead's rotation page calls Cat weaving the highest-damage playstyle in raid and M+, and Method has Wildstalker weave in Cat Form by default. [L3 low | rdr-wowhead-resto-talents, rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- The Dreamgrove damage list (also SimulationCraft's default Restoration list) casts Cat abilities only when Circle of the Wild is talented. Otherwise it runs caster damage (with a Cat Form window for Heart of the Wild on one target): Sunfire when refreshable, Starsurge under 8 targets, Moonfire, Starfire on several targets, Wrath. It was written in March 2026, before the 12.1 changes. [L3 med P12.0 | rdr-dreamgrove-resto-apl, rdr-simc-resto-apl]
- Cat weaving, Wowhead: Prowl before combat, Rake the highest-health enemy, spread Rake, Rip at 5 combo points, then Swipe on 3 or more targets or Shred on 1-2; on a single target with Rip already up use Ferocious Bite. Put Rake and Shred on your caster bar so Fluid Form shifts you for free. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Method's damage order: caster DoTs (Sunfire, Moonfire), Rake or Shred into Cat Form, Rip then Ferocious Bite at 5 combo points, Swipe for AoE; on a single target Rake from stealth, Heart of the Wild for an empowered Feral Frenzy, Rip at 5 points, Shred. [L4 med | rdr-method-resto-playstyle]
- Maxroll's list: Rip, Ferocious Bite at 4+ combo points, Rake, Shred on a target; in AoE Rip and Rake on as many targets as possible, Thrash, Swipe. Use Call of the Elder Druid (Heart of the Wild) in Cat Form for damage, or in Bear Form to counter a damage event in very high keys. [L4 med P12.1.5 | rdr-maxroll-resto-mplus]
- Mana comes back from damage spells: Master Shapeshifter returns mana on Wrath, Starfire and Starsurge, and a larger amount on a 5-combo-point Rip, Ferocious Bite or Maim. [L3 high | rdr-method-resto-talents, rdr-wowhead-resto-abilities]
- Liveliness is Wowhead's M+ default pick over Master Shapeshifter: more damage, a bit less healing, and it drops a key mana source. [L3 med | rdr-wowhead-resto-abilities, rdr-wowhead-resto-talents]

## Defensives
<!-- kind: defensives -->

- Barkskin: 8 seconds, 20% less damage, 1-minute cooldown, usable while stunned or incapacitated. Wowhead calls it a strong, low-cooldown defensive. [L1 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata, rdr-wowhead-resto-abilities]
- Bear Form raises armor and health, works as a spammable defensive, and Method says to use Barkskin or Bear Form when needed. Frenzied Regeneration is often too big a time investment while healing. [L3 high | rdr-wowhead-resto-abilities, rdr-method-resto-playstyle]
- Ironbark: 12 seconds, 20% less damage taken, 1.5-minute cooldown, on any ally including yourself. Regenerative Heartwood adds 4 seconds and shares your Rejuvenations with the target. [L1 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata, rdr-wowhead-resto-abilities, rdr-method-resto-talents]
- Maxroll's FAQ says to start using Ironbark as a personal defensive. [L4 med P12.1.5 | rdr-maxroll-resto-mplus]
- Passive defence: Ursoc's Spirit (health) is taken in all content, with Matted Fur, Thick Hide, Well-Honed Instincts and Oakskin as defensive nodes. Protective Growth (Keeper of the Grove) works while Regrowth is on you. [L3 high | rdr-wowhead-resto-abilities, rdr-wowhead-resto-overview]
- Tranquility's roots prevent knockbacks and absorb 60% of your health. [L1 high | rdr-wowhead-spell-tooltips, rdr-simc-druid-spelldata]
- Shapeshifting removes roots. Maxroll's trash tips cite this for Glacial Tomb in Den of Nalorakk and Verdant Stomp in the Blinding Vale. [L4 med P12.1.5 | rdr-maxroll-resto-mplus]
- Night Elf Shadowmeld can cancel targeted mechanics or push them to someone else; Method and Maxroll recommend Night Elf for high keys. Troll's Berserking is 10% Haste. [L4 med | rdr-method-resto-stats, rdr-maxroll-resto-mplus]

## Utility
<!-- kind: interrupts_utility -->

- There is no interrupt: Wowhead says Restoration no longer brings a kick. Its group tools are crowd control, a dispel and the best raid buff. [L3 high | rdr-wowhead-resto-mplus]
- Mark of the Wild gives the group 3% Versatility, and Wowhead rates it one of the best group buffs, strongest when you are the only Druid. [L3 high | rdr-wowhead-resto-abilities, rdr-wowhead-resto-mplus]
- Nature's Cure removes Magic, plus Curse and Poison with Improved Nature's Cure, which Restoration gets for free. Remove debuffs as they land because they often deal damage over time. Charges recharge in 8 seconds. [L3 high | rdr-wowhead-resto-mplus, rdr-wowhead-resto-abilities, rdr-simc-druid-spelldata]
- Soothe has niche M+ use and sits in the tree path. Wowhead says you end up with it most of the time. [L3 med | rdr-wowhead-resto-abilities]
- Ursol's Vortex is taken as a pathing node and is the default choice. It slows mobs and pulls them back once; use it for kiting, or with a knockback to stop a group. Many mobs recast afterwards. [L3 high | rdr-wowhead-resto-mplus, rdr-wowhead-resto-abilities]
- Incapacitating Roar (Bear Form, 3 seconds, 10 yards, 30-second cooldown) is Wowhead's last resort when casters are not interrupted, and Method lists it for AoE crowd control. Mighty Bash is a 4-second single-target stun with a 1-minute cooldown. [L3 high | rdr-wowhead-resto-mplus, rdr-wowhead-resto-abilities, rdr-method-resto-playstyle, rdr-simc-druid-spelldata]
- Typhoon is a niche AoE stop that knocks mobs away and can lower group damage by unstacking them; pair it with Ursol's Vortex. Mass Entanglement roots all enemies within 12 yards for 10 seconds. [L3 high | rdr-wowhead-resto-mplus, rdr-wowhead-resto-abilities, rdr-simc-druid-spelldata]
- Stampeding Roar gives allies within 15 yards 60% movement speed for 8 seconds; Improved Stampeding Roar cuts 60 seconds off its cooldown. Rebirth is the battle resurrection, on a 10-minute cooldown. [L3 high | rdr-wowhead-resto-abilities, rdr-wowhead-resto-mplus, rdr-simc-druid-spelldata]
- Wild Charge differs by form: in Cat Form it leaps behind an enemy and dazes it, in Bear Form it charges and roots, and in caster form it flies to an ally. Method calls it one of the most important personal utility picks. [L4 med | rdr-method-resto-talents]
- Symbiotic Relationship copies a small part of the healing you give and receive on the buffed ally. Put it on the tank (Method) or any squishy ally (Wowhead). [L3 med | rdr-wowhead-resto-abilities, rdr-method-resto-playstyle]
- Affix Ascendant: Typhoon and Incapacitating Roar both hit several orbs. Maxroll names Incapacitating Roar first. [L3 high | rdr-wowhead-resto-mplus, rdr-maxroll-resto-mplus]
- Affix Voidbound: bank 5 combo points in Cat Form before the Void Emissary spawns so you can Rip or Ferocious Bite it; do it if incoming damage allows. Maxroll says there is nothing special you can do. [L3 med | rdr-wowhead-resto-mplus, rdr-maxroll-resto-mplus]
- Affix Devour: dispel the healing absorb at once, then heal the rest (Wowhead: Swiftmend one ally and Regrowth another); ask other dispellers to help. Wowhead says Restoration handles the orb affix (Pulsar) well because of mobility. [L3 high | rdr-wowhead-resto-mplus, rdr-maxroll-resto-mplus]
- Wowhead has one talent build for all eight Season 2 dungeons. Its per-dungeon tips are marked as to come after the season began. [L3 high | rdr-wowhead-resto-mplus]

## Hero talents in M+
<!-- kind: talents -->

- Wowhead marks Wildstalker as the best M+ build and says the tree choice matters less in M+ than in raid. Dreamgrove always plays Wildstalker in M+, Maxroll says it beats Keeper of the Grove in most scenarios, and Method gives it as the recommended M+ build. [L3 high | rdr-wowhead-resto-talents, rdr-dreamgrove-compendium, rdr-maxroll-resto-mplus, rdr-method-resto-talents]
- Wildstalker: strong single-target healing, synergy with the Everbloom Apex, and extra damage in Cat Form. It does not force Cat Form. Thriving Growth gives Symbiotic Blooms, a HoT that raises healing to the target. [L3 high | rdr-wowhead-resto-overview, rdr-wowhead-resto-abilities, rdr-method-resto-talents]
- Wildstalker pick details: Vigorous Creepers adds damage and healing to targets with Thriving Growth effects, Implant guarantees one on Swiftmend and Wild Growth, Bursting Growth pops when you Rejuvenate a target with Symbiotic Blooms. Rejuvenate targets that carry a Symbiotic Bloom first. [L3 med | rdr-wowhead-resto-abilities, rdr-method-resto-playstyle]
- Talent changes in 12.1.5, Vick: Resilient Flourishing replaces Root Network (heard "Road Network"), for more healing per second, because Vigorous Creepers (healing +20%) stays up longer, Symbiotic Blooms last longer and block Rampancy more often, and Bloodseeker Vines last longer and are not lost when the target dies (the target takes 4% damage for longer). He no longer plays Tranquil Mind or Flash of Clarity, and takes Overgrowth and Abundance. [L3 med P12.1.5 | rdr-vick-12-1-5-update@1:16, rdr-vick-12-1-5-update@1:21, rdr-vick-12-1-5-update@1:26, rdr-vick-12-1-5-update@2:07]
- Wowhead marks Green Thumb, Rampancy and Patient Custodian as new Wildstalker passives; it says Patient Custodian raises most HoT healing. [L3 med | rdr-wowhead-resto-abilities]
- Keeper of the Grove: Grove Guardians come from Swiftmend and Wild Growth. Each active guardian adds 5% healing through Harmony of the Grove. It suits burst healing (several guardians at once) and has the Protective Growth defensive. In its raid advice Wowhead says Wild Growth's mana cost limits how many guardians you make. [L3 med | rdr-wowhead-resto-overview, rdr-wowhead-resto-talents, rdr-method-resto-playstyle, rdr-maxroll-resto-mplus]
- Method says Keeper of the Grove loses less if you skip Cat weaving: healing slightly higher, damage lower. Its 12.1 Sylvan Beckoning lets a Swiftmend summon a Dryad that casts a 10% Tranquility, extended by Flourish. [L4 med | rdr-method-resto-playstyle]
- Wowhead's Keeper of the Grove build for M+ exists, and Wowhead's overview says Keeper still plays well. [L3 med | rdr-wowhead-resto-talents, rdr-wowhead-resto-overview]
- Wowhead's default M+ build takes Lifetreading, Liveliness, Convoke the Spirits over Incarnation, and Cat-form damage talents; it calls Verdant Infusion taken in both content types and Power of the Archdruid a key talent. [L3 med | rdr-wowhead-resto-rotation, rdr-wowhead-resto-abilities, rdr-wowhead-resto-talents]
- Dreamgrove says the class tree is flexible for utility and damage if you take all the healing nodes. Method says its M+ layout keeps Incapacitating Roar, Typhoon and Ursol's Vortex reachable. [L3 med | rdr-dreamgrove-compendium, rdr-method-resto-talents]

## Gear and trinkets
<!-- kind: gear -->

- Stats: Wowhead's stat page ranks Intellect, Haste, Mastery, Versatility, Critical Strike; its gear page writes Mastery equal to Haste and Crit weak; Method's M+ line is item level, Haste, Mastery, Versatility, Crit. Item level comes first in all of them, and Dreamgrove tells you to sim with QE Live. [L3 low | rdr-wowhead-resto-stats, rdr-wowhead-resto-bis, rdr-method-resto-stats, rdr-dreamgrove-compendium]
- Wowhead says to follow the same stat priority in raid and M+, except that some very high key players take Versatility for defence. Method suggests more Haste and Versatility for high keys. Vick (12.1.5) says he takes as much Versatility as his gear allows, unchanged since before (the stat named before it is garbled in the transcript). [L3 med | rdr-wowhead-resto-stats, rdr-method-resto-stats, rdr-vick-12-1-5-update@0:30]
- Stat diminishing returns start at 1380 Critical Strike, 1320 Haste, 1380 Mastery and 1620 Versatility rating, and cut 10% per breakpoint. Sockets and Leech each count for about 5 item levels. [L3 med | rdr-wowhead-resto-stats]
- Best raid trinket for Restoration: Soulcoiler Ritual Vessel (item 270162), described as extremely powerful in raid and dungeon; it drops from the first boss. Wavecaller's Seastone (item 270167) is a solid Haste and Intellect stat stick from the Lair boss. [L3 high | rdr-wowhead-resto-bis, rdr-maxroll-resto-mplus]
- M+-only trinkets on Wowhead: Lightspire Core (item 250214, Blinding Vale), called a generically very good trinket, and Unstable Felheart Crystal (item 250255, Murder Row). Maxroll ranks Lightspire Core B tier and Unstable Felheart Crystal in its lowest tier; Maxroll's S tier is Soulcoiler Ritual Vessel, Gebbo's Bottomless Bag and Wavecaller's Seastone. Vick (12.1.5) drops the Seastone for a double on-use with Unstable Felheart Crystal, which Blizzard buffed twice in the past months, so that it is now a very strong external cooldown, "basically your entire health bar" (and stronger in its Mythic version), next to Soulcoiler Ritual Vessel; he and Maxroll disagree on the Crystal. [L3 low | rdr-wowhead-resto-bis, rdr-maxroll-resto-mplus, rdr-vick-12-1-5-update@0:30, rdr-vick-12-1-5-update@1:00, rdr-vick-12-1-5-update@1:02]
- Best weapon is the dagger Jan'thrazet, the Soul Fang (item 271092), from Ula'tek in the raid; the M+ alternative is the staff Staff of the Lightning Serpent (item 159636) from Temple of Sethraliss. Ring: Sickening Signet of Atroxus (item 252258, Voidscar Arena). [L3 high | rdr-wowhead-resto-bis, rdr-maxroll-resto-mplus]
- Wowhead says that if you can get one raid item for keys, take Soulcoiler Ritual Vessel. Wowhead lists a full M+-only set that includes no raid items, and notes some key pieces are missing this season. [L3 med | rdr-wowhead-resto-bis]
- Wowhead says every shoulder drop is poor, so craft Shoulders; its best-in-slot table also lists the bracers and boots as crafted. Catalyst targets: helm from Ula'tek, chest from Nek'zali, gloves from Entombed Sentinels, legs from The Coiled Altar. [L3 med | rdr-wowhead-resto-bis]
- Omnium Folio on Wowhead: take Rune of Unleashed Fire (1279599) for stat uptime; the choices on node 5 give the same healing per second. [L3 med | rdr-wowhead-resto-bis]
- Embellishments: Arcanoweave Lining (armor) and Darkmoon Sigil: Hunt (weapons and offhands). Maxroll calls both very strong. [L3 med | rdr-wowhead-resto-bis, rdr-maxroll-resto-mplus]
- Consumables: Flask of the Blood Knights, Lightfused Mana Potion, Concentrated Silvermoon Health Potion and Thalassian Phoenix Oil on both Method and Maxroll. [L4 high | rdr-method-resto-stats, rdr-maxroll-resto-mplus]
- Enchants differ: weapon Acuity of the Ren'dorei (Method) or Berserker's Rage (Maxroll); legs Sunfire Silk Spellthread (Method) or Arcanoweave Spellthread (Maxroll); food Blooming Feast or Harandar Celebration (Method) or Silvermoon Parade (Maxroll). [L4 low | rdr-method-resto-stats, rdr-maxroll-resto-mplus]

## Common mistakes
<!-- kind: mistakes -->

- Letting Lifebloom drop, or letting it run out before refreshing in the last 4.5 seconds. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle, rdr-maxroll-resto-mplus]
- Moving Lifebloom between targets and losing its stacks. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Holding Swiftmend until someone is hurt; Wowhead says cast it on cooldown for its attached effects. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Holding Tranquility, Convoke or Incarnation just in case; this costs mana and raises the risk of a death. [L3 high | rdr-wowhead-resto-overview, rdr-wowhead-resto-rotation]
- Reacting to damage instead of pre-HoTing 5-6 seconds ahead of telegraphed bursts. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Casting Wild Growth on an isolated player, or casting it on every cooldown with low mana. [L3 high | rdr-method-resto-talents, rdr-wowhead-resto-rotation]
- Spamming Rejuvenation with no reason and running out of mana. [L3 high | rdr-method-resto-talents, rdr-wowhead-resto-rotation]
- Spending Soul of the Forest on a target standing alone, letting it expire, or pressing Convoke first. [L4 med | rdr-method-resto-playstyle]
- Casting Wrath in the middle of an Abundance cycle instead of in downtime. [L3 med | rdr-wowhead-resto-rotation]
- Leaving Efflorescence off the group, or letting Lifetreading drop it under a Lifebloom target who stands alone. [L3 med | rdr-wowhead-resto-rotation, rdr-wowhead-resto-overview]
- Forgetting to apply Symbiotic Relationship or Mark of the Wild before a key. [L3 med | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]
- Refusing Lifebloom on yourself in high keys on the old rule. Vick says he would have judged it in any other season, but in 12.1.5 above +20 it is the only real way to play it: the Apex splash healing needs it, and you are not as tanky as you think (too much spiky and raw damage, even with Versatility and Bear Form). [L3 med P12.1.5 | rdr-vick-12-1-5-update@5:14, rdr-vick-12-1-5-update@7:04, rdr-vick-12-1-5-update@7:13, rdr-vick-12-1-5-update@7:24, rdr-vick-12-1-5-update@7:35]
- Spending too much healing time on damage when the group is not comfortable; damage is secondary. [L3 high | rdr-wowhead-resto-rotation, rdr-method-resto-playstyle]

## Log checks
<!-- kind: log_checks -->

- Wowhead's raid advice is 90% or more uptime on Rejuvenation, Germination and Regrowth on yourself, and 100% on Lifebloom, read from the log's buffs tab. [L3 med | rdr-wowhead-resto-rotation]
- Swiftmend recharges in 15 seconds per charge, so a cast count far below one per 15 seconds of fight time points to held casts. [L5 low]
- Rejuvenation count under 5 when Regrowth is being cast means Abundance was off. [L5 low]
- Tranquility, Convoke or Incarnation unused for several minutes in a key points to a held cooldown. [L5 low]
- Dispellable debuffs that ticked for their full duration while Nature's Cure was ready are missed dispels. [L5 low]

## Spell ids
<!-- kind: spell_ids -->

Ids come from the 12.1.7 build 71586 SpellName table and the SimulationCraft spell data.

- Healing: Rejuvenation 774, Regrowth 8936, Lifebloom 33763, Swiftmend 18562, Wild Growth 48438, Efflorescence 145205 (ground aura 81262), Nature's Swiftness 132158, Soul of the Forest 158478, Power of the Archdruid 392302, Abundance 207383, Omen of Clarity 113043, Flash of Clarity 392220, Germination 155675, Photosynthesis 274902, Verdancy 392325, Lifetreading 1217941, Everbloom 392167 (ranks 1244331 and 1244470), Intensity 1264649, Nature's Bounty 1263879, Overgrowth 203651, Verdant Infusion 392410, Ysera's Gift 145108, Grove Guardians 102693, Mastery: Harmony 77495, Flourish 197721, Improved Swiftmend 470549, Regenerative Heartwood 392116. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Cooldowns: Tranquility 740, Convoke the Spirits 323764, Incarnation: Tree of Life 33891, Cenarius' Guidance 393371, Reforestation 392356, Innervate 29166, Ironbark 102342, Barkskin 22812, Call of the Elder Druid 319454 (the Heart of the Wild active; 426784 is the spec passive), Genesis 1302255, Passing Seasons 382550. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Mana: Master Shapeshifter 289237, Liveliness 426702, Embrace of the Dream 392124, Lycara's Teachings 378988. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Damage: Cat Form 768, Prowl 5215, Rake 1822, Rip 1079, Ferocious Bite 22568, Shred 5221, Swipe 106785, Maim 22570, Thrash 106830, Feral Frenzy 274837, Moonfire 8921, Sunfire 93402, Wrath 5176, Starfire 194153, Starsurge 78674, Fluid Form 449193, Circle of the Wild 474530, Grievous Wounds 474526. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Defensives and forms: Bear Form 5487, Frenzied Regeneration 22842, Matted Fur 385786, Well-Honed Instincts 377847, Oakskin 449191, Improved Barkskin 327993, Thick Hide 16931, Ursine Vigor 340541, Ursoc's Spirit 449182. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Utility: Mark of the Wild 1126, Nature's Cure 88423, Improved Nature's Cure 392378, Soothe 2908, Ursol's Vortex 102793, Typhoon 132469, Incapacitating Roar 99, Mighty Bash 5211, Mass Entanglement 102359, Stampeding Roar 77761 (talent 106898), Improved Stampeding Roar 288826, Rebirth 20484, Symbiotic Relationship 474750, Wild Charge 102401, Tiger Dash 252216, Cyclone 33786, Hibernate 2637. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Keeper of the Grove: Dream Surge 433831, Harmony of the Grove 428731, Power of Nature 428859, Sylvan Beckoning 1264614, Dryad's Dance 1264776, Spirit of the Thicket 1264899, Treants of the Moon 428544, Protective Growth 433748, Blooming Infusion 429433, Cenarius' Might 455797, Control of the Dream 434249, Power of the Dream 434220. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Wildstalker: Thriving Growth 439528, Symbiotic Blooms 439530, Vigorous Creepers 440119, Implant 440118, Root Network 439882, Bursting Growth 440120, Strategic Infusion 439890, Wildstalker's Power 439926, Resilient Flourishing 439880, Twin Sprouts 440117, Green Thumb 1270565, Rampancy 1270586, Patient Custodian 1270592. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Tier set: 2-piece 1296609, 4-piece 1296610. [L1 high | rdr-wago-spellname, rdr-simc-druid-spelldata]
- Rampant Growth 278515, Shadowmeld 58984, Berserking 26297 and Rune of Unleashed Fire 1279599 are in the SpellName table but not in the SimulationCraft druid dump (Shadowmeld and Berserking are racials). [L4 high | rdr-wago-spellname, rdr-wowhead-resto-abilities]

## Not covered
<!-- kind: gaps -->

Dungeon-by-dungeon plans (Wowhead's tips are empty), video guides from proven players beyond Vick's 12.1.5 update (the Voulk QE Live values are not read), and exact talent trees (the build strings are in the Wowhead and Method pages, not decoded here).
