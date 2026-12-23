---
patch: "12.1.7"
season: "Midnight Season 2"
dungeons: [temple_of_sethraliss]
topics: [mythic-plus, timer, season-2-changes, bosses, trash, avoidable-damage, interrupts, dispels, mechanics, spell-ids, dps]
---

# Temple of Sethraliss in Mythic+

Retail patch 12.1.7, Midnight Season 2. Temple of Sethraliss is a Battle for Azeroth dungeon in Vol'dun, back in the rotation with a heavy rework; four bosses: Adderis and Aspix, Merektha, Galvazzt, Avatar of Sethraliss. The mechanics lines come from guides written for 12.1 (Wowhead 27 August, Method 18 August) and carry the P12.1 tag; the Blizzard hotfixes of 18 August and 13 October changed several abilities and are written as official. Oonolive's French video guide is a third voice for the mechanics. Spell ids are the ones the combat log carries.

## Timer
<!-- kind: timer -->

- Keystone timer 32 minutes (1920 s). [L1 high | dgb-wago-challenge-mode, dgb-raiderio-static]
- The +2 limit is 25:36 (1536 s) and the +3 limit is 19:12 (1152 s) in the game table; one data site only, Raider.IO does not carry them. [L4 med | dgb-wago-challenge-mode]
- Wowhead's guide says 33 minutes. The live game files (build 12.1.7.71586) and Raider.IO both say 32, so 33 is a guide error. [L4 low P12.1 | tos-wowhead-guide]
- Wowhead's 12.1 preview says a straight route gave only about 85% trash count (BfA Temple gave over 125%), so extra trash must be pulled. This is a PTR figure; the 25 August hotfix swapped one pack and adjusted the count to keep the same routing. [L4 low P12.1 | tos-wowhead-first-look, tos-wowhead-guide, dgb-hotfixes-12-1]

## Season 2 changes (official)
<!-- kind: tuning -->

- Blizzard lists Temple of Sethraliss among the returning dungeons with design and quality-of-life updates for Season 2. [L1 high P12.1 | wow-12-1-notes]
- Hotfix 18 August, Avatar of Sethraliss: Corrupted Lifeforce soak time raised to 6 seconds (was 4.5) and made more visible; the Corruption debuff's physical vulnerability is 250% (was 300%) with 33% more periodic damage; Tainted Strike's periodic damage is down 50%, capped at 2 applications, duration 25 seconds; Cleansed Lifeforce's healing aura stops at 3 applications and ticks every 3 seconds (was 2); Defiling Taint shows as a debuff on the Avatar's frame. [L1 high P12.1 | dgb-hotfixes-12-1]
- Blizzard's stated aim for that change: less passive healing of the boss through Cleansed Lifeforce so player healing counts, and more group participation in Corrupted Lifeforce, with more time and better visibility to do it. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 18 August: Lightning Serpent's Lingering Storm no longer overlaps with itself. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfixes 19 and 20 August: Spark Channeler could be turned by crowd control unexpectedly (fixed); Static Anomaly now counts correctly toward enemy forces (the requirement was adjusted without changing routing); the Avatar's progress bar could reach 100% at 99% health (fixed). [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 25 August: a Faithless Subjugator was replaced by a Lightning Serpent (enemy forces adjusted to keep routing); Swarming Krolusks idle longer after spawning. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 22 September: Shrouded Fang's Slither Strike can no longer be cast while the Fang is crowd controlled. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 13 October (12.1.5): Static Anomaly's Spark Step damage reduced by 25%. [L1 high P12.1.5 | dgb-hotfixes-12-1-5]
- PTR notes before launch: Loose Sparks' detection radius reduced to match the visual; Mistweaver's Way of the Crane can target the Avatar when healing is not blocked by Defiling Taint; Twisted Hexxer's Hex Muck ticks every 2 seconds (was 1.5). [L1 high P12.1 | dgb-wowhead-qol-ptr]

## Bosses
<!-- kind: avoidable -->

### Adderis and Aspix
<!-- kind: boss:2124 -->

