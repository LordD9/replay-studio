# Patches

Current: Patch 2, game version 1.0.8, Steam build 27447005, 17 December 2026. Patch 3 is not out (checked 2026-12-18).

Official notes give direction only ("increased", "reduced"), never numbers. Numbers below come from datamine sites that read the game files. Values are written `before -> after`. Where two sites disagree, both values are written at L4. Per-model and per-squad values are marked. DPS is damage per second, the files store damage per minute.

## Timeline, newest first

| Date | Update | Steam build | Version | Content | 
|---|---|---|---|---|
| 2026-12-17 | Patch 2 | 27447005 | 1.0.8 | Orks and Walkers balance, Maelstrom Victory Points cut, Dominion income fix on 10 maps, match timer, settings, Space Marine decals. [L1 high | patch-2-notes, core-dow4guides-patch-changes] |
| 2026-12-10 | Patch 1 | 27288060 | 1.0.7 | Input delay, faster matchmaking, Sicarian Ruststalkers nerf, HQ HP up, Stratagem changes, Last Stand wargear. [L1 high | patch-1-notes, core-dow4guides-patch-changes] |
| 2026-12-08 | Hotfix 1.0.6 | 27209568 | 1.0.6 | No Steam post, announced on the official Discord. Necron crash fix, CPU-specific Connection Error fix, multiplayer unit-spawn exploit closed. No stat changes. [L4 high | core-dow4guides-patch-notes, core-dawnofwar4db-patch-notes] |
| 2026-12-04 | Hotfix 1.0.5 | 27144697 | 1.0.5 | First hotfix with balance changes (Technoarcheologist, Skitarii Marshal, Chronomancer, Reserve costs). [L1 high | hotfix-1-0-5-notes, core-dow4guides-patch-notes] |
| 2026-12-03 | Day 1 Patch | 27088309 | none given | Fixes and options only, no stat changes. [L1 high | day-1-patch-notes, core-dow4guides-patch-notes] |
| 2026-12-01 | Hotfix 1.0.3 | 27061036 | 1.0.3 | Stability, lobby performance, Steam Cloud saves. No balance changes. [L1 high | hotfix-1-0-3-notes, core-dow4guides-patch-notes] |
| 2026-11-30 | Launch changelog | ? | none given | Commander Edition early play: Tab selection, more hotkeys, lobby modifier warnings. [L1 high P0 | launch-changelog] |

- Commander Edition early play began 2026-11-30. The Standard Edition global launch was 2026-12-03. [L1 high P0 | launch-changelog, day-1-patch-notes]
- Patch 2 also carries an internal build number 7153 on two datamine sites. [L4 med | core-dow4codex-patch-2, core-dow4central-patch-2]
- SteamDB patch notes were not readable (HTTP 403). Build numbers above come from dow4guides' build-by-build comparison. [L4 med | core-dow4guides-patch-changes]

## Upcoming

- Official: Multiplayer Pings, Spectator Mode and Replays, new maps and Crusade Mode are planned for the opening months of 2027. No replay or spectator feature exists in the game yet. [L1 high | dev-update-2026-12-18]
- Patch 3 is planned for the first week of January 2027. This comes from a DualShockers interview with creative director Jan Theysen, summarised by dow4guides, not from official notes. [L4 med | core-dow4guides-patch-notes, core-dow4tactics-home]
- In that interview, before Patch 2: Space Marines were at a 50.2% win rate. In the first week, before Patch 1, Orks were lowest (mid to high 40s) and Necrons highest (mid 50s). [L4 low | core-dow4guides-patch-notes]

## Patch 2 (17 December 2026, build 27447005)

Official focus: Orks and Walker units. Walkers get survivability and damage "particularly when facing larger groups of enemies". [L1 high | patch-2-notes]

### Orks

