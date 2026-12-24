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

- Healing Breeze (spell 1297696), Earthwhisper Tender: top priority interrupt, because it heals every nearby enemy. Use a purge on priority mobs if a cast gets through. Spare interrupts go on its Earth Bolt (spell 1241214). yumytv (PTR) expects Earth Bolts to go off whenever several of these casters are pulled, because not every one is kicked: press a major defensive when you see the bolt on you, and do not blame the group. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells, hlr-yumytv-s2-dungeons@46:17, hlr-yumytv-s2-dungeons@47:09, hlr-yumytv-s2-dungeons@47:15, hlr-yumytv-s2-dungeons@50:30, hlr-yumytv-s2-dungeons@50:34]
- Scavenge (spell 1239352), Keen-Eyed Striker next to a berry bush: interrupt it, or the offering is lost. yumytv (PTR) crowd-controls the bird, or pulls it, stuns it and drags it away; the healer stays out of combat with it and clicks the berries while the first pack is gathered. [L3 high P12.1.5 | don-method, don-wh-journal, hlr-yumytv-s2-dungeons@44:43, hlr-yumytv-s2-dungeons@44:54, hlr-yumytv-s2-dungeons@45:00, hlr-yumytv-s2-dungeons@45:04]
- Frigid Roar (spell 1309919), Frigid Mauler: halves haste and movement speed. Interrupt every cast. yumytv (PTR): do not pull too many Maulers, because a missed kick only means the Roar is cast again and the healer can do nothing about it. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells, hlr-yumytv-s2-dungeons@51:09, hlr-yumytv-s2-dungeons@51:14]
- Arc Lightning (spell 1297778), Stormbound Mystic: it arcs to up to three players. Interrupt every cast. Spare interrupts go on its Lightning Bolt. yumytv (PTR): groups keep their kick for Arc Lightning, so the Lightning Bolts go through; heal them. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells, hlr-yumytv-s2-dungeons@55:49]
- Winter's Shroud (spell 1235829), the Fractured Shivercores of Sentinel of Winter: keep interrupts on it, because each cast raises the Frost damage the group takes. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells]
- Loa Speaker Nanea: keep an interrupt rotation on her random-target Lightning Bolt. [L3 high P12.1.5 | don-method]
- Death Knight tools: Mind Freeze for the kicks, and Death Grip to pull ranged casters into the group. Untested. [L5 low]

## Avoidable damage and dangerous mechanics
<!-- kind: avoidable -->

### First area (the offerings and The Hoardmonger's trash)
<!-- kind: boss:3207 -->

