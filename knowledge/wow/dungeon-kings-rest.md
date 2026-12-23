---
patch: "12.1.7"
season: "Midnight Season 2"
dungeons: [kings_rest]
topics: [mythic-plus, timer, season-2-changes, bosses, trash, avoidable-damage, interrupts, dispels, mechanics, spell-ids, dps]
---

# Kings' Rest in Mythic+

Retail patch 12.1.7, Midnight Season 2. Kings' Rest is a Battle for Azeroth dungeon in Zuldazar, back in the rotation with design and quality-of-life updates; four bosses: The Golden Serpent, Mchimba the Embalmer, The Council of Tribes, Dazar the First King. The mechanics lines come from guides written for 12.1 (Wowhead 27 August, Method 18 August) and carry the P12.1 tag; the Blizzard hotfixes of 18 and 25 August changed several abilities and are written as official. No hotfix since names this dungeon (the 13 October post has no Kings' Rest entry, nor the December ones). Oonolive's French video guide is a third voice for the mechanics. Spell ids are the ones the combat log carries.

## Timer
<!-- kind: timer -->

- Keystone timer 33 minutes (1980 s). [L1 high | dgb-wago-challenge-mode, dgb-raiderio-static]
- The +2 limit is 26:24 (1584 s) and the +3 limit is 19:48 (1188 s) in the game table; one data site only, Raider.IO does not carry them. [L4 med | dgb-wago-challenge-mode]
- Wowhead's guide also says 33 minutes. [L4 high P12.1 | kr-wowhead-guide]
- Every mob must be pulled to reach the trash count. [L4 high P12.1 | kr-wowhead-guide]

## Season 2 changes (official)
<!-- kind: tuning -->

- Blizzard lists Kings' Rest among the returning dungeons with design and quality-of-life updates for Season 2. [L1 high P12.1 | wow-12-1-notes]
- Hotfix 18 August: the Council of Tribes encounter now ends the moment Zanazal the Wise is defeated; Impaling Spear's ground visual was made clearer; Shadow of Zul's Dark Revelation now prefers non-tank players; Ghostly Brute's Seismic Upheaval and Honored Raptor's Hunting Leap got clearer ground visuals. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 25 August: Finished Mummy and Half-Finished Mummy are now elites; Risen Hexer now casts Shadow Bolt (was Shadowfrost Bolt); Phantom Hex Priest now uses Shadow magic (was Nature); Shadow of Zul's ability cooldown was increased; Bloodsworn Assassin's Sudden Rupture now avoids targeting the same player twice in a row. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 25 August: Aka'ali the Conqueror and Zanazal the Wise wait briefly before attacking players; Kula's Whirling Axes visual updated. [L1 high P12.1 | dgb-hotfixes-12-1]
- Risen Hexer's bolt is called Shadowfrost Bolt in the August guides and Shadow Bolt after the 25 August hotfix; Method's tracker lists id 1294815 for both names and the live game files name 1294815 Shadowfrost Bolt, so the id of the new Shadow Bolt is unconfirmed. [L4 low P12.1 | kr-method-tracker, dgb-hotfixes-12-1]

## Bosses
<!-- kind: avoidable -->

### The Golden Serpent
<!-- kind: boss:2139 -->

- Spit Gold (265773): a 6-second fire DoT on two random players; on expiry it leaves a Molten Gold puddle (265914) under them. Use a defensive if needed and drop the puddles next to existing ones. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Lucre's Call (265923): turns every Molten Gold puddle into an Animated Gold (npc 135406) that walks to the boss. Each one that arrives gives the boss a Luster stack (265991: a shield worth 10% health and +25% damage, stacking). Cleave them down, with slows and CC, before they arrive; killed ones return to puddles. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Serpentine Gust: a 5-second channel of AoE nature damage with a pushback; healers prepare group defensives or healing cooldowns. Wowhead's journal lists it as 1311987, Method's tracker as 265781; the game files hold both. [L4 med P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Tail Thrash (265910): tank hit, "not particularly dangerous" per Method, a tank defensive per Wowhead. [L4 low P12.1 | kr-wowhead-guide, kr-method-guide]
- Do not let the adds hit the boss; stay out of the puddles. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide]

### Mchimba the Embalmer
<!-- kind: boss:2142 -->

