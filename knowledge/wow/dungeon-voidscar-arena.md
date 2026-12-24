---
patch: "12.1.7"
season: "Midnight Season 2"
dungeons: [voidscar_arena]
topics: [mythic-plus, timer, route, bosses, trash, avoidable-damage, interrupts, dispels, mechanics, spell-ids, dps]
---

# Voidscar Arena in Mythic+

Retail patch 12.1.7, Midnight Season 2. Voidscar Arena is a Midnight dungeon in Voidstorm, three bosses: Taz'Rah, Atroxus, Charonus. Spell ids are the ones the combat log carries; the Spell ids section is checked against the game files, the mechanics lines come from guides written for 12.1 (Wowhead 27 August, Method 18 August) and carry the P12.1 tag. The 13 October (12.1.5) hotfix changed several numbers below; no 12.1.7 or later hotfix names this dungeon. Oonolive's French video guide is a third voice for the mechanics. Spell ids first, prose second: use the id to match a log line.

## Timer
<!-- kind: timer -->

- Keystone timer 30 minutes (1800 s). [L1 high | dgb-wago-challenge-mode, dgb-raiderio-static]
- The +2 limit is 24:00 (1440 s) and the +3 limit is 18:00 (1080 s) in the game table; one data site only, Raider.IO does not carry them. [L4 med | dgb-wago-challenge-mode]
- Wowhead's guide gives the same 30 minutes. [L4 high P12.1 | vsa-wowhead-guide]

## Changes since launch (official)
<!-- kind: tuning -->

- Hotfix 18 August: Proof of Mastery and Proof of Endurance are now buffs; Aegyra's Champion's Spear health reduced by 15%; Raj'kess's Disruption Orb cast time reduced to 13 seconds (was 15). [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 25 August: a pack near the Watchful Harrower moved closer to the stairs; Nether Dash line visuals turn more smoothly. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 1 September: the visuals of Taz'Rah's Dark Bloom orbs were updated to match their impact radius. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 14 August: Brutok's Smashing Charge could charge through doors; fixed. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 13 October (12.1.5): Feral Saberon's Savage Leap cooldown up 25%; Chitigoth's Insidious Aura channel cut to 8 seconds (was 10); Brutal Overseer's Brutal Slams damage increase per slam cut to 8% (was 10%). [L1 high P12.1.5 | dgb-hotfixes-12-1-5]
- Hotfix 13 October (12.1.5): Atroxus's Poison Splash periodic damage down 11% and Toxic Aura periodic damage down 20%; Charonus's Condensed Mass periodic damage down 20%. [L1 high P12.1.5 | dgb-hotfixes-12-1-5]
- Method's tracker (18 August) already writes 8% per Brutal Slam, the value the 13 October hotfix gives; the tracker page was probably refreshed after the hotfix, and its date is not shown on the cached copy. [L4 low P12.1.5 | vsa-method-tracker, dgb-hotfixes-12-1-5]

## Route: left or right at the start
<!-- kind: route -->

- The first choice sends the group left or right. Each side has its own lieutenant who gives a 30-minute buff when killed: left, Aegyra the Unyielding gives Proof of Endurance (3% versatility); right, Raj'kess the Spellstorm gives Proof of Mastery (3 mastery). [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Method recommends left: fewer interrupts needed and the more generally useful buff. [L4 med P12.1 | vsa-method-guide]
- yumytv (PTR) mostly took the right side, Raj'kess, because the other side was a lot more annoying; Method recommends the left. The two do not agree. [L3 low P12.1 | hlr-yumytv-s2-dungeons@32:39, hlr-yumytv-s2-dungeons@32:44, vsa-method-guide]
- Right has more Enthralled Shamans and the Voidtouched Magi; left has more Dominated Brawlers. [L4 med P12.1 | vsa-method-guide]
- Whatever the side, the arena itself is shared: after the first wave its mobs spawn as you pull, so the pace is yours. [L4 med P12.1 | vsa-method-guide]

## Bosses
<!-- kind: avoidable -->

### Taz'Rah
<!-- kind: boss:3285 -->

- Nether Dash (1222098): each Ethereal Shade dashes in a line through a player and leaves a stacking 15-second shadow DoT. Spread loosely near the edge so the lines do not cleave allies. yumytv (PTR) calls the lines the main damage event of the fight: plan the healing as soon as they come out, press the raid trinket for the first hit and a defensive, then heal through the long DoT while people run about and ground effects are hard to place. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@35:43, hlr-yumytv-s2-dungeons@36:13, hlr-yumytv-s2-dungeons@36:43, hlr-yumytv-s2-dungeons@37:55, hlr-yumytv-s2-dungeons@37:59]
- Umbral Rupture (1296963): a 10-yard AoE around each shade and the boss, leaving a puddle for 120 seconds. Keep the shades close together so the puddles clump. yumytv (PTR) drops them at the side of the room to save space, since the puddles stay long enough to fill it and make the dodging much harder. [L4 high P12.1 | vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@37:43, hlr-yumytv-s2-dungeons@37:48, hlr-yumytv-s2-dungeons@38:09]
- Dark Bloom (1300259): raid-wide shadow damage; orbs erupt from the existing puddles (Void Fissure 1296967). Keep rotating around the room after each Umbral Rupture to dodge the orbs. yumytv (PTR) calls it a one-time check that everyone is topped after the DoT runs out, so keep healing even if the bars look full; the real danger is what follows: do not get lured into panic healing, because the orbs are the dodge moment that kills in a real key. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@36:43, hlr-yumytv-s2-dungeons@37:13, hlr-yumytv-s2-dungeons@37:43]
- Void Blast (1297017): tank-targeted shadow hit with a knockback; use a defensive and do not get knocked into a puddle. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Wowhead's one-line plan: dodge the orbs, dodge the other Nether Dash lines. [L4 med P12.1 | vsa-wowhead-guide]

