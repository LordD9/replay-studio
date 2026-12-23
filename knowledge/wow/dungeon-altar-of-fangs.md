---
patch: "12.1.7"
season: "Midnight Season 2"
dungeons: [altar_of_fangs]
topics: [mythic-plus, timer, bosses, trash, interrupts, avoidable-damage, dps-notes]
---

# Altar of Fangs in Mythic+

Retail patch 12.1.7, Midnight Season 2. Altar of Fangs is the new three-boss dungeon of patch 12.1, in the Vaults of Atal'Utek on the Coiled Isle. Spell names and ids come from the Dungeon Journal text and spell data on Wowhead, checked against the 12.1.7 spell-name table from wago.tools. Pack and boss advice comes from Tactyks (Method), a Wowhead guide and a French video by Oonolive uploaded on 17 August from a Mythic 0 run. Tag `P12.1` marks a claim whose newest source predates 12.1.7: Blizzard cut the dungeon's trash health and damage again on 21 August, 25 August and 13 October 2026, so damage values and some timings may have moved.

## Timer
<!-- kind: timer -->

- The Mythic+ timer is 30:00. The +2 threshold is 24:00 and the +3 threshold is 18:00. [L1 high | da-wago-challengemode, da-thewowdb-season2]
- Wowhead's dungeon page prints 29 minutes and its season overview, written from the PTR, prints 30:00. Trust the client values above. [L4 low P12.1 | aof-wh-guide, da-wowhead-s2-overview]

## Spell ids
<!-- kind: spell_ids -->

- This file writes 76 distinct spell ids next to ability names. A script compared each id with the 12.1.7 spell-name table and found the written name for every one. Toxic Barrage (spell 1310357) is written Preparing Toxin in the journal text but the spell table names it Toxic Barrage. Where several ids carry one name and text, they are variants of the same ability and the combat log may carry any of them. [L1 high | da-wago-spellname, aof-wh-journal]

## Interrupts and stops
<!-- kind: interrupts_and_stops -->

- Piercing Hiss (spell 1294557), Primal Serpent: a group-wide hit with a large haste reduction. Interrupt or stun every cast and give one player to each serpent. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@3:28]
- Toxic Atrophy (spell 1310358), The Writhing Coil: the boss casts it three times in a row after Toxic Barrage (spell 1310357, shown as Preparing Toxin in the journal). Each cast stacks a damage and movement-speed reduction on the group. Interrupt all three, one kick after the other, not all kicks on the first cast. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@11:17]
- Toxic Atrophy (spell 1310974) is also cast by three of the five Uncoiled Writhes in the add phase. Keep kicks or a crowd control ready for it. A cast that lands gives the whole group a minute-long damage reduction. [L3 med P12.1 | aof-method, aof-wh-journal, aof-oonolive@12:57]
- Mass Envenom (spell 1307567), Ula'tek's Chosen: interrupt every cast. [L3 high P12.1 | aof-method, aof-wh-journal]
- Envenom (spell 1307571), High Evolutionist: kick as many casts as you can, and remove the poison with a Poison dispel. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@9:57]
- Evolve (spell 1306385 and 1306386), High Evolutionist: a six-second channel that heals the caster and ends with a shield and crowd-control immunity. It cannot be kicked. A crowd control or stun stops it, otherwise break the shield at once. A completed Evolve upgrades Envenom into Mass Envenom. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@10:11]
- Paralyzing Shots (spell 1294569), Twinfang Harrower: a magic DoT with a ramping slow on two random players. Dispel it with Magic dispels or remove it with a freedom effect. [L3 high P12.1 | aof-method, aof-wh-journal]
- Fetid Spit from Primal Serpents hits random players, so expect extra damage on top of Piercing Hiss. [L3 med P12.1 | aof-method]
- Death Knight tools for these stops: Mind Freeze for the kicks, Asphyxiate or Death Grip for the Evolve channel. Untested; the Evolve stun comes from Oonolive saying a stun or a bump stops the channel. [L5 low]

