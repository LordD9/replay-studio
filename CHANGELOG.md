# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow [SemVer](https://semver.org/).

This repository starts at 0.x while in beta; 1.0.0 will be the first finished release. It follows the original DoW4 Replay Studio (Node) by its author, listed at the end as "Node 1.0" and "Node 2.0". That code is kept in `legacy/`.

## [0.9.1] - 2027-01-01

### Added

- `sakura`, a light theme: petal porcelain surfaces, plum-raspberry ink and deep jewel accents, with a glass that is actually translucent so the halo shows through. Its headings wear a script type; the body, the tables and the map names keep the sans one.
- Two fantasy themes. `grimdark` puts charcoal surfaces under bone text with muted heraldic accents, for long analysis sessions. `high-fantasy` is the light one: parchment surfaces, midnight ink and jewel accents.
- `sakura` draws a few petals in a band under the top bar. They are absent on a phone, when the system asks for less motion or less transparency, and on any page that holds a video player.

### Changed

- The default theme is `neon` again. A server that never chose a theme shows the flat look at the next update; a stored `glass` preference keeps its value and its rendering.
- The top bar gives way on a phone instead of widening the page. At a 390 px viewport the page measured 527 px and now fits, up to a 110% root text size.

### Fixed

- The contrast test asked `--color-on-accent` to read on the glass stop. That token is the ink that sits on an accent fill, never on glass, and its pair stays asserted against all six accents.

## [0.9.0] - 2027-01-01

### Added

- A theme preference for the whole UI, stored by the server. `neon` is today's flat look, and `glass` frosts the panels with the same neon palettes. The contrast tests check every theme with every accent.
- `glass`, the default: a purple glow behind frosted cards and top bar. The frost only runs from a 56rem window up and when the system allows transparency; below that, and for a player who asks their system for less transparency, the panels are opaque.

