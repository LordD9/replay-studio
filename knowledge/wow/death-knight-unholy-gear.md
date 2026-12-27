---
patch: "12.1.7"
season: "Midnight Season 2"
specs: [death_knight_unholy]
topics: [gear, trinkets, enchants, gems, stats, embellishments, tier-set, consumables]
---

# Unholy Death Knight gear for Mythic+

Retail patch 12.1.7, Midnight Season 2. Ids matter more than names here: item id, enchant id and gem id are the values a combat log carries, so every pick lists them. Item and gem ids were read from SimulationCraft's item table and checked against wago.tools (both from build 12.1.7.71586).

How the sources rank. SimulationCraft is the base: its Unholy profile is a single gear set, not a ranked list, and it is written by Taeznak, who also writes the Wowhead and Method guides. So the SimC profile, Wowhead and Method are one voice. Bloodmallet gives sim charts built on that profile. parses.gg shows what 234 players wear (popularity, not quality). Where a current SimC output (the APL, the spell data, bloodmallet's runs) and a guide differ, SimC's value is used and the guide is marked outdated or divergent. The profile's gear set is a snapshot dated 29 September, older than the guides, so it does not overrule their item picks: those stay alternatives beside it.

## Reading the sims
<!-- kind: gear -->

- The SimC profile's gear was last changed on 2026-09-29, before the Kith'ix raid and 12.1.7 (its 27 December regeneration only renamed a Soul Reaper target filter). Bloodmallet's run of 23 December (build 518c670) uses the profile's 13 non-trinket item ids unchanged, so the profile was not changed for 12.1.7. [L3 high | gear-simc-profile-rider, gear-bloodmallet-trinkets-st]
- Bloodmallet charts exist only for 1, 3 and 5 permanent targets (fight styles castingpatchwerk, castingpatchwerk3, castingpatchwerk5). They are non-movement fights of 300 seconds at 0.1% target error, not dungeon pulls, so Mythic+ is read between the 3 and 5 target charts. [L3 high | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t]
- Every bloodmallet percentage below is the DPS of the profile with that one trinket in one slot, over the same profile with that slot empty. It overstates the gain of swapping one real trinket for another, and it ignores the second trinket. [L3 high | gear-bloodmallet-trinkets-st]

## Stat priority
<!-- kind: gear -->

- Strength first: item level is usually the best upgrade, more than tuned secondaries. [L3 med | gear-wowhead-stats, gear-wowhead-bis, gear-method-stats]
- Secondary order, Wowhead: Critical Strike, then Mastery, then Haste, then Versatility. The same order holds for San'layn and for Rider of the Apocalypse. Crit is slightly ahead of Mastery on average, Haste closely behind, Versatility as close to 0 as possible. [L3 med | gear-wowhead-stats]
- Secondary order, Method: Crit, then Mastery, then Haste (written Mastery >= Haste), then Versatility, the same for single target and multi-target. [L3 med | gear-method-stats]
- Method's reasons: Crit works with Mastery and several crit talents; Haste does not speed up disease ticks; Mastery scales a lot in multi-target; Versatility gains value only once the other stats reach diminishing returns, late in the expansion. [L3 med | gear-method-stats]
- Diminishing returns start at 1380 Critical Strike rating, 1320 Haste, 1380 Mastery and 1620 Versatility. Each breakpoint cuts the gain by 10%. Bloodlust and percentage procs are not counted. [L3 med | gear-wowhead-stats]
- Bloodmallet, 1 target: with a fixed pool of 3051 secondary rating split in steps of 10% (84 splits, each stat 10% to 70%), the best split is 50% Crit, 10% Haste, 30% Mastery, 10% Versatility. The next two are 40/10/40/10 (0.25% lower) and 40/20/30/10 (0.27% lower). [L3 med | gear-bloodmallet-secondary-st, gear-bloodytools-secdist]
- Bloodmallet, 3 targets: best split 50/10/30/10, then 40/10/40/10 (0.39% lower) and 40/20/30/10 (0.83% lower). [L3 med | gear-bloodmallet-secondary-3t, gear-bloodytools-secdist]
- Bloodmallet, 5 targets: best split 40/20/30/10, then 50/10/30/10 (0.46% lower) and 40/10/40/10 (0.52% lower). [L3 med | gear-bloodmallet-secondary-5t, gear-bloodytools-secdist]
- Across the three charts the best splits keep Crit at 40% to 50%, Mastery near 30%, Haste at 10% to 20% and Versatility at the 10% floor of the test. An even 30/30/30/10 split is 1.3% (1 target), 1.7% (3 targets) and 2.4% (5 targets) behind the best. Most of the pool in Versatility (10/10/10/70) is 13.4% to 13.8% behind in all three. Gaps under about 0.3% are inside the sim's noise. [L3 med | gear-bloodmallet-secondary-st, gear-bloodmallet-secondary-3t, gear-bloodmallet-secondary-5t]
- The SimC profile's gear carries 1111 Crit, 680 Haste, 1323 Mastery and 107 Versatility rating, with 1924 Strength and an item level of 338.93. It is a gear set, not a target distribution. [L3 med | gear-simc-profile-rider]
- Both hero trees have the same stat order in Wowhead. The SimC San'layn and Rider profiles carry the same gear. [L3 med | gear-wowhead-stats, gear-simc-profile-rider, gear-simc-profile-sanlayn]

## Best in slot, slot by slot
<!-- kind: gear -->

Each line: SimC profile pick with ids, Wowhead's BiS pick where it differs, alternatives for Mythic+.

- Weapon: Maze-roa, Warlord's Fury, item 268213, enchant 6245 (Rune of the Apocalypse). SimC and Wowhead agree; Wowhead lists its source as The Coiled Altar. [L1 high | gear-simc-item-data, gear-wago-itemsparse]
- Weapon pick: SimC wears Maze-roa and Wowhead's BiS table and Method's overall list name it. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Weapon alternative for Mythic+ without a raid drop: Xathuux's Cleave, item 251134, a Murder Row drop that Wowhead and Method both list as the best Mythic+ weapon. [L3 med | gear-wowhead-bis, gear-method-gearing, gear-simc-item-data, gear-wago-itemsparse]
- Head: Baleful Grave-Knight's Casque, item 271474, tier piece, gem 240983, enchant 7991. In the profile the tier piece takes the stats of Greathelm of Temptation (item 251126, a Mythic+ drop per Wowhead). [L3 med | gear-simc-profile-rider, gear-wowhead-bis]
- Head alternative (Wowhead, differs from SimC): catalyse Corroded Hulk's Skullcap, item 281239, from the Kith'ix raid, instead of Greathelm of Temptation. Wowhead's reason: a catalysed item keeps its stats in Season 2, so pick the best base item; it does not say why this one. SimC's base stays the pick. [L3 med | gear-wowhead-bis, gear-simc-profile-rider, gear-simc-item-data, gear-wago-itemsparse]
- Neck: Aqirbane Reliquary, item 268265, two gems (240898 each in the profile). SimC, Wowhead and Method agree; source Ula'tek. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Neck alternative for Mythic+: Graft of the Domanaar, item 251234, from Voidscar Arena in Method's Mythic+ list. [L3 med | gear-method-gearing, gear-simc-item-data, gear-wago-itemsparse]
- Shoulders: Baleful Grave-Knight's Gibbets, item 271472, tier piece, enchant 7973. In the profile it takes the stats of Cinderfury Shoulderguards (item 251138, from Murder Row), which is also Wowhead's catalyst target for shoulders. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Back: Silken Voodoo Drape, item 268253, from The Coiled Altar. SimC, Wowhead and Method agree. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Back alternative for Mythic+: Adherent's Silken Shroud, item 239656, crafted, in Method's Mythic+ list. [L3 med | gear-method-gearing, gear-simc-item-data, gear-wago-itemsparse]
- Chest: Baleful Grave-Knight's Breastplate, item 271477, tier piece, enchant 7987. In the profile it takes the stats of Reckless Spirit Breastplate (item 268222, from The Coiled Altar), also Wowhead's catalyst target for chest. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Wrists: Spellbreaker's Bracers, item 237834, crafted with Mastery and Versatility (SimC crafted_stats 49/40), gem 240898, embellishment Arcanoweave Lining. SimC, Wowhead and Method agree. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Hands: Baleful Grave-Knight's Deathgrips, item 271475, tier piece, dropped by Entombed Sentinels per Wowhead and Method, no enchant in the profile. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Hands, Wowhead's catalyst alternative: Gauntlets of the Avian Sentinel, item 159413, from King's Rest. [L3 med | gear-wowhead-bis, gear-simc-item-data, gear-wago-itemsparse]
- Waist: Girdle of Toxic Regret, item 268259, one gem (240898), from The Coiled Altar. SimC, Wowhead and Method agree. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Waist alternative for Mythic+: Girdle of Pestilent Purification, item 159418, from King's Rest (Method writes the name with a typo). [L3 med | gear-method-gearing, gear-simc-item-data, gear-wago-itemsparse]
- Legs: Baleful Grave-Knight's Greaves, item 271473, tier piece, enchant 8159 (Forest Hunter's Armor Kit). In the profile the piece has item level forced to 344 and takes the stats of Chausses of Unbound Rancor (item 271878, from Ula'tek). Wowhead's BiS table lists the Chausses, its raid list the Greaves. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Legs alternative for Mythic+: Bedrock Breeches, item 251182, from The Blinding Vale in Method's Mythic+ list. [L3 med | gear-method-gearing, gear-simc-item-data, gear-wago-itemsparse]
- Boots: Spellbreaker's March, item 237828, crafted with Crit and Mastery (SimC crafted_stats 32/49), enchant 8019, embellishment Arcanoweave Lining. SimC, Wowhead and Method agree. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Boots alternative for Mythic+: Auric Puddle Stompers, item 159412, from Temple of Sethraliss in Method's Mythic+ list. [L3 med | gear-method-gearing, gear-simc-item-data, gear-wago-itemsparse]
- Rings, pick (SimC profile): Vile Alchemist's Band (item 268249) and Sickening Signet of Atroxus (item 252258), each with gem 240898 and enchant 7967. [L3 med | gear-simc-profile-rider]
- Rings, alternative (Wowhead BiS table, same pair in Method's overall list): Band of the Swarmcaller (item 281029, Kith'ix) and Band of the Amani Warlord (item 273792, Altar of Fangs). They differ from SimC's pair. Neither guide gives a reason for choosing them, and the profile file was last changed on 2026-09-29, so this is not proof that SimC would now choose them; no source here sims these rings against SimC's pair. Treat them as the guides' alternative to SimC's pick. [L3 med | gear-wowhead-bis, gear-method-gearing, gear-simc-profile-rider]
- Rings by source in Method: raid list Vile Alchemist's Band (Vashnik) and Band of the Swarmcaller; Mythic+ list Band of the Amani Warlord and Sickening Signet of Atroxus (from Voidscar Arena). [L3 med | gear-method-gearing, gear-simc-item-data, gear-wago-itemsparse]
- Trinkets: Voracious Heart of Ula'tek (item 270175) and Zul'jin's Guillotine Technique (item 270173) in the SimC profile, in Wowhead's BiS table and in Method's lists. Ranking and target-count differences are in the trinket section. [L3 high | gear-simc-profile-rider, gear-wowhead-bis, gear-method-gearing]
- Item names and ids above: Maze-roa 268213, Aqirbane Reliquary 268265, Silken Voodoo Drape 268253, Girdle of Toxic Regret 268259, Vile Alchemist's Band 268249, Sickening Signet of Atroxus 252258, Spellbreaker's Bracers 237834, Spellbreaker's March 237828, Voracious Heart of Ula'tek 270175, Zul'jin's Guillotine Technique 270173. [L1 high | gear-simc-item-data, gear-wago-itemsparse]

## Tier set
<!-- kind: gear -->

- The set is "Baleful Grave-Knight's Crucible", five slots: head 271474 (Casque), shoulders 271472 (Gibbets), chest 271477 (Breastplate), hands 271475 (Deathgrips), legs 271473 (Greaves). The SimC profile wears all five. [L1 high | gear-simc-set-bonus, gear-wago-itemsparse]
- 2-piece: your Magus of the Dead and Lord of the Dead cast a more powerful Necrotic Bolt instead of Frostbolt, and Withering Grasp instead of Shadow Bolt. 4-piece: Necrotic Bolt's damage is up 130%, and Withering Grasp's damage is up 130%, against enemies below 35% health. SimC's spell data holds the same text and values. [L3 high | gear-wowhead-bis, gear-method-gearing, simc-dk-spelldata]
- The SimC bonus spells for Unholy are 1296654 (2-piece) and 1296655 (4-piece), set id 2055. [L4 med | gear-simc-set-bonus, simc-dk-spelldata]
- Both guides call the bonuses passive: they act on summoned pets, add no button or rotation change, and only push talent picks (Wowhead says the talents were already wanted). [L3 med | gear-wowhead-bis, gear-method-gearing]
- In Season 2 the Catalyst keeps the original item's secondary stats and item level, so pick the best piece for each slot first, then convert it. Wowhead's catalyst targets: head Corroded Hulk's Skullcap (281239), shoulders Cinderfury Shoulderguards (251138), chest Reckless Spirit Breastplate (268222), legs Chausses of Unbound Rancor (271878), hands Gauntlets of the Avian Sentinel (159413). [L3 med | gear-wowhead-bis, gear-simc-item-data, gear-wago-itemsparse]
- Mythic+ dungeons give three of the five tier slots through the Catalyst in Method's Mythic+ list: head and shoulders from Murder Row, chest from Ruby Life Pools, hands from King's Rest. [L3 med | gear-method-gearing]

## Weapon and trinket set bonus
<!-- kind: gear -->

- "Bite of Zul'jan" is a 2-piece set made of Zul'jin's Guillotine Technique (270173), Aman'muso, Warlord's Vengeance (268209) and Maze-roa (268213), for all classes. The SimC profile wears Guillotine and Maze-roa and counts the bonus as active. [L3 med | gear-simc-set-bonus, gear-simc-profile-rider, gear-wago-itemsparse]
- Wowhead and Method both say Guillotine has a bonus with Maze-roa, and Method says Guillotine does well on 1 to 2 targets and falls off in mass AoE. [L3 med | gear-wowhead-bis, gear-method-gearing]

## Trinkets
<!-- kind: trinkets -->

Gains below are bloodmallet's, tier MID2, SimC build 518c670, 2026-12-23. "At 318" is the item level shared by raid and dungeon trinkets; Darkmoon Dominion and Alchemist Stone do not have 318 (315 and 321), so they are compared at 328. "Top" is the best level up to 334 (334 for raid trinkets, 331 for dungeon ones). Percent is the gain over the empty slot, shown as 1 target / 3 targets / 5 targets.

- Voracious Heart of Ula'tek (item 270175, raid, on-use): first in all three charts. At 318: 10.6% / 10.4% / 9.8%. At 334: 11.9% / 11.8% / 11.3%. At 344: 12.9% / 12.8% / 12.2%. [L3 high | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t, gear-method-gearing]
- Voracious Heart lead over the second trinket at 318: 1.9 points on 1 target (Twisted Horror's Tendril), 1.2 points on 3 targets (Tendril), 0.4 points on 5 targets (Tendril). The lead shrinks as targets are added. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t]
- Twisted Horror's Tendril (item 281215, raid, passive): the best passive in all three charts at 318 (8.7% / 9.2% / 9.4%) and the only top-three trinket that rises with target count: 9.5% / 10.0% / 10.3% at 331. Method calls it the strongest passive stat trinket and says it beats Keeper's Seething Core and Gebbo's for Mythic+. [L3 high | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t, gear-method-gearing]
- Zul'jin's Guillotine Technique (item 270173, raid, passive, direct damage): at 318 it is 7.5% / 8.6% / 7.5%, behind Tendril on every chart. At 334 it is 8.9% / 10.3% / 8.9%. At 334 on 3 targets it is 0.3 points above Tendril at 331 (10.3% vs 10.0%), about a tie. On 5 targets it is 1.4 points behind Tendril at those levels. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t]
- Guillotine's gain depends strongly on its item level. From 318 to 334 it gains 1.3 to 1.7 points on every chart, against 0.7 to 0.9 for Keeper's Seething Core and Gebbo's (318 to 331). So an old comparison at one item level can reverse. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t]
- Pairing, single target and low target count: Method and Wowhead pair the on-use Heart with Guillotine (and Maze-roa). In AoE Method replaces Guillotine with Gebbo's Bottomless Bag. Bloodmallet at 331 with 5 targets has Tendril ahead of Guillotine (10.3% vs 8.9% at 334) and Gebbo's at 8.2%. [L3 med | gear-method-gearing, gear-wowhead-bis, gear-bloodmallet-trinkets-5t]
- Keeper's Seething Core (item 270165, raid, passive, haste): 7.7% / 7.9% / 6.8% at 318. It is lower on 5 targets than on 3: 1.1 points less at 318. Method calls it a solid alternative to Gebbo's and Guillotine. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t, gear-method-gearing]
- Gebbo's Bottomless Bag (item 270164, raid, passive): 7.4% / 7.7% / 7.5% at 318, flat across target counts. Method names it the AoE replacement for Guillotine. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t, gear-method-gearing]
- Tattered Amani War Banner (item 273797, Altar of Fangs, on-use): 7.3% / 7.4% / 7.3% at 318. The best dungeon on-use in Wowhead's and Method's Mythic+ lists. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t, gear-wowhead-bis, gear-method-gearing]
- Vile Vial of Volatile Venom (item 273796, Altar of Fangs, on-use): 7.4% / 7.4% / 7.2% at 318, level with the Banner. Not in the guides' lists. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t]
- Coiled Fangstone (item 273795, Altar of Fangs, on-use): 6.5% / 7.2% / 7.2% at 318, 7.5% / 8.4% / 8.3% at 331. It gains with target count between 1 and 3. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t]
- Darkmoon Dominion: Hunt (item 246304, crafted/profession): 8.2% / 8.4% / 8.3% at 328, flat across target counts, close to the dungeon trinkets at 331. Method suggests a crafted 2-hand weapon with the Darkmoon Sigil: Hunt embellishment early in the season. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t, gear-method-gearing]
- Merektha's Fang (item 158367, Temple of Sethraliss): 4.4% at 318 on 1 target, 6.0% on 3 targets, 6.6% on 5 targets. A trinket for many targets only. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t]
- Weaker in all three charts at 318: Idol of the War Loa (item 250229) 6.8% to 7.0%; Resonant Bellowstone (item 250228) 6.6% to 6.8%; Font of Venomous Rage (item 270168) 6.4% / 5.6% / 5.1%, which loses value as targets are added. [L3 med | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-3t, gear-bloodmallet-trinkets-5t]
- Wowhead's rule: trinkets with Crit, Mastery or Strength are good, and an on-use trinket should be paired with a passive proc trinket for burst windows. [L3 med | gear-wowhead-bis]
- The SimC action list uses a buff trinket with Army of the Dead, Forbidden Knowledge or a Dark Transformation with over 5 seconds left, and uses the potion at the same moments. [L3 med | gear-simc-profile-rider]
- Trinket ids (names read from both tables): Voracious Heart of Ula'tek 270175, Zul'jin's Guillotine Technique 270173, Twisted Horror's Tendril 281215, Keeper's Seething Core 270165, Gebbo's Bottomless Bag 270164, Tattered Amani War Banner 273797, Vile Vial of Volatile Venom 273796, Coiled Fangstone 273795, Darkmoon Dominion: Hunt 246304, Merektha's Fang 158367, Idol of the War Loa 250229, Resonant Bellowstone 250228, Font of Venomous Rage 270168. [L1 high | gear-simc-item-data, gear-wago-itemsparse]
- Community use, parses.gg, Mythic+ keystone band 10, 234 Unholy players: the trinkets most worn in slot 1 are Light Company Guidon (item 249344, 41 players), Vile Vial of Volatile Venom (32) and Zul'jin's Guillotine Technique (29). Voracious Heart is not in the top four of either slot. Light Company Guidon and Gaze of the Alnseer (item 249343) are not in bloodmallet's trinket charts or the guides read here. [L4 low P12.1 | gear-parses-gg-m10]