- Only one of them can be damaged: Storm Blessed (1289229) makes one immune and starts on Aspix; it passes to the other when the one hit reaches 40% health, so swap targets. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Gale Force (1289062): a line on every player and a large knockback; spread loosely so the lines do not cleave, and use a wall to stop yourself if you cannot cancel the push. It is always followed by Thunder and Lightning (1288235), a group soak then a 20-yard AoE; collapse into melee at once after the push to split the soak, then leave the AoE. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Tempest Winds (1288864): winds on two players that build into zones for 2 minutes which silence and pacify anyone who touches them for 4 seconds. Move out of the group and drop them where Gale Force will not push you into them. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Gust (1288457): a random nature hit and a 4-second DoT; healers spot-heal the target. [L4 med P12.1 | tos-method-guide, tos-method-tracker]
- Overload (1288428) on Adderis doubles his attack speed for 8 seconds and adds nature damage to each swing; tank defensive. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- When Adderis dies Aspix enters Frenzy (1292035) and casts Gust, Gale Force and Tempest Winds more often. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]

### Merektha
<!-- kind: boss:2125 -->

- Lightning Bite (1290797): tank hit plus a 7-second nature DoT on every cast; defensive each time. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- A Knot of Snakes (1290031): snakes wrap two players, stunning them and damaging them until a crowd control or damage breaks the knot, which spawns snakes. A marker shows who is targeted: stack in melee so one AoE CC breaks both, then cleave the snakes under the boss. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker, tos-wowhead-first-look]
- Thunder Spit (1289602): a 4-second DoT that drops a circle under the target each second and leaves Lingering Storm puddles (1289589); drop the circles at the outside of the arena and use a defensive for the DoT if needed. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Serpentstorm (1293048): raid-wide nature damage, a knockback, an 8-second DoT and many circles; healers prepare and nobody gets knocked into a puddle. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- At full energy Hatch (1289205) summons 3 Toxic Vipers and a Storm Serpent (npc 62265), then Merektha Burrows (264172, with Burrowquake 1300227) until they are dead. She occasionally charges and stuns players; dodge the charge. Burrow now repeats on a timer instead of at fixed health thresholds. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker, tos-wowhead-first-look]
- Add phase: interrupt Poison Spit (267027) from the Vipers and poison-dispel the DoT; tank the Storm Serpent near existing puddles or the edge because its Storm Catalyst (1291622) drops a puddle. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]

### Galvazzt
<!-- kind: boss:2126 -->

- Lightning Spire (274006): three beams form from lightning strikes (knockback) and channel energy into the boss for 8 seconds unless someone stands between a spire and Galvazzt; that player is Galvanized (266923: 250% more physical damage taken and heavy damage). A non-tank intercepts, with defensives and cooldowns spread out. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker, tos-wowhead-first-look]
- At 100 energy Galvazzt casts Consume Charge (266512): a raid hit, -50% damage done for 20 seconds, and +25% damage for him per stack (Capacitance 266511). Method says this likely wipes the group. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Induction (1290531) drops a large puddle under him (Induction Field 1291815); the tank moves the boss around the room whenever it is cast and to make spires easy to soak. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- The fight no longer has constant rot damage; the hard part is soaking three beams at once. [L4 low P12.1 | tos-wowhead-first-look]

### Avatar of Sethraliss
<!-- kind: boss:2127 -->

