---
patch: "12.1.7"
season: "Midnight Season 2"
dungeons: [den_of_nalorakk]
topics: [mythic-plus, timer, bosses, trash, interrupts, avoidable-damage, dps-notes]
---

# Den of Nalorakk in Mythic+

Retail patch 12.1.7, Midnight Season 2. Den of Nalorakk is the three-boss dungeon in Zul'Aman where the group relives Nalorakk's trials in a dream. Spell names and ids come from the Dungeon Journal text and spell data on Wowhead, checked against the 12.1.7 spell-name table from wago.tools. Pack and boss advice comes from Tactyks (Method, updated 14 October 2026), a Wowhead guide and a French video by Oonolive. Tag `P12.1.5` marks a claim whose newest source predates 12.1.7 but follows the 12.1.5 update; tag `P12.1` marks a claim from before it.

## Timer
<!-- kind: timer -->

- The Mythic+ timer is 32:00. The +2 threshold is 25:36 and the +3 threshold is 19:12. [L1 high | da-wago-challengemode, da-thewowdb-season2]
- Wowhead's season overview, written from the PTR, agrees: 32:00. [L4 high P12.1 | da-wowhead-s2-overview]

## Spell ids
<!-- kind: spell_ids -->

- This file writes 53 distinct spell ids next to ability names. A script compared each id with the 12.1.7 spell-name table and found the written name for every one. No name differs. Where several ids carry one name and text, they are variants of the same ability and the combat log may carry any of them. [L1 high | da-wago-spellname, don-wh-journal]

## Interrupts and stops
<!-- kind: interrupts_and_stops -->

- Healing Breeze (spell 1297696), Earthwhisper Tender: top priority interrupt, because it heals every nearby enemy. Use a purge on priority mobs if a cast gets through. Spare interrupts go on its Earth Bolt (spell 1241214). [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells]
- Scavenge (spell 1239352), Keen-Eyed Striker next to a berry bush: interrupt it, or the offering is lost. [L3 high P12.1.5 | don-method, don-wh-journal]
- Frigid Roar (spell 1309919), Frigid Mauler: halves haste and movement speed. Interrupt every cast. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells]
- Arc Lightning (spell 1297778), Stormbound Mystic: it arcs to up to three players. Interrupt every cast. Spare interrupts go on its Lightning Bolt. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells]
- Winter's Shroud (spell 1235829), the Fractured Shivercores of Sentinel of Winter: keep interrupts on it, because each cast raises the Frost damage the group takes. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells]
- Loa Speaker Nanea: keep an interrupt rotation on her random-target Lightning Bolt. [L3 high P12.1.5 | don-method]
- Death Knight tools: Mind Freeze for the kicks, and Death Grip to pull ranged casters into the group. Untested. [L5 low]

## Avoidable damage and dangerous mechanics
<!-- kind: avoidable -->

### First area (the offerings and The Hoardmonger's trash)
<!-- kind: boss:3207 -->