## Embellishments
<!-- kind: gear -->

- Method: Arcanoweave Lining is easily the best embellishment for Unholy. Best on cloak and bracers once close to BiS; before that, crafting other slots to raise item level can be worth it. [L3 med | gear-method-gearing]
- The SimC profile puts Arcanoweave Lining (bonus id 12384, item 208649, spell 1283697) on both crafted pieces, the bracers and the boots. [L3 high | gear-simc-embellishment, gear-simc-profile-rider]
- Darkmoon Sigil: Hunt (bonus id 12693, item 213045, spell 1245054) on a crafted two-hand weapon is Method's early-season option if no raid weapon dropped. Its stat buff depends on the enemy type: Elemental, Aberration, Demon give Haste; Mechanical, Beast give Crit; Humanoid, Dragonkin give Mastery; Undead, Giant, unspecified give Versatility. [L3 med | gear-method-gearing, gear-simc-embellishment]
- Method adds that the weapon is the slot with the biggest damage gain, and that most Season 2 raid bosses give Crit or Mastery from Sigil: Hunt. This is a raid statement; its effect in dungeons is not shown by any source here. [L3 low | gear-method-gearing]

## Upgrades (Venomforge, bonus rolls)
<!-- kind: gear -->

- Voidforge can raise fully upgraded Hero or Myth track weapons and trinkets to Venomforged: +6 item levels over the previous maximum, so Myth reaches 340 and Hero 328; crafted items made with Myth crests get +7 and reach 338. Method's priority is weapon, then trinkets, then neck. [L3 med | gear-method-gearing]
- Method's high-priority bonus-roll targets (Nebulous Voidcore): from The Coiled Altar Maze-roa and Zul'jin's Guillotine Technique, from Ula'tek Voracious Heart of Ula'tek, Aqirbane Reliquary and Chausses of Unbound Rancor. [L3 med | gear-method-gearing]