### Atroxus
<!-- kind: boss:3286 -->

- Monstrous Roar (1262497): raid-wide physical damage that ignores armor, and it makes a Toxic Creeper emerge. yumytv (PTR) sends every defensive and healing cooldown the moment the Creeper appears: the party is hit hard until it dies, and a group that does not swap to it at once loses someone; apart from the puddles the rest of the fight asks for little. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@40:30, hlr-yumytv-s2-dungeons@40:41, hlr-yumytv-s2-dungeons@40:48, hlr-yumytv-s2-dungeons@40:53, hlr-yumytv-s2-dungeons@41:29]
- Toxic Creeper (npc 239070): fixates the tank and pulses AoE nature damage every 0.5 seconds (Toxic Aura 1222692) until it dies; DPS swap to it at once. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Sickening Bite (1282892): each Creeper melee hit puts +50% nature damage taken on its target for 5 minutes, stacking; the tank kites it, because stacks make Hulking Claw nearly unsurvivable. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Hulking Claw (1222642): tank buster, nature hit plus a 10-second DoT. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-tracker]
- Poison Splash (1226031): channelled raid damage that drops poison globs and puddles for one minute; touching a puddle applies Mind-Numbing Poison (1263971, -30% haste for 5 seconds). Avoid the puddles; dispel the poison only if the mechanic was failed. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Noxious Breath (1222724): frontal on a random player; stay near the boss so the line is easy to leave. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]

### Charonus
<!-- kind: boss:3287 -->

- Unstable Singularity (1264191): three singularities near the boss, pulsing AoE shadow damage and drawing players in; a player pulled in is Atomized (1310026), unable to attack or cast for 15 seconds. yumytv (PTR) stands roughly in the middle but not on the boss, to leave room for the melee; the damage starts when the circles appear and is medium group healing. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@42:55]
- Gravitic Orbs (1223298): an orb fixates each DPS and stacks Condensed Mass (1263983, a DoT and 2% slow per stack). An orb that comes within 6 yards of a singularity is destroyed; kite orbs through one. Use defensives or freedom effects to clear the stacks. yumytv (PTR) calls the orbs the scariest moment of the fight because the damage pulses to the whole group, not only the carriers: start ramping your healing as they go out and keep healing cooldowns for it, a blink or pre-positioning shortens it a lot. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@43:25, hlr-yumytv-s2-dungeons@43:31, hlr-yumytv-s2-dungeons@43:36, hlr-yumytv-s2-dungeons@43:47, hlr-yumytv-s2-dungeons@43:50, hlr-yumytv-s2-dungeons@43:54, hlr-yumytv-s2-dungeons@44:29]
- Method writes that kiting an orb through a singularity "destroys them both"; Wowhead's journal only says the orb is destroyed. [L4 low P12.1 | vsa-method-guide, vsa-wowhead-guide]
- Coordinate with pings which singularity each DPS takes. [L4 med P12.1 | vsa-wowhead-guide]
- Cosmic Crash (1227197): comets on every player, an 8-yard AoE plus a 20-second DoT and a knockback. Spread loosely. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Dark Waves (1311923): frontal on the tank; point it away from the group and use a defensive. [L4 high P12.1 | vsa-method-guide, vsa-method-tracker]
- Void Cascade (1222755): projectiles aimed at one player; run away from the boss to buy time to dodge while the others leave the path. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide]