- The group must collect six offerings from berry bushes, barrels of apples or fishing. There are more than six, so the pulls can change. [L3 high P12.1.5 | don-method, don-wh-guide]
- Spirit of Hunger (immune to crowd control): it spawns a Starvation Effigy that casts Insatiable Hunger (spell 1238801), a curse that cuts the group's maximum health, and then channels Feast of Misery (spells 1238687, 1249737, 1238725) for group damage. Focus the Effigy at once, remove the curse with a Curse dispel, and prepare healers for the channel. yumytv (PTR) takes the Effigy appearing on the pull as the sign to start AoE healing, since it overlaps with the Feast; it dies fast if the DPS focus it, and a player in danger can be cursed-dispelled. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells, don-oonolive@1:55, hlr-yumytv-s2-dungeons@45:19, hlr-yumytv-s2-dungeons@45:31, hlr-yumytv-s2-dungeons@45:36, hlr-yumytv-s2-dungeons@45:52, hlr-yumytv-s2-dungeons@46:01]
- Insatiable Hunger stacks reduce maximum health by 15% each. Blizzard's 17 August notes capped it at 5 stacks. Pull one Spirit of Hunger at a time. Yoda: with a raging bear and armor reductions at the same time, the lost health makes the tank hard to keep alive. [L1 high P12.1 | da-hotfix-0817, don-wh-spells, don-wh-guide, don-yoda-tank@1:24, don-yoda-tank@1:26, don-yoda-tank@1:31]
- Oonolive says the dungeon hurts tanks and keeps healers busy from the first pull, and that the bears are the main source of the extra damage: do not run away from them, they move faster than you and big pulls reach 200% movement speed. [L4 med P12.1 | don-oonolive@1:48, don-oonolive@9:14]
- Oonolive adds that the enrage on the bears stacks with each cub that dies and can be dispelled, but it builds up again as the pull goes on. [L4 med P12.1 | don-oonolive@2:36]
- After the Effigy is destroyed the Spirit's life-steal channel still hits the group, and Strikers dash and leave bleeds: Oonolive uses a small defensive and healers pump. [L4 med P12.1 | don-oonolive@4:20]
- Earthwhisper Tender: Oonolive says to kick its heal at once, otherwise the pack heals itself continuously. [L4 high P12.1 | don-oonolive@3:30]
- Keen-Eyed Striker: Razor Dive (spells 1238439 and 1238440) jumps to a random player and leaves a stacking bleed. Use a defensive or a bleed cleanse, mainly when it overlaps with other damage. [L3 high P12.1.5 | don-method, don-wh-spells]
- Some offerings come from fishing, which tends to fall to the healer: do not start while the group is about to pull a Spirit of Hunger, only at the end of a pull or after telling the group. yumytv (PTR). [L3 med P12.1 | hlr-yumytv-s2-dungeons@48:13]
- Thornclaw Gatherer: Shredding Claws (spells 1241217 and 1238247) stacks an armor-reduction debuff on the tank. Watch the stacks and kite or use a crowd control to drop them. Its Rotten Supplies (spell 1297699) leaves ground puddles on random players. Since 25 August the cooldown is 17 seconds, up from 14. Yoda: with high stacks, take a few steps back, let them fall off and re-tank the pack; a bear together with the gatherers in the first area is the worst combination for a tank. [L3 high P12.1.5 | don-method, don-wh-spells, da-hotfix-0825, don-yoda-tank@0:30, don-yoda-tank@1:15, don-yoda-tank@1:18, don-yoda-tank@1:21]
- Territorial Matriarch: each dying cub gives her a stack of Mother's Wrath (spell 1238053), more damage and speed, so tanks need a defensive or a soothe when the cubs die. yumytv (PTR) found these bears mostly chill, a rage and tank hits. Yoda (Blood DK, 12.1) gives the numbers as +50% damage and +80% movement speed per stack: a bear with several stacks can be soothed and becomes a target dummy; without a soothe there is almost no counterplay (you cannot kite it), so the group should focus the bear down. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells, hlr-yumytv-s2-dungeons@48:10, hlr-yumytv-s2-dungeons@48:13, don-yoda-tank@0:35, don-yoda-tank@0:38, don-yoda-tank@0:46, don-yoda-tank@0:57, don-yoda-tank@1:00, don-yoda-tank@1:05, don-yoda-tank@1:11]
- Blizzard's 25 August hotfix removed two Earthwhisper Tenders from the first area. [L1 high P12.1 | da-hotfix-0825]
- The warding incense altars (one at the entrance, one before the boss) give Versatility to the whole group: a player with 25 skill in Midnight Alchemy or a Druid in bear form uses them. Blizzard raised the buff to 5%, made it affect all allies in the instance and keep it through death. [L1 high P12.1 | da-hotfix-0817, don-wh-guide]

### The Hoardmonger
<!-- kind: boss:3207 -->

