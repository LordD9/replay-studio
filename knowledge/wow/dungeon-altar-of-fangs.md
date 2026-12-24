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

- Piercing Hiss (spell 1294557), Primal Serpent: a group-wide hit with a large haste reduction. Interrupt or stun every cast and give one player to each serpent. yumytv (PTR) says a cast that goes off is group damage and group haste, very bad: watch one of them and use your own crowd control when a cast is about to land, while the DPS focus them. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@3:28, hlr-yumytv-s2-dungeons@1:00:36, hlr-yumytv-s2-dungeons@1:00:41, hlr-yumytv-s2-dungeons@1:00:47, hlr-yumytv-s2-dungeons@1:00:53]
- Toxic Atrophy (spell 1310358), The Writhing Coil: the boss casts it three times in a row after Toxic Barrage (spell 1310357, shown as Preparing Toxin in the journal). Each cast stacks a damage and movement-speed reduction on the group. Interrupt all three, one kick after the other, not all kicks on the first cast. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@11:17]
- Toxic Atrophy (spell 1310974) is also cast by three of the five Uncoiled Writhes in the add phase. Keep kicks or a crowd control ready for it. A cast that lands gives the whole group a minute-long damage reduction. [L3 med P12.1 | aof-method, aof-wh-journal, aof-oonolive@12:57]
- Mass Envenom (spell 1307567), Ula'tek's Chosen: interrupt every cast. [L3 high P12.1 | aof-method, aof-wh-journal]
- Envenom (spell 1307571), High Evolutionist: kick as many casts as you can, and remove the poison with a Poison dispel. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@9:57]
- Evolve (spell 1306385 and 1306386), High Evolutionist: a six-second channel that heals the caster and ends with a shield and crowd-control immunity. It cannot be kicked. A crowd control or stun stops it, otherwise break the shield at once. A completed Evolve upgrades Envenom into Mass Envenom. yumytv (PTR) kicks the Envenoms and stops the Evolves, and a healer who sees a Mass Envenom pack should hit the Evolutionist and break its shield at once, not the big yellow-nameplate mob, because the volley is uninterruptible until the shield is gone. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@10:11, hlr-yumytv-s2-dungeons@1:07:39, hlr-yumytv-s2-dungeons@1:08:58, hlr-yumytv-s2-dungeons@1:09:01, hlr-yumytv-s2-dungeons@1:09:36, hlr-yumytv-s2-dungeons@1:09:41, hlr-yumytv-s2-dungeons@1:09:45]
- Paralyzing Shots (spell 1294569), Twinfang Harrower: a magic DoT with a ramping slow on two random players. Dispel it with Magic dispels or remove it with a freedom effect. yumytv (PTR) calls it the healer's priority one: the first hit is nasty, it keeps coming from the Harrowers and cannot be healed through, and every slow removal should go on it (a Mage's Barrier talent, a Druid's shapeshift when off cooldown, Tiger's Lust, Freedom). [L3 high P12.1 | aof-method, aof-wh-journal, hlr-yumytv-s2-dungeons@1:01:13, hlr-yumytv-s2-dungeons@1:01:19, hlr-yumytv-s2-dungeons@1:01:29, hlr-yumytv-s2-dungeons@1:01:36, hlr-yumytv-s2-dungeons@1:01:40, hlr-yumytv-s2-dungeons@1:01:48, hlr-yumytv-s2-dungeons@1:04:16, hlr-yumytv-s2-dungeons@1:04:31, hlr-yumytv-s2-dungeons@1:04:36]
- Fetid Spit from Primal Serpents hits random players, so expect extra damage on top of Piercing Hiss. yumytv (PTR) says the first hit of the spits is very high and hard to predict, so a pull with Harrowers, Blades and Serpents is dangerous if you sight read it; a bleed and the debuff together can take most of a player's health in a high key. [L3 med P12.1 | aof-method, hlr-yumytv-s2-dungeons@1:15:55, hlr-yumytv-s2-dungeons@1:16:10, hlr-yumytv-s2-dungeons@1:16:14, hlr-yumytv-s2-dungeons@1:16:20, hlr-yumytv-s2-dungeons@1:16:24, hlr-yumytv-s2-dungeons@1:16:35]
- Death Knight tools for these stops: Mind Freeze for the kicks, Asphyxiate or Death Grip for the Evolve channel. Untested; the Evolve stun comes from Oonolive saying a stun or a bump stops the channel. [L5 low]

## Avoidable damage and dangerous mechanics
<!-- kind: avoidable -->

### Starting area (Rav'i trash, six or five Caustic Mist Totems)
<!-- kind: boss:3456 -->

