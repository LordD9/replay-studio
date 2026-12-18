# Core mechanics

Faction-independent rules, Patch 2 (build 27447005). The Field Manual is qualitative; numbers come from datamine sites. Faction mechanics (Waaagh!, Dominion, Noosphere, Armour of Contempt, Reserves) are in the faction docs.

## Resources and income

- Requisition is the basic resource, Power the advanced one (the Field Manual UI text says Energy). Every unit and building costs Requisition; advanced ones also cost Power. [L1 high P1 | field-manual]
- The HQ gives a base income. Capturing and upgrading Requisition Points and Power Nodes raises it; generators on Power Nodes raise Power. [L1 high P1 | field-manual]
- Orks add Waaagh!. Necrons use only Dominion. [L1 high P1 | field-manual]
- Base income at Medium: 310 Requisition and 15 Power per minute before any point. Start stock at Medium: 400 Requisition, 30 Power (lobby table). [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy]
- Ranked starts at 400 Requisition, 0 Power, 20 Dominion for Necrons. dow4guides measured 409 Requisition and 0 Power for Space Marines and Orks, 408 and 0 for Adeptus Mechanicus. [L4 med | core-dow4tactics-home, core-dow4guides-about]
- Requisition Point: +65 per minute. Upgrade tiers I, II, III replace that with 130, 195, 260 (Auspex Shrine, Listenin' Shack, Sensorium). Power Node +15, generator +10. [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy, core-dow4codex-tips]
- An upgraded point can no longer be captured by the enemy. [L4 med P1 | core-dow4codex-tips]
- Capture takes 15 s at radius 20. Extra squads do not capture faster (only the fastest counts); a teammate's squad counts as yours; an enemy unit in the fight stops all progress. [L4 med | core-dow4guides-multiplayer, core-wikitactics-economy]

### Efficiency loss (Resource Decay)

- Official: each extra point gives less than the last; hover the resource figure to see Efficiency Loss and Upkeep. [L1 high P1 | field-manual]
- The tooltip reads Income (gross), Resource Decay (tax), Supply Cost (upkeep), Effective Income (net). [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy]
- Requisition decay is marginal, like tax brackets, on point and generator income only; base income is never decayed. 0-300 per minute 0%, 300-500 10%, 500-800 33%, above 800 66%. [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy, core-fextralife-resources]
- Power decay: 0-90 per minute 0%, 90-105 10%, 105-120 30%, above 120 50%. [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy, core-fextralife-resources]
- Worked: 600 Requisition per minute from points keeps 547; 900 keeps 715. [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy]

### Upkeep and population

- Official: stronger units cost more upkeep; it cuts income as the army grows and acts as a soft population cap. [L1 high P1 | field-manual]
- Upkeep ("Supply Cost") is charged per unit per minute after decay. Net income never falls below 50 Requisition and 5 Power per minute (Necrons: 5 Dominion). [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy]
- Examples: Intercessors 32 Requisition per minute, Gorkanaut 120, Necron Warriors 1 Dominion. Nine Intercessor squads take 288 of the 310 base income. [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy, core-dow4codex-tips]
- Heroes take no population but cost upkeep. Population cap 200 at Medium (180 in 6-player online games); squads use 5 to 17. [L1 high | core-dow4guides-multiplayer, core-wikitactics-economy]

## Command Points and Stratagems

- Official: Stratagems are strong with long cooldowns and cost Command Points, earned by killing enemies, growing the base, completing research and holding points. Each Commander brings its own Stratagems. [L1 high P1 | field-manual]
- Orks use no Command Points: their Stratagems unlock through Waaagh!, cooldowns still apply. [L1 high P1 | field-manual]
- Command Points (Space Marines / Necrons / Adeptus Mechanicus): capture a point 0.06 each; every 1,000 damage dealt 0.06; kill an enemy unit 0.03 / 0.042 / 0.042; produce a unit 0.048 / 0.03 / 0.03; construct 0.03 / 0.048 / 0.042; upgrade 0.03 / 0.06 / 0.054; destroy an enemy building 0.054; veterancy gain 0.03; reinforce a model 0.018 / 0.0006 / 0.012. [L4 high | core-dow4guides-mechanics, core-fextralife-resources]
- Holding one point earns 0.0252 / 0.036 / 0.036 per minute, so five held points alone give 1 point per 7:56 (Space Marines) or 5:33 (the others). Fighting and building earn far more. [L4 med | core-dow4guides-mechanics]
- Anticipation timer (the warning before a strike lands): Patch 1 shortened it for all Stratagems (official). Files, dow4guides only: Bombing Run, Rok Drop, Bomb Squig 3 s; Orbital Beam, Radiation Bombardment, Gravity Pulse 4.5 s. Impact time did not change. [L4 med | patch-1-notes, core-dow4guides-patch-notes]
- Since Patch 1: Precognition costs 0 Command Points, Gravity Pulse cooldown 360 s, Translocation Science needs a friendly Power Matrix destination. [L1 high | patch-1-notes, core-dow4guides-patch-notes, core-dow4codex-patch-1]

## Damage, armour and saves

- Armour and Armour Penetration (AP) run 0 to 10. Each armour point above the weapon's AP removes 8% of damage; at or below AP, full damage. Incoming damage never falls below 10% of the hit. AP 1 against armour 4 deals 76%; AP 2 against armour 10 deals 36%. [L1 high | core-dow4guides-mechanics, core-dow4codex-tips]
- Damage = weapon damage x target-type multiplier x armour reduction, then other modifiers. Target types: Infantry, Heavy infantry, Vehicle, Structure (C'tan Shard: Monster). No multiplier means x1. [L4 high | core-dow4guides-mechanics]
- Invulnerable save: against damage-per-second weapons and splash it cuts every tick; against single shots it is a roll per hit. Effective save = save x (1 - save penetration). Average effect: health x 1/(1 - save). [L4 med | core-dow4guides-mechanics]
- How armour and invulnerable save combine is not settled. dow4guides states no combined formula. dow4codex.wiki claims sustained weapons never stack them (the better one applies). Unverified. [L4 low | core-dow4codex-wiki-home]
- Damage x0.7: infantry firing while moving; continuous-fire guns shooting into a melee fight (snipers, plasma, melta, cannons, grenades and Shoota Boyz' guns are exempt); any melee damage against melee specialists. [L1 high | core-dow4guides-mechanics, core-dow4codex-tips]
- 338 of 430 weapons never miss; the rest roll a fixed chance by target size. A squad shares one HP pool and overkill carries to the next model. Percentage buffs add. [L4 med | core-dow4guides-mechanics]
- Use anti-armour weapons against vehicles and structures. Cheap fast melee (Scarabs, Choppa Boyz) that binds ranged units (Flash Gitz, Eliminators) cuts their damage. [L1 high P1 | field-manual]

### Veterancy

- Official: a unit levels up when its XP bar fills, gets stronger and may unlock upgrades. [L1 high P1 | field-manual]
- Ranks 1 to 10, +10% health per rank. First rank needs about 1,200 XP for most Space Marines, 1,100 for most Orks, 1,750 for Necrons and Adeptus Mechanicus. A dead squad loses its XP; a retreating and reinforced one keeps its ranks. [L4 med P1 | core-dow4codex-tips]
- Weapon damage grows with rank only on 13 non-commander Space Marine units (+5% per rank); everyone else gains HP only. [L4 low | core-dow4codex-tips, core-dow4codex-wiki-home]

## Cover, garrisons, stealth

- Cover (walls, trenches): 50% damage from the protected side, 100% from the exposed side. Garrison buildings: 0% from the protected side, 50% from the exposed side. Area attacks from any side split 50/50. [L1 med | core-dow4guides-mechanics, core-dow4codex-tips]
- Cover is directional. Melee, flamers and damage over time ignore it or push the squad out. [L4 med | core-dow4guides-mechanics, core-dow4codex-tips]
- One squad per spot. Garrison buildings 2,000 HP, armour 7; destructible cover 1,500 HP, armour 12. No Necron unit can use cover or garrisons. [L4 med | core-dow4guides-mechanics]
- No detector units exist. Hidden units take 30% less damage. Only Space Marines can reveal stealth. [L4 med | core-dow4guides-mechanics]

## Retreat, reinforcement, orders

- Retreat (R) disengages from melee and runs to the nearest friendly structure. A red arrow shows; a new order is accepted when it turns yellow. A unit in melee is bound and slowed; retreat is the only fast exit. [L1 high P1 | field-manual]
- Retreating units take 30% less damage and move at retreat speed (7.5 for most infantry). [L4 med | core-dow4guides-mechanics, core-dow4codex-tips]
- Reinforce (T) costs a percentage of the unit's price. One click one model, double-click all, right-click automatic. In big fights pulling a hurt unit out may beat paying. [L1 high P1 | field-manual]
- Reinforce cost share: Necrons free, Orks and Adeptus Mechanicus 50%, Space Marines 75%; 9 to 22 s per model. Commanders heal 20% of max HP per 10 s. [L4 med | core-dow4guides-mechanics]
- Stances: Aggressive chases and may stray far; Defensive fires only at close or attacking enemies; Stationary never moves. [L1 high P1 | field-manual]
- Attack-move stops to kill what it meets. The right-drag Attack Rectangle assigns several targets. Research is free (time only): queue it all. [L1 high P1 | field-manual]
- A single right-click makes every squad hit one target. Attack-move and the drag box use a slot system that can send your front line at the enemy back line; bunch up first. [L4 med | core-dow4guides-mechanics]

## Game modes

- Annihilation: destroy all enemy HQs. Default mode, most maps (24). Time-out is a draw for every team. In 1v1 a fully built second HQ keeps you alive (not for Necrons). [L1 med | field-manual, core-dow4guides-multiplayer]
- Domination: hold more Strategic Locations; 4,000 Victory Points to win; lead by 1 location +3 per second, by 2 +6, all held +12. [L1 med | core-dow4guides-multiplayer, core-wikitactics-multiplayer]
- Maelstrom: objects appear at random spots; collect yours or destroy the enemy's. After Patch 2 the Victory Points to win are 150 (2 players), 300 (4), 450 (6), 150 (4-player free-for-all); before 250, 500, 750, 250. [L1 high | field-manual, patch-2-notes, core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Maelstrom pacing after Patch 2: first objectives 1:10, then every 90 s; from 6:00 every 60 s; from 10:00 every 60 s; from 16:00 every 45 s with a 30 s warning. [L1 high | core-dow4guides-patch-notes, core-dow4codex-patch-2]
- Maelstrom: 3 objectives at once (4 in 4-player), 10 Victory Points each, 20 vision radius that also reveals stealth until secured. [L4 med | core-dow4guides-multiplayer]
- Formats: up to 6 players in any split (1v1, 2v2, 3v3, free-for-all, mixed). Party friends fill free slots. [L1 high P1 | field-manual]

## Teams

- Resource sharing, when on: net transfer = sum over allies of (ally point income - your point income) / team size (2 or 3). Base income and upkeep are never shared. Decay applies to your whole point income before the split, not to shares received. [L4 med P1 | core-wikitactics-economy, core-dow4tactics-economy]
- Team games add a "From Allies" tooltip line; a 2v2 on hotfix 1.0.5 read +32.5 per minute. [L4 med | core-dawnofwar4db-coop]
- Whether ranked team games run with sharing is not documented. [L5 low]

## Ranked and matchmaking

- Queue: Multiplayer, Leaderboard tab, Enter Ranked Queue; tick 1v1, 2v2, 3v3, Free For All (all ticked by default, kept since Patch 1). [L4 high | core-dawnofwar4db-ranked, core-cixgaming-ranked]
- Ranked uses a fixed rule set; resource and damage sliders exist only in lobbies you host. Quick Match finds a match from the Lobby Browser tab. [L1 high P1 | field-manual]
- Players report five placement matches, then one overall MMR for every size plus a points board per faction. [L4 low | core-dawnofwar4db-ranked, core-cixgaming-ranked]
- Patch 1 widened the starting MMR tolerance and added a queue timer. Patch 2 added an optional match timer and no queue change. [L1 high | patch-1-notes, patch-2-notes]
- No replays or spectator mode yet; planned for early 2027. [L1 high | dev-update-2026-12-18]