- At 90%, 70% and 40% health the boss uses Resourceful Measures (spell 1235072), runs to the nearest unused pile and empowers one ability. Method recommends meat first, bones second, mushrooms last. [L3 high P12.1.5 | don-method, don-wh-journal]
- The meat pile turns Ravenous Bellow (spell 1234681) into Hearty Bellow (spell 1235125), which adds a knockback to the group damage and DoT. Healers prepare for the damage in any case. yumytv (PTR) found it mild and not overlapping with much, and presses his trinket early when it is empowered. [L3 high P12.1.5 | don-method, don-wh-journal, hlr-yumytv-s2-dungeons@49:10, hlr-yumytv-s2-dungeons@49:13]
- The bone pile turns the frontal Earthshatter Slam (spell 1234021) into Bonespike Slam (spell 1235129), which leaves bone spikes that damage and slow anyone who touches them (Bonespiked, spell 1235405). Step out of the cone. [L3 high P12.1.5 | don-method, don-wh-journal]
- The mushroom pile (Overflowing Supplies, spell 1235105) makes Spoiled Supplies (spell 1234233) drop more Rotten Mushrooms. Each mushroom must be soaked before 12 seconds, otherwise it bursts as Putrid Burst (spell 1245593) and poisons the whole group. A soak applies the stacking Toxic Spores (spell 1234846), a Poison dispel removes it. Spread the soaks. yumytv (PTR) says every mushroom must be soaked, since the burst comes later during another mechanic; players soak eagerly and one stack of the poison is minor. [L3 high P12.1.5 | don-method, don-wh-journal, hlr-yumytv-s2-dungeons@49:13, hlr-yumytv-s2-dungeons@49:43]

### Sentinel of Winter trash (the Harsh Winds gauntlet)
<!-- kind: boss:3208 -->

- Oonolive says the wind damage scales with the key level, so use movement speed to reach a sheltered spot and watch for the hidden icon. [L4 med P12.1 | don-oonolive@10:00]
- The Harsh Winds push players back unless they stand behind terrain where there is no snow. Pull mobs into the sheltered spots. [L3 high P12.1.5 | don-method, don-oonolive@10:28]
- Frigid Maulers (shown as Marteleurs in the transcript): always kick the cast that halves haste and movement speed. [L4 high P12.1 | don-oonolive@10:42]
- Do not kill Glacial Revenants in the middle of the group: they leave a large puddle. [L4 high P12.1 | don-oonolive@11:00]
- First lieutenant of the gauntlet: one ability roots the group in ice, the other is the Pulverize area. Group up to break the ice or use Blessing of Freedom, then leave the area quickly. [L4 med P12.1 | don-oonolive@11:25]
- Frostfang: Frostbite adds frost damage to its hits and Bloodrush (spell 1241226) gives it 60% attack and movement speed for the first 10 seconds. Tanks should be ready for the first 10 seconds of the pull. [L3 high P12.1.5 | don-method, don-wh-spells]
- Terra Rumbler: Rumbling Ward (spells 1296518 and 1296519) is a shield that pulses area damage while it holds. Break it first. yumytv (PTR): the shield cannot be removed, so the DPS must break it; the danger is being pushed about by the winds while shields are up. [L3 high P12.1.5 | don-method, don-wh-spells, hlr-yumytv-s2-dungeons@50:45, hlr-yumytv-s2-dungeons@50:50, hlr-yumytv-s2-dungeons@51:02, hlr-yumytv-s2-dungeons@51:05]
- Glacial Revenant: Cryo Surge (spell 1239860) is a Magic DoT on a random player that splashes. Spread loosely and dispel it. Move out of the Snowdrift the mob leaves on death. yumytv (PTR) calls it the pain of the gauntlet because the group is tied to its shelter from the winds: it cannot be freed, only dispelled, and with two Revenants not every one can be. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-spells, hlr-yumytv-s2-dungeons@51:18, hlr-yumytv-s2-dungeons@51:24, hlr-yumytv-s2-dungeons@52:00, hlr-yumytv-s2-dungeons@52:03]
- Avatar of Determination (immune to crowd control): Glacial Tomb (spells 1241463, 1241464, 1241468) roots all players in ice. Destroy the tombs or use freedom effects. Run out of the Pulverize area hit. yumytv (PTR): do not pull it if you can avoid it; the slam is hard to see and comes with a screen effect, and a wall nearby breaks line of sight, so the healer stands where the group stands. [L3 high P12.1.5 | don-method, don-wh-spells, don-wh-guide, hlr-yumytv-s2-dungeons@51:24, hlr-yumytv-s2-dungeons@52:41, hlr-yumytv-s2-dungeons@52:46, hlr-yumytv-s2-dungeons@52:51, hlr-yumytv-s2-dungeons@52:56, hlr-yumytv-s2-dungeons@53:02]
- The pull with Glacial Revenants, a Terra Rumbler and the Avatar is the hardest of the gauntlet: debuffs, AoE and a root together. Groups fight the first three and the Avatar alone, which is slow. yumytv (PTR). [L3 low P12.1 | hlr-yumytv-s2-dungeons@52:24, hlr-yumytv-s2-dungeons@52:29, hlr-yumytv-s2-dungeons@52:34, hlr-yumytv-s2-dungeons@52:41]
- The Winter Squall (immune to crowd control): it keeps casting Harsh Winter (spells 1309947, 1309964, 1309951) and pulses damage until it dies. Killing it ends the Harsh Winds. [L3 high P12.1.5 | don-method, don-wh-spells]
- Snowworn Provisions halfway through the gauntlet, on the right side, give a buff to Night Elves, Trolls and Druids in bear form: Rune of Anchoring, 50% less movement force for 15 minutes. [L3 med P12.1.5 | don-method]