## Avoidable damage and dangerous mechanics
<!-- kind: avoidable -->

### Starting area (Rav'i trash, six or five Caustic Mist Totems)
<!-- kind: boss:3456 -->

- Tactyks says six Caustic Mist Totems must be destroyed to open the way to Rav'i. Oonolive, on the PTR, counts five. Wowhead's tip only says all of them. [L3 low P12.1 | aof-method, aof-oonolive@1:05, aof-wh-guide]
- Ritual Chieftain (immune to crowd control): Dismember (spell 1306911) is a heavy physical hit on the tank, so use a defensive. The Chieftain's Unstable Totem (spell 1306893) pulses damage on everyone while the Chieftain lives. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@2:36]
- Blood Sacrifice (spells 1306641, 1306550, 1306517, 1306549, 1306657), Ritual Chieftain: damage plus a large healing absorb on all five players. Healers should remove it quickly. [L3 high P12.1 | aof-method, aof-wh-spells]
- Blood Sacrifice also makes red adds that leave ground damage. Move out of them and leave a puddle behind. [L4 med P12.1 | aof-oonolive@2:44]
- Click each Caustic Mist Totem after killing its Chieftain; if you skip one you walk the route again. [L3 high P12.1 | aof-oonolive@2:59, aof-method]
- Tanks: stand either at the top or at the bottom of the stairs, not half way, which is bad for healers. [L4 med P12.1 | aof-oonolive@3:18]
- Twinfang Harrower (immune to crowd control): Toxic Breath (spells 1306668 and 1306669) is a frontal line that then sweeps, so face the mob away from the group. Duostrike (spells 1294572 and 1302194) makes its melee hit twice. [L3 high P12.1 | aof-method, aof-wh-spells]
- Ravenous Descendant: Ravenous Claws (spell 1306333) and Ravenous (spell 1306308) stack a melee attack-speed buff for 2 seconds. Tanks should drop the stacks with a one-second kite, a short stun or a soothe. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@3:45]
- The Wowhead spell text read on 22 December says 10% attack speed per stack. Oonolive, on the pre-launch PTR build, counts a cap of 20 stacks at 20% each, 400% attack speed. Treat his figure as the older value. [L4 low P12.1 | aof-wh-spells, aof-oonolive@4:08]
- Venom Leech: Gorge (spell 1307098) heals it on melee hits and Septic Spatter (spells 1306129, 1305637, 1305641, 1306232, 1294432, 1306235) leaves a ground circle on death. [L3 high P12.1 | aof-method, aof-wh-spells]

### Rav'i
<!-- kind: boss:3456 -->

- Ravenous Stomp (spells 1307894 and 1307915) hits the whole group, breaks stalactites that stun anyone under them for 2 seconds, and drops Fresh Meat (spell 1307703) on some of the Carrion Piles. [L1 high | aof-wh-journal, da-wago-spellname]
- Tanks: drag Rav'i to the Carrion Pile with no Fresh Meat before Ssscavenging (spell 1298221). A pile with Fresh Meat sends her into Feeding Frenzy (spell 1307765), which makes the shield phase twice as fast. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@5:43]
- Ssscavenging gives her a shield that absorbs all damage and applies the stacking Carrion Burst (spell 1307700) to the group every 3 seconds until the shield breaks. In Mythic+ each chunk of Messy Eater (spell 1306345) that is not caught explodes into a Carrion Burst. Put one player in each soak and break the shield fast. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@6:36]
- A missed soak hits the group hard: Oonolive says a miss kills you in a high key. [L4 med P12.1 | aof-oonolive@6:56]
- Triple Shot (spells 1296220 and 1297876): a damage-over-time venom on three players that also splashes within 5 yards. Spread loosely and use a defensive when it overlaps with other damage. Pre-cast Anti-Magic Shell on it. [L3 high | aof-method, aof-wh-journal, aof-wh-guide, wowhead-unholy-mplus]
- Regurgitate (spells 1296058 and 1296069): three waves aimed at a random player. Avoid them and dispel the disease on anyone hit. Oonolive says the hitbox is wider than the visual. [L3 med P12.1 | aof-method, aof-wh-journal]
- Hydrastrike (spell 1298683) is heavy melee damage on the tank. Scent of Blood (spell 1310378) raises her attack speed when the pile has Fresh Meat. [L1 high | aof-wh-journal, da-wago-spellname]