## Enchants
<!-- kind: gear -->

- Weapon: Rune of the Apocalypse, enchant 6245. SimC, Wowhead and Method agree; Wowhead calls it the best Death Knight runeforge. [L1 high | gear-simc-permanent-enchant, gear-wago-enchantment]
- Weapon enchant pick: SimC, Wowhead and Method all give Rune of the Apocalypse. [L3 high | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats]
- Head: Empowered Blessing of Speed, enchant 7991, in SimC, Wowhead and Method. [L1 high | gear-simc-permanent-enchant, gear-wago-enchantment]
- Head pick: SimC, Wowhead and Method agree on Blessing of Speed. Among the 234 players of parses.gg, 103 (44.0%) wear Empowered Rune of Avoidance (enchant 8017) and 76 (32.5%) wear Blessing of Speed. The guides do not discuss Avoidance. [L4 low | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats, gear-parses-gg-m10]
- Shoulders pick: Akil'zon's Swiftness, enchant 7973 (SimC and Wowhead). Alternative from Method: Flight of the Eagle (enchant 7971); Method gives no reason. [L3 med | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats]
- Shoulder enchant ids: 7973 and 7971, both named in SimC's table and wago.tools; the community pick is Amirdrassil's Grace (enchant 8001), worn by 109 of 234 players (46.6%), against 63 (26.9%) for Akil'zon's Swiftness. [L4 low | gear-simc-permanent-enchant, gear-wago-enchantment, gear-parses-gg-m10]
- Chest: Mark of the Worldsoul, enchant 7987, in SimC, Wowhead and Method; worn by 205 of 234 players (87.6%). [L3 high | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats, gear-parses-gg-m10]
- Legs: Forest Hunter's Armor Kit, enchant 8159 (armor kit items 244640 and 244641, the two qualities), in SimC, Wowhead and Method; worn by 200 of 234 players (85.5%). [L3 high | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats, gear-parses-gg-m10, gear-wago-itemsparse]
- Boots: Farstrider's Hunt, enchant 8019, in SimC, Wowhead and Method. Among the 234 players, 106 (45.3%) wear Lynx's Dexterity (enchant 7963) and 71 (30.3%) wear Farstrider's Hunt. [L4 low | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats, gear-parses-gg-m10]
- Rings: Eyes of the Eagle, enchant 7967, on both rings in SimC, Wowhead and Method; 191 of 234 players wear it on ring 1 (81.6%) and 203 on ring 2 (86.8%). [L3 high | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats, gear-parses-gg-m10]
- Enchant ids and names confirmed in both tables: 6245 Rune of the Apocalypse, 7967 Eyes of the Eagle, 7973 Akil'zon's Swiftness, 7987 Mark of the Worldsoul, 7991 Empowered Blessing of Speed, 8019 Farstrider's Hunt, 8159 (the armor kit's +Agility/Strength and +Stamina). [L1 high | gear-simc-permanent-enchant, gear-wago-enchantment]
- Hands, wrists, waist and neck carry no enchant in the SimC profile. [L3 med | gear-simc-profile-rider]