- The `neon` theme wears Quicksand for its display type, carried in the bundle so the desktop app draws it offline. `neon` also draws one neon per screen now: the accent badge keeps its halo and the surfaces went flat.
- The tier rule per faction is now pinned by a test: only the Necrons upgrade their HQ, so Orks climb Waaagh! levels and Adeptus Mechanicus builds production instead of reaching tiers (#84).
- Two fantasy themes, opt-in from the settings. `grimdark` puts charcoal surfaces under bone text with muted heraldic accents, for long analysis sessions. `high-fantasy` is the light one: parchment surfaces, midnight ink and jewel accents. Both are tokens and a surface block, with their names in the en and fr catalogs; the stored preference keeps its spelling.

### Changed

- The top bar gives way on a phone instead of widening the page: at a 390 px viewport the page measured 527 px, and it now fits at every root text size up to 110%.
- In a WoW review, a teammate's spec notes are now a short group brief (group buffs and externals, the interrupt and the stops with their cooldowns, dispels), at most 900 bytes per spec, instead of the spec's whole utility section. Every spec doc has one, written from the facts it already held. The Blinding Vale test dossier goes from 79,971 to 69,693 bytes against its 80,000 cap.

### Fixed

- On a match page, a long map name no longer runs under the team names: it wraps in the middle column instead of widening it.

- In the Windows app, the setup and the settings now say whether the log exists at the path in the field, not at the default install path. A WoW install on another drive no longer shows "No Logs folder found" once its folder is chosen (#233).

## [0.8.0] - 2026-12-28

### Added

- WoW coaching notes for Protection Warrior, a tank spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's generated Protection action lists (Colossus and Mountain Thane, one target and three or more, last regenerated on 4 October and checked against the 12.1.5 and 12.1.7 notes and the later hotfixes, none of which changes the list; its one profile is Colossus, so no simulation measures Mountain Thane), its 12.1.7.71586 spell data, Bloodmallet's trinket and stat charts (damage only: the guides' Haste-first stat order is kept for a tank because part of its reason, Shield Block availability and parry, is survival the sim cannot see), the Wowhead and Method guides (two different authors, checked against SimulationCraft with each disagreement and its resolution written in the notes), official patch notes and hotfix posts, and Raider.IO's Season 2 ranking for hero tree and build popularity (740 Mountain Thane against 20 Colossus Protection loadouts). SimulationCraft models no survival, so defensive cooldown timing, Shield Block management, pull entry, gathering and kiting come from two proven players' talk videos transcribed with timestamps (Spritepizza, Protection world 5 on raider.io, in Awoo's 14 October guide, and Topicx, world 25, 2 September); no third proven player's Protection video with commentary was found and the sources file lists every candidate and why it was rejected. They are sent to a player coached as `warrior_protection`.
- WoW coaching notes for Fury Warrior, a melee DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's generated Fury action lists (Slayer and Mountain Thane, one target and two or more, last regenerated on 11 August and checked against the later 12.1 hotfixes, the 12.1.5 and 12.1.7 notes, none of which adds a Fury ability or condition), its Slayer raid profile and its 12.1.7.71586 spell data (talent strings decoded and compared with the guides', the charts' and the ranking's), Bloodmallet's trinket and stat charts (the stat order is the sim's, which Wowhead's matches and Method's Mastery-first order does not), the Wowhead and Method guides (two different authors, checked against SimulationCraft with each disagreement and its resolution written in the notes, among them the tier set 4-piece numbers both guides print from before the 18 August hotfix), official patch notes and hotfix posts, and Raider.IO's Season 2 ranking for hero tree and build popularity (395 Slayer and 384 Mountain Thane Fury loadouts, so neither tree is written as the better one). One proven player's talk guide (Cnewbster, Fury world 87 on raider.io, 12.1, transcribed with timestamps) adds the opener and tier set reasoning, and a second talent video of his adds low-confidence swap choices; no proven player's 12.1.5 or 12.1.7 Fury video with usable commentary was found (the world 1 player's key videos carry only party communication), and the sources file lists every candidate and why it was rejected. They are sent to a player coached as `warrior_fury`.
- WoW coaching notes for Arms Warrior, a melee DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's generated Arms action list (Slayer and Colossus lists chosen by talent, last regenerated on 1 September and checked against the 12.1.5 and 12.1.7 notes and the August hotfixes, none of which changes Arms afterwards), its Slayer profile and its 12.1.7.71586 spell data (talent strings decoded and compared with the guides' and the ranking's), Bloodmallet's trinket and stat charts (the stat order is the sim's and the guides' at once), the Wowhead and Method guides (two different authors, checked against SimulationCraft with each disagreement and its resolution written in the notes), official patch notes and hotfix posts, and Raider.IO's Season 2 ranking for hero tree and build popularity (944 of 945 Arms loadouts are Slayer). One proven player's talk guide (Ragish, Arms world 417 on raider.io, 12.1, transcribed with timestamps) adds the reasons behind the list; no proven player's 12.1.5 or 12.1.7 Arms video was found (the best-credentialed commentator's key video carries only party communication), and the sources file lists every candidate and why it was rejected. They are sent to a player coached as `warrior_arms`.
- WoW coaching notes for Destruction Warlock, a ranged DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's generated Destruction action list (one list for both hero trees, checked against the 12.1.5 and 12.1.7 notes, which have no Destruction change; its Rain of Fire thresholds predate the 27 October buff and are marked as the old reference), its two Season 2 profiles (Hellcaller and Diabolist, talent strings decoded and compared with the guides') and its 12.1.7.71586 spell data, Bloodmallet's trinket and stat charts (the stat order is the sim's for its own profiles, with the guides' Haste-first order recorded as divergent), the Wowhead and Method guides (two different authors, checked against SimulationCraft with each disagreement and its resolution written in the notes), official patch notes and hotfix posts, and Raider.IO's Season 2 ranking for hero tree and build popularity. No proven player's Destruction video for 12.1.5 or 12.1.7 was found (the world 1 player's key videos and streams carry only party communication), and the sources file lists every candidate and why it was rejected. They are sent to a player coached as `warlock_destruction`.
- WoW coaching notes for Demonology Warlock, a ranged DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's generated Demonology action list (one list for both hero trees, checked current against build 12.1.7.71586), its two Season 2 profiles (Diabolist and Soul Harvester, talent strings decoded and compared with the guides'), Bloodmallet's trinket, stat and race charts, the Wowhead and Method guides (two different authors, checked against SimulationCraft where it is current, with each disagreement and its resolution written in the notes), official patch notes and hotfix posts, and Raider.IO's Season 2 ranking for hero tree and build popularity (896 of 898 ranked loadouts play Diabolist). No video is cited: the proven players' Season 2 key videos that were transcribed (Babybrain, Abiegaelle, Niipplets) had only party callouts or silence, and the guides found were from creators without proof or from before Season 2; the sources file lists every query and video. The notes say where the guides and the simulator disagree (the hero tree, the Tyrant timing, the tier set's 4-piece numbers, the Fel Ravager's interrupt, the stat order). They are sent to a player coached as `warlock_demonology`.
- WoW coaching notes for Restoration Shaman, a healer, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on the Wowhead and Method guides (two different authors), QE Live's Restoration Shaman model (its dungeon stat weights), Wowhead's healer tier list, official patch notes and hotfix posts, the 12.1.7 spell data and two Season 2 videos transcribed with Whisper (Ictinus, ranked 27 in the world for Restoration on raider.io, and AutomaticJak, who signs Wowhead's healer tier list). SimulationCraft refuses Restoration healing, so it is cited only for its seven-line damage list. The notes cover the Totemic and Farseer priorities, Stormstream Totem, cooldowns, defensives, interrupts and dispels by dungeon, affixes, stats and the tier set, with spell ids.
- WoW coaching notes for Affliction Warlock, a ranged DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's generated Affliction action list (one list for both hero trees, checked current against build 12.1.7.71586), its Season 2 profiles (talent strings decoded and compared with the guides'), Bloodmallet's trinket and stat charts, the Wowhead and Method guides (two different authors, checked against SimulationCraft where it is current, with each disagreement and its resolution written in the notes), official patch notes and hotfix posts, Raider.IO's Season 2 ranking for hero tree and build popularity, and two videos of Arsyn (ranked 5 in the world for Affliction on Raider.IO, US 1) transcribed with Whisper: a 12.1.5 preview guide of 4 October and a commented +19 Altar of Fangs key of 17 October. No 12.1.7 video was found. The notes say where the guides, the simulator and the videos disagree; the sources file lists the gaps. They are sent to a player coached as `warlock_affliction`.
- WoW coaching notes for Enhancement Shaman, a melee DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's generated Enhancement action list, its two Season 2 profiles (Stormbringer and Totemic, whose talent strings were decoded and compared with the guides') and its 12.1.7 spell data, Bloodmallet's trinket and stat charts, the Wowhead and Method guides (two different authors, checked against SimulationCraft where it is current, with each disagreement and its resolution written in the notes), official patch notes and hotfix posts, and one 12.1 guide video transcribed with Whisper (zor thas, ranked 7 in the world for Enhancement on Raider.IO). No 12.1.5 or 12.1.7 video was found and the sources file lists the gaps. They are sent to a player coached as `shaman_enhancement`.
- WoW coaching notes for Subtlety Rogue, a melee DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's Subtlety action list, its Season 2 profile (Deathstalker) and its 12.1.7 spell data, Bloodmallet's trinket and stat charts, the Wowhead and Method guides (two different authors, checked against SimulationCraft where it is current, with each disagreement and its resolution written in the notes), official patch notes and hotfix posts, and four 12.1.5 videos transcribed with Whisper (Lassitude, ranked 193 in the world for Subtlety on Raider.IO). No 12.1.7 video was found and the notes say where the guides, the simulator and the videos disagree; the sources file lists the gaps. They are sent to a player coached as `rogue_subtlety`.
- WoW coaching notes for Outlaw Rogue, a melee DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's Outlaw action list, its Season 2 profile and its 12.1.7 spell data, Bloodmallet's trinket and stat charts, the Wowhead and Method guides (both by ForeverGuy, counted as one voice), official patch notes and hotfix posts, and a 2 December forum post by Tomelvis, ranked 1 in the world for Outlaw on Raider.IO. No proven player's Outlaw video for 12.1.5 or 12.1.7 was found (the world 1 player's key videos have no commentary), and the notes say where the guides and the forum post disagree; the sources file lists the gaps. They are sent to a player coached as `rogue_outlaw`.
- WoW coaching notes for Assassination Rogue, a melee DPS spec, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's Assassination action list, its two Season 2 profiles (Deathstalker and Fatebound) and its 12.1.7 spell data, Bloodmallet's trinket and stat charts, the Wowhead and Method guides (both by Whispyr, counted as one voice), official patch notes and hotfix posts, and two 12.1.5 videos transcribed with Whisper (Whispyr, and Lassitude, ranked 373 in the world for Assassination on Raider.IO). The sources file lists the gaps. They are sent to a player coached as `rogue_assassination`.
- WoW coaching notes for Discipline Priest, a healer, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on the Wowhead and Method guides, Wowhead's healer tier list, official patch notes and hotfix posts (including the 22 September Atonement buff for dungeons), the 12.1.7 spell data and four 2026 videos of Discipline players transcribed with Whisper (Moarsoulz, ranked 1,389 in the world for Discipline on Raider.IO, and AutomaticJak, the Wowhead author). SimulationCraft refuses Discipline by default and has no Season 2 profile, and QE Live's Discipline weights date from 2025, so nothing is simulated and the notes say what is sourced and what is not; the sources file lists the gaps (no 12.1.5 or 12.1.7 video, one independent voice short). They are sent to a player coached as `priest_discipline` together with the shared healer notes.
- WoW coaching notes for Holy Priest, a healer, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on the Wowhead and Method guides, Wowhead's healer tier list, official patch notes and hotfix posts, the 12.1.7 spell data and three 12.1 videos transcribed with Whisper (AmazingJamo, ranked 259 in the world for Holy on Raider.IO; Moarsoulz, ranked 1,389 for Discipline; and AutomaticJak, the Wowhead author). SimulationCraft refuses Holy by default and has no Season 2 profile, and QE Live's Holy model gives the same weights for dungeons and raid, so nothing is simulated and the notes say what is sourced and what is not; the sources file lists the gaps (no 12.1.5 or 12.1.7 video, the two guides disagree with each other and with the videos on Haste and on the Prayer of Mending order). They are sent to a player coached as `priest_holy` together with the shared healer notes.
- WoW coaching notes for Shadow Priest in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (the live action list, both MID2 profiles, spell data), the Wowhead and Method guides, Wowhead's DPS tier list, Bloodmallet trinket and stat simulations, official patch notes and hotfix posts, and six 2026 videos by LoyalxDice (ranked 71 in the world for Shadow on Raider.IO) transcribed with Whisper. They cover both hero trees and say plainly that the spec did not change in 12.1.5 or 12.1.7, that the guides and the video player disagree on Haste against Mastery and on which hero tree is the bursty one, and that no long 12.1.5 or 12.1.7 guide by a proven player was found; the sources file lists the gaps. They are sent to a player coached as `priest_shadow`.
- WoW coaching notes for Retribution Paladin in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (the live action list, both MID2 profiles, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and a 12.1 video by Lightblade (a ranked Retribution player on Raider.IO) transcribed with Whisper. They cover both hero trees and say plainly that no 12.1.5 or 12.1.7 video by a proven player was found, that the two guides follow one priority list and that nothing settles Templar against Herald of the Sun. They are sent to a player coached as `paladin_retribution`.
- WoW coaching notes for Protection Paladin, a tank, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list, both MID2 profiles, spell data) for the damage side, the Wowhead and Method guides for the tank side, the Wowhead tank tier list, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and videos of two proven Protection Paladins (Tactyks of Method and YoDa), and cover both hero trees. Nothing simulates block, parry, Shield of the Righteous uptime or damage taken, so the notes say what is sourced and what is not. They are sent to a player coached as `paladin_protection`.
- WoW coaching notes for Holy Paladin, a healer, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on the Wowhead and Method guides, the Wings Is Up quickview guide, QE Live's Holy Paladin model, Wowhead's healer tier lists, official patch notes and hotfix posts, the 12.1.7 spell data and two August 2026 videos (AutomaticJak and yumytv). SimulationCraft does not support the spec, so nothing is simulated; the sources file lists the gaps. They are sent to a player coached as `paladin_holy` together with the shared healer notes.
- WoW coaching notes for Mistweaver Monk, a healer, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on the Wowhead and Method guides, the Ortemis and Megasett guides, Wowhead's healer tier lists, official patch notes and hotfix posts, the 12.1.7 spell data and two videos of proven Mistweaver players (SimulationCraft does not support the spec and QE Live has no Mythic+ model for it yet, so nothing is simulated; the sources file lists the gaps). They are sent to a player coached as `monk_mistweaver` together with the shared healer notes.
- WoW coaching notes for Windwalker Monk in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (the live action list with its Shado-Pan and Conduit of the Celestials branches, the MID2 profile, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and a 12.1 outlook video by J-Funk (the Method guide's author, ranked 853 in the world for Windwalker on Raider.IO) transcribed with Whisper. The notes say plainly that no 12.1.5 or 12.1.7 Windwalker video by a proven player was found, that the two guides copy one priority list, and that they do not settle Shado-Pan against Conduit.
- WoW coaching notes for Brewmaster Monk, a tank, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list with its Master of Harmony and Shado-Pan lists, profile, spell data) for the damage side, the Wowhead and Method guides for the tank side, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and videos of Sha, a top Brewmaster, and cover both hero trees. Nothing simulates Stagger, Purifying Brew timing or damage taken, so the notes say what is sourced and what is not.
- WoW coaching notes for Frost Mage in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list with its Spellslinger and Frostfire lists, both MID2 profiles, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, a 12.1.5-era Frostfire guide by Binggles (a player ranked 166 in the world for Frost on Raider.IO) and the Frost part of a 12.1 Mage roundtable, both transcribed with Whisper. The notes say plainly that no 12.1.7 Frost video was found, and that the guides print some 12.1 launch values the hotfixes later changed (Ice Barrier's absorb, Improved Ice Barrier); they use the live values.
- WoW coaching notes for Fire Mage in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list with its Sunfury and Frostfire lists, both MID2 profiles, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and two 12.1 videos transcribed with Whisper (Binggles' Fire guide, from a player ranked 37 in the world for Fire on Raider.IO, and a Mage roundtable's Fire defensive talk). The card says plainly that no 12.1.5 or 12.1.7 Fire video by a proven player was found, and that Wowhead rates Fire viable but behind Arcane and Frost in M+.
- WoW coaching notes for Arcane Mage in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list with its Spellslinger and Sunfury lists, both MID2 profiles, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and one 12.1 video by Khaelt, the Method guide's author and a top-10 Arcane player on raider.io, transcribed with Whisper (no 12.1.5 or 12.1.7 video with spoken Arcane guidance was found, and the notes say so). The guides print some tier set and talent values that the spell data has since changed (set bonuses, Improved Prismatic Barrier); the notes use the live values and say so. The coach sends them to a coached Arcane Mage and to a key with two specs.
- WoW coaching notes for Augmentation Evoker, a support DPS, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's action list, class module and spell data (its list dates from 19 September; there is no Season 2 Augmentation profile and no Bloodmallet chart, and the simulation plays the spec next to stand-in allies, so Prescience targeting and buff timing against a real group are not simulated and the notes say so), the Wowhead and Method guides, official patch notes and hotfixes, and one 12.1.5 Mythic+ video by SuSuhNo, an Augmentation player in the top 0.15% on raider.io, transcribed with Whisper.
- WoW coaching notes for Havoc Demon Hunter in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list, profiles, spell data), the Wowhead and Method guides, Bloodmallet simulations, official patch notes and hotfixes, and Shadarek's videos, and cover both hero trees.
- WoW coaching notes for Vengeance Demon Hunter, a tank, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list, profile, spell data) for the damage side, the Wowhead and Method guides for the tank side, Bloodmallet trinket simulations, official patch notes and hotfixes, and two videos of Vengeance players transcribed with Whisper. Healing and damage taken are not simulated by anyone: the notes say so.
- WoW coaching notes for Devourer Demon Hunter, a new Midnight caster, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list, profile, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and a video of the Method guide's author transcribed with Whisper, and cover both hero trees (Annihilator is the M+ pick).
- WoW coaching notes for Feral Druid in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list, profile, spell data), the Wowhead, Method and Dreamgrove guides, Bloodmallet trinket and stat simulations, and official patch notes and hotfixes, and cover both hero trees. No video is cited: the two Feral key runs transcribed with Whisper had no spoken commentary, and the notes say so.
- WoW coaching notes for Guardian Druid, a tank, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's action list and spell data (there is no Season 2 Guardian profile and no Bloodmallet chart), the Wowhead and Method guides, the Dreamgrove compendium for principles the later guides repeat, official patch notes and hotfixes, and three videos transcribed with Whisper (one by Method's Guardian author, two at low confidence), and cover both hero trees. Healing and damage taken are not simulated by anyone: the notes say so.
- WoW coaching notes for Devastation Evoker, a caster, in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft's action list and spell data (its list dates from 15 September; there is no Season 2 Devastation profile and no Bloodmallet chart), the Wowhead and Method guides, official patch notes and hotfixes, and one video transcribed with Whisper (by the Wowhead guide's author, recorded on 12.1, so the same voice as that guide), and cover both hero trees. Scalecommander is the M+ pick.
- WoW coaching notes for Beast Mastery Hunter in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list, profile, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and three videos by two of the best Beast Mastery players (transcribed with Whisper). The coach sends them to a coached Beast Mastery Hunter and to a key with two specs.
- WoW coaching notes for Marksmanship Hunter in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list with its dungeon-route lines, profile, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and three videos by two of the best Marksmanship players (transcribed with Whisper; no 12.1.7 video with spoken guidance exists, and the notes say so), and cover both hero trees; Sentinel is the pick. The Wowhead guide and the SimulationCraft list share an author, and the notes say so. The coach sends them to a coached Marksmanship Hunter and to a key with two specs.
- WoW coaching notes for Survival Hunter in Mythic+ (Midnight Season 2, patch 12.1.7). They rest on SimulationCraft (action list with its dungeon-route lines, profile, spell data), the Wowhead and Method guides, Bloodmallet trinket and stat simulations, official patch notes and hotfixes, and one video by a Survival world rank 1 player (a 12.1 launch guide, transcribed with Whisper; no 12.1.5 or 12.1.7 Survival video was found, and the notes say so), and cover both hero trees; Sentinel is the pick. Sources disagree on how strong the spec is in M+ and the notes show both reads. The coach sends them to a coached Survival Hunter and to a key with two specs.