### Sentinel of Winter
<!-- kind: boss:3208 -->

- The arena is ice and players slide when they move. [L3 high P12.1.5 | don-method, don-wh-guide]
- Frozen Tempest (spell 1235656) pulses damage on the group and pushes it away, and more damage hits players outside the eye of the storm. Tank the boss on top of the corpse of a Fractured Shivercore: the snowdrift stops the pushback. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Glacial Torment (spells 1235548 and 1235549) is a Magic DoT: dispel it, and heal the players you cannot dispel. yumytv (PTR) mostly heals through it: the boss is not high damage and the debuffs only hurt in higher keys, so a cooldown only if needed. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide, hlr-yumytv-s2-dungeons@53:44, hlr-yumytv-s2-dungeons@53:51, hlr-yumytv-s2-dungeons@54:51]
- Shattering Frostspike (spell 1235783) makes two icicles that reveal Fractured Shivercores. Kill them, keep interrupts on Winter's Shroud, and on death each one shoots Rimeshatter (spell 1263590) ice shards. Someone must stand in the shards: if nobody is hit, Rime Detonation (spell 1263597) hits and roots everybody for 4 seconds. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Oonolive's boss plan: three players get the Glacial Torment debuff and the healer dispels one. Stack at the start so the tornadoes all land in one spot. Kill and kick the two adds quickly. Every add death leaves a soak: if nobody takes it, it hits the whole group and roots it. yumytv (PTR): after the first add dies everyone runs to the second, so watch the soaks if the DPS focus the adds. [L4 med P12.1 | don-oonolive@13:41, don-oonolive@14:04, don-oonolive@14:12, hlr-yumytv-s2-dungeons@53:51, hlr-yumytv-s2-dungeons@54:51]
- At 100 energy the boss casts Frozen Tempest. Oonolive says to stand inside the circle to take far less damage, and that a corpse in the circle stops the pushback. The white area outside adds damage. [L4 med P12.1 | don-oonolive@15:12, don-oonolive@15:48]
- Raging Squall (spell 1235623): stack the group so every tornado spawns in one place, then rotate around the room. [L3 high P12.1.5 | don-method, don-wh-journal]

### Nalorakk trash
<!-- kind: boss:3209 -->