- The group must collect six offerings from berry bushes, barrels of apples or fishing. There are more than six, so the pulls can change. [L3 high P12.1.5 | don-method, don-wh-guide]
- Spirit of Hunger (immune to crowd control): it spawns a Starvation Effigy that casts Insatiable Hunger (spell 1238801), a curse that cuts the group's maximum health, and then channels Feast of Misery (spells 1238687, 1249737, 1238725) for group damage. Focus the Effigy at once, remove the curse with a Curse dispel, and prepare healers for the channel. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells, don-oonolive@1:55]
- Insatiable Hunger stacks reduce maximum health by 15% each. Blizzard's 17 August notes capped it at 5 stacks. Pull one Spirit of Hunger at a time. [L1 high P12.1 | da-hotfix-0817, don-wh-spells, don-wh-guide]
- Oonolive says the dungeon hurts tanks and keeps healers busy from the first pull, and that the bears are the main source of the extra damage: do not run away from them, they move faster than you and big pulls reach 200% movement speed. [L4 med P12.1 | don-oonolive@1:48, don-oonolive@9:14]
- Oonolive adds that the enrage on the bears stacks with each cub that dies and can be dispelled, but it builds up again as the pull goes on. [L4 med P12.1 | don-oonolive@2:36]
- After the Effigy is destroyed the Spirit's life-steal channel still hits the group, and Strikers dash and leave bleeds: Oonolive uses a small defensive and healers pump. [L4 med P12.1 | don-oonolive@4:20]
- Earthwhisper Tender: Oonolive says to kick its heal at once, otherwise the pack heals itself continuously. [L4 high P12.1 | don-oonolive@3:30]
- Keen-Eyed Striker: Razor Dive (spells 1238439 and 1238440) jumps to a random player and leaves a stacking bleed. Use a defensive or a bleed cleanse, mainly when it overlaps with other damage. [L3 high P12.1.5 | don-method, don-wh-spells]
- Thornclaw Gatherer: Shredding Claws (spells 1241217 and 1238247) stacks an armor-reduction debuff on the tank. Watch the stacks and kite or use a crowd control to drop them. Its Rotten Supplies (spell 1297699) leaves ground puddles on random players. Since 25 August the cooldown is 17 seconds, up from 14. [L3 high P12.1.5 | don-method, don-wh-spells, da-hotfix-0825]
- Territorial Matriarch: each dying cub gives her a stack of Mother's Wrath (spell 1238053), more damage and speed, so tanks need a defensive or a soothe when the cubs die. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells]
- Blizzard's 25 August hotfix removed two Earthwhisper Tenders from the first area. [L1 high P12.1 | da-hotfix-0825]
- The warding incense altars (one at the entrance, one before the boss) give Versatility to the whole group: a player with 25 skill in Midnight Alchemy or a Druid in bear form uses them. Blizzard raised the buff to 5%, made it affect all allies in the instance and keep it through death. [L1 high P12.1 | da-hotfix-0817, don-wh-guide]

### The Hoardmonger
<!-- kind: boss:3207 -->

- At 90%, 70% and 40% health the boss uses Resourceful Measures (spell 1235072), runs to the nearest unused pile and empowers one ability. Method recommends meat first, bones second, mushrooms last. [L3 high P12.1.5 | don-method, don-wh-journal]
- The meat pile turns Ravenous Bellow (spell 1234681) into Hearty Bellow (spell 1235125), which adds a knockback to the group damage and DoT. Healers prepare for the damage in any case. [L3 high P12.1.5 | don-method, don-wh-journal]
- The bone pile turns the frontal Earthshatter Slam (spell 1234021) into Bonespike Slam (spell 1235129), which leaves bone spikes that damage and slow anyone who touches them (Bonespiked, spell 1235405). Step out of the cone. [L3 high P12.1.5 | don-method, don-wh-journal]
- The mushroom pile (Overflowing Supplies, spell 1235105) makes Spoiled Supplies (spell 1234233) drop more Rotten Mushrooms. Each mushroom must be soaked before 12 seconds, otherwise it bursts as Putrid Burst (spell 1245593) and poisons the whole group. A soak applies the stacking Toxic Spores (spell 1234846), a Poison dispel removes it. Spread the soaks. [L3 high P12.1.5 | don-method, don-wh-journal]

### Sentinel of Winter trash (the Harsh Winds gauntlet)
<!-- kind: boss:3208 -->