### Changed

- The Unholy Death Knight gear sources now record why parses.gg is allowed: it runs its own open, downloadable log database and does not redistribute Warcraft Logs data.
- WoW coaching notes for Outlaw Rogue, Frost and Unholy Death Knight (with its gear note), Elemental Shaman, Feral and Balance Druid and Arcane Mage: where a current SimulationCraft action list, spell data or Bloodmallet run disagrees with a guide, the card now gives SimulationCraft's value at normal confidence and marks the guide outdated or divergent (the owner's rule that SimulationCraft is the source of truth when current), and the SimulationCraft pins and Bloodmallet runs are refreshed.
- WoW coaching notes for Havoc and Devourer Demon Hunter, Devastation Evoker, Beast Mastery, Marksmanship and Survival Hunter, Fire and Frost Mage, Windwalker Monk, Retribution Paladin, Shadow Priest and Assassination Rogue, and the stat-order claims of Elemental Shaman and Feral Druid: the same SimulationCraft rule, plus a check on stat orders: when two current guides agree against a Bloodmallet fit, their stated reason is quoted and judged, and the guides' order stands where the reason is real and the chart cannot model it (Devourer, Elemental, Windwalker at one target, Retribution, Shadow, Survival, Marksmanship), while the simulation's order wins where there is no reason (Havoc Haste, Windwalker five-target Critical Strike, Feral). SimulationCraft pins moved to the Midnight tip.

## [0.7.1] - 2026-12-25

### Security

- `import-lol` sends the Riot API key only to Riot. `--region` was a free string placed in the host name, so `--region attacker.example/x?` sent the key elsewhere. It now takes one of `americas`, `asia`, `europe` or `sea`.
- `import-lol` reads the key only from `RIOT_API_KEY`. `--api-key` is gone, since a key on the command line shows in the process list and the shell history.
- The League agent and `import-lol-lcu` skip the certificate check of the League client, which serves a self-signed certificate on this PC. The Live Client Data URL must now be a loopback IP (not `localhost`, which a hosts file can point elsewhere) with no user or password, and neither client follows a redirect or goes through a proxy from `HTTPS_PROXY` or `ALL_PROXY`, so no request and no LCU password leaves the PC without a certificate check.

### Fixed

- A tooltip stays on the screen. One near an edge, like a marker late in the timeline, is moved back in by what sticks out, and a hidden tooltip no longer takes room: before, it widened a League match page to 405 px on a 402 px iPhone, which then scrolled sideways.
- The timeline's last axis label ends at its tick when the tick sits at the end of the match, as a 30:00 League game does. Centred, it stuck out of the timeline and could widen a phone page by a pixel.
- League of Legends uses the same short wording as the other games in the timeline legend (Minor, Objective, Major), and its item timings share the list style of the DoW4 build steps.

## [0.7.0] - 2026-12-24

### Added

- League of Legends, by Saussette. A new `lol` game crate parses a match into the typed model. The agent records a running match from the client's Live Client Data API (`127.0.0.1:2999`). Two CLI commands import past matches: `import-lol` from Riot's Match-V5 API (key from `--api-key` or `RIOT_API_KEY`), and `import-lol-lcu` from the local League client's match history, with no key. The knowledge base gets Patch 16.24.1 notes (core mechanics, maps, jungle, a replay rubric and one note per champion), the coach gets League review instructions, and the web UI shows a match's champions, teams and item timings.
- A colour per game. The *Games* page has a row of six swatches for each game (pink, gold, blue, green, red, violet): the choice applies at once to the whole app for that game, so WoW can be gold while Dawn of War IV stays pink, and it survives a reload. It is stored on the server as `accents` in `GET` and `PUT /api/v1/preferences`, a map from a game to an accent, and a game with no entry is pink. A test keeps the text on every palette at 4.5:1 contrast, so a new palette cannot make a button unreadable.