- Beast Snagga Boyz, official: Thump Guns no longer deal more than intended against vehicles and structures; reduced HP; reduced Armour; more XP needed per veterancy level. [L1 high | patch-2-notes]
- Beast Snagga Boyz, files: squad HP 3,000 -> 2,300 (per model 300 -> 230). Armour 3 -> 2. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Beast Snagga Boyz, files: XP per veterancy level 600, 700, 800, 900, then 900 each -> 700, 800, 900, 1,000, 1,100, then 1,100 each. XP to level 10: 8,400 -> 10,000. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Beast Snagga Boyz, files: Thump Gun damage multipliers. Vehicles x2 -> x1.3. Monsters x2 -> x1.6. Heavy infantry x1.6 -> x1.2. Structures x2 -> x0.75. The old x2 against light infantry, light vehicles, heavy vehicles and heroes is gone (x1). [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Beast Snagga Hut, official: higher Requisition and Power cost. Files: 100 Req + 5 Power -> 130 Req + 15 Power. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Squighog Riders (named Squig Hog Riders or Squighog Boyz on the sites), official: more HP, more melee damage except against structures. Files: squad HP 1,500 -> 2,100 (per model 500 -> 700). Stikka melee 18.3 -> 22.5 DPS, with a new x0.75 against structures. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Stormboyz, official: lower Requisition cost, more HP, more melee damage. Files: 210 -> 180 Req. Squad HP 2,500 -> 2,600 (per model 250 -> 260). Choppa 4.5 -> 5 DPS. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Stormboyz Power cost: dow4guides and dow4central say it stays 5. dow4codex says the files drop the 5 Power and calls that unconfirmed in game. Check the build menu. [L4 low | core-dow4guides-patch-notes, core-dow4central-patch-2, core-dow4codex-patch-2]
- Mega Nobz, official: more HP, new Invulnerable Save. Files: squad HP 4,800 -> 5,400 (per model 1,600 -> 1,800). Invulnerable save 0% -> 15%. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Mega Nobz, not in the official notes: Armour 6 -> 7, cost 350 -> 320 Req (Power 40 and Waaagh! 18 unchanged). [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Deff Dread, official: more HP, more melee damage, lower Requisition cost, more Big Shoota and Kustom Mega-Blasta damage. Files: HP 4,000 -> 5,000 (melee version 5,000 -> 6,000). Melee 60 -> 70 DPS. Each Big Shoota 26.7 -> 46.7 DPS. Kustom Mega-Blasta 35 -> 65 per shot. Cost 430 -> 380 Req. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Deff Dread, not in the official notes: Big Shoota Armour Penetration 7 -> 5, so part of the damage gain is lost against armoured targets. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Gorkanaut, official: more HP, more melee damage, more Mega Shoota damage. Files: HP 10,000 -> 15,000. Melee 108.3 -> 141.7 DPS (6,500 -> 8,500 per minute). Mega Shoota 75 -> 91.7 DPS (4,500 -> 5,500 per minute). [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2, core-dow4armory-patch-2]
- Wurrboy, official: higher Requisition and Power cost. Files: 200 Req + 30 Power -> 350 Req + 55 Power. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Gorgutz / Warboss Shokk Rifle, official: "adjusted to reflect its tooltip": much lower overall damage, more against vehicles and monsters, less against structures. Files: 160 -> 60 per shot. Multiplier against vehicles and monsters x2.5 -> x2.8. Against structures x2.5 -> x1.2. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Shokk Rifle net effect against a vehicle, before armour: 400 per hit -> 168 per hit. The multiplier rose, but the base damage fell more, so the vehicle "buff" is a nerf. Structures: 400 -> 72. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Gorgutz / Warboss Kustom Mega-Blasta, official: more overall damage, more against vehicles and structures. Files: 23 -> 40 per shot. Multiplier against vehicles, monsters and structures x2 -> x2.5. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Not in the official notes: Gun Wagon 500 -> 450 Req, Deffkoptas 300 -> 280 Req. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Dakka! Dakka! Dakka!, official: fixed, "did not apply its effects as described". Files: the bonus now goes straight to every unit within radius 12 of the target point, instead of an area effect attached to one target. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Dakka! Dakka! Dakka! bonus size: dow4guides' patch page says +20% damage for 20 s. dow4guides' mechanics page and dow4codex say +30% damage and +20% XP gain for 20 s. [L4 med | core-dow4guides-patch-notes, core-dow4guides-mechanics, core-dow4codex-patch-2]
- Ork AI now recruits Mekguns (fix). [L1 high | patch-2-notes]

### Space Marines

- Redemptor Dreadnought, official: more HP, more melee damage, more Macro Plasma Incinerator and Heavy Onslaught Gatling damage, more Heavy Flamer range, more Power cost, new Invulnerable Save, new Armour of Contempt gained on kills and new veterancy levels. [L1 high | patch-2-notes]
- Redemptor, files: HP 5,500 -> 6,500. Melee 100 -> 158.3 DPS. Heavy Onslaught Gatling 83.3 -> 108.3 DPS. Invulnerable save 0% -> 10%. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Redemptor, files: Macro Plasma Incinerator 200 -> 300 impact and 15 -> 25 blast damage. Overcharged 350 -> 500 impact and 30 -> 45 blast. Power cost 55 -> 65 (Reserve 60 -> 70), Requisition 550 unchanged. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Redemptor Armour of Contempt, files: maximum 0 -> 2,000, starts empty, +400 per veterancy level. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Redemptor Armour of Contempt: +200 per enemy unit killed, the same as other Space Marine units. [L4 med | core-dow4guides-patch-notes]
- Redemptor Heavy Flamer range: the official notes say "increased", but dow4guides found no change in the game files. Maximum range is 18 before and after Patch 2. dow4codex agrees ("notes say longer range, files still 18"). Do not assume more reach. [L1 med | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Redemptor, fix: the Heavy Onslaught Gatling variant no longer moves too close on an attack order. Files: that variant's combat range 30 -> 50. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Invictor Warsuit, official: more HP, more melee damage, more Twin Ironhail Autocannon damage, new Armour of Contempt. [L1 high | patch-2-notes]
- Invictor, files: HP 3,800 -> 4,300. Melee 75 -> 91.7 DPS. Twin Ironhail Autocannon 66.7 -> 75 DPS. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2]
- Invictor Armour of Contempt, files: maximum 0 -> 1,000, starts empty, +200 per veterancy level. Kills add more (dow4guides: +200 per enemy unit killed). [L1 med | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Cyrus / Captain, official: shorter Instigator Bolt Rifle range, longer Combi-Plasma cooldown. Files: Instigator Bolt Rifle range now 60. Combi-Plasma cooldown 25 s -> 40 s. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Cyrus Instigator range before Patch 2: dow4guides says no cap of its own and that he closes to 55 to fire. dow4codex says 90. [L4 low | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Not in the official notes: Eliminator Sergeant Instigator Bolt Rifle range 70 -> 60. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]

### Necrons

- Canoptek Wraiths, official: reduced Invulnerable Save. Files: 40% -> 30%. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4central-patch-2, core-dow4armory-patch-2]
- Deathmarks, official: less ranged damage, more accuracy. Files: 40 -> 30 per shot. Hit chance 85%, 95% or 55% by target size -> 100% against every size. A new multiplayer-only version of the rifle. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4armory-patch-2]
- Deathmarks, which size had which hit chance before: 85% against standard targets, 95% large, 55% small. Average damage per shot, before armour, is now +36% against small targets, -12% against standard, -21% against large. [L4 med | core-dow4codex-patch-2]
- Deathmarks Synaptic Disintegrator DPS after Patch 2 is 15. Before: 19.4 (dow4guides) or 20 (dow4central). [L4 med | core-dow4guides-patch-changes, core-dow4central-patch-2]
- Necron Dominion income was lower than intended on 10 maps and is fixed: Ruin's Promise, Silent Desolation, Factory Assault, Machine District, Hivehold, Bad Zones, Cold Haven, Shattered Edifice (all 4 players), Scarred Land, Labyrinth of Steel (both 6 players). Shattered Edifice was then slightly reduced to match similar maps. [L1 high | patch-2-notes]
- Per-map values of the Dominion income setting are in maps.md. [L4 med | core-dow4guides-patch-notes]
- Fixed: Necron teleportation shader crash on some graphics cards. [L1 high | patch-2-notes]

### Adeptus Mechanicus

- Kataphron Destroyers, official: more Flamer range. Files: 16 -> 20. [L1 high | patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Not in the official notes: small Cognis flamer turret (Cognis Weapon Platform) range 17 -> 20. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]

### Maelstrom

- Official: fewer Victory Points to win, more time between objective announcements and their appearance late in the match, better announcement timing in Skirmish. [L1 high | patch-2-notes]
- Files, Victory Points to win: 2 players 250 -> 150, 4 players 500 -> 300, 6 players 750 -> 450, 4-player free-for-all 250 -> 150. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2, core-dow4tactics-home]
- Files, objective pacing: first objectives 1:07 -> 1:10. Second step from 8:00 -> 6:00, every 60 s. Third step from 12:00 -> 10:00, every 40 s -> 60 s. From 16:00: every 20 s -> 45 s, warning 15 s -> 30 s. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]