## Trash before Taz'Rah
<!-- kind: boss:3285 -->

- Lost Sethrak: Venomous Spit (1250640) leaves a circle and a puddle; avoid them. [L4 med P12.1 | vsa-method-guide, vsa-method-tracker]
- Feral Saberon: Savage Leap (1267894) hits a random player and bleeds for 5 seconds; defensive or bleed cleanse. Its cooldown was raised by 25% on 13 October. yumytv (PTR): the room of bleeds is nasty and its mobs jump to you, so stand close to or on top of the pack so that they cannot get away, track who has a bleed (some players get two) and give them very heavy healing. [L4 med P12.1.5 | vsa-method-guide, vsa-method-tracker, dgb-hotfixes-12-1-5, hlr-yumytv-s2-dungeons@33:28, hlr-yumytv-s2-dungeons@33:32, hlr-yumytv-s2-dungeons@33:36, hlr-yumytv-s2-dungeons@33:45]
- Enthralled Shaman: Lava Bolt (1228176) on a random target is a spare-kick cast; Magma Totem (1246820) pulses AoE fire every 0.3 seconds, swap to it and kill it. yumytv (PTR): most groups line of sight the Shamans to pull them in. [L4 high P12.1 | vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@32:03]
- Dominated Brawler: interrupt every Demoralizing Shout (1298899, -25% damage done for 15 seconds). Bloodsurge (1254826) stacks Enrage on melees: a soothe, a defensive, a CC or kiting. yumytv (PTR) says it puts big damage on the party if it goes through; with two Shamans to kick as well his group crowd-controlled a Brawler and pulled it into the next pack. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@31:43, hlr-yumytv-s2-dungeons@31:49, hlr-yumytv-s2-dungeons@31:53]
- The start of the dungeon is quiet if the DPS stop what they should, so use your cooldowns with Bloodlust and press defensives while the pack is gathered just in case. yumytv (PTR) calls the pack of Brawlers and Shamans mostly a lot of single-target pressure on the DPS, with only the Shadowbolt Volley and the shout as group-wide casts that need a kick. [L3 low P12.1 | hlr-yumytv-s2-dungeons@32:12, hlr-yumytv-s2-dungeons@32:17, hlr-yumytv-s2-dungeons@32:22, hlr-yumytv-s2-dungeons@32:25, hlr-yumytv-s2-dungeons@32:29, hlr-yumytv-s2-dungeons@32:35]
- Brutal Overseer (lieutenant, immune to CC): Brutal Slams (1298901) is an absorb shield that pulses AoE physical damage, each pulse stronger, until the shield is broken; break it. Macestorm (1228126) charges a random player, then whirls for 6 seconds and fixates that player; run from it. [L4 high P12.1 | vsa-method-guide, vsa-method-tracker]
- Aegyra the Unyielding (lieutenant, immune to CC): Ferocious Leap (1299133) bleeds a random player and is always followed by the Earthsplitter AoE (1299145); stay toward the outside. Champion's Spear (1298908) tethers everyone and pulses until destroyed; destroy it fast, because Savage Smash (1298933) follows at once and wants players spread. [L4 high P12.1 | vsa-method-guide, vsa-method-tracker]
- Longtooth Tuskarr (right path): Bolster (1310319) is an enrage (+50% damage done, -20% damage taken); soothe it. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Voidtouched Magi (lieutenant, immune to CC): interrupt every Shadowbolt Volley (1299938). Null Eruption (1299913) targets two players: move away from the group, because it leaves a puddle. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Raj'kess the Spellstorm (lieutenant, immune to CC): Forked Lightning (1311754) hits the tank and bounces to two more players. Orb of Disruption (1311747) summons three orbs with a 13-second cast that does AoE nature damage and -20% haste: swap to the orbs at once and kill them before the cast ends. Thundering Storm (1299270) is a channel with circles; healers prepare. yumytv (PTR) calls the big AoE cast the first real healing check of the dungeon: press defensives and set your healing cooldowns for it, because the quiet start makes it easy to be caught off guard. [L4 high P12.1 | vsa-method-guide, vsa-method-tracker, dgb-hotfixes-12-1, hlr-yumytv-s2-dungeons@32:49, hlr-yumytv-s2-dungeons@33:05, hlr-yumytv-s2-dungeons@33:09, hlr-yumytv-s2-dungeons@33:18, hlr-yumytv-s2-dungeons@33:22]