- Oonolive says the wind damage scales with the key level, so use movement speed to reach a sheltered spot and watch for the hidden icon. [L4 med P12.1 | don-oonolive@10:00]
- The Harsh Winds push players back unless they stand behind terrain where there is no snow. Pull mobs into the sheltered spots. [L3 high P12.1.5 | don-method, don-oonolive@10:28]
- Frigid Maulers (shown as Marteleurs in the transcript): always kick the cast that halves haste and movement speed. [L4 high P12.1 | don-oonolive@10:42]
- Do not kill Glacial Revenants in the middle of the group: they leave a large puddle. [L4 high P12.1 | don-oonolive@11:00]
- First lieutenant of the gauntlet: one ability roots the group in ice, the other is the Pulverize area. Group up to break the ice or use Blessing of Freedom, then leave the area quickly. [L4 med P12.1 | don-oonolive@11:25]
- Frostfang: Frostbite adds frost damage to its hits and Bloodrush (spell 1241226) gives it 60% attack and movement speed for the first 10 seconds. Tanks should be ready for the first 10 seconds of the pull. [L3 high P12.1.5 | don-method, don-wh-spells]
- Terra Rumbler: Rumbling Ward (spells 1296518 and 1296519) is a shield that pulses area damage while it holds. Break it first. [L3 high P12.1.5 | don-method, don-wh-spells]
- Glacial Revenant: Cryo Surge (spell 1239860) is a Magic DoT on a random player that splashes. Spread loosely and dispel it. Move out of the Snowdrift the mob leaves on death. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells]
- Avatar of Determination (immune to crowd control): Glacial Tomb (spells 1241463, 1241464, 1241468) roots all players in ice. Destroy the tombs or use freedom effects. Run out of the Pulverize area hit. [L3 high P12.1.5 | don-method, don-wh-spells, don-wh-guide]
- The Winter Squall (immune to crowd control): it keeps casting Harsh Winter (spells 1309947, 1309964, 1309951) and pulses damage until it dies. Killing it ends the Harsh Winds. [L3 high P12.1.5 | don-method, don-wh-spells]
- Snowworn Provisions halfway through the gauntlet, on the right side, give a buff to Night Elves, Trolls and Druids in bear form: Rune of Anchoring, 50% less movement force for 15 minutes. [L3 med P12.1.5 | don-method]

### Sentinel of Winter
<!-- kind: boss:3208 -->

- The arena is ice and players slide when they move. [L3 high P12.1.5 | don-method, don-wh-guide]
- Frozen Tempest (spell 1235656) pulses damage on the group and pushes it away, and more damage hits players outside the eye of the storm. Tank the boss on top of the corpse of a Fractured Shivercore: the snowdrift stops the pushback. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Glacial Torment (spells 1235548 and 1235549) is a Magic DoT: dispel it, and heal the players you cannot dispel. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Shattering Frostspike (spell 1235783) makes two icicles that reveal Fractured Shivercores. Kill them, keep interrupts on Winter's Shroud, and on death each one shoots Rimeshatter (spell 1263590) ice shards. Someone must stand in the shards: if nobody is hit, Rime Detonation (spell 1263597) hits and roots everybody for 4 seconds. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Oonolive's boss plan: three players get the Glacial Torment debuff and the healer dispels one. Stack at the start so the tornadoes all land in one spot. Kill and kick the two adds quickly. Every add death leaves a soak: if nobody takes it, it hits the whole group and roots it. [L4 med P12.1 | don-oonolive@13:41, don-oonolive@14:04, don-oonolive@14:12]
- At 100 energy the boss casts Frozen Tempest. Oonolive says to stand inside the circle to take far less damage, and that a corpse in the circle stops the pushback. The white area outside adds damage. [L4 med P12.1 | don-oonolive@15:12, don-oonolive@15:48]
- Raging Squall (spell 1235623): stack the group so every tornado spawns in one place, then rotate around the room. [L3 high P12.1.5 | don-method, don-wh-journal]

### Nalorakk trash
<!-- kind: boss:3209 -->

- Oonolive says the Magma Totems have almost no health and spawn about every 24 seconds. Focus one totem at a time, do not use area damage on them, and destroy them the moment they spawn. [L4 high P12.1 | don-oonolive@17:12, don-oonolive@18:01]
- Ruthless Totemcaller: swap to its Magma Totem (spell 1246820) and kill it quickly. [L3 high P12.1.5 | don-method, don-wh-spells]
- Grizzled Warbringer (immune to crowd control): Primal Echo (spell 1246957) hits the whole group and applies a short physical DoT. Healers prepare and players use personal defensives. Avoid the circles of Poison Spear Volley (spell 1247030). [L3 high P12.1.5 | don-method, don-wh-spells, don-wh-guide]
- Bonded Beasttamer: Bestial Wrath (spell 1246865) enrages the mob and its Loyal Saberfang. Soothe it. The Saberfang's Shred Armor stacks on the tank, so use defensives or kite. [L3 high P12.1.5 | don-method, don-wh-journal]
- Loa Speaker Nanea: Oonolive wants a kick rotation on her chain lightning, which also targets non-tanks, and the Earthquake players placed at the outside of the map. [L4 high P12.1 | don-oonolive@18:17]
- Loa Speaker Nanea (immune to crowd control): Earthquake goes on two random players, so move them away from the group and overlap existing puddles. Destroy the Volatile Totems (spell 1247376) as fast as possible. [L3 high P12.1.5 | don-method, don-wh-spells]
- Stormbound Mystic: Oonolive confirms Arc Lightning is the cast to kick, then Lightning Bolt. [L4 high P12.1 | don-oonolive@16:29]
- Bonded Beasttamer's small pets apply an armor-reducing bleed on the tank, so the pack is hard because armor loss, Magma Totems and Arc Lightning come together. [L4 med P12.1 | don-oonolive@17:26]
- Wowhead says the second area has many trash mobs and some lieutenants worth much enemy-force count. [L4 med P12.1 | don-wh-guide]