### Other Patch 2 changes

- Fixed: several ability cooldowns took longer than intended. [L1 high | patch-2-notes]
- Fixed: a player could recruit more than one Hero or C'tan Shard. [L1 high | patch-2-notes]
- Added: optional in-game match timer (Settings). Fixed: Join button could disappear in a lobby. [L1 high | patch-2-notes]
- Added: unit silhouette toggle, camera pan acceleration, minimap click-to-jump, minimap rotation lock, minimap ping sound toggle, separate Shouts/Radio, Guttural and Dialogue volume, main menu music theme, mute when unfocused. [L1 high | patch-2-notes]
- Last Stand: Necron teleportation no longer restricted to the Power Matrix there. Multiplayer still requires it. Six wargear effects now survive a Hero's death. [L1 med | patch-2-notes, core-dow4guides-patch-notes]
- Painter: over 100 new Space Marine decals. [L1 high | patch-2-notes]

## Patch 1 (10 December 2026, build 27288060)

### Multiplayer and controls

- Input and unit selection reworked to cut input delay in all modes, including multiplayer and co-op. [L1 high P1 | patch-1-notes]
- Matchmaking: wider starting MMR tolerance that widens faster over the first three minutes, queue timer, preferences saved between matches, return to the Multiplayer or Ranked tab after a match, post-match text chat, leaderboard scrolls to your entry. [L1 high P1 | patch-1-notes]
- Fixed: Necron Reserve error under heavy use. Fixed: Build Menu hotkey with Stratagem, Wargear or Structure menu open, numpad control groups, hotkey icons, fullscreen cursor lock. [L1 high P1 | patch-1-notes]