## Trash in the arena and before Atroxus
<!-- kind: boss:3286 -->

- Sycophantic Tarasek: Melt Armor (1250043) is a stacking magic debuff on the tank (-10% armor for 10 seconds); a magic dispel or a defensive. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Chitigoth (lieutenant, immune to CC): Insidious Aura (1234855) is a channelled AoE (8 seconds since 13 October); avoid the roaming Ravenous Swarms (1250079). yumytv (PTR) says Insidious Aura starts with no windup about ten seconds into the pull, so start healing as soon as you pull it: a healer who is not ready loses players. [L4 high P12.1.5 | vsa-method-guide, vsa-method-tracker, dgb-hotfixes-12-1-5, hlr-yumytv-s2-dungeons@33:45, hlr-yumytv-s2-dungeons@34:15, hlr-yumytv-s2-dungeons@35:26]
- Raging Raptor: Feral Rage (1249661) enrages nearby enemies (+20% melee haste); soothe it. [L4 med P12.1 | vsa-method-guide, vsa-method-tracker]
- Protective Turtle: Shell Guard (1250021) gives -50% damage to nearby allies for 10 seconds, then stuns the Turtle and it takes 20% more damage for 15 seconds. Stay away during the shell, then swap to it and burst. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Brutok (lieutenant, immune to CC): Smashing Charge (1234890) is a tank-aimed line that knocks back and stuns Brutok at the wall (+20% damage taken); aim it at a wall and step out. Fel Steps (1269284) burn with every step, so move him as little as possible. Head Bash (1245186) is a tank hit with a knockback. yumytv (PTR): his AoE hurts the group while the tank runs him around; if the party blows up for no reason, the tank is moving him. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@34:46, hlr-yumytv-s2-dungeons@34:52, hlr-yumytv-s2-dungeons@35:34, hlr-yumytv-s2-dungeons@35:38]
- Abducted Drakonid: avoid the circles of Fire Spit (1249238); it also leaves a 10-second DoT. [L4 med P12.1 | vsa-method-guide, vsa-method-tracker]
- Angry Krolusk: interrupt every Violent Sand (1249621, AoE nature damage and a 40% slow for 12 seconds). [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]

## Trash between Atroxus and Charonus
<!-- kind: boss:3287 -->

- Savage Shredclaw: Shred Defense (1233535) on the tank adds +20% damage taken for 10 seconds; defensive. [L4 med P12.1 | vsa-method-guide, vsa-method-tracker]
- Killvore Screamer: always interrupt Mad Shriek (1233398), an AoE fear of 6 seconds. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Agitated Voidscythe (lieutenant, immune to CC): Corrosive Essence (1289265) is a poison DoT on three players (12 seconds); poison dispels or defensives. Rip and Slice (1311778) is a tank hit with an 8-second bleed. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Blistercreep: Blisterburst (1233264) makes three fire circles when it dies; step out of them. [L4 high P12.1 | vsa-method-guide, vsa-method-tracker]
- Watchful Harrower (lieutenant, immune to CC): stack on the random-target Sky Strike (1239856) soak to split it, then run out of the AoE that follows. Void Beam (1300138) channels into a random player for 4 seconds: heal that player, use a defensive or a combat drop. [L4 high P12.1 | vsa-method-guide, vsa-method-tracker]
- Right path is recommended after Atroxus if the group has several poison dispels; the left side holds the Harrower. [L4 med P12.1 | vsa-method-guide]