### Writhing Coil area
<!-- kind: boss:3457 -->

- High Evolutionist and Rattling Writhe: the Writhe's Rattle (spells 1294849 and 1294859) is heavy channelled group damage that cannot be stopped, and Corrosive Fangs (spell 1294845) makes the tank take 20% more damage. Use a defensive on the tank and do not pull many casters together. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@9:02]
- Bloodletter leaves blood puddles on its melee hits through Bloodletting. Hatchlings hatch from eggs you step on or from some pulls, and Nascent Hunger (spells 1306382 and 1306383) makes them fixate random players. Slow or crowd-control them. [L3 high P12.1 | aof-method, aof-wh-spells]
- A High Evolutionist that gets its shield is the priority target in the room before the second boss. [L4 high P12.1 | aof-wh-guide, aof-oonolive@9:49]

### The Writhing Coil
<!-- kind: boss:3457 -->

- Synchronized Venom (spell 1299189) is a long damage-over-time on every player for most of phase one. Pre-cast Anti-Magic Shell. [L3 high | aof-method, aof-wh-journal, wowhead-unholy-mplus]
- Vindictive Onslaught (spell 1299940): Burrowing Charge (spell 1300083) is a line to step out of, then Venom Jet (spell 1300044) is a frontal on the same player. Point it away from the group. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@11:45]
- Tail Scythe (spell 1298949) is the tank buster. Tactyks says it is not particularly dangerous. [L3 med P12.1 | aof-method, aof-wh-journal]
- Death Rattle (spell 1299053) ramps group damage until the tethers from Vine Grip (spell 1287798) are pulled far enough from the boss. Wowhead says everyone must run or the group wipes. Use movement abilities. Oonolive says break the vines one at a time. [L3 high P12.1 | aof-method, aof-wh-guide, aof-wh-journal, aof-oonolive@12:05]
- Uncoil (spell 1287811) splits the boss into five Uncoiled Writhes that fixate players (Spiteful Hunt, spell 1300503, with Spiteful Venom, spell 1305368). Damage on the Writhes goes to the boss, so stack them with slows and crowd control and use damage cooldowns. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@12:26]
- After about 25 seconds the Writhes converge for Assimilation (spell 1300686) and Undermining (spell 1305393) knocks back near the middle, so stay out of the centre. Death's Advance or Death Charge can ignore the knockback. [L3 high | aof-method, aof-wh-journal, wowhead-unholy-mplus]

### Zul'jan area
<!-- kind: boss:3458 -->

- Ascendant Serpent (immune to crowd control, mini-boss): Infest (spell 1308865) puts a circle and DoT on all players and spawns Hatchlings. Spread loosely then group to cleave them. Dodge Virulent Whirl (spells 1295073, 1295055, 1295076, 1295072). Point Noxious Spray (spells 1294958 and 1294934) away from the group and use a defensive. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@14:25]
- Destroy all four Infusion Totems, then kill the Ascendant Serpent, to open the exit of the room. [L3 high P12.1 | aof-method, aof-wh-guide, aof-oonolive@14:02]
- Blade of the Altar: Laced Edge (spells 1308518 and 1308512) is random-target damage that teleports behind a player. [L3 high P12.1 | aof-method, aof-wh-spells]
- Ula'tek's Chosen: Toxic Surge (spells 1306852 and 1306853) shoots line attacks and pulses heavy damage. Healers need a cooldown. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@15:28]
- Living Venom bursts on death: Venom Burst (spells 1303366 and 1306230). Do not kill them together or the burst overlaps and can wipe. Stagger the kills and use a group defensive when it overlaps with Toxic Surge. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@15:16]
- Last pack before Zul'jan: an Ula'tek's Chosen with two Ritual Chieftains. Oonolive says to burst this pack, not the boss, and to kick the Chosen as much as possible. [L4 med P12.1 | aof-oonolive@16:44]