### Balance

- Sicarian Ruststalkers, official: still assassins, but less effective against vehicles and structures and costlier. Files: transonic blades 23.3 -> 20 DPS (1,400 -> 1,200 per minute). Armour Penetration 6 -> 4. Damage multiplier against vehicles x0.3. Against buildings x0.2. Cost 240 Req + 18 Power -> 300 Req + 35 Power. [L1 high | patch-1-notes, core-dow4guides-patch-notes, core-dow4codex-patch-1]
- Ruststalkers multiplier before Patch 1: vehicles x1 (both sites). Buildings x1 (dow4guides) or x0.7 (dow4codex). [L4 med | core-dow4guides-patch-notes, core-dow4codex-patch-1]
- HQ HP, official: higher for Chapter Keep, Mega Bossbunka, Dominus Forgeshrine and Tomb Citadel (all tiers). Files: Mega Bossbunka 8,000 -> 12,000. Dominus Forgeshrine 8,000 -> 12,000. Tomb Citadel 8,000 -> 12,000, then 10,500 -> 15,750, 13,000 -> 19,500, 16,000 -> 24,000. [L1 high | patch-1-notes, core-dow4guides-patch-notes, core-dow4codex-patch-1]
- Chapter Keep HP: 10,000 -> 15,000 (dow4guides) or 10,000 -> 12,000 (dow4codex). [L4 med | core-dow4guides-patch-notes, core-dow4codex-patch-1]
- Stratagem anticipation timer, official: reduced across all Stratagems. [L1 high P1 | patch-1-notes]
- Stratagem anticipation timer, files (dow4guides only): the red ground warning marker is shorter for four Stratagems. Bombing Run 6 s -> 3 s. Orbital Beam 6 s -> 4.5 s. Rok Drop 4.5 s -> 3 s. Bomb Squig 4.5 s -> 3 s. Radiation Bombardment and Gravity Pulse stay at 4.5 s. The time until the strike lands did not change. [L4 med | core-dow4guides-patch-notes]
- Gravity Pulse cooldown 200 s -> 360 s (multiplayer override). [L1 high | patch-1-notes, core-dow4guides-patch-notes, core-dow4codex-patch-1]
- Precognition (Chief Librarian) Command Point cost 4 -> 0. [L1 high | patch-1-notes, core-dow4guides-patch-notes, core-dow4codex-patch-1]
- Translocation Science can only teleport units to a position inside a friendly Power Matrix. [L1 high | patch-1-notes, core-dow4guides-patch-notes]
- Last Stand: higher wargear damage bonuses for Captain, Chaplain, Chronomancer and Warboss, plus wargear fixes. No multiplayer effect. [L1 high P1 | patch-1-notes]

## Hotfix 1.0.6 (2026-12-08, build 27209568)

- Fixed crashes when fighting alongside or against Necrons, a CPU-specific Connection Error, and an exploit that spawned units in multiplayer. No unit stat changed. [L4 high | core-dow4guides-patch-notes, core-dawnofwar4db-patch-notes]

## Hotfix 1.0.5 (2026-12-04, build 27144697)