- Drain Fluids (267618): a nature channel on a random player; avoid the circles it spawns. If targeted, use a defensive or a combat drop to cut the channel. If it completes the target gets Desiccation (267626: -50% damage and movement speed until healed above 90% health), so healers push them above 90%. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Burn Corruption (267639): a 10-yard fire AoE on a random player that leaves Burning Ground (267874); drop it away from the boss and from the sarcophagi so they do not block the path. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Awakening Slam (1312146): raid-wide shadow damage that opens two crypts and summons two Half-Finished Mummies (npc 136264). Top the group first, cleave the Mummies, and keep an interrupt on their Wretched Discharge (267763, a 12-second disease on the whole group). [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Entomb (267702): traps a random player in one of four crypts; Mchimba then opens the other crypts one at a time (Open Coffin 271290) and each empty one frees a Finished Mummy. Free the trapped player to stop it: spread out to find the crypt that is shaking (Struggle 267764). [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Command Constructs (1312848) makes nearby Interment Constructs Embalm players (1312569). [L4 low P12.1 | kr-wowhead-guide]
- Wowhead's tip: the second boss room can be pulled in two pulls, one for each side. [L4 med P12.1 | kr-wowhead-guide]

### The Council of Tribes
<!-- kind: boss:2140 -->

- Three councilors fight one after another, Kula the Butcher first. A defeated councilor returns to its urn but comes back to use one ability now and then. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide]
- Kula the Butcher (npc 135475): Whirling Axes (266206) is a 10-yard knockback then two axes that spiral out; Method tanks her in the middle of the arena because the ability keeps being cast from her body after she dies. Severing Axe (266231) is a physical hit and an 8-second bleed on a random player: bleed cleanse or defensive, otherwise focus healing on them. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Aka'ali the Conqueror (npc 135470): Barrel Through (266951) is a charge on a random player with damage split among everyone within 7 yards; stack in a safe spot, and it is still cast after Aka'ali is dead. Debilitating Backhand (266237) is a tank hit with a knockback and Shattered Defenses (266238: +200% physical damage taken for 10 seconds); kite until it falls off or use a big defensive. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Zanazal the Wise (npc 135472): Arc Lightning (1305810) hits the tank and arcs to two players; Poison Nova (267273) is an AoE 12-second poison: interrupt it. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Call of the Elements (267060) summons three totems: Explosive Totem (npc 135764, Explode 267077 after 9 seconds, a lethal raid hit), Thundering Totem (npc 135761, Disruption 267257 interrupts all players for 4 seconds) and Torrent Totem (npc 135765, Torrent 267105 knocks back). Kill the Explosive Totem first, then the Thundering, then the Torrent. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]

### Dazar, the First King
<!-- kind: boss:2143 -->

- On pull Dazar summons Reban (npc 136984); at 80% health he mounts T'zala (npc 136976) and becomes empowered. They share 100% of the damage taken (Eternal Bond 1303523). Method focuses Reban first to remove his mechanics before Dazar is empowered. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Reban: Hunting Leap jumps to the tank and does a frontal through the target's position; Deathly Roar (269369) is an AoE shadow hit and a 4-second fear: keep it interrupted. The leap is id 1303039 in Method's tracker and 269231 in Wowhead's journal. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Aerial Smash (1303115) targets two players; spread and avoid cleaving allies. Mounted it becomes Quaking Leap, which targets four players and adds raid damage the healer prepares for; a combat drop on the furthest target cancels it. The leap is id 268932 in Method's tracker and 1303327 in Wowhead's journal. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Blade Combo (268586) is a short channel of rising damage on the tank: defensive. Mounted, T'zala's Savage Maul (1303490) comes just before it: a bleed and +10% physical damage taken for 10 seconds; bleed cleanse if needed. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Gilded Destruction (1303267): raid-wide fire damage and a 15-second DoT that makes Dazar's melee swings frontals in a cone; the tank points him away from the group for the duration. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Impaling Spear (1302945): spears fall where players stand (7-yard AoE, bleed); move when they appear and use a defensive or bleed cleanse if hit. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]

## Trash before The Golden Serpent
<!-- kind: boss:2139 -->