## Gems
<!-- kind: gear -->

- Diamond (epic) gem: Indecipherable Eversong Diamond, item 240983 (+primary stat; the lower-quality twin is 240982). The profile has one, on the head, and Wowhead names it as the diamond to use. [L1 high | gear-simc-item-data, gear-wago-itemsparse]
- Method sees little difference between Indecipherable (+32 primary stat) and Powerful Eversong Diamond (item 240967, +23 primary stat and +0.15% critical effect per unique Midnight gem colour) and says to sim which is better for your gear. [L3 med | gear-method-stats, gear-simc-gem-data]
- Other sockets: Wowhead says Flawless Masterful Garnet (item 240908, Crit and Mastery) or Flawless Deadly Amethyst (item 240898, Mastery and Crit), or any gem that is not Versatility, depending on the stat balance. The SimC profile uses 240898 in all six non-diamond sockets (2 neck, wrists, waist, 2 rings). [L3 med | gear-wowhead-enchants, gear-simc-profile-rider]
- Gem facts: 240898 Flawless Deadly Amethyst gives Mastery and Critical Strike; 240908 Flawless Masterful Garnet gives Critical Strike and Mastery; 240890 Flawless Deadly Peridot gives Haste and Critical Strike; 240892 Flawless Masterful Peridot gives Haste and Mastery. Item level 295 versions; the 278 versions are the item before each (240897, 240907, 240889, 240891). [L4 med | gear-simc-gem-data, gear-simc-item-data]
- Gem colours (Method): Peridot is Haste, Garnet is Crit, Amethyst is Mastery, Lapis is Versatility. Use the two-stat gems, since they give more stats overall. [L3 med | gear-method-stats]
- Gem names and ids: 240983 Indecipherable Eversong Diamond, 240967 Powerful Eversong Diamond, 240908 Flawless Masterful Garnet, 240898 Flawless Deadly Amethyst. [L1 high | gear-simc-item-data, gear-wago-itemsparse]
- Community use, parses.gg, 234 players, 874 gems counted: Flawless Masterful Garnet 296 (33.9%), Indecipherable Eversong Diamond 191 (21.9%), Flawless Deadly Amethyst 184 (21.1%), Flawless Masterful Peridot (item 240892) 74 (8.5%). [L4 med P12.1 | gear-parses-gg-m10]