- Stage one: Essence Defilers channel Defiling Taint (1301199), which stops all external healing on the Avatar until they die, and each wave brings a Corrupted Guardian and a Twisted Hexxer. Both Defilers must die. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker, tos-wowhead-first-look]
- Corrupted Guardian (npc 166913): Tainted Strike (1303446 in Method, 1300803 in Wowhead's journal) is a tank hit and a shadow DoT, now capped at 2 stacks of 25 seconds; Vile Charge (1302618 in Method, 1302616 in the journal) charges a player: defensive. Priority target. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker, dgb-hotfixes-12-1]
- When a Guardian dies it does a 20-yard AoE (Unstable Corruption 1302761) and leaves three Corrupted Lifeforce soaks (1300871) that explode into Corruption Burst (1302826) after 6 seconds. Soaking cleanses them for the Avatar to consume but gives the soaker Corruption (1300877: -33% healing, +250% physical damage taken, 15 seconds, stacking), so DPS soak them, or a tank with a defensive. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker, tos-wowhead-first-look, dgb-hotfixes-12-1]
- Twisted Hexxer: keep an interrupt rotation on Flame Shock (268013); Latent Hex (1302153) on two players leaves a puddle that turns players into frogs (Hex Muck 1300684): drop it outside the room. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Stage two: with both Defilers dead the Avatar can be healed. The healer focuses the Avatar while kiting the Faithless Tormentors (Shadowlash 1300714: fixate on a healer, -5% healing per hit, stacking) that spawn in waves of 5 for about 30 seconds. DPS and tank crowd control and AoE them; each one that dies heals the Avatar for 0.7% of her health, and the Avatar Siphons the Weak (1302296) from those below 25%. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker, tos-wowhead-first-look]
- Wowhead's tip: the faster the adds are AoE'd down in the healing phase, the more adds spawn. [L4 med P12.1 | tos-wowhead-guide]
- Agony of Sethraliss (1301253): 4.5-yard nature circles that keep appearing around the room. [L4 med P12.1 | tos-wowhead-guide, tos-method-tracker]

## Trash before Adderis and Aspix
<!-- kind: boss:2124 -->

- Storm Adept: keep interrupts on Lightning Bolt (1291262), a random nature hit. [L4 high P12.1 | tos-method-guide, tos-method-tracker]
- Sandswept Hunter: Arrow Barrage (1308116) is a 9-second channel on a random player: stop it with crowd control. Avoid the circle of Sandburst Arrow (1292585). [L4 high P12.1 | tos-method-guide, tos-method-tracker]
- Barbed Krolusk: Serrated Charge (1291399) leaps on a random player and bleeds 6 seconds; bleed cleanse or defensive if it overlaps with other damage. [L4 high P12.1 | tos-method-guide, tos-method-tracker]
- Shrouded Fang starts in stealth, usually near a neutral Rogue Krolusk. If the stealth is not broken it casts Poisoned Cheap Shot (1308100), a stun and 5-second poison: interrupt it or poison-dispel to remove the stun. Slither Strike (1295635) teleports and hits a random player. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Sandfury Stonefist (lieutenant, immune to CC): Ground Pound (265966) is an AoE and knockback; Sunder Slam (1291468) on the tank adds +50% physical damage taken for 10 seconds: defensive. [L4 high P12.1 | tos-method-guide, tos-method-tracker]

## Trash before Merektha (the bridge)
<!-- kind: boss:2125 -->

- The bridge to Merektha is full of circles to dodge. [L4 med P12.1 | tos-method-guide]
- Sand-Sworn Rider (immune to CC): Swarming Krolusks (1292990) summons two Krolusks that use Serrated Charge; Scouring Sand (272655) is a random frontal that disorients for 4 seconds, so play close to the mob. Wowhead calls the Riders deadly because they keep summoning adds that bleed random players. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Poisonous Viper: Cytotoxin (1308148) is a 10-second poison on a random player; poison dispel or defensive. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Lightning Serpent: Serpent's Stormcall (1310396) adds nature damage to its melee for 8 seconds and leaves a puddle; tank defensive. [L4 med P12.1 | tos-method-guide, tos-method-tracker]
- Dutiful Tamer: also summons Swarming Krolusks (1292990). [L4 med P12.1 | tos-method-guide, tos-method-tracker]
- Krolusk Matriarch (immune to CC): Scouring Sand (272655) as above; Head Butt (272654) hits the tank and is not dangerous. [L4 high P12.1 | tos-method-guide, tos-method-tracker]
- Brood Tender: Venom Bolt (1310683) on a random player; spare interrupts. [L4 med P12.1 | tos-method-guide, tos-method-tracker]
- Faithless Subjugator: interrupt or curse-dispel Addle Mind (1314082), a 5-second disorient. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]

## Trash before Galvazzt
<!-- kind: boss:2126 -->