- Minion of Zul: Bound by Shadow (269935) is a magic absorb shield (+20% damage) and the Minion dies at once if the shield is removed: a purge or break it. If one fixates you, avoid its melee: Pit of Despair (273434) is a 12-second magic fear. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Animated Guardian (lieutenant, immune to CC): Heavy Slams (1310755) adds an AoE to its melee, worse below 50% health when Released Inhibitors (270016, +75% attack speed) triggers. Suppression Slam (270003) is a random frontal that stuns for 2.5 seconds; stay close to the mob to leave it easily. [L4 high P12.1 | kr-method-guide, kr-method-tracker]
- Umbral Warrior: Shadow Slash (1311942) is an instant tank hit now and then. [L4 med P12.1 | kr-method-guide, kr-method-tracker]
- Risen Hexer: interrupt every Hex Volley (269972), an AoE with a 12-second curse. Its bolt (Shadowfrost Bolt in the August guides, Shadow Bolt since 25 August; id 1294815 in Method's tracker) hits a random player and slows 30% for 6 seconds: use a spare interrupt, and a magic dispel or freedom if it lands. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Shadow-Borne Champion (lieutenant, immune to CC): soothe Ancestral Fury (269976, +150% damage for 10 seconds). Shadow Whirlwind (1305945) is an AoE with circles under everyone. Vigilant Defense (269928) points a shield at a random player: go behind the mob. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]

## Trash before Mchimba: the gauntlet and the rooms
<!-- kind: boss:2142 -->

- After the Golden Serpent the group fights the troll kings and queens in a random order. [L4 high P12.1 | kr-method-guide]
- King Rahu'ai (lieutenant, immune to CC): Forked Lightning (1296719) bounces to two more players; run out of the Overload (270889) AoE when it shows. [L4 high P12.1 | kr-method-guide, kr-method-tracker]
- Guard Captain Atu: purge Captain's Bulwark (1296671, -30% damage taken for 18 seconds on allies), or CC to delay the cast. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Seneschal M'bara: interrupt every Unholy Mending (270901, a magic heal of 7% every 2 seconds for 10 seconds) and purge it if one lands. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- King Timaji and Queen Wasi share health (Eternal Bond 1297326). Timaji (immune to CC): Erupting Slam (1306056) on a random player, so move away from allies; kite him when Bladestorm (270927) fixates you. Wasi: interrupt Bind Soul (270920, a 10-second magic charm) and Soul Bolt (1294972). [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Queen Patlaa (lieutenant, immune to CC): Shoot (1294883) on random players, avoid the puddles of Shadow Volley (1305982), poison dispel or freedom for Serpent Strike (1306763, 8-second poison, 50% slow), soothe Bestial Berserk (1297763, +25% movement and attack speed on nearby enemies including her raptor). [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Skeletal Hunting Raptor (immune to CC): Hunting Leap (270500) aims a frontal through a random player. [L4 med P12.1 | kr-method-guide, kr-method-tracker]
- King A'akul (immune to CC): Mortal Bleed (1297918) is a tank bleed (18 seconds, -20% healing received): defensive or bleed cleanse. Blood Drain (1297970) hits every bleeding player and heals him. [L4 high P12.1 | kr-method-guide, kr-method-tracker]
- Bloodsworn Assassin: Sudden Rupture (1297781) teleports to a random player and bleeds 18 seconds with a 10% slow; clear it before King A'akul's Blood Drain. It no longer picks the same player twice in a row since 25 August. [L4 high P12.1 | kr-method-guide, kr-method-tracker, dgb-hotfixes-12-1]
- Purification Construct (lieutenant, immune to CC): Heavy Slams (1310755) AoE with its melee, and a large Purification Strike (270293) with a puddle in front. [L4 high P12.1 | kr-method-guide, kr-method-tracker]
- Embalming Fluid: on death it fires 4-yard circles (271563) at every player: dodge them; poison dispel for Lingering Fluid (271564) and Putrid Seekers (1298104). [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Interment Construct (lieutenant, immune to CC): Entomb (271555) stores a random player in a nearby crypt and it channels Wail of Mourning (271561, shadow AoE every 2 seconds for up to 30 seconds) until freed: use the extra action button to shake the crypt and free them. [L4 high P12.1 | kr-method-guide, kr-method-tracker]
- Half-Finished Mummy: interrupt every Wretched Discharge (267763). [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]

## Trash before The Council of Tribes
<!-- kind: boss:2140 -->

- Spectral Shaman: swap to the Healing Tide Totem (270497, heals 10% every 2.5 seconds for 30 seconds) and kill it quickly. Frost Shock (270499) slows 25% with magic: dispel or freedom. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Phantom Hex Priest: interrupt or curse-dispel every Hex (270492, a 5-second hex); Spectral Bolt (1295125) is a random spare-kick target. It casts Shadow magic since 25 August. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker, dgb-hotfixes-12-1]
- Royal Berserker (lieutenant, immune to CC): Bloodthirsty Axe (1301851) puts a 12-second bleed on two random players; avoid Violent Lunge (270482), a leap and knockback AoE. [L4 high P12.1 | kr-method-guide, kr-method-tracker]
- Ghostly Brute (lieutenant, immune to CC): Soul Crush (1302028) on the tank (-30% armor for 15 seconds): defensive. Seismic Upheaval (270514) is an 18-yard AoE knock-up around the mob. [L4 high P12.1 | kr-method-guide, kr-method-tracker]
- Honored Raptor: Hunting Leap (270500) frontal through a random player; avoid it or CC the cast. [L4 med P12.1 | kr-method-guide, kr-method-tracker]

## Shadow of Zul (mini boss before Dazar)
<!-- kind: boss:2143 -->

- Shadow of Zul (lieutenant, immune to CC): Shadow Barrage (272388) on random players, Pool of Darkness (273361) creates two soaks that pulse AoE shadow damage unless a player stands in each; Dark Revelation (1298304) hits two players with an 18-yard AoE and spawns a Minion of Zul. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Players must stay in the soaks at all times, spread with the circles, and purge the Minions of Zul as they spawn; move away from the group to avoid cleave when Revelation targets you. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide]
- Since 18 August Dark Revelation prefers non-tank players, and since 25 August the ability cooldown is longer. [L1 high P12.1 | dgb-hotfixes-12-1]

## Casts to interrupt or stop (ids)
<!-- kind: interrupts_and_stops -->

- Wowhead's interrupt table: Hex Volley (269972, Risen Hexer), Bind Soul (270920, Queen Wasi), Unholy Mending (270901, Seneschal M'bara), Wretched Discharge (267763, Half-Finished Mummy), Hex (270492, Phantom Hex Priest), Poison Nova (267273, Zanazal), Deathly Roar (269369, Reban). [L4 high P12.1 | kr-wowhead-guide]
- Wowhead's purge and dispel table: Pit of Despair (276031, magic, only after a failed mechanic), Lingering Fluid (271564, poison), Putrid Seekers (1298104, poison), Hex (270492, curse, only after a failed mechanic), Savage Maul (1303490, bleed), Bound by Shadow (269935), Ancestral Fury (269976, enrage), Bestial Berserk (1297763, enrage), Captain's Bulwark (1296671), Unholy Mending (270901). [L4 high P12.1 | kr-wowhead-guide]

## Spell ids checked against the game files
<!-- kind: spell_ids -->

- The Golden Serpent: Spit Gold 265773, Molten Gold 265914, Lucre's Call 265923, Luster 265991, Tail Thrash 265910, Serpentine Gust 265781 and 1311987. [L1 high | kr-wowhead-spells, dgb-wago-spellname]
- Mchimba: Drain Fluids 267618, Desiccation 267626, Burn Corruption 267639, Burning Ground 267874, Awakening Slam 1312146, Wretched Discharge 267763, Entomb 267702, Open Coffin 271290, Struggle 267764, Command Constructs 1312848, Embalm 1312569. [L1 high | kr-wowhead-spells, dgb-wago-spellname]
- Council: Whirling Axes 266206, Severing Axe 266231, Barrel Through 266951, Debilitating Backhand 266237, Shattered Defenses 266238, Arc Lightning 1305810, Poison Nova 267273, Call of the Elements 267060, Explode 267077, Torrent 267105, Disruption 267257. [L1 high | kr-wowhead-spells, dgb-wago-spellname]
- Dazar: Eternal Bond 1303523, Gilded Destruction 1303267, Blade Combo 268586, Aerial Smash 1303115, Quaking Leap 268932 and 1303327, Hunting Leap 1303039 and 269231, Deathly Roar 269369, Impaling Spear 1302945, Savage Maul 1303490. [L1 high | kr-wowhead-spells, dgb-wago-spellname]
- Trash casts to stop or purge: Hex Volley 269972, Bound by Shadow 269935, Unholy Mending 270901, Bind Soul 270920, Hex 270492, Captain's Bulwark 1296671, Ancestral Fury 269976, Bestial Berserk 1297763, Wretched Discharge 267763, Healing Tide Totem 270497. [L1 high | kr-wowhead-spells, dgb-wago-spellname]
- Trash damage and mechanics: Pit of Despair 273434, Heavy Slams 1310755, Suppression Slam 270003, Released Inhibitors 270016, Shadow Slash 1311942, Shadowfrost Bolt 1294815, Shadow Whirlwind 1305945, Vigilant Defense 269928, Forked Lightning 1296719, Overload 270889, Erupting Slam 1306056, Bladestorm 270927, Soul Bolt 1294972, Shoot 1294883, Shadow Volley 1305982, Serpent Strike 1306763, Hunting Leap 270500, Mortal Bleed 1297918, Blood Drain 1297970, Sudden Rupture 1297781, Purification Strike 270293, Embalming Fluid 271563, Entomb 271555, Wail of Mourning 271561, Frost Shock 270499, Spectral Bolt 1295125, Bloodthirsty Axe 1301851, Violent Lunge 270482, Soul Crush 1302028, Seismic Upheaval 270514, Shadow Barrage 272388, Pool of Darkness 273361, Dark Revelation 1298304. [L1 high | kr-wowhead-spells, dgb-wago-spellname]

## Oonolive's French video guide (23 minutes, 18 August)
<!-- kind: guide -->

Oonolive's guide is an ASR transcript: read names and numbers as low confidence unless another source agrees. It is a dungeon-mechanics source, ranked below Taeznak and the SimulationCraft list for class advice. He calls the dungeon linear, the trash basic, and says the bosses are where the particulars are.

- First pack: four big golems (Animated Guardians) and adds that fixate for 8 seconds (Minions of Zul). Deal with the adds by running into them with a mass dispel, or slow them; they must not touch you, because they fear. The golems have a frontal and make every melee hit an AoE, and at 50% they enrage their attack speed and the enrage cannot be removed, so healers expect a lot of damage under 50%. [L4 high P12.1 | kr-oonolive-guide@1:19, kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Risen Hexer: the only mob to kick at the pylon, and the kicks matter a great deal because it targets someone and kills in a very high key. [L4 high P12.1 | kr-oonolive-guide@2:38, kr-wowhead-guide, kr-method-guide]
- The big shield mob (Shadow-Borne Champion): turn it the right way when it shields, because he says the shield sends every spell back instead of reducing it; afterwards it has a buff of +150% damage but is slowed, so it can be kited. [L4 med P12.1 | kr-oonolive-guide@3:15, kr-method-guide, kr-method-tracker]
- The Golden Serpent: two Spit Gold casts on two players; drop the puddles on a set spot, each time as close as possible to the last, and leave when it expires. Serpentine Gust damages everyone and pushes back: do not get pushed into the gold. At the end of the Gust the boss animates the puddles, so bump or slow the blobs and kill them at once; a blob that touches the boss is a wipe in a high key (more damage and an absorb). Keep players stacked on the boss so cleave works. [L4 high P12.1 | kr-oonolive-guide@4:13, kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Seneschal M'bara: kick the heal. King Rahu'ai: when he casts Overload do not stay in melee or you are one-shot. [L4 high P12.1 | kr-oonolive-guide@6:09, kr-method-guide, kr-method-tracker]
- The caster with two spells (Queen Wasi): a bolt that hurts a lot and a charm; he says to kick it absolutely and to rotate kicks. King Timaji jumps on a player (the one in the circle steps away) and then does a storm: melee step away, and the fixated player runs without crossing the group. [L4 high P12.1 | kr-oonolive-guide@6:32, kr-method-guide, kr-method-tracker]
- Queen Patlaa: step away when her raptor leaps, avoid the volley, and dispel the enrage on her and the raptor (the enrage can be removed). King A'akul: bleeds on the tank and on players, two huge bleeds on the tank and -20% healing received; Stoneform removes the bleeds. [L4 high P12.1 | kr-oonolive-guide@7:03, kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- The construct on the bridge only makes a smash that leaves a magma zone: move it and never stand in the zone. Embalming Fluid blobs leave big green puddles when they die: leave them. [L4 high P12.1 | kr-oonolive-guide@8:01, kr-method-guide, kr-method-tracker]
- At Mchimba's room: kick the Mummies, because a Wretched Discharge that lands can one-shot; the Interment Construct only puts someone in a tomb. Do not look at the map, look for the tomb that moves (there are four); the longer it takes the more damage, up to a one-shot. [L4 high P12.1 | kr-oonolive-guide@8:47, kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Mchimba: one player takes Drain Fluids, spam heals on them and push them back to full health, otherwise they stay at -50% damage and speed; Burn Corruption goes to the outer edge of the map and away from the tombs; the Slam brings Mummies, kick again; then someone is sent to a tomb, so split up and look for the one that moves, because opening the wrong one brings another Mummy and damage. [L4 high P12.1 | kr-oonolive-guide@10:00, kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Phantom Hex Priest: kick or dispel the hex, and kick the bolt as much as possible. Spectral Shaman: its Frost Shock slow hurts in a high key, and the totem must be switched to at once. [L4 high P12.1 | kr-oonolive-guide@11:44, kr-method-guide, kr-method-tracker]
- Royal Berserker is the trash problem: it throws an axe and the bleed hurts a lot in a high key; he says the axe goes to 4 players, while the tracker says 2. [L4 low P12.1 | kr-oonolive-guide@12:20, kr-method-tracker]
- Ghostly Brute: leave its big stomp; its Soul Crush adds 30% to the damage the tank takes. [L4 med P12.1 | kr-oonolive-guide@12:52, kr-method-tracker]
- Raptors are the real danger here: do not finish a cast in their path, and do not dodge sideways. Step forward through the raptor when it dashes, so the claws land behind you. [L4 high P12.1 | kr-oonolive-guide@13:08, kr-method-guide, kr-wowhead-guide]
- The Council: Kula's Whirling Axes is a dance: step out, let the blade pass, wait one round, come back; a hit from the blade is a one-shot at some key level. The second councilor does a soak and a tank buster that adds damage taken; the councilors are slowed, so you can run. When one dies it keeps using its ability, so go back to the centre for the blade. [L4 high P12.1 | kr-oonolive-guide@15:39, kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Zanazal's totems: focus the explosion totem first with cooldowns or the group is one-shot, then the disrupting one that stops kicks, then the torrent totem. [L4 high P12.1 | kr-oonolive-guide@17:36, kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Zanazal's Poison Nova (267273) is interrupted, as Wowhead and Method say, but late in the cast, not as soon as it starts: the longer he casts, the more damage the group does, and a late kick lines up with skipping the next totem phase, so the group spends fewer kicks over the fight. [L4 med P12.1 | kr-oonolive-guide@17:19, kr-wowhead-guide, kr-method-guide]
- Shadow of Zul: huge damage on everyone; players with the debuff step away, then two orbs must be soaked and the Minion that fixates must not touch you (fear). If nobody soaks he says the whole group dies in a high key; a slow, a ping of where you soak and a stun on the Minion make it deal no damage. [L4 high P12.1 | kr-oonolive-guide@18:56, kr-wowhead-guide, kr-method-guide, kr-method-tracker]
- Dazar: there are three possible safe zones; the add (Reban) pops and does a frontal, so step aside, always focus it and kick it. At Gilded Destruction the DoT hurts everyone and the tank never faces the raid. Dazar and T'zala share damage; kill the king first. Two small spear hits are better than one big one that one-shots and stuns. Blade Combo needs a tank defensive every time. He expects the boss to be nerfed. [L4 high P12.1 | kr-oonolive-guide@19:55, kr-wowhead-guide, kr-method-guide, kr-method-tracker]

## For an Unholy Death Knight
<!-- kind: for_spec:death_knight_unholy -->

- Wowhead's Unholy page says to use Death Grip to keep the mummies grouped and easy to deal with in Kings' Rest. [L3 med | wowhead-unholy-mplus]
- Mind Freeze is the Unholy kick; the kicks that matter most are Hex Volley, Unholy Mending, Wretched Discharge and Hex, and Death Knights bring no purge or dispel, so Minions of Zul, Bound by Shadow, Ancestral Fury and the totems fall to other classes or to damage. [L5 low]
- Priority targets: the Minions of Zul shield (break it, or let a purge kill them), the Animated Gold before they reach the Golden Serpent, the Healing Tide Totems, Reban before Dazar mounts, the Half-Finished Mummies at Mchimba, and the totems at the Council in the order Explosive, Thundering, Torrent. [L4 high P12.1 | kr-wowhead-guide, kr-method-guide]
- The only timing the guides give is to prepare healing and defensives for the damage windows (Awakening Slam, Gilded Destruction, Quaking Leap); nothing in them lines up Unholy burst with a phase. [L4 low P12.1 | kr-wowhead-guide, kr-method-guide]

## Gaps
<!-- kind: gaps -->

No percentage of trash count per pack is given by the sources read. No source after August speaks about this dungeon except the hotfixes.