### Zul'jan
<!-- kind: boss:3458 -->

- Ritual of the Fang (spell 1300876): four beams from the floor must each be soaked, otherwise he pulses stacking group damage (Fang Empowered, spell 1300888). Pre-assign a line to each player. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@18:11]
- Soaking a beam gives stacking Ritual Venom (spells 1300894 and 1300901). It lasts about 50 seconds and bursts for lethal damage on expiry in Mythic+, one-shotting the player. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@18:26]
- Bloodletting (spell 1301217): physical hits from Zul'jan clear Ritual Venom stacks and leave a blood pool that damages anyone inside for 30 seconds. Boneslicer (spell 1301413) clears all stacks and starts a 7-second DoT, so stand in one of its two casts. Chop Down (spell 1301350) also clears stacks, and it drops a pool too. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@19:01]
- Keep blood pools out of the middle where the beams are soaked: tank at one edge, not in the centre. [L3 high P12.1 | aof-method, aof-oonolive@19:09]
- Players with no stacks left should not walk into Boneslicer. Oonolive says normally four players take it and the healer does not. [L4 med P12.1 | aof-oonolive@20:00]
- Axegrinder: three spinning axes bounce around the room after each ritual. Avoid them, because one hit can kill. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@20:08]
- Tank: use a defensive on Chop Down, and do not drop blood in the centre. [L3 high P12.1 | aof-method, aof-oonolive@19:01]

## For an Unholy Death Knight
<!-- kind: for_spec:death_knight_unholy -->

- Rav'i and The Writhing Coil need Anti-Magic Shell before the damage-over-time lands. [L3 high | wowhead-unholy-mplus]
- On the last packs before Rav'i, Oonolive says players tend to hold cooldowns for the boss and should use them on the pack instead. [L4 med P12.1 | aof-oonolive@5:12]
- The Writhing Coil add phase is the burst window: damage on the five Uncoiled Writhes goes to the boss. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@12:26]
- Oonolive calls The Writhing Coil not a damage race: the kicks and the strategy matter more than damage. [L4 med P12.1 | aof-oonolive@10:41]
- Priority targets: the Ritual Chieftain, a shielded High Evolutionist, the Ula'tek's Chosen, and the Hatchlings (cleave them down). [L3 med P12.1 | aof-method, aof-wh-guide, aof-oonolive@16:44]

## Tuning since the dungeon went live
<!-- kind: tuning -->

- Blizzard's 25 August hotfix removed one High Evolutionist from the area after Rav'i. [L1 high P12.1 | da-hotfix-0825]
- Blizzard's 17 August notes for the Season 2 launch added a way back to the entrance from Rav'i's chamber and improved the Hunting Leap marker. [L1 high P12.1 | da-hotfix-0817]
- On 13 October Blizzard cut Altar of Fangs more than any other dungeon: Ascendant Serpent lost 21% health, Living Venom lost 25% and half its burst damage, and Twinfang Harrower's Paralyzing Shot now lasts 14 seconds instead of 20. This is a third-party summary of Blizzard's post. [L4 med P12.1.5 | da-pullwise-1012]

## Gaps
<!-- kind: gaps -->

Enemy-force values per pack, the route and the exact pack order were not checked for this file.
The Mythic+ version of Rav'i after the 21 August change to Feeding Frenzy was not confirmed from Blizzard's own post.
No high-key player video for Altar of Fangs was transcribed. Oonolive's video was uploaded on 17 August on a Mythic 0 run, in French, and read through speech recognition.