- Oonolive says the Magma Totems have almost no health and spawn about every 24 seconds. Focus one totem at a time, do not use area damage on them, and destroy them the moment they spawn. [L4 high P12.1 | don-oonolive@17:12, don-oonolive@18:01]
- Ruthless Totemcaller: swap to its Magma Totem (spell 1246820) and kill it quickly. yumytv (PTR) says the healer should hit these totems too, since they have very little health and a DPS in cooldowns should not spend a valuable global on them. [L3 high P12.1.5 | don-method, don-wh-spells, hlr-yumytv-s2-dungeons@55:21]
- Grizzled Warbringer (immune to crowd control): Primal Echo (spell 1246957) hits the whole group and applies a short physical DoT. Healers prepare and players use personal defensives. Avoid the circles of Poison Spear Volley (spell 1247030). yumytv (PTR) calls these some of the hardest trash of the dungeon: Primal Echo, random bolts and single-target damage, and two bears with back-to-back AoE are very dangerous; pulling the two packs together can wipe. [L3 high P12.1.5 | don-method, don-wh-spells, don-wh-guide, hlr-yumytv-s2-dungeons@54:51, hlr-yumytv-s2-dungeons@56:56, hlr-yumytv-s2-dungeons@57:01]
- Bonded Beasttamer: Bestial Wrath (spell 1246865) enrages the mob and its Loyal Saberfang. Soothe it. The Saberfang's Shred Armor stacks on the tank, so use defensives or kite. yumytv (PTR): the Saberfangs fixate a player with no debuff, only a red outline and an arrow, and a stun handles it; the Totemcaller pack drops totems on the stairs, so the healer stays back and does not run ahead. [L3 high P12.1.5 | don-method, don-wh-journal, hlr-yumytv-s2-dungeons@56:16, hlr-yumytv-s2-dungeons@56:46, hlr-yumytv-s2-dungeons@56:50]
- Loa Speaker Nanea: Oonolive wants a kick rotation on her chain lightning, which also targets non-tanks, and the Earthquake players placed at the outside of the map. [L4 high P12.1 | don-oonolive@18:17]
- Loa Speaker Nanea (immune to crowd control): Earthquake goes on two random players, so move them away from the group and overlap existing puddles. Destroy the Volatile Totems (spell 1247376) as fast as possible. yumytv (PTR): the earthquakes are mild; the first two ticks of the Volatile Totems are the dangerous part, and the second tick is the one that kills, so press the trinket and the healing cooldowns as soon as the totems spawn, and the group must kill at least one quickly. [L3 high P12.1.5 | don-method, don-wh-spells, hlr-yumytv-s2-dungeons@57:13, hlr-yumytv-s2-dungeons@57:42, hlr-yumytv-s2-dungeons@58:12]
- Stormbound Mystic: Oonolive confirms Arc Lightning is the cast to kick, then Lightning Bolt. [L4 high P12.1 | don-oonolive@16:29]
- Bonded Beasttamer's small pets apply an armor-reducing bleed on the tank, so the pack is hard because armor loss, Magma Totems and Arc Lightning come together. [L4 med P12.1 | don-oonolive@17:26]
- Wowhead says the second area has many trash mobs and some lieutenants worth much enemy-force count. [L4 med P12.1 | don-wh-guide]

### Nalorakk
<!-- kind: boss:3209 -->

- Echoing Maul (spell 1242860) marks three players, then an Echo appears on each. Drop the marks together near an edge, away from the group, near existing Echoes if possible. Echoes hit anyone who gets too close with Spectral Slash. yumytv (PTR): a player hit by an Echo gets a bleed, so do not get knocked back into one. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide, hlr-yumytv-s2-dungeons@58:33, hlr-yumytv-s2-dungeons@59:05]
- Overwhelming Onslaught (spells 1297792 and 1243585): the whole group stands behind Zul'jarra's Defensive Stance shield (spell 1261776) for three large hits, and the last hit knocks the group back. Tanks keep their back away from Echoes. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide]
- Forceful Slam (spell 1297797): a tank soak on Zul'jarra after Onslaught. If nobody is hit, Zul'jarra casts Demoralizing Scream. [L3 high P12.1.5 | don-method, don-wh-journal, don-wh-guide, hlr-yumytv-s2-dungeons@59:05]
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
## For a Blood Death Knight
<!-- kind: for_spec:death_knight_blood -->