- Official: Commanders and their attached units no longer share one melee weapon (it dealt more damage than intended). Switching weapon while attached no longer raises a Commander's maximum HP. [L1 high P0 | hotfix-1-0-5-notes]
- Official: Technoarcheologist's Litany of the Electromancer deals much less damage, especially against vehicles and structures. Files (dow4guides only): multiplier against vehicles and monsters x10 -> x2, against heavy infantry x3 -> x1, structures now x2. [L4 med | hotfix-1-0-5-notes, core-dow4guides-patch-notes]
- Official: Skitarii Marshal damage reduction cut so he cannot become unkillable. Directed Binharic Entanglement no longer applies twice and now gives its Armour Penetration. Cantic Thrallnet and Battlefield Processing Cortex reduced. Files (dow4guides only): Directed Binharic Entanglement 35% -> 15% damage reduction, now +1 Armour Penetration. Cantic Thrallnet 25% -> 15%. Battlefield Processing Cortex 100% -> 15%. [L4 med | hotfix-1-0-5-notes, core-dow4guides-patch-notes]
- Official: Chronomancer invulnerable save buffs reduced. Files (dow4guides only): Timesplitter Mantle 25% -> 10%. Autodivinator 25% -> 15%. [L4 med | hotfix-1-0-5-notes, core-dow4guides-patch-notes]
- Official: lower Reserve production cost for Redemptor Dreadnought, Terminator Squad and Eradicator Squad. Values after: Redemptor 620 Req + 60 Power, Terminators 630 Req + 50 Power, Eradicators 520 Req + 30 Power. Before (dow4guides): Redemptor 820 Req + 90 Power, Terminators 70 Power, Eradicators 40 Power. Patch 2 then raised the Redemptor Reserve Power 60 -> 70. [L4 med | hotfix-1-0-5-notes, core-dow4guides-patch-notes, core-dawnofwar4db-patch-notes]
- Official: the same post announces bans and leaderboard removals for cheaters. [L1 high P0 | hotfix-1-0-5-notes]

## Earlier updates

- Day 1 Patch (2026-12-03): Terminators and Meganobz could stay alive for seconds at 0 HP (fixed), extra Space Marine units in Last Stand (fixed), unexpected error in Skirmish and multiplayer (fixed), Painter animation pause, experimental 32:9 support, Master Volume above 100. No stat changes in the files. [L1 high | day-1-patch-notes, core-dow4guides-patch-notes]
- Hotfix 1.0.3 (2026-12-01): Last Stand stability, lobby performance, Steam Cloud saves, server stability. [L1 high P0 | hotfix-1-0-3-notes]
- Open bug: a model being sync-killed stays at 0 HP until the animation ends, so a squad that reinforces in that time can look as if it never died. [L4 med | core-dow4guides-patch-notes]

## What Patch 2 changes for coaching

- Any match played before 2026-12-17 ran on Patch 1 values. Ork, Walker, Wraith, Deathmark and Maelstrom observations from those games do not transfer without a check. [L1 high | patch-2-notes]
- Hypothesis: Beast Snagga Boyz lose their anti-vehicle edge (Thump Gun x2 -> x1.3 against vehicles, 300 -> 230 HP per model), so Space Marine and Adeptus Mechanicus armour should face them with less fear than in Patch 1 replays. [L5 low | core-dow4guides-patch-notes]
- Hypothesis: Ork Walkers (Gorkanaut 15,000 HP, Deff Dread 5,000 HP and 380 Req) are the Ork answer to armour now, and the Shokk Rifle is no longer one. A review of an Ork player should check whether they shifted to Walkers. [L5 low]
- Hypothesis: the Redemptor with a 10% invulnerable save, 6,500 HP and Armour of Contempt is harder to trade into with low-AP squads. 10% invulnerable save is about 11% more effective HP before Armour of Contempt. [L5 low | core-dow4guides-mechanics]
- Hypothesis: Deathmarks hit every size now, so they are better against small targets (+36% per shot) and worse against standard and large ones. [L5 low | core-dow4codex-patch-2]
- Hypothesis: Necron Dominion income on the ten fixed maps ramps faster than in Patch 1 replays, so Necron boom timings from those maps are stale. Map list and values in maps.md. [L5 low | patch-2-notes]
- Hypothesis: Maelstrom ends sooner at 150 Victory Points in 1v1, so objective control matters more than base destruction in that mode. This is the stated intent of the patch. [L5 low | patch-2-notes]