- After Merektha the first Loose Spark gauntlet appears: orbs spiral in patterns you dodge through while killing a nearby Spark Channeler, which stops more orbs from spawning. [L4 high P12.1 | tos-method-guide, tos-wowhead-first-look]
- Agitated Nimbus (lieutenant, immune to CC): Accumulate Charge (1293464 in Method, 1310739 in Wowhead's table) is a magic buff (+8% damage, 3 stacks): purge it. Release Charge (1293475) is a large AoE hit that grows with stacks; use defensives if the Nimbus has several. Avoid the circles of Call Lightning (1293650). [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Imbued Stormcaller: dispel every Imbued Conduction (1296052, a 20-second magic DoT that stuns 3 seconds when it expires) and rotate interrupts on its Lightning Bolt (1291262). [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Static Anomaly: spread loosely to avoid cleaving Spark Step (264763), a teleport and 5-yard AoE nature hit (25% weaker since 13 October); Static Shock (1310693) adds nature damage to its melee. [L4 high P12.1.5 | tos-method-guide, tos-method-tracker, dgb-hotfixes-12-1-5]

## Trash before the Avatar
<!-- kind: boss:2127 -->

- The room before the Avatar holds Faithless Conscripts that are worth no count and only hit the tank. [L4 med P12.1 | tos-method-guide]
- To open the way, two Eyes of Sethraliss must be energized by clicking them: the closest player takes a damage-over-time debuff while the bar fills, and a few mobs spawn. [L4 high P12.1 | tos-method-guide, tos-wowhead-first-look]
- Orb Watcher (lieutenant, immune to CC): Venomous Slash (1308546) on the tank leaves circles near everyone; Caustic Stomp (1303486) is a group hit with a 10-second DoT. [L4 high P12.1 | tos-method-guide, tos-method-tracker]
- Temple Disruptor: Essence Disruption (1303535) channels into the nearest eye and stops it from gaining energy; interrupt or crowd control it. Wowhead adds that the Disruptors channel only while the orb is active: CC the mob to finish the orb and have it follow you. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Twisted Hexxer (immune to CC): rotate interrupts on Flame Shock (268013); move Latent Hex (1302153) away from the group and avoid the puddle. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Faithless Tormentor: fixates a random player (favouring the healer); its melee stacks Shadowlash (1300714). [L4 high P12.1 | tos-method-guide, tos-method-tracker]

## Casts to interrupt or stop (ids)
<!-- kind: interrupts_and_stops -->

- Wowhead's interrupt table: Poisoned Cheap Shot (1308100, Shrouded Fang), Addle Mind (1314082, Faithless Subjugator), Poison Spit (267027, Merektha's Toxic Vipers), Essence Disruption (1303535, Temple Disruptor), Flame Shock (268013, Twisted Hexxer). [L4 high P12.1 | tos-wowhead-guide]
- Wowhead's dispel table: Poisoned Cheap Shot (1308100, poison, only if the stealth was not broken), Cytotoxin (1308148, poison), Addle Mind (1314082, curse, only after a failed mechanic), Poison Spit (267027, poison, only after a failed mechanic), Imbued Conduction (1296052, magic), Accumulate Charge (1310739, magic). [L4 high P12.1 | tos-wowhead-guide]
- Method's tracker marks Lightning Bolt (1291262), Venom Bolt (1310683) and Arrow Barrage (1308116, a stop) as spare-kick or stop casts. [L4 med P12.1 | tos-method-tracker]

## Spell ids checked against the game files
<!-- kind: spell_ids -->