- Tactyks says six Caustic Mist Totems must be destroyed to open the way to Rav'i. Oonolive, on the PTR, counts five. Wowhead's tip only says all of them. [L3 low P12.1 | aof-method, aof-oonolive@1:05, aof-wh-guide]
- Ritual Chieftain (immune to crowd control): Dismember (spell 1306911) is a heavy physical hit on the tank, so use a defensive. The Chieftain's Unstable Totem (spell 1306893) pulses damage on everyone while the Chieftain lives. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@2:36]
- yumytv (PTR) believes the Chieftain's AoE is meant to pulse only once it is dragged away from its totem, although on the PTR it pulsed all the time and made the pull very dangerous, and suggests fighting it by its totem. Method does not say this. [L3 low P12.1 | hlr-yumytv-s2-dungeons@1:03:03, hlr-yumytv-s2-dungeons@1:03:14, hlr-yumytv-s2-dungeons@1:03:30, hlr-yumytv-s2-dungeons@1:03:35, hlr-yumytv-s2-dungeons@1:03:46]
- Blood Sacrifice (spells 1306641, 1306550, 1306517, 1306549, 1306657), Ritual Chieftain: damage plus a large healing absorb on all five players. Healers should remove it quickly. yumytv (PTR) calls it a long windup for a big healing absorb and a DoT that wears the group down until it is cleared: use the big healing cooldowns, the trinket if you have not used it on the opener, and expect a second one later in the pull; the whole group presses defensives for it. [L3 high P12.1 | aof-method, aof-wh-spells, hlr-yumytv-s2-dungeons@1:01:53, hlr-yumytv-s2-dungeons@1:02:23, hlr-yumytv-s2-dungeons@1:02:53]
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
- Ssscavenging gives her a shield that absorbs all damage and applies the stacking Carrion Burst (spell 1307700) to the group every 3 seconds until the shield breaks. In Mythic+ each chunk of Messy Eater (spell 1306345) that is not caught explodes into a Carrion Burst. Put one player in each soak and break the shield fast. yumytv (PTR) calls the two damage events medium, the first intermission lighter than the later ones, and presses defensives and healing cooldowns there without emptying the bag, so spread them over the two sets of Regurgitate and the intermissions. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@6:36, hlr-yumytv-s2-dungeons@1:05:43, hlr-yumytv-s2-dungeons@1:06:39, hlr-yumytv-s2-dungeons@1:07:09]
- A missed soak hits the group hard: Oonolive says a miss kills you in a high key. [L4 med P12.1 | aof-oonolive@6:56]
- Triple Shot (spells 1296220 and 1297876): a damage-over-time venom on three players that also splashes within 5 yards. Spread loosely and use a defensive when it overlaps with other damage. Pre-cast Anti-Magic Shell on it. [L3 high | aof-method, aof-wh-journal, aof-wh-guide, wowhead-unholy-mplus]
- Regurgitate (spells 1296058 and 1296069): three waves aimed at a random player. Avoid them and dispel the disease on anyone hit. Oonolive says the hitbox is wider than the visual. yumytv (PTR) says the boss turns toward the ranged players and it is one of the few mechanics where you must look at the boss, not at your feet. [L3 med P12.1 | aof-method, aof-wh-journal, hlr-yumytv-s2-dungeons@1:06:13, hlr-yumytv-s2-dungeons@1:06:20, hlr-yumytv-s2-dungeons@1:06:30, hlr-yumytv-s2-dungeons@1:06:39]
- Hydrastrike (spell 1298683) is heavy melee damage on the tank. Scent of Blood (spell 1310378) raises her attack speed when the pile has Fresh Meat. [L1 high | aof-wh-journal, da-wago-spellname]

### Writhing Coil area
<!-- kind: boss:3457 -->