### Nalorakk
<!-- kind: boss:3209 -->

- Echoing Maul (spell 1242860) marks three players, then an Echo appears on each. Drop the marks together near an edge, away from the group, near existing Echoes if possible. Echoes hit anyone who gets too close with Spectral Slash. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Overwhelming Onslaught (spells 1297792 and 1243585): the whole group stands behind Zul'jarra's Defensive Stance shield (spell 1261776) for three large hits, and the last hit knocks the group back. Tanks keep their back away from Echoes. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Forceful Slam (spell 1297797): a tank soak on Zul'jarra after Onslaught. If nobody is hit, Zul'jarra casts Demoralizing Scream. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Fury of the War God (spell 1243002): at 100 energy the Echoes charge at Zul'jarra and cast Echoing Fury (spell 1243408) on the first target they meet. Stand in their path as a wall. An Echo that reaches her triggers Demoralizing Scream. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Oonolive calls Nalorakk a shared-effort boss: the tank does most of the work, but a missed mechanic is deadly in a high key. Each Echo stays until the end, so place them all on the same side, which makes the later charge lanes predictable. [L4 med P12.1 | don-oonolive@19:29, don-oonolive@23:37]
- Stand behind Zul'jarra's shield for Onslaught: Oonolive says damage taken is 80% lower there. After the three hits everyone leaves the area except the tank, who soaks Forceful Slam with a big defensive. [L4 med P12.1 | don-oonolive@20:11, don-oonolive@20:39]
- During Fury of the War God Oonolive stops each red Echo before it reaches Zul'jarra. A miss gives the whole group a 30-second debuff, and two of them kill a player in a high key. Players with an immunity can take turns to intercept. [L4 med P12.1 | don-oonolive@21:13, don-oonolive@22:45, don-oonolive@23:11]
- The Echo transition returns about every 45 seconds. [L4 low P12.1 | don-oonolive@23:21]
- Forceful Roar (spell 1255385) pushes the group, so keep the boss away from the Echoes. [L1 high | don-wh-journal, da-wago-spellname]

## For an Unholy Death Knight
<!-- kind: for_spec:death_knight_unholy -->

- Make the Starvation Effigy the damage target when it appears. Oonolive says it sits high up, so you have to target it directly. [L3 high P12.1.5 | don-method, don-wh-guide, don-oonolive@1:55]
- Break the Rumbling Ward shield first, and when you are rooted by the Avatar of Determination swap to the Glacial Tombs. [L3 high P12.1.5 | don-method, don-wh-spells, don-wh-guide]
- Single-target the Magma Totems and the Volatile Totems instead of using area damage, so Epidemic is the wrong button for them. [L5 low]
- Priority targets: the Spirit of Hunger's Effigy, a Terra Rumbler with its ward, the Avatar of Determination, the Ruthless Totemcaller's Magma Totem, and Nanea's Volatile Totems. [L3 high P12.1.5 | don-method, don-wh-guide]

## Tuning since the dungeon went live
<!-- kind: tuning -->

- Den of Nalorakk is not among the six dungeons changed on 13 October. [L4 med P12.1.5 | da-pullwise-1012]
- 17 August: Insatiable Hunger is limited to 5 stacks, Rimeshatter's soak area visual was updated and the incense buff was raised to 5%. [L1 high P12.1 | da-hotfix-0817]

## Gaps
<!-- kind: gaps -->

Enemy forces per pack and the exact route were not checked for this file.
Oonolive's video was uploaded on 22 August on a Mythic 0 run, in French, and read through speech recognition.