- Adderis and Aspix: Storm Blessed 1289229 and 1310311, Gust 1288457 and 1288455, Gale Force 1289062, Tempest Winds 1288864, Thunder and Lightning 1288235 and 1288049, Overload 1288428, Frenzy 1292035. [L1 high | tos-wowhead-spells, dgb-wago-spellname]
- Merektha: Lightning Bite 1290797, A Knot of Snakes 1290031 and 263958, Thunder Spit 1289602 and 1289109, Serpentstorm 1293048, Hatch 1289205, Burrow 264172 and 264206, Burrowquake 1300227, Poison Spit 267027, Storm Catalyst 1291622, Lingering Storm 1289589. [L1 high | tos-wowhead-spells, dgb-wago-spellname]
- Galvazzt: Lightning Spire 274006, 1291598 and 1291618, Energize 265973, Galvanized 266923, Consume Charge 266512, Capacitance 266511, Induction 1290531, Induction Field 1291815. [L1 high | tos-wowhead-spells, dgb-wago-spellname]
- Avatar: Defiling Taint 1301199, Tainted Strike 1303446 and 1300803, Vile Charge 1302618 and 1302616, Unstable Corruption 1302761, Corrupted Lifeforce 1300871, Corruption 1300877, Corruption Burst 1302826, Consume Lifeforce 1302895, Latent Hex 1302153, Hex Muck 1300684, Shadowlash 1300714, Siphon the Weak 1302296, Agony of Sethraliss 1301253, Flame Shock 268013. [L1 high | tos-wowhead-spells, dgb-wago-spellname]
- Trash to interrupt, stop or dispel: Poisoned Cheap Shot 1308100, Addle Mind 1314082, Essence Disruption 1303535, Cytotoxin 1308148, Imbued Conduction 1296052, Accumulate Charge 1293464 and 1310739, Arrow Barrage 1308116, Lightning Bolt 1291262, Venom Bolt 1310683. [L1 high | tos-wowhead-spells, dgb-wago-spellname]
- Other trash: Sandburst Arrow 1292585, Serrated Charge 1291399, Slither Strike 1295635, Sunder Slam 1291468, Ground Pound 265966, Scouring Sand 272655, Swarming Krolusks 1292990, Serpent's Stormcall 1310396, Head Butt 272654, Release Charge 1293475, Call Lightning 1293650, Static Shock 1310693, Spark Step 264763, Venomous Slash 1308546, Caustic Stomp 1303486. [L1 high | tos-wowhead-spells, dgb-wago-spellname]

## Oonolive's French video guide (25 minutes, 17 August)
<!-- kind: guide -->

Oonolive's guide is an ASR transcript: read names and numbers as low confidence unless another source agrees. It is a dungeon-mechanics source, ranked below Taeznak and the SimulationCraft list for class advice. He calls the new Temple much simpler than the Battle for Azeroth one, and says in the video that he played it at world-first level then (a key among the best in the world, top 3 by his memory); that is his own statement.