## Trash before Charonus
<!-- kind: boss:3287 -->

- To open the arena doors, kill all three Devouring Brutalizers. [L4 high P12.1 | vsa-method-guide]
- Devouring Brutalizer (lieutenant, immune to CC): Dreadbellow (1252406) is an AoE knockback with a 12-second DoT; do not get pushed into another pack. Brutalize (1300243) channels on the tank. When Devour (1300249) starts, find the low-health mob it targets and kill it before the cast ends; if it lands the Brutalizer heals 50% and gains +20% damage for 30 seconds. yumytv (PTR) says the group damage of these pulls ebbs and flows with the mobs the tank takes, and that the AoE of the Brutalizers and the bleeds of the jumpers repeat the same pattern. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker, hlr-yumytv-s2-dungeons@41:29, hlr-yumytv-s2-dungeons@41:59, hlr-yumytv-s2-dungeons@42:11, hlr-yumytv-s2-dungeons@42:16]
- Voidminder: interrupt or CC Mending Void (1310324), a 20-second channelled heal; Dimensional Shred (1227020) teleports to a random player and hits. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Scavenging Siphoid: Void Tentacles (1269878) adds shadow damage to its melee attacks. [L4 med P12.1 | vsa-method-guide, vsa-method-tracker]

## Casts to interrupt or stop (ids)
<!-- kind: interrupts_and_stops -->

- Interrupt priority in Wowhead's table: Demoralizing Shout (1298899), Shadowbolt Volley (1299938), Violent Sand (1249621), Mad Shriek (1233398), Mending Void (1310324); on the boss side no interrupt. [L4 high P12.1 | vsa-wowhead-guide]
- Spare kicks go on Lava Bolt (1228176). [L4 med P12.1 | vsa-method-guide, vsa-method-tracker]
- Dispels and purges in Wowhead's table: Melt Armor (1250043, magic), Corrosive Essence (1289258, poison), Mind-Numbing Poison (1263971, poison, only after a failed mechanic), Bolster (1310319, enrage). [L4 high P12.1 | vsa-wowhead-guide]
- Stop with a CC or kill: Brutal Slams shield (1298901), Orb of Disruption (1311747), Mending Void (1310324), Devour target (1300249). [L4 med P12.1 | vsa-method-guide, vsa-method-tracker]

## Spell ids checked against the game files
<!-- kind: spell_ids -->

- Taz'Rah: Nether Dash 1222098, Umbral Rupture 1296963, Void Fissure 1296967, Dark Bloom 1300259, Void Blast 1297017. [L1 high | vsa-wowhead-spells, dgb-wago-spellname]
- Atroxus: Monstrous Roar 1262497, Toxic Aura 1222692, Sickening Bite 1282892, Hulking Claw 1222642, Poison Splash 1226031, Mind-Numbing Poison 1263971, Noxious Breath 1222724. [L1 high | vsa-wowhead-spells, dgb-wago-spellname]
- Charonus: Unstable Singularity 1264191, Atomized 1310026, Gravitic Orbs 1223298, Condensed Mass 1263983, Cosmic Crash 1227197, Dark Waves 1311923, Void Cascade 1222755. [L1 high | vsa-wowhead-spells, dgb-wago-spellname]
- Interrupts: Demoralizing Shout 1298899, Shadowbolt Volley 1299938, Violent Sand 1249621, Mad Shriek 1233398, Mending Void 1310324, Lava Bolt 1228176. [L1 high | vsa-wowhead-spells, dgb-wago-spellname]
- Trash lieutenants: Brutal Slams 1298901, Macestorm 1228126, Ferocious Leap 1299133, Earthsplitter 1299145, Champion's Spear 1298908, Savage Smash 1298933, Null Eruption 1299913, Forked Lightning 1311754, Orb of Disruption 1311747, Thundering Storm 1299270. [L1 high | vsa-wowhead-spells, dgb-wago-spellname]
- Trash others: Venomous Spit 1250640, Savage Leap 1267894, Magma Totem 1246820, Bloodsurge 1254826, Bolster 1310319, Melt Armor 1250043, Insidious Aura 1234855, Ravenous Swarm 1250079, Feral Rage 1249661, Shell Guard 1250021, Smashing Charge 1234890, Fel Steps 1269284, Head Bash 1245186, Fire Spit 1249238, Shred Defense 1233535, Corrosive Essence 1289265, Rip and Slice 1311778, Blisterburst 1233264, Sky Strike 1239856, Void Beam 1300138, Dreadbellow 1252406, Brutalize 1300243, Devour 1300249, Dimensional Shred 1227020, Void Tentacles 1269878. [L1 high | vsa-wowhead-spells, dgb-wago-spellname]
- Where Wowhead's journal lists a second id for the same name the log may carry either: Savage Leap 1267754, Venomous Spit 1268707, Brutal Slams 1298900, Insidious Aura 1250695, Ravenous Swarm 1234833, Corrosive Essence 1289258, Smashing Charge 1234917, Fire Spit 1249236, Sky Strike 1239855, Brutalize 1300244, Void Tentacles 1269866. [L4 low P12.1 | vsa-wowhead-guide, vsa-method-tracker]