- High Evolutionist and Rattling Writhe: the Writhe's Rattle (spells 1294849 and 1294859) is heavy channelled group damage that cannot be stopped, and Corrosive Fangs (spell 1294845) makes the tank take 20% more damage. Use a defensive on the tank and do not pull many casters together. yumytv (PTR): the pull with the Writhe's AoE comes about 10 to 12 seconds in, takes a major healing cooldown at least for each cast and usually repeats near the end, so use the trinket and defensives and stop the Evolves. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@9:02, hlr-yumytv-s2-dungeons@1:08:30, hlr-yumytv-s2-dungeons@1:08:37, hlr-yumytv-s2-dungeons@1:08:43, hlr-yumytv-s2-dungeons@1:08:50, hlr-yumytv-s2-dungeons@1:08:53, hlr-yumytv-s2-dungeons@1:08:58, hlr-yumytv-s2-dungeons@1:09:06]
- Bloodletter leaves blood puddles on its melee hits through Bloodletting. Hatchlings hatch from eggs you step on or from some pulls, and Nascent Hunger (spells 1306382 and 1306383) makes them fixate random players. Slow or crowd-control them. [L3 high P12.1 | aof-method, aof-wh-spells]
- A High Evolutionist that gets its shield is the priority target in the room before the second boss. [L4 high P12.1 | aof-wh-guide, aof-oonolive@9:49]
- The room with four High Evolutionists before the Writhing Coil is a pull of single-target debuffs (Envenoms, casters, bleeds from the Blades' jumps) with a lot of group damage; yumytv (PTR) saw a safe tank take it in two pulls, while most groups take it in one and many blow up. [L3 med P12.1 | hlr-yumytv-s2-dungeons@1:11:57, hlr-yumytv-s2-dungeons@1:12:27]

### The Writhing Coil
<!-- kind: boss:3457 -->

- Synchronized Venom (spell 1299189) is a long damage-over-time on every player for most of phase one. Pre-cast Anti-Magic Shell. yumytv (PTR) calls the boss the ultimate rot fight: a debuff you cannot remove that only ticks, otherwise dodging, and a healer who keeps the bars up. [L3 high | aof-method, aof-wh-journal, wowhead-unholy-mplus, hlr-yumytv-s2-dungeons@1:10:33, hlr-yumytv-s2-dungeons@1:10:36, hlr-yumytv-s2-dungeons@1:10:40]
- Vindictive Onslaught (spell 1299940): Burrowing Charge (spell 1300083) is a line to step out of, then Venom Jet (spell 1300044) is a frontal on the same player. Point it away from the group. [L3 high P12.1 | aof-method, aof-wh-journal, aof-oonolive@11:45]
- Tail Scythe (spell 1298949) is the tank buster. Tactyks says it is not particularly dangerous. [L3 med P12.1 | aof-method, aof-wh-journal]
- Death Rattle (spell 1299053) ramps group damage until the tethers from Vine Grip (spell 1287798) are pulled far enough from the boss. Wowhead says everyone must run or the group wipes. Use movement abilities. Oonolive says break the vines one at a time. yumytv (PTR) says the boss charges to the edge of the room just before it to bait your movement ability, so keep one for the pull. [L3 high P12.1 | aof-method, aof-wh-guide, aof-wh-journal, aof-oonolive@12:05, hlr-yumytv-s2-dungeons@1:10:57]
- Uncoil (spell 1287811) splits the boss into five Uncoiled Writhes that fixate players (Spiteful Hunt, spell 1300503, with Spiteful Venom, spell 1305368). Damage on the Writhes goes to the boss, so stack them with slows and crowd control and use damage cooldowns. yumytv (PTR): the damage in this phase is light, and the Writhes' melee gives a damage-down that makes the DPS run from the fixates until they learn it. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@12:26, hlr-yumytv-s2-dungeons@1:11:27]
- After about 25 seconds the Writhes converge for Assimilation (spell 1300686) and Undermining (spell 1305393) knocks back near the middle, so stay out of the centre. Death's Advance or Death Charge can ignore the knockback. [L3 high | aof-method, aof-wh-journal, wowhead-unholy-mplus]

### Zul'jan area
<!-- kind: boss:3458 -->

- Ascendant Serpent (immune to crowd control, mini-boss): Infest (spell 1308865) puts a circle and DoT on all players and spawns Hatchlings. Spread loosely then group to cleave them. Dodge Virulent Whirl (spells 1295073, 1295055, 1295076, 1295072). Point Noxious Spray (spells 1294958 and 1294934) away from the group and use a defensive. yumytv (PTR) says the debuff on everyone is its main damage event and the first wave is not scary: the hatchlings fixate and the tank cannot hold them, and the second set of circles, 20 to 30 seconds in, is where to start sending cooldowns. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@14:25, hlr-yumytv-s2-dungeons@1:13:02, hlr-yumytv-s2-dungeons@1:13:06, hlr-yumytv-s2-dungeons@1:13:12, hlr-yumytv-s2-dungeons@1:13:22, hlr-yumytv-s2-dungeons@1:13:27, hlr-yumytv-s2-dungeons@1:13:40]
- Destroy all four Infusion Totems, then kill the Ascendant Serpent, to open the exit of the room. [L3 high P12.1 | aof-method, aof-wh-guide, aof-oonolive@14:02]
- Blade of the Altar: Laced Edge (spells 1308518 and 1308512) is random-target damage that teleports behind a player. yumytv (PTR): each Blade puts a bleed that can stack on one player, which is very dangerous with an exploding Living Venom; a safe tank pulls the slimes alone, then the Blades, then the slimes alone, though high keys must pull Blades with slimes. [L3 high P12.1 | aof-method, aof-wh-spells, hlr-yumytv-s2-dungeons@1:15:09, hlr-yumytv-s2-dungeons@1:15:39, hlr-yumytv-s2-dungeons@1:15:45]
- Ula'tek's Chosen: Toxic Surge (spells 1306852 and 1306853) shoots line attacks and pulses heavy damage. Healers need a cooldown. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@15:28]
- Living Venom bursts on death: Venom Burst (spells 1303366 and 1306230). Do not kill them together or the burst overlaps and can wipe. Stagger the kills and use a group defensive when it overlaps with Toxic Surge. yumytv (PTR) calls the burst extreme group damage and says to watch the health of these low-health mobs: they count as lesser mobs, so the nameplate moves to the top of the screen. Press the trinket as they near death, and do not spend everything on the Serpent first; he lost players doing that. [L3 high P12.1 | aof-method, aof-wh-spells, aof-oonolive@15:16, hlr-yumytv-s2-dungeons@1:13:49, hlr-yumytv-s2-dungeons@1:14:00, hlr-yumytv-s2-dungeons@1:14:07, hlr-yumytv-s2-dungeons@1:14:12, hlr-yumytv-s2-dungeons@1:14:42, hlr-yumytv-s2-dungeons@1:14:58]
- Last pack before Zul'jan: an Ula'tek's Chosen with two Ritual Chieftains. Oonolive says to burst this pack, not the boss, and to kick the Chosen as much as possible. yumytv (PTR) says it looks worse than it is, since the Chieftains are offset and their Blood Sacrifices come back to back instead of together; the danger is a bleed into a Blood Sacrifice, and a Chosen kick that goes off mass-poisons the group. [L4 med P12.1 | aof-oonolive@16:44, hlr-yumytv-s2-dungeons@1:15:04, hlr-yumytv-s2-dungeons@1:17:05, hlr-yumytv-s2-dungeons@1:17:35]