- Storm Adept: kick its lightning bolt. A hidden mob (Shrouded Fang) sits by a neutral Rogue Krolusk; stun or fear it when it comes out, or the tank is stunned. [L4 high P12.1 | tos-oonolive-guide@1:22, tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Sandswept Hunter: Arrow Barrage on one player can be stunned or healed through. Sandfury Stonefist: a big stomp with a knockback, and a hit on the tank that adds 50% damage taken: tank cooldown. [L4 high P12.1 | tos-oonolive-guide@1:56, tos-method-guide, tos-method-tracker]
- Adderis and Aspix: only one is vulnerable; hitting the shielded one no longer reflects damage onto you. Spread for the lines of Gale Force and go straight back to melee to soak. Aspix can no longer be kicked. Tempest Winds hits two players: put the zones on a side. Overload on Adderis calls for a tank cooldown. Kill them near the same time, or the survivor goes into frenzy. [L4 high P12.1 | tos-oonolive-guide@3:30, tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- The Gale Force and Tempest zones scale with key level: in a top-world key one hit kills, so take time to dodge them. [L4 med P12.1 | tos-oonolive-guide@5:48, tos-method-guide]
- On the bridge, the tank who has the Sand-Sworn Rider rushes to the safe zone before it summons its Krolusks. [L4 med P12.1 | tos-oonolive-guide@6:12, tos-wowhead-guide, tos-method-guide]
- Lightning Serpent: its lightning buff and the puddle it leaves on death are the dangers; step out. [L4 high P12.1 | tos-oonolive-guide@6:34, tos-method-guide, tos-method-tracker]
- Brood Tender: always kick it, and avoid the frontal that disorients; dispel the poisons; do not pull everything at once. Faithless Subjugator: kick Addle Mind. [L4 high P12.1 | tos-oonolive-guide@7:24, tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Merektha: a big magic (lightning) hit on the tank; everyone stacks for the Knots of Snakes, and the stunned players are freed by damage or by a freedom effect; he adds that a Death Knight can free itself with Anti-Magic Shell or Icebound Fortitude. [L4 low P12.1 | tos-oonolive-guide@9:03, tos-method-guide]
- Thunder Spit puts arrows on players' heads: move, because the strikes bounce and leave puddles. [L4 high P12.1 | tos-oonolive-guide@10:00, tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Merektha's transition: she burrows; the tanks go to the big egg and stay out of the Storm Catalyst line; kick the poison spits; the boss shows its direction with a line, so leave it. [L4 high P12.1 | tos-oonolive-guide@10:30, tos-method-guide, tos-method-tracker]
- Agitated Nimbus is "the terror of the dungeon": Release Charge hits for the stacks it holds and one-shots in a very high key, and Call Lightning leaves zones. Its Accumulate Charge (+8% damage) is removed by a purge or dispel (he lists Demon Hunter, a Warlock absorb, priest and shaman); at 3 stacks it detonates. [L4 high P12.1 | tos-oonolive-guide@11:50, tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Spark orbs: touching one stuns, and in a high key it kills; a caster can hit the Spark Channeler from range. Imbued Stormcaller: kick the bolt. Static Anomalies only dash on a player, so never stack. A Nimbus that already has 3 stacks from the Stormcallers must be dispelled at once. [L4 high P12.1 | tos-oonolive-guide@13:00, tos-method-guide, tos-method-tracker]
- Galvazzt: three beams to soak, but tanks never soak: nature damage every 0.5 seconds and +250% physical damage taken. Every pylon needs a soaker; one player cannot soak all three, and the boss must never reach 100 energy because Consume Charge one-shots in a high key. After Induction, move the boss again. [L4 high P12.1 | tos-oonolive-guide@15:17, tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Eye gauntlet: pull the map and bring the mobs to the green eye, click the orb once, then fight beside it. The Orb Watcher makes a strong DoT and summons two Temple Disruptors: kick, stun or bump them, because while they live the egg cannot charge; try to charge before the Watcher dies. [L4 high P12.1 | tos-oonolive-guide@18:22, tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Avatar: the Tormentors fixate only the healer. Kick the Twisted Hexxer's Flame Shock without fail, since it can one-shot someone; the healer with the hex steps out of the group and uses a cooldown. [L4 high P12.1 | tos-oonolive-guide@20:35, tos-wowhead-guide, tos-method-guide, tos-method-tracker]
- Avatar, first phase: the tank takes the Corrupted Guardian (magic debuff, a dash on a player), everybody kills the Essence Defiler, steps out of the zone, picks up the small orbs and kicks the Hexxer. After the Defiler dies the boss can be healed. In the healing phase the Tormentors heal her when they die, so kill them. The Guardian leaves a large purple puddle on death, so a melee team must not place it on the Defiler. [L4 high P12.1 | tos-oonolive-guide@21:39, tos-wowhead-guide, tos-method-guide, tos-method-tracker]

## For an Unholy Death Knight
<!-- kind: for_spec:death_knight_unholy -->

- Wowhead's Unholy page says to use Death Grip to keep the adds stacked in Temple of Sethraliss. [L3 med | wowhead-unholy-mplus]
- Mind Freeze is the Unholy kick (Flame Shock, Lightning Bolt, Poison Spit, Essence Disruption, Addle Mind); Death Knights bring no purge or dispel, so Accumulate Charge, Imbued Conduction and the poisons need other classes. [L5 low]
- Method says to put damage into the Corrupted Guardian first in the Avatar fight; the Essence Defilers must also die before the healing phase. Other priority targets: the Spark Channeler after Merektha; the Toxic Vipers and the Storm Serpent in Merektha's add phase; whichever of Adderis and Aspix is not immune. [L4 high P12.1 | tos-wowhead-guide, tos-method-guide, tos-method-tracker]

## Gaps
<!-- kind: gaps -->

The Method trackers do not show a date on the cached copies; their dates are those of the matching guides. No source after August speaks about this dungeon except the hotfixes.