## Oonolive's French video guide (25 minutes, 17 August)
<!-- kind: guide -->

Oonolive's guide is an ASR transcript: read names and numbers as low confidence unless another source agrees. It is a dungeon-mechanics source, ranked below Taeznak and the SimulationCraft list for class advice.

- Left gives Proof of Endurance (versatility) and right gives Proof of Mastery. Most groups go left because mastery is not good for every class, while versatility raises damage and lowers damage taken. He ran left. [L4 high P12.1 | vsa-oonolive-guide@1:23, vsa-wowhead-guide, vsa-method-guide]
- He judges that the right-hand side before Atroxus is not played at the moment: poison and mobs that stack the tank's damage taken by 40, 60 and 80%. Method's guide recommends that same right path if the group has several poison dispels. [L4 low P12.1 | vsa-oonolive-guide@13:56, vsa-method-guide]
- No mob is a real problem; the dungeon is mobs to handle. Kick the Enthralled Shaman's fire cast and kill its Magma Totem, which has a single hit point. [L4 high P12.1 | vsa-oonolive-guide@2:07, vsa-method-tracker]
- Kick every Dominated Brawler's Demoralizing Shout (-25% damage done, stackable). [L4 high P12.1 | vsa-oonolive-guide@2:13, vsa-wowhead-guide, vsa-method-tracker]
- Brutal Overseer: a big hit on the tank and an AoE that stacks every second while its shield stands, so break the shield as fast as possible and kick the Brawlers so your damage is not cut. [L4 high P12.1 | vsa-oonolive-guide@3:10, vsa-method-guide, vsa-method-tracker]
- Aegyra: never fight her in the middle of the room; bring her to a side and have the player who gets the leap take it to a side, because the leap bleeds and blocks part of the room. The spear grips everyone: focus it down at once, then spread. He says the left mini bosses are harder than the right ones, this one especially in big keys. [L4 high P12.1 | vsa-oonolive-guide@4:29, vsa-method-guide, vsa-method-tracker]
- Abducted Drakonid: the fire balls cannot be kicked and leave a DoT on players. [L4 med P12.1 | vsa-oonolive-guide@6:08, vsa-method-tracker]
- Chitigoth: stay out of the poison tornadoes (Ravenous Swarm) and use defensives and strong healing for the Insidious Aura. [L4 high P12.1.5 | vsa-oonolive-guide@6:36, vsa-method-guide, vsa-method-tracker, dgb-hotfixes-12-1-5]
- Raging Raptor enrages allies for +20% damage; kite them. [L4 high P12.1 | vsa-oonolive-guide@7:05, vsa-method-tracker]
- Protective Turtle: he says it takes 75% less damage and shields everything packed with it, and that at the end it stuns itself and takes +20% damage for a while, which is the time to pull it. Method's tracker gives -50% for 10 seconds and +20% for 15 seconds. [L4 low P12.1 | vsa-oonolive-guide@7:15, vsa-method-tracker]
- Brutok: tank him near a wall; the longer his charge, the harder it hits, and Head Bash comes first, then the charge goes the way the tank faces; "we want him to travel 0 cm". [L4 high P12.1 | vsa-oonolive-guide@7:42, vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Kick the Angry Krolusk's storm (Violent Sand). The arena is much simpler than in the Mythic 0 tests. [L4 high P12.1 | vsa-oonolive-guide@8:35, vsa-wowhead-guide, vsa-method-tracker]
- Taz'Rah: every player gets a shade's line; do not stand where several lines cross, or you take two or three stacks, which kills in a high key. After each set the tank moves the boss because of a big tank hit; the puddles then shoot orbs that one-shot in high keys; keep moving and spread again, and after the last set many orbs come out. He calls it one of the most technical bosses of the season. [L4 high P12.1 | vsa-oonolive-guide@9:24, vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Killvore Screamer must be kicked or the whole group is feared; never pull several of them together. [L4 high P12.1 | vsa-oonolive-guide@12:33, vsa-wowhead-guide, vsa-method-tracker]
- Watchful Harrower: one player is targeted; everybody stacks in the soak (the more players, the less damage and the less knock-up), then leaves the white zone; it also beams a player. [L4 high P12.1 | vsa-oonolive-guide@12:42, vsa-method-guide, vsa-method-tracker]
- Atroxus: a healer and tank boss; a first poison under his feet, a big tank hit with a nature bleed (small cooldown), a frontal, and puddles under your feet. After the roar the tank moves the boss a little away and everyone focuses the Creeper at once, since it damages every second as it moves; the tank must not stand against it, because it gives +50% nature damage taken. Poison dispels are needed. [L4 high P12.1 | vsa-oonolive-guide@14:36, vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- To open the arena: kill the three Devouring Brutalizers. Their Dreadbellow is a DoT on everyone, Brutalize is a 7-second channel on the tank that needs strong defensives, and Devour on a mob must be answered by killing that mob quickly. [L4 high P12.1 | vsa-oonolive-guide@17:02, vsa-method-guide, vsa-method-tracker]
- Charonus: an easy boss for tanks and DPS but demanding for healers. Three singularities appear behind him at random; stand in the middle. Cosmic Crash puts a DoT on everyone and each open rift hurts every second. Three players get an orb: pass through the rifts to remove it, never keep it, because the longer you keep it the more damage the whole group takes. Dark Waves is a big cone on the tank: use the big defensive. Void Cascade is usually on the healer or a caster: run in movement and do not attack; tanks must not stand in front. [L4 high P12.1 | vsa-oonolive-guide@18:44, vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]

## For an Unholy Death Knight
<!-- kind: for_spec:death_knight_unholy -->

- Mind Freeze is the Unholy interrupt; use it on Demoralizing Shout, Shadowbolt Volley, Violent Sand, Mad Shriek and Mending Void first, since Death Knights bring no dispel or purge for Melt Armor, Corrosive Essence or Bolster. [L5 low]
- Wowhead's Unholy page lists Death Grip, slows, blinds, Anti-Magic Zone and a battle resurrection as the spec's group utility and gives no Voidscar-specific Death Knight tip. [L3 med | wowhead-unholy-mplus]
- Anti-Magic Shell stops a magic debuff from applying but does not remove one already on you; Melt Armor is a magic debuff, Mind-Numbing Poison and Corrosive Essence are poisons. [L3 med | method-unholy-playstyle, vsa-method-tracker]
- Priority targets: the Toxic Creeper on Atroxus, the Orb of Disruption orbs, the Brutal Overseer's shield, the Protective Turtle right after it is stunned, the Magma Totem and the Devour target. [L4 high P12.1 | vsa-wowhead-guide, vsa-method-guide, vsa-method-tracker]
- Cooldown windows the sources give: burst the Protective Turtle while it is stunned (+20% damage taken for 15 seconds) and Brutok after he hits the wall (stunned, +20% damage taken). Nothing in the sources times Dark Transformation or Army of the Dead to a boss phase. [L4 med P12.1 | vsa-wowhead-guide, vsa-method-tracker]

## Gaps
<!-- kind: gaps -->

No damage number is cited: Wowhead's journal values are not scaled for the key level.