- Pull a bear without waking its cubs: every bear on the second route comes with two cubs, so tag the bear alone with Death Grip or Dark Command (a single-target ability); never hit the yearlings on purpose. If you fail, two yearlings join and all three bears enrage; the yearlings are also linked to the bear when Frost Fangs are in the pack, so be careful running through it. Yoda (12.1). [L3 med P12.1 | don-yoda-tank@2:14, don-yoda-tank@2:18, don-yoda-tank@2:23, don-yoda-tank@2:53, don-yoda-tank@2:58]
- The Frost Fangs' Frost Bite is a hard magic hit on the tank that can sync across several Fangs: Anti-Magic Shell is very effective against it, and the number of Fangs in a pull is how dangerous it is for the tank; the danger elsewhere in that area falls on the group (the Revenants' DoTs), not on you. Yoda (12.1). [L3 med P12.1 | don-yoda-tank@3:05, don-yoda-tank@3:08, don-yoda-tank@3:15, don-yoda-tank@3:20, don-yoda-tank@3:25, don-yoda-tank@3:30, don-yoda-tank@3:50]
- The Avatar of Determination's Glacial Tomb roots everyone; if the tomb is not broken before Pulverize, a tank stunned in a pack dies. Yoda (12.1). [L3 med P12.1 | don-yoda-tank@3:40, don-yoda-tank@3:41, don-yoda-tank@3:43, don-yoda-tank@3:45]
- The Hoardmonger and Nalorakk are not dangerous for a tank (soak poisons on the first boss; the cubs' bear and its AoE DoT are the only risk; on the second the hard part is aiming the adds), and in the gauntlet the bears are no danger to a tank (he still skips them) and neither is the mini boss. Yoda (12.1). [L3 low P12.1 | don-yoda-tank@1:35, don-yoda-tank@1:40, don-yoda-tank@1:45, don-yoda-tank@1:49, don-yoda-tank@4:00, don-yoda-tank@4:03, don-yoda-tank@6:04]
- The Sentinel of Winter gauntlet is the hardest tank area of the dungeon, perhaps of the pool: Grizzled Warbringers' Primal Echo makes the healer unwilling to heal you, Totems keep the healer busy, the Bonded Beasttamer shoots whoever has aggro (keep aggro on it, and Bestial Wrath is soothable though only 25%), and the cats apply a debuff (armor or physical damage taken, stacking to 3, missing from MDT) that is the signal for your cooldowns or kiting. Kiting stops some of the damage but the archers keep hitting, splits the pack and leaves the totems; split the pack as marked, keep all cooldowns for it, and kite so the pack stays near the archers. Yoda (12.1). [L3 med P12.1 | don-yoda-tank@4:13, don-yoda-tank@4:16, don-yoda-tank@4:22, don-yoda-tank@4:30, don-yoda-tank@4:38, don-yoda-tank@4:40, don-yoda-tank@5:01, don-yoda-tank@5:08, don-yoda-tank@5:16, don-yoda-tank@5:21, don-yoda-tank@5:26, don-yoda-tank@5:35, don-yoda-tank@5:43, don-yoda-tank@5:51, don-yoda-tank@5:56]


## Tuning since the dungeon went live
<!-- kind: tuning -->

- Den of Nalorakk is not among the six dungeons changed on 13 October. [L4 med P12.1.5 | da-pullwise-1012]
- Hotfix 23 October (12.1.5): Nalorakk's Echoing Maul could sometimes land in the wrong place; fixed. [L1 high P12.1.5 | dgb-hotfixes-12-1-5]
- 17 August: Insatiable Hunger is limited to 5 stacks, Rimeshatter's soak area visual was updated and the incense buff was raised to 5%. [L1 high P12.1 | da-hotfix-0817]

## Gaps
<!-- kind: gaps -->

Enemy forces per pack and the exact route were not checked for this file.
Oonolive's video was uploaded on 22 August on a Mythic 0 run, in French, and read through speech recognition.