### Zul'jan
<!-- kind: boss:3458 -->

- Ritual of the Fang (spell 1300876): four beams from the floor must each be soaked, otherwise he pulses stacking group damage (Fang Empowered, spell 1300888). Pre-assign a line to each player. yumytv (PTR) calls the beams medium damage that needs no major cooldown, only some healing; the tank brings him back to the centre at once so that everyone knows their line before the beams start. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@18:11, hlr-yumytv-s2-dungeons@1:18:05, hlr-yumytv-s2-dungeons@1:19:42, hlr-yumytv-s2-dungeons@1:19:47, hlr-yumytv-s2-dungeons@1:19:51]
- Soaking a beam gives stacking Ritual Venom (spells 1300894 and 1300901). It lasts about 50 seconds and bursts for lethal damage on expiry in Mythic+, one-shotting the player. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@18:26]
- Bloodletting (spell 1301217): physical hits from Zul'jan clear Ritual Venom stacks and leave a blood pool that damages anyone inside for 30 seconds. Boneslicer (spell 1301413) clears all stacks and starts a 7-second DoT, so stand in one of its two casts. Chop Down (spell 1301350) also clears stacks, and it drops a pool too. yumytv (PTR) calls clearing the stacks the highest damage event: either everyone takes the bleed together and the healer sends cooldowns, or it is staggered, so choose and tell the group; keep moving, because the puddles hurt and casters who stand still in them take far more than expected. [L3 high P12.1 | aof-method, aof-wh-journal, aof-wh-guide, aof-oonolive@19:01, hlr-yumytv-s2-dungeons@1:18:35, hlr-yumytv-s2-dungeons@1:19:10, hlr-yumytv-s2-dungeons@1:19:15, hlr-yumytv-s2-dungeons@1:19:21, hlr-yumytv-s2-dungeons@1:19:29]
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
- Hotfix 13 October (12.1.5), the largest cut of any dungeon: Primal Serpent's Piercing Hiss damage down 25% and its cooldown up 10%; Ravenous Descendant health down 9%; Twinfang Harrower health down 6%, Paralyzing Shot periodic damage down 20% and its duration 14 seconds (was 20); Ritual Chieftain's Blood Sacrifice healing absorb down 12%; Rattling Writhe health down 6% and Rattle periodic damage down 25%; Bloodletter health down 5%; Ascendant Serpent health down 21%; Living Venom health down 25% and Venom Burst damage down 50%; Rav'i's Carrion Burst periodic damage down 10%; Zul'jan's Axegrinder periodic damage down 15%; the Evolve of the High Evolutionist has a more prominent visual. Blizzard's own post; a third party's summary agrees. [L1 high P12.1.5 | dgb-hotfixes-12-1-5, da-pullwise-1012]

## Gaps
<!-- kind: gaps -->

Enemy-force values per pack, the route and the exact pack order were not checked for this file.
The Mythic+ version of Rav'i after the 21 August change to Feeding Frenzy was not confirmed from Blizzard's own post.
No high-key player video for Altar of Fangs was transcribed. Oonolive's video was uploaded on 17 August on a Mythic 0 run, in French, and read through speech recognition.