## Consumables
<!-- kind: gear -->

- Flask: Flask of the Magisters (items 241322 and 241323, the two qualities) is the SimC default for the Rider profile, and Wowhead and Method name it. [L3 high | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats]
- Flask alternatives: Wowhead lists Flask of the Shattered Sun (items 241326, 241327) as equal for most players and says to check Flask of the Blood Knights (items 241324, 241325) as Haste gains value with gear. SimC's San'layn profile uses Blood Knights. [L3 med | gear-wowhead-enchants, gear-simc-profile-sanlayn]
- Combat potion: Potion of Recklessness (items 241288, 241289) in SimC, Wowhead (always best) and Method. [L3 high | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats]
- Cheaper potion: Light's Potential (items 241308, 241309), since Strength is still valuable. [L3 med | gear-wowhead-enchants]
- Health potion: Silvermoon Health Potion (items 241304, 241305) in Wowhead; Concentrated Silvermoon Health Potion (items 271883, 271884) in Method. [L3 med | gear-wowhead-enchants, gear-method-stats, gear-wago-itemsparse]
- Food: Silvermoon Parade (feast, item 255845) in SimC and Wowhead; Harandar Celebration (feast, item 255846) in Method; Royal Roast (item 242275) as personal food in Wowhead and Method. Both guides say main-stat food is the choice. [L3 med | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats]
- Weapon oil: Thalassian Phoenix Oil (items 243733 and 243734; weapon enchant 8051 for rank 1 and 8052 for rank 2), used by the SimC profile and named first in Wowhead and Method. Alternative: Refulgent Whetstone (items 237370, 237371) for swords and axes, Refulgent Weightstone (items 237367, 237369) for maces. [L3 high | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats, gear-simc-temp-enchant, gear-wago-itemsparse]
- Oil use: 177 of 234 players (75.6%) have Thalassian Phoenix Oil rank 2 on the main hand and 20 (8.5%) rank 1. [L4 med P12.1 | gear-parses-gg-m10]
- Augment rune: Void-Touched Augment Rune (item 259085) in SimC, Wowhead and Method. [L3 high | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats]
- Consumable ids and names read from both tables: 241322 Flask of the Magisters, 241324 Flask of the Blood Knights, 241326 Flask of the Shattered Sun, 241288 Potion of Recklessness, 241308 Light's Potential, 255845 Silvermoon Parade, 242275 Royal Roast, 259085 Void-Touched Augment Rune. [L1 high | gear-simc-item-data, gear-wago-itemsparse]
- Consumable ids found only in wago.tools (SimC's item table has no row for them): 241304 Silvermoon Health Potion, 271883 Concentrated Silvermoon Health Potion, 243733 Thalassian Phoenix Oil, 237370 Refulgent Whetstone, 237367 Refulgent Weightstone, 244640 Forest Hunter's Armor Kit. [L4 med | gear-wago-itemsparse]

## Where sources disagree
<!-- kind: gear -->

SimC's value is the pick; the other is the alternative.

- Rings: SimC pick Vile Alchemist's Band 268249 and Sickening Signet of Atroxus 252258; Wowhead alternative Band of the Swarmcaller 281029 and Band of the Amani Warlord 273792 (no reason given). [L3 med | gear-simc-profile-rider, gear-wowhead-bis]
- Head base item: SimC pick Greathelm of Temptation 251126 under the Casque; Wowhead alternative Corroded Hulk's Skullcap 281239 (reason: any base item keeps its stats when catalysed). [L3 med | gear-simc-profile-rider, gear-wowhead-bis]
- Shoulder enchant: SimC and Wowhead pick 7973 Akil'zon's Swiftness; Method alternative 7971 Flight of the Eagle. [L3 med | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats]
- Trinket order: bloodmallet runs SimC itself (23 December, newer than Wowhead's 17 December and Method's 2 December), so its ranking is SimC's and wins. Wowhead and Method put Guillotine second; at equal item level 318 bloodmallet puts Twisted Horror's Tendril ahead of it on all three charts, and at 334 against Tendril at 331 Guillotine edges ahead on 3 targets by 0.3 points, about a tie. Tendril is the pick for many targets, as Method says for Mythic+; Guillotine only pulls level or ahead on 3 targets at a higher item level, and SimC's profile wears it. [L3 high | gear-bloodmallet-trinkets-st, gear-bloodmallet-trinkets-5t, gear-method-gearing, gear-wowhead-bis, gear-simc-profile-rider]
- Head and boots enchant: SimC, Wowhead and Method pick Blessing of Speed and Farstrider's Hunt. The community wears Avoidance (44.0%) and Lynx's Dexterity (45.3%) more; popularity is not a sim result, so these stay alternatives. [L4 low | gear-simc-profile-rider, gear-wowhead-enchants, gear-method-stats, gear-parses-gg-m10]

## Gaps
<!-- kind: gaps -->

- No source here ranks items in a slot from a sim: SimC gives one gear set, Wowhead and Method give lists. Item level on each track is not given for most alternatives. [L5 low]
- Trinket pairs (use trinket plus passive) are not simmed by bloodmallet, only one trinket at a time. [L5 low]
- Bloodmallet has no charts for dungeon-style pulls or for 2, 4 or 8 targets. [L5 low]