### Changed

- Every game is pink by default. World of Warcraft no longer turns the app gold on its own: the colour comes from the player's choice, not from the game. The Windows app's settings do not offer it, since it is a display preference of the server.

## [0.6.2] - 2026-12-24

### Added

- The WoW notes carry claims from proven players' videos, transcribed with Whisper (#160): BOND and Mac for Elemental Shaman, Vick for Restoration Druid, Kigglypuff for Preservation Evoker, Obli for Frost Death Knight, adept for Balance Druid, each with its source and timestamp. `role-healer.md` holds the advice every healer spec shares, from three yumytv videos.
- Second video pass on the WoW notes (#160), Whisper large-v3 only: yumytv's Season 2 healer walk-through of the eight dungeons (spec-independent advice in the healer notes, mechanics in each dungeon), Kusa for Restoration Druid, Voulk and AutomaticJak on Season 2 healer trinkets, Kig and Youtee for Preservation Evoker, Yoda for Blood Death Knight (a 12.1 guide, the 12.1.5 damage video, the gather review, a tank walk-through of Den of Nalorakk and The Blinding Vale with a new Blood section in both dungeons), AutomaticJak's Restoration Druid guide, and Marcelian&Flame for Frost Death Knight. Obli's 12.1 Frost guide and the October Death Knight podcast were redone with large-v3 (the first pass had used large-v3-turbo after YouTube refused subtitles): every cited timestamp was re-checked and re-anchored.
- The same pass curates the claims it touches against the current patch: the Murder Row, Blinding Vale and Preservation tuning from Blizzard's hotfixes (13 October, 25 August, 22 September), Yoda's own Boiling Point and Blood Boil aggro claims against his newer 12.1.5 video, and the Frost claim on the two-target niche, which the turbo transcript had backwards. Dossier sizes stay under their limits (Blinding Vale 77,851 B of 80,000, Den of Nalorakk 53,766 B of 60,000).

### Changed


- The healer notes go to a healer being coached, not to every key with a healer, since a group always has one (#160). `MatchScope` keeps the local player's role when there is no opponent, as in a WoW group.
- Notes shared by several specs have a typed scope, `Scope::AnyRole` (#160): the healer notes go with a key that has a healer, and the review sends them only to a healer. The Elemental notes hold one claim per fact, so the review dossier of a key stays under its budget.

## [0.6.1] - 2026-12-23

### Added

- The WoW review sends the coach the sections of the notes that matter for the key, not whole files (#172). Each `##` of a WoW doc has a kind (`<!-- kind: priority -->`, see `knowledge/README.md`) and a test refuses a section without one. The coached player's spec gives its role, priority, cooldowns, defensives, interrupts and utility and common mistakes; the others' specs only their interrupts and utility, and only when a cast went through the player's interrupt; the dungeon its timer, interrupts, the sections of the bosses pulled in the log (by encounter id) and the way in for a key logged from its start; any other section only when it names a spell of the findings. Gear and trinkets come with a gap in the loadout. The real Blinding Vale +10 went from 195 KB to 66 KB (notes 192 KB to 59 KB, 4.7 KB of them the loadout's gaps), the Den of Nalorakk +9 from 143 KB to 42 KB. A cited claim must be in a section that was sent.
- The WoW dossier carries the player's loadout against parses.gg's reference (#172): the sample and `thin`, the talent picks that differ in number, and only the gear slots with a missing enchant or gems or a trinket outside the most worn. A parses.gg that cannot be reached leaves it out; the review does not wait on it.
- The server refuses a WoW answer whose priorities are not the costliest mistakes, or not in cost order (#172). A tie may go either way.
- A World of Warcraft key has its own page and list (#154). The page reuses the match page's header, player and timeline: the dungeon in the language shown (the 8 Season 2 dungeons), the key level, the result (timed, depleted or abandoned; French keeps the players' words *time* and *deplete*) with the key's time, the group with each player's class colour and spec, the bosses and the findings on two rows of the timeline, the review's chapters that seek the video, and a note when the log starts in the middle of the key. The list shows the dungeon, level, result, time and date. Each game keeps its own filter and sort while you switch between games. The talents and gear comparison has no route the web UI can call, so the page does not show it yet.
- The WoW review names the three findings that cost the most for the next key, and follows them across keys (#161). Each priority has its moment in the video (a chapter at that second, so the existing seek works), what to do instead, and the note it rests on, a claim of the dungeon's or the spec's doc that the Studio checks word for word. The server refuses an answer that cites a finding the dossier lacks, another moment than the finding's, a doc or a claim that is not in the dossier. The next key of the same player (any dungeon) is checked against the last review's priorities with no model: `Fixed`, `Better` (the cost fell by a third, or fewer occurrences), `Same`, `Worse` (the cost rose by a third) or `Unknown` (a log that opens mid-key, a spell of another dungeon, an ability of another spec). The model is given the verdicts and must copy them. The review keeps its priorities as typed data (`Coaching::wow_priorities`). The anonymized full Den of Nalorakk +9 key joins the fixtures.
- A server-only user chooses their games from the web UI (#177). *Games* in the account menu, next to *Change password* and *Devices*, opens `/account/games`: each game is a checkbox, and saving writes the server's `games` preference, so enabling World of Warcraft shows it in the game switcher. The page can also turn a game off, which the Windows app never does, and needs at least one. A browser session and a device token may both `PUT /api/v1/preferences`, as a test now states. The wizard, the Windows settings and this page use one `GamesPicker`.
- The agent follows the World of Warcraft combat log, cuts it per Mythic+ key and records each key (#156). It reads the newest `WoWCombatLog*.txt` of the `Logs` folder by byte offset, so an evening of 1.7 GB is read once and never held in memory, only the key in progress. A key goes from its header to its `CHALLENGE_MODE_END`, a reconnect inside it included; a key left for another, or when the game closes, is uploaded as abandoned. Raids and the open world are never uploaded. Each key is its own upload, compressed with gzip (`Content-Encoding: gzip` on `POST /api/v1/logs/wow`, about 3 MB for 50 MB), and the recorder starts and stops with it, with `Wow.exe` as the game's process. A real evening with two keys and a raid between them gives two uploads, each one run.
- The server reads World of Warcraft logs at ingest (#156). A log with advanced combat logging off is `422` with the reason, not a server error, and the agent drops a key the server refuses and shows why on its settings page instead of retrying for ever.
- The `wow` crate reads a `WoWCombatLog` into Mythic+ runs (#155): the dungeon, key level and affixes, the group with each player's class and spec, the bosses with their kill times, whether the key was timed, and for the player whose log it is their casts, damage taken by spell and source, deaths with the last 10 seconds before them, interrupts and every aura on them. Everything is read from ids, so a French or any other client works. A key the client reloaded in the middle of is one run, and a log that opens inside a key says so (`log_start`), since the key time comes from the game's own total. A log written with advanced combat logging off is refused with a message saying so. The studio turns a run into a match summary with the dungeon as its map and `class_spec` as each player's role, so the coach picks the dungeon and spec notes. The server reads them at ingest since #156.
- A WoW run has ranked findings (#157), computed from the log with no model: `wow::findings(&run)` lists what went wrong and what it cost, the costliest first, each with its evidence. Deaths (the killing blow, the damage of the last 10 seconds, the defensives whose base cooldown was over; cost: the seconds dead until the next cast plus the key's 5 s penalty), avoidable damage by spell against the dungeon notes' list (cost: that damage over the healing the player received per second, in seconds of a healer's time), casts the notes say to interrupt that went through within range of a ready interrupt (1.5 s each, one global cooldown), major cooldowns held ready through a full cooldown of fighting or cast outside a fight, and time not casting in a fight. Cooldowns are judged by their base values, so a finding never claims an ability was unavailable, and a run whose log opens mid-key claims nothing about what came before it. Each finding is a `finding` marker on the match timeline. The tables (interrupts, defensives and cooldowns of Elemental Shaman, the three Death Knight specs, Balance and Restoration Druid and Preservation Evoker; avoidable and interruptible spell ids of the 8 dungeons) cite SimulationCraft and the notes, and a test fails when an id is not in its dungeon's notes. On the real Blinding Vale key it finds the death at 1:06, caused by Solar Breath, a frontal the notes say to avoid. The parser now also keeps the fights, each hit the player took, the healing they received and the creature casts with their distance to the player.
- The coach has sourced notes for the 8 Season 2 Mythic+ dungeons (#160): bosses, avoidable damage, interrupts with their spell ids and timers. It also has notes on Unholy Death Knight gear: SimulationCraft's best in slot, Wowhead's alternatives and bloodmallet's trinket sims. The dungeon's notes reach the coach when the match is on that dungeon, whoever plays; the gear notes, when a player of the match plays Unholy Death Knight. The MCP tool `get_knowledge` takes an optional `map` next to `roles` for the same choice without a match.
- The coach has sourced Mythic+ notes for five more specs (#160): Blood and Frost Death Knight, Balance and Restoration Druid, Preservation Evoker. Each covers the spec's priority, cooldowns, defensives, utility and gear, with spell ids; SimulationCraft settles the DPS specs, the spec's recognised experts the tank and healers.
- The coach has sourced Mythic+ notes for Elemental Shaman (#160): priority for one target and AoE, cooldowns, defensives, interrupts and utility by dungeon and affix, Farseer and Stormbringer, SimulationCraft's best in slot with Wowhead's alternatives, and Bloodmallet's trinket and stat sims, with spell ids. SimulationCraft's action priority list, profiles and spell data settle it; Wowhead and Method's guides and Blizzard's patch notes add to it.
- The coach can hold a key's own talents and gear against what players of the spec run (#158). The `wow` crate reads the local player's loadout from `COMBATANT_INFO`, the talent picks (node, entry, rank) and the gear (item, level, enchant, temporary enchant, gems) at their latest boss pull, and the MCP tool `compare_loadout(match_id)` compares it with the parses.gg reference for their spec at the key's level: the picks missing from and extra to the most played build, and per slot the most worn item with its share, the player's item, the enchant and gems the player lacks. Every answer carries the reference's `sample`, `bracket`, `cohort` and `thin`. On the Blinding Vale +10 of an Elemental Shaman, against the 518 parses of the band of keys 10 to 19, the build shares 76 picks of the most played build's 79, the gear has no enchant and no gem, and Flametongue is on the main hand. A key stored by an earlier version has no loadout until the server re-parses it at its next start. The dossier of a review does not carry the comparison yet. `get_reference_build` now says its `cohort`.

### Changed

- The app names a game's item from one place, the game registry (#154). *Matches* in the navigation is *Replays*. Dawn of War IV says *match* (fr *match*, was *partie*) and World of Warcraft says *key* (fr *clé*): the list, the empty states, the pin button, the not-found page, the timeline, the coaching request and the Windows tray read it from `games.ts`. A test fails when a dictionary string says match or partie, so it cannot drift back. Code, routes, the API and MCP keep `match` until #178.
- `Game::parse_log` takes the log's bytes and returns a `LogError` (#156), so each game reads its own encoding and a parser can refuse a log with a message. It was a `&str` and a `serde_json::Error`, and gave nothing for World of Warcraft.

## [0.6.0] - 2026-12-22

### Added

- The coach has sourced notes for Unholy Death Knight in Mythic+ (#160): 102 claims, each tagged with how well it is backed and by which source. The sources are Wowhead and Method's guides by Taeznak, SimulationCraft's Death Knight module, Blizzard's patch notes, Bicepspump's videos and a podcast with Waalpen. A claim whose newest source predates patch 12.1.7 says so (`P12.1`). The notes reach the coach when a player of the match plays Unholy Death Knight.
- Enabled games (#153). The Windows app's first-run wizard starts with *Your games*, one checkbox per game with at least one required, then asks for the log of each: `Player.log` for Dawn of War IV, the `Logs` folder for World of Warcraft, filled in when it is in its default place. The settings page enables or disables a game on this PC, and a game turned off keeps its matches. Only an enabled game has a log watcher, and enabling one from the settings starts its watcher without restarting the app. The server keeps the games the UI shows in its preferences (`games` in `GET` and `PUT /api/v1/preferences`, `["dow4"]` until set): this PC adds its games to them and never removes one, since another PC may play it. The match list shows its game filter only when the server shows more than one game.
- The coach can look up what players of a World of Warcraft spec run in Mythic+ (#158). The MCP tool `get_reference_build(spec, keystone_level)` reads the open parses.gg API and returns the most played talent builds (with their import string) and the most worn gear per slot, from the newest season's bracket that holds the key level, or the nearest. Every answer carries its `sample` and `bracket`, and says `thin` under 20 parses so the coach does not call a few players the meta. A spec parses.gg knows nothing about answers `no_data`, not an error. On 22 December 2026 Unholy Death Knight had 234 parses in the band of keys 10 to 19, 52 in the band of 2 to 9 and 1 at 20 and above. Answers are kept 6 hours, within parses.gg's 20 requests a second. Comparing with the player's own loadout waits for the combat log parser.

- Game switcher (#154). With two or more enabled games, the header has a game selector, and the whole app follows it: the match list, its record, and the accent (pink for Dawn of War IV, gold for World of Warcraft). The game is in the address (`?game=wow`), so a reload or a shared link keeps it, and the top bar's links carry it. A match page shows its own game, and the selector leads to the other game's list. With one enabled game nothing changes. A per-game registry (`ui/src/games.ts`) says which panels a game's match page shows. World of Warcraft has the shared ones until its parser lands.

### Changed

- Space Marine build milestones name their building (#167): `bdg_spm_production1` is the Chapel Barracks, `production2` the Armoury and `production3` the Sanctum, whatever order they are built in. The match summary carries `chapel_barracks`, `armoury` and `sanctum` in place of `production1` to `production3`, and the match page shows Chapel Barracks, Armoury and Sanctum (Chapelle-caserne, Arsenal and Sanctum in French, the game's own French names). Other factions keep the raw stem. The knowledge base lists the log ids of these buildings and of the Vanguard and Heavy Armour attachments, so the coach no longer reads the Armoury as a second barracks. The server re-parses stored matches when it starts, so older matches pick up the names with the update.
- The match list's own game filter is gone: the header's switcher is the one place that picks the game, so there is no "All games" list any more.
- The Windows app's settings file lists `games`, each with its log, in place of `player_log`. A file from an earlier version loads as Dawn of War IV alone, with its old path.

### Fixed

- On a phone, the match page no longer runs off the screen when the map is named by its scenario id (`HIGHLANDS_PRISMSITE_DOMINATION_3V3`): the header column shrinks to the card and the map name breaks after each `_` (#166).

## [0.5.5] - 2026-12-21

### Changed

- A team-game review only receives the team notes about the factions in the match. `team-games.md` files each faction-specific note under a `###` heading naming the factions it needs (`### Space Marines and Necrons`), and that section is left out unless all of them are in the match. In the reference 2v2 (Space Marines and Necrons on both sides), this drops 23 KB of team notes. The size cap for that review goes from 301 KB to 335 KB: the new notes still take it to 330 KB.

- Team games notes (`team-games.md`) add what four more videos say about playing as a pair: KillerPigeon's and AlphaReplay's 2v2s of 9 December (P0), a Bikerushownz stream of 17 December and Turin's 21 December Faction Wars lobbies, which are custom 3v3 and 2v3 games, not 2v2 and not ranked, and are labelled so. 95 claims across the seven sections and four sources in `mirrors-and-teams.toml`. Ranked resource sharing stays undocumented; the videos give players' readings only.

## [0.5.4] - 2026-12-21

### Added

- A frame of the match video above each review diagram (#141). A tactical diagram has `at_s`, the match second it depicts: required of the server's own review, which refuses one outside the fight it was shown, 5 s of margin each side, and optional elsewhere. `GET /api/v1/matches/{game}/{id}/frame?t=` returns the full screen at that second as a JPEG, at most 1280 px wide, kept on disk in a bounded cache. The match page shows it above the diagram with its time, and a tap plays the video from there. Without a recording or a frame, the diagram stands alone.

### Changed

- The notes sent with a review follow the match's sides (#140). Measured on the 2v2 of match 6b2580c16b1d865f5e952074 (local Space Marines with a Necron ally against Necrons and Space Marines): the notes go from 421,334 to 300,254 bytes of text, and the dossier of the first pass, notes included, from 430,927 to 309,206 bytes of JSON. Build-order docs keep only their `## Against` sections for the opponents' factions (-90,465 bytes), matchup docs keep only the local faction against each opposing faction, so the Necron mirror of the two allies' side is gone (-19,246), and the patch notes lose the sections of factions not in the match and those of Patch 1, the hotfixes and earlier updates (-11,369). `get_knowledge` with a `match_id` gives the same notes as the review. Without a known local player, or without opponents, nothing is cut.

## [0.5.3] - 2026-12-21

### Changed

- Review polish after review 15 (#139). Times: the dossier now gives every time as `m:ss` next to its seconds (`start` and `end` of a fight and a banking window, `t` of a timeline step, a bank sample, a tier or a milestone, `duration`), and the instructions ask for `m:ss` in prose. A review whose summary, chapter titles and notes, annotation labels or diagram titles, labels and notes write decimal seconds (`816,1875 s`) or seconds above 59 (`100 s`) is refused with the place and the text, and gets the usual one retry. The second pass no longer prints seconds beside a frame's time.
- Voice: the instructions say a French review uses *tu* throughout and writes game terms in the review's language (*Maître de compagnie*). A French review that says *vous*, *vos* or *votre* is refused and retried the same way.
- A tactical diagram is drawn on the part of the map it uses: the box of its zones, groups and arrows, a margin, at least 30 % of the map, as a square. A small map beside the legend shows which part that is. Labels, strokes and discs keep their size on screen, so text stays at the 12 px small size on a phone instead of shrinking with the map.
- Zone labels are placed before group labels, so a group label gives way to a zone's, and no label sits on a group's disc. The three arrow kinds differ at a glance, on the map and in the legend: a move is thin with a small head, a retreat is dashed, an attack is thick with a large head. The French legend says *Toi*, not *Vous*.

## [0.5.2] - 2026-12-21

### Changed

- DoW4 build-order references now carry what strong players say about their builds, from 15 transcribed videos (SargeGG, Turin, BlueInferno, Anthonyontv, Costin, ZenOvermind and Patch 2 analyses): why a path wins or loses, the building timings the replay logs do not show, and Patch 2 openings. Where a pro disagrees with the replay counts, both are written.

## [0.5.1] - 2026-12-21

### Changed

- Each version now also gets a GitHub Release on this repository, with its notes and a link to the downloads, instead of a bare tag.
- The review's second pass no longer resends the matchup notes. It sends the reviewer instructions, the dossier without `knowledge`, the first answer, the colour legend and the frames. Review 12 used 163,545 prompt tokens because the second call replayed the whole first conversation, notes included. The first pass and its retry still carry the notes. (#134)
- Review diagrams are typed data, not free SVG (#133). A diagram has zones, groups (you, ally, enemy), arrows (move, retreat, attack) and notes on a 0 to 100 map grid. The Studio draws it itself, in its own colours and the player's minimap colours when set, with labels placed so they never cross an arrow, each other or the frame, and a generated legend. The server review can only write this type, and its second answer is refused without one. `save_coaching` accepts it with `kind: "tactical"`; SVG diagrams, old and new (`kind: "svg"`), stay readable.

## [0.5.0] - 2026-12-21

### Added

- Optional global disk quota across games (`GET` and `PUT /api/v1/storage/global`). Over it, the worker thins recordings of all games, oldest upload first, with the same guarantees as a game's quota: no pinned span is thinned and no match log is deleted. The Storage tab has an *All games* block for it.
- Bytes saved per game in the Storage tab: uploaded, kept now, saved and the share saved. `GET /api/v1/storage` gives `uploaded_bytes` and `recordings_bytes` for each game.
- A re-encoded recording is decoded in full before it replaces its input, for Compressed and Thinned. A decode error fails the step, keeps the previous file and shows FFmpeg's last error line. Cut is not decoded, since it copies the streams and a retry cannot fix an error in the source.
- A recording of a single match is cut down to the match, with 30 s on each side, when the agent sent its offset. Without an offset the recording stays whole, since an unknown offset is stored as 0 and could cut real footage. Recordings already stored count as unknown.
- DoW4 build-order references, one doc per faction with a section per opponent: the standard opening, the tech paths actually played with their record, reference timings (median, range, games) and what to check in a replay. Built from the Patch 2 replays, with pros' reasons cited from the matchup notes.

### Changed

- DoW4 matchup and team notes are recounted on 178 Patch 2 replays (was 137), and claims the new games contradict are rewritten. They also add 12 long streams: Singletrack, Turin, The Salty Scarab, Anthonyontv (rank 1 Mechanicus), Hupsaiya, uThermal.

## [0.4.3] - 2026-12-20

### Fixed

- The review gives the model 64,000 tokens and 15 minutes per call: reasoning over 4 minimap frames needs more than 16,000. The ceiling only caps a runaway answer; the model is billed for what it writes.

## [0.4.2] - 2026-12-20

### Fixed

- The review reads the answer of reasoning models such as Mistral 5 Flash, which send their thinking and their text as a list of parts, and gives them 16,000 tokens, since their reasoning counts in the same budget.

## [0.4.1] - 2026-12-20

### Added

- MCP tools `start_review` and `review_status`. An assistant connected with a device token can ask the server to review a match with the player's review model, then poll the status and read the saved review with `get_match`, instead of reviewing it itself with 2 to 10 million tokens and no guaranteed verdict or diagram. The HTTP route to start an analysis stays signed-in-only, and so does setting the review model.

### Changed

- The error for a review with no model set is now `no review model is configured: the player sets one in the Studio settings`, over HTTP too.

## [0.4.0] - 2026-12-19

### Changed

- Match reviews are run by the server: one call to the configured model with a compact dossier of the match, and a second one with 4 minimap frames of the turning-point fight only when the model asks for it. The answer is checked, retried once if refused, and the analysis shows the tokens it used. The agent setting becomes the review model: an OpenAI-compatible API that accepts images.

- DoW4 matchup and team notes: 13 more commentated games and guides (Singletrack, Turin, N7 SHARK, KroLuWar, WintergamingTV, Iron Initiative on the Patch 2 Orks, and four 2v2 and 3v3 games), mostly for Space Marines against Necrons and Mechanicus, the Ork matchups and team games.

## [0.3.9] - 2026-12-19

### Added

- DoW4 matchup notes for all ten faction pairings, mirrors included, and a team-games note. The coach gets a matchup note only when both factions are in the match, and the team note only with more than two players. Each note is built from Patch 2 replays (timed build orders, and results where the replay site knows them), VortiX's matchup pages and transcripts of strong players' videos.
- The matchup and team notes now give strong players' reasons, from 24 more commentated games and guides: why they open the way they do, which unit answers which, the mistakes they name, and what they disagree on.
- Team colours for the coach. In the minimap calibration the player types once the six hex codes the game fixes for every format (their own, two allies', three enemies'), or picks them. `get_frames` then starts a minimap answer with a legend block saying which colour is which side, for the colours the match's format needs (1v1, 2v2, 3v3), so the coach can name the sides of a fight. `PUT /api/v1/preferences` carries them as `minimap_colours`.

## [0.3.8] - 2026-12-19

### Added

- Minimap calibration. The match page has a *Calibrate the minimap* control: the player frames the game's minimap over their own video, and `get_frames` crops that box instead of the fixed square measured at the Medium HUD Scale. It fits other HUD Scales and ultrawide screens. `PUT /api/v1/preferences` carries it as `minimap`, a full replace, so a client that changes the language sends the box back.

### Changed

- `get_frames` returns the minimap by default, about five times cheaper than the whole screen and showing both armies. `view: "screen"` gives the old frame. The review method opens the video only for the fight that turned the match, and only when the telemetry cannot explain it, then requires a diagram of that fight.

## [0.3.7] - 2026-12-19

### Added

- MCP tool `get_frames`: still frames of a match's video at up to 6 match seconds, so the coach can see positions and army compositions during a fight instead of judging from telemetry alone. The review method now asks the coach to open the fight that turned the match on video, say whether it was winnable, and draw what to do instead.

## [0.3.6] - 2026-12-19

### Changed

- DoW4 coaching notes rebuilt from 120 traced sources. Each claim states its evidence level, confidence, sources (with video timestamps) and whether it predates Patch 2; a test rejects untraced claims. Adds unit tables per faction, the map pool and a review method for the coach.

## [0.3.5] - 2026-12-18

### Changed

- Updated DoW4 coaching knowledge metadata and faction notes to Patch 2 (`v1.0.8`, build `27447005`): Walkers buff, full Orks rebalance, and Necron 4p map Dominion fix.

### Fixed

- Windows app, all-in-one mode: saving anything from the window (starting record, settings, pins) no longer fails with *cross-site request refused*. The window's requests now reach the built-in server without the WebView's `Origin`, which never matched the server's address.

## [0.3.4] - 2026-12-18

### Added

- Starting career record (*Starting record* / *Bilan de départ*) in the match list stats card to set in-game wins and losses, automatically updated as new matches arrive. The record is stored on the server, so every browser and the Windows app share it.
- Antigravity setup tab in the *AI assistant* MCP page (`~/.gemini/config/mcp_config.json`).
- *Analyse with the agent* on the match page. The server sends one request to an OpenAI-compatible agent set up on the *AI assistant* page (address, model, optional token that no route returns), and the agent reads the match and saves its review over MCP. The Studio still runs no model. Only a signed-in person can set the agent or start an analysis, a device token gets `403`.

### Fixed

- Windows app: `ffmpeg` and `ffprobe` no longer flash console windows while cutting or compressing recordings (`CREATE_NO_WINDOW`).
- DoW4: a match your team surrendered shows as a loss. The game still writes `win` in its result after your team surrenders; the parser now reads the `surrendered teams` line instead. The server parses every stored log again at start-up, so matches already uploaded are corrected too.

## [0.3.3] - 2026-12-18

### Added

- An *AI assistant* tab, from the top bar on the server and in the Windows app: the MCP address, a button that creates a device token for the assistant, and the setup for Claude Desktop, Claude Code and other MCP clients, ready to copy. The device list shows which token an assistant uses.
- CI fails when a top bar link and the title of its page name the place differently.

### Changed

- Storage settings read as a timeline without repeated words: *Whole video for* 7 days, *Then keep* all fights but skirmishes, *Until* 90 days, *After that* pinned moments only. The quota shows under the usage, and the next pass heading says what it frees, instead of a figure repeating each field. Selects line up with the inputs beside them.
- CI also fails when a label or hint repeats on a screen, or when fields side by side do not line up.
- The web UI fits a phone, in portrait and landscape, and a portrait tablet. Under 56rem the top bar keeps the logo, the pages and the account avatar; the match list turns into one card per match, sortable by date, duration and fights; the match header stacks the teams under the map; forms take the full width. On a touch screen every control is at least 44 px, and the keyboard shortcuts are hidden.
- CI opens every page at the sizes of the iPhone 18 Pro (402 px) and Pro Max (440 px) in WebKit, Safari's engine, in portrait and landscape with the height Safari's bars leave and the width the notch leaves, then at 768 and 1440 px in Chromium, in English and French, and fails when a page scrolls sideways, a control is smaller than a fingertip on a touch screen, two controls on one screen share a name or a destination, two texts draw over each other, or bars pinned to the screen take more than a quarter of the visible height.
- Lint and tests refuse a hand-drawn button or input outside the primitives, an inline style other than a position, an address outside `ui/src/paths.ts`, a media query other than the phone width, a touch screen or reduced motion, a spacing value off the spacing scale, a fixed size wider than an iPhone 18 Pro, a stylesheet with an unbalanced brace, a `vh` unit (it runs under Safari's bars: use `svh` or `dvh`), and `viewport-fit=cover` without the safe areas.

## [0.3.2] - 2026-12-18

### Added

- Retention: after 7 days a recording is thinned to its medium and high fights and its pins, after 90 days to its pins only, and dropped when nothing is left. Each removed fight keeps one frame. The delays, the fights kept and a disk quota per game are user settings. See [docs/media.md](docs/media.md#retention).
- Pins: the match page pins the whole match from its header, or the fight under the playhead from the timeline. Pinned spans are never thinned nor deleted. `POST` and `DELETE /api/v1/matches/{game}/{id}/pins`.
- A *Storage* page per game, in the browser and the Windows app: usage, quota, the retention settings and what the next pass will free (`GET /api/v1/storage`, `PUT /api/v1/storage/{game}`).
- A *Media* page on the server, with three tabs. *Receptions*: each upload in progress and those of the last 7 days, with the device that sends it, bytes received, rate, last chunk, and a stalled flag after 2 minutes without a chunk. *Processing*: the step the media worker runs with FFmpeg's progress, the steps waiting, the failed ones, and whether it waits for the game in all-in-one mode. *Storage*: the settings above, moved here; `/storage` leads to it. `GET /api/v1/media/receptions`, `GET /api/v1/media/processing`.
- Windows app: an *Uploads* page lists every queued recording with its match, file, size, state, bytes sent, rate and time left. It pauses and resumes all uploads, retries a failed one at once, and removes one after asking. The video file stays on the PC. The tray menu and tooltip say what uploads, as in "Envoi 2/2 — 12,2 / 13,3 Go — 4 min", in the window's language, and name what failed with a link to where it shows. Not run on Windows.
- Over a game's quota, the worker thins then removes its oldest unpinned recordings first. It never deletes a pinned span nor a match log.
- In all-in-one mode the media worker waits while the game runs.
- Attach a video to a match after the fact. In the Windows app, a match without video has *Attach a video*: the picked MP4 goes through the same queue as a recording and uploads once the game is closed. A match with a video has *Replace the video*. `POST /api/v1/matches/{game}/{id}/media` refuses a second video unless the request replaces it.
- When NVIDIA App's recording is not found after 2 minutes, the agent looks for an MP4 covering the match in the Videos folder and the folder NVIDIA App is set to, with their subfolders. The match page offers it, and uploads it only if the user attaches it. The settings warn under the gallery folder and name the folder searched.

### Changed

- The DoW4 coaching knowledge covers Patch 2 (build 27447005): Walkers buff and the Orks rebalance. Thanks saussette.
- A recording's `match_start_offset_s` now comes from the file: its last write is its end, its MP4 header gives its length, and the log gives the match start. It was always 0.

### Fixed

- One recording per match. A PvP match that logs no result (left, rematch, crash) now ends when the next PvP match appears in the log: the agent stops its recording, queues it, and records the next match. Before, one recording could run across several matches and was filed under the first one only. A result for a match the agent never started is logged as a warning with both match ids.
- The agent finds NVIDIA App recordings in nested folders. It searches the gallery and its subfolders three levels down, so a gallery set to `Videos` finds `Videos\NVIDIA\DawnOfWar4\`. The search for a lost recording goes as deep.
- One video for several matches. *Attach a video* accepts the same file for each match it covers, each with its own offset. The file uploads once, and the server cuts each match out of it, 30 s before its start to 30 s after its end. Before, the second match silently got nothing.
- Windows app: with `REPLAY_STUDIO_TOKEN` set on the PC, *Connect* created a device token the app never sent, and the server kept refusing it. The settings and the refused-token message now say the variable is in use and how to remove it. *Connect* creates nothing while it is set.
- Windows app: an upload no longer blocks the app. Saving the settings, pausing recording, quitting or updating used to wait for the whole recording upload, hours for a 13 GB file, while the window answered "Replay Studio is not set up yet". The upload now stops after the chunk in flight and resumes from the server's offset at the next start, and the window keeps its server during a restart. Tested on Linux only, not run on Windows.
- Windows app: when the tray says something failed, the settings page now says what (match log upload, recorder or recording upload) and the error. `DesktopState` carries `failures`, refreshed every 5 s.
- Connecting a PC again replaces its device token on the server instead of adding a device. `POST /api/v1/auth/devices` takes `replaces`, the previous token.
- DoW4: tier timings only for Necrons, the faction that has tiers. Space Marines, Orks and Adeptus Mechanicus get their build milestones instead: the first production or research building of each kind, in build order. A Space Marine `production3` built before `production2` no longer reads as tier 3. The match page shows *Tiers* or *Build milestones* (*Étapes de build*), and the MCP summary carries the same `progression`. Orks and Adeptus Mechanicus tiers wait on [#84](https://github.com/LordD9/replay-studio/issues/84).

## [0.3.1] - 2026-12-17

### Added

- Accounts on the server: the web UI logs in with a username and password, machines use one device token each (`rs_...`), created and revoked through the API. Sessions last 30 days while used. Failed logins are limited to 5 per username and per IP in 15 minutes. See [docs/api.md](docs/api.md#accounts-and-devices).
- `replay-studio reset-password --data-dir <dir> <username>` prints a new password, for example through `docker compose exec`.
- The Windows app can pair with a home server from a username, a password and a device name (`/desktop/pair`), and keeps the device token in Windows Credential Manager. The wizard and the settings ask for them and press *Connect*; the token field moved under *Advanced*.
- Web UI screens for accounts: first-run setup of the admin with the server token and a password strength hint, login that says how long to wait after too many attempts and sends back to the page asked for, change password, and a device list to add a token (shown once, with a copy button) or revoke one. The header has an account menu with these pages, the language and log out.
- The UI speaks English and French. It follows the browser or OS language on first launch; the header and the desktop settings switch it.
- Match page: a scoreboard with both teams face to face, and the coaching in a side panel next to the video from 1200 px wide.
- Match list: a strip with wins and losses, win rate, average duration and most played faction.
- Every view has a loading skeleton, an empty state and an error state.
- The server keeps the player's UI language (`GET`/`PUT /api/v1/preferences`), and coaching agents get it from `get_knowledge` so they write their review in it.
- Match list: sort by date, duration or fights, filter by result. Both stay in the link.
- Match page: a match with no review gives a request to copy for the coaching agent. A video that cannot play says so, with *Try again*. Keyboard shortcuts sit in a disclosure under the video.
- The login page says when the session ended, and keeps the password reset command, with its Docker form, behind *Need help?*.
- UI tests render every page in English and French and check one primary button, no serious or critical axe violation, and French typography on the rendered text.
- Releases ship the Windows app: the installer `replay-studio-setup-<version>-x64.exe` with a detached ed25519 signature, and `replay-studio-desktop-<version>-x86_64-pc-windows-msvc.zip` that the installed app updates itself from, without admin rights.

### Changed

- The web UI no longer asks for a token nor keeps one in the browser: it logs in, and videos play with the session cookie, without `?token=` in their URL.
- `REPLAY_STUDIO_TOKEN` is now a bootstrap token: it guards `/api` and `/mcp` until the admin account is created with it, then opens nothing. Upgrading an existing server: create the admin once with the old token (`POST /api/v1/auth/setup`), then give each agent and MCP client a device token with `--token`.
- The server starts on a network address once an account exists, even without `REPLAY_STUDIO_TOKEN`.
- `serve` logs to stderr through `tracing`.
- New look: dark esports dashboard with a pink and violet accent, faction colours and icons, monospace figures for timers and dates. Fonts are bundled, nothing is fetched from the internet.
- Diagrams of a coaching review are drawn on a dark grid; `save_coaching` asks for a transparent background.
- Licensed under PolyForm Noncommercial 1.0.0: free for noncommercial use, commercial use needs an agreement.
- The original Node version (`legacy/`) is removed; it stays in the git history.
- CI checks pull requests and `main` on Linux and Windows. macOS is only built for numbered releases.
- UX pass over every screen, listed in [docs/design/ux-audit.md](docs/design/ux-audit.md): a coloured card stripe marks a status only, disabled buttons look disabled, empty and error states have a button, the timeline labels its rows and keeps colour for chapters, teams mirror each other, a revoked device carries a badge, and the Windows app shows a connected PC as connected.
- The updater installs the latest full release only. Before, a pre-release newer than it could be installed in its place.

## [0.3.0] - 2026-12-16

Rewrite in Rust as one binary for Windows, Linux and macOS, with a Docker server for home servers.

### Added

- Split setup: an agent on the gaming PC uploads to a server in Docker, which stores the matches and serves the MCP tools. The all-in-one setup stays (#10, #14).
- Server API and Docker image, bearer token, refuses to listen on the network without a token (#10).
- The server keeps every raw log and re-parses them all after a parser fix, so old matches benefit from it (#3).
- Resumable recording upload with a SHA-256 check (#11).
- Upload queue on the gaming PC: waits for the game to close, pauses when it starts again, survives restarts, deletes the local copy once the server has it (#14).
- Coaching history: every review of a match is kept (#13).
- The agent starts and stops NVIDIA App recordings and picks the finished video from the gallery folder. It finds NVIDIA App on a fallback port through its discovery file.
- `get_knowledge` returns only the notes for the match's factions instead of the whole base (#12).
- `replay-studio parse <Player.log>` prints the matches as JSON.
- Web UI in React, built into the binary so the all-in-one app and the Docker server serve the same one: match list, match page with fight timeline and saved reviews. Its API types are generated from the Rust types, and CI fails if they drift (#19).
- Media pipeline on the server: once a recording is uploaded, it is remuxed to MP4 (Cut), then re-encoded to AV1 (SVT-AV1, preset 8, CRF 35) at 30 fps and 1080p at most, with Opus audio (Compressed). A recording that is already AV1 at 30 fps and 12 Mbit/s at most is only remuxed, never re-encoded. The match lists the codec, frame rate, bit rate, width and height of each recording. Each step checks its output with ffprobe before it deletes its input. Without FFmpeg the recording stays raw and playable, and the match says why (#5).
- `GET /api/v1/media/{sha256}/content` streams a recording with HTTP Range support. It also takes the token as `?token=`, so a `<video>` tag can play it (#5).
- The match answer lists its recordings with their state, size, duration and `match_start_offset_s` (#5).
- The Docker image ships a static FFmpeg (#5).
- Video player on the match page. It plays the most processed recording and says when processing is still running or stopped. The timeline shows the playhead and the coaching chapters, and a click on a fight or a chapter seeks to it. The drawings of a chapter show over the video while it plays. Keys: space, left and right arrows, N and P.
- `replay-studio agent --server <url>` watches `Player.log`, records each PvP match with NVIDIA App, uploads the log when the match ends and the video once the game is closed. A recorder failure never blocks the log. A log overwritten by a game restart is detected.
- `replay-studio run` serves on `127.0.0.1:17420` and runs the agent in the same process: the one command for a single player.
- `replay-studio send <Player.log> --server <url>` uploads one log by hand.
- Windows app (`replay-studio-desktop`, Tauri 2) for gaming PCs, in all-in-one or home server mode. A first-run wizard asks where the matches live and tests the server connection, checks NVIDIA App, finds the game log and turns on launch at login. The window shows the same UI, its API calls go through the app, which adds the token, so the token stays in Windows Credential Manager and out of the page. The app lives in the tray with the agent's state and a pause for recording. It installs per user without admin rights. CI builds the installer, releases do not ship it yet.
- The agent logs to the terminal and to a daily file, the last 7 kept.
- `run` and `agent` update themselves from the releases of the public `LordD9/replay-studio-releases`, with no token, at start-up and every 6 hours, only while the game is closed and no log waits for upload, then restart. `replay-studio update` does it now. They refuse an older version and any archive whose zipsign signature does not match the key built into the binary. Off with `--no-auto-update` or `REPLAY_STUDIO_AUTO_UPDATE=0`, other source with `REPLAY_STUDIO_UPDATE_REPO`.
- Release workflow on a `v*` tag: signed archives for Windows, Linux and macOS with their SHA-256 and the CHANGELOG section, published on the public `LordD9/replay-studio-releases` with the public Docker image `ghcr.io/lordd9/replay-studio`. No personal token: a deploy key pushes to that repository, which publishes with its own workflow token (see docs/release.md). CI lints the workflows with actionlint.

### Changed

- The server's data folder has one folder per game, `games/<game id>/`, with its raw logs and media. A folder from an earlier build is moved into it at the first start.
- `Player.log` parser, fight detection and KPIs ported from `telemetry.mjs` with the same thresholds, now covered by tests (#1 tracks validation on real logs, #2 the threshold tuning).
- Coaching format: one variant per drawing (`arrow`, `circle`, `rect`, `label`) with a frame position, checked against the match duration and the frame bounds before saving. Replaces the optional fields of `present_coaching` (#13).
- The `radius` of a circle drawing is in percent of the frame width.
- Diagrams are shown as images, so an SVG from an agent can never run a script (#13).
- MCP over HTTP with a token instead of a local stdio process, so an agent on another machine can coach (#10).
- Recording backend: NVIDIA App overlay through its MCP server, as in 2.0, behind an interface that will also take OBS (#16).
- Knowledge base files renamed by topic and compiled into the binary; a test keeps the files and the registry in sync (#12).
- `compose.yaml` pulls `ghcr.io/lordd9/replay-studio:latest` and opts in to Watchtower. `compose.build.yaml` builds from the checkout instead.

### Not ported yet

- Video player with drawings over the video.
- Log watcher and automatic PvP recording on the gaming PC.
- Frame and clip extraction with FFmpeg, victory and defeat detection by OCR.
- One-click "Pack Gemini / ChatGPT" export and AI answer import.
- Installers and desktop shortcuts.

### Fixed

- The Docker image did not start (`GLIBC_2.38 not found`): the builder now matches the Debian 12 runtime, and CI starts the image and calls `/healthz`.

- Tier 2 and tier 3 timings were never found: real logs name buildings with a variant suffix (`bdg_spm_production3_s1`). The parser is now tested on a real Patch 1 match (#1).

- Docker image build after adding a crate (#15).

### Docs

- Media lifecycle: cut, compress and thin after the match, retention and per-game quotas as settings (#4, #6, #7, #8).
- README for players and self-hosters, API reference, this changelog (#17).

## Node 2.0 - 2026-12-15

Original Node version. Windows, Linux (Proton) and macOS.

### Added

- Match history in the style of League of Legends, from the official JSON telemetry of `Player.log`.
- Automatic fight detection, HUD boards and a video player with annotated chapters.
- Local MCP server for Claude Desktop, Cursor, Windsurf, Goose and Gemini CLI, and a side panel for Antigravity. Tools include `present_coaching`, `list_replays`, `analyze_replay_local` and `extract_frame_or_clip`.
- "Pack Gemini / ChatGPT": one click exports HUD boards, the clips of the three biggest fights and a full prompt, then imports the AI answer as chapters, arrows and a tactical diagram.
- Windows auto-record of PvP matches through the NVIDIA overlay, and archiving of each match's `Player.log` block before the game overwrites it.
- Victory and defeat detection by OCR on Windows.
- One-click installers for Windows and Linux/macOS, with a desktop shortcut.

### Changed

- Knowledge base rebuilt for Patch 1 (build `27288060`) in 8 modules: patches, core mechanics, replay rubric, Necron playbook, Space Marines, Orks, Adeptus Mechanicus, sources and audit. Fixes 14 errors of the first base, including the missing Patch 1 and the 2v2/3v3 economy.

## Node 1.0 - 2026-12-10

First version, with a knowledge base frozen on hotfix 1.0.5/1.0.6.

[Unreleased]: https://github.com/LordD9/replay-studio/compare/v0.3.3...HEAD
[0.3.3]: https://github.com/LordD9/replay-studio/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/LordD9/replay-studio/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/LordD9/replay-studio/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/LordD9/replay-studio/compare/e2d461d...v0.3.0
