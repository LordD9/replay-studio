---
patch: "12.1.7"
season: "Midnight Season 2"
specs: [death_knight_unholy]
topics: [mythic-plus, rotation, cooldowns, defensives, interrupts, utility, hero-talents, mistakes]
---

# Unholy Death Knight in Mythic+

Retail patch 12.1.7, Midnight Season 2. Most advice comes from Taeznak, who writes the Wowhead and Method guides and maintains the SimulationCraft Death Knight module. Those guides and the SimulationCraft rotation list are one voice, not several. Bicepspump is the independent second voice, from 12.1 videos. Tag `P12.1` marks a claim whose newest source predates 12.1.7. Where a guide and the SimulationCraft list disagree, the list's value is written at normal confidence and the guide is marked divergent or outdated; other disagreements are written as both values at low confidence.

## Patch and season
<!-- kind: patch -->

- Patch 12.1.7 (Echoes of the Worldcore) is the live retail patch; Blizzard's hotfix post of 21 December 2026 is filed under it. [L1 high | wow-12-1-7-notes, wow-hotfixes-2026-12-21]
- Midnight Season 2 is the current Mythic+ season. The 12.1.5 update added its mid-season refresh and Keystone Mythic. [L1 high P12.1.5 | wow-12-1-5-live]
- Patch 12.1 (Season 2) changed Unholy to cut summon density, which is why Army of the Dead, Soul Reaper and Lord of the Dead work differently from Season 1. [L1 high P12.1 | wow-12-1-notes]
- Method dates its Unholy guide 2 December for 12.1.7, Wowhead's M+ page was updated 17 December without naming a patch, and SimulationCraft's Death Knight spell data comes from the live build 12.1.7.71586. [L3 med | method-unholy-intro, wowhead-unholy-mplus, simc-dk-spelldata]

## What the spec does in M+
<!-- kind: role -->

- Unholy is a two-handed plate melee DPS built on plagues and undead pets, with a very bursty profile in single target and AoE. [L3 high | wowhead-unholy-overview, wowhead-unholy-rotation]
- Dark Transformation (45-second cooldown) and Army of the Dead (90-second cooldown) set the burst windows. San'layn plays around the 45-second cycle, Rider around the 90-second one. [L3 high | wowhead-unholy-overview, method-unholy-playstyle, simc-dk-spelldata]
- AoE comes from the same abilities as single target: Epidemic replaces Death Coil, Outnumber lets Lesser Ghouls cast Sweeping Claws during Dark Transformation, and Menacing Magus makes the Magi cleave. [L3 high | wowhead-unholy-mplus, wowhead-unholy-rotation, method-unholy-talents]
- Strengths in M+: solid burst AoE, and strong priority damage on new adds. [L3 high | wowhead-unholy-mplus]
- Weaknesses in M+: slower ramp, so weaker on small pulls; little priority damage; and the Season 2 builds favour high keys, so Unholy does worse at low key levels. [L3 high | wowhead-unholy-mplus]
- Wowhead rates the group utility as broad: Death Grip, slows, blinds, Anti-Magic Zone and a battle resurrection, with an answer to most situations. [L3 high | wowhead-unholy-mplus]
- Wowhead says San'layn's self-healing makes the spec nearly impossible to kill. [L3 med | wowhead-unholy-overview]
- In early Season 2 (October podcast), a panelist who mainly plays M+ said Unholy feels amazing in M+ when its timings line up and very meh when they do not, and answered yes when asked whether it is S tier in M+. [L3 med P12.1 | dk-state-podcast-2026-10@8:47]

## Resources and core loop
<!-- kind: core_loop -->

- Six runes recharge in about 10 seconds each (shorter with haste), at most three recharging at once. Each rune spent gives 10 Runic Power. [L3 high | method-unholy-playstyle, simc-dk-spelldata, bicepspump-rotation-12-1@0:40]
- Festering Strike costs two runes and gives Lesser Ghoul stacks. Festering Scythe costs no rune, gives stacks and refreshes the Festering Scythe buff. Scourge Strike spends one stack to summon a Lesser Ghoul. [L3 high | method-unholy-talents, simc-dk-spelldata, bicepspump-rotation-12-1@1:08]
- Never press Scourge Strike with no Lesser Ghoul stack; press Death Coil or Epidemic instead. [L3 high | method-unholy-talents, bicepspump-rotation-12-1@1:53]
- Keep the Festering Scythe buff up at all times: it speeds up disease ticks by 35% and the Scythe itself costs no rune. The SimulationCraft list refreshes it when 3 seconds or less remain. [L3 high | method-unholy-talents, simc-unholy-apl, bicepspump-rotation-12-1@1:23]
- Keep the plagues on every target with Outbreak. Virulent Plague spreads to many targets; Dread Plague sits on one target, and most procs come from it. [L3 high | wowhead-unholy-abilities, method-unholy-playstyle, bicepspump-rotation-12-1@2:14]
- Outbreak: the SimulationCraft list casts it when no target has Dread Plague, and with Blightburst only when Putrefy is more than two global cooldowns away or in the first 5 seconds; that wins. Wowhead and Method's "when Virulent Plague is missing" diverges from the list. [L3 high | simc-unholy-apl, wowhead-unholy-rotation, method-unholy-playstyle]
- Spend Sudden Doom procs at once with Death Coil, or Epidemic in AoE. [L3 high | wowhead-unholy-rotation, simc-unholy-apl, bicepspump-rotation-12-1@2:05]
- Lesser Ghoul stacks: the SimulationCraft AoE list casts Festering Strike under 3 stacks and in single target it is the last filler; that wins. Wowhead's "before Dark Transformation at 3 stacks or fewer (single target), 5 or fewer (AoE)" and Bicepspump's "around 4, never over 8" (27 August, 12.1) diverge from it and are not modelled. [L3 high | simc-unholy-apl, wowhead-unholy-rotation, bicepspump-rotation-12-1@1:46]
- Resource priority depends on the hero tree. Rider: spend runes first. San'layn: spend Runic Power first. Either way, spend Sudden Doom procs. [L3 med P12.1 | bicepspump-rotation-12-1@3:28]

## Changes since Season 1 that old advice misses
<!-- kind: tuning -->

- Army of the Dead: 8 Lesser Ghouls for 30 seconds. While it is up, Scourge Strike gives Orders (Death Order, Epidemic Order) to the existing ghouls instead of summoning new ones. [L1 high | wow-12-1-notes, wowhead-unholy-overview, bicepspump-overview-12-1@0:32]
- Soul Reaper no longer spends Putrefy charges. It now spends up to 3 Lesser Ghoul stacks to summon them. [L1 high | wow-12-1-notes, wowhead-unholy-overview, method-unholy-intro, bicepspump-overview-12-1@1:47]
- Reanimation became Lord of the Dead: with 3 Magus of the Dead active, they are sacrificed to summon a Lich (Lord of the Dead). [L1 high | wow-12-1-notes, wowhead-unholy-overview, bicepspump-overview-12-1@1:13]
- A Dread Plague that moves to a new target within 40 yards keeps its extended duration. [L1 high P12.1 | wow-12-1-notes, bicepspump-overview-12-1@2:38]
- Commander of the Dead: Dark Transformation raises the damage of your summons by 10% or 20% (rank 1 or 2) for 30 seconds, down from 15% and 30%. This is the 12.1.0 value, not rechecked on 12.1.7. [L1 high P12.1 | wow-12-1-notes]
- Lord of the Dead: the Lich lasts 15 seconds and casts Frostbolts that chain between 2 enemies, and Menacing Magus adds 3 more chain targets. These are the 12.1.0 values. [L1 high P12.1 | wow-12-1-notes]
- 12.1.0 also raised Epidemic damage by 54% (not Graveyard's) and cut the plague extension of Runic Power spenders to 1 second, from 1.5. These are the 12.1.0 values. [L1 high P12.1 | wow-12-1-notes]
- Wowhead says Lord of the Dead is now close to a forced capstone pick, together with the Season 2 tier set. [L3 high | wowhead-unholy-overview]

## Priority: single target and AoE
<!-- kind: priority -->

- Single target outside Forbidden Knowledge, Wowhead order: Outbreak if Virulent Plague is missing; Festering Strike before Dark Transformation at 3 stacks or fewer; Soul Reaper under 35%; Blightfall; Army of the Dead; Dark Transformation; Soul Reaper about 7 seconds after Dark Transformation; Putrefy while Dark Transformation is active; Festering Scythe if its buff is about to end; Death Coil on Sudden Doom; Festering Strike with no stacks; Scourge Strike with stacks; Death Coil. [L3 high | wowhead-unholy-rotation]
- AoE outside Forbidden Knowledge, Wowhead order: Outbreak if Virulent Plague is missing; Festering Strike before Dark Transformation at 5 stacks or fewer; Blightfall; Army of the Dead; Dark Transformation; Festering Scythe if due; Soul Reaper on cooldown; Putrefy while Dark Transformation is active; Death and Decay if targets stay in it; Epidemic on Sudden Doom; Festering Strike with no stacks; Scourge Strike with stacks; Epidemic. [L3 high | wowhead-unholy-rotation]
- The SimulationCraft list runs the single-target list with 1 or 2 enemies and the AoE list from 3. Single target: Soul Reaper while Dark Transformation is up and its cooldown is under 38 seconds (7 seconds in), or under 35% health; Putrefy while Dark Transformation is up and Runic Power deficit is over 10; Death Coil on Sudden Doom or within 10 of Runic Power cap. [L3 high | simc-unholy-apl]
- SimulationCraft AoE (3+ enemies): Festering Strike to keep the Scythe buff; Putrefy in Dark Transformation or at full charges; Soul Reaper on the boss in the Dark Transformation window; Epidemic on Sudden Doom or when Runic Power is nearly capped; Festering Strike under 3 Lesser Ghoul stacks; Scourge Strike with stacks; Epidemic as filler. [L3 med | simc-unholy-apl]
- AoE, Method order (San'layn): Outbreak (unless Blightburst); Festering Strike before Dark Transformation; Army of the Dead; Dark Transformation; Putrefy while Dark Transformation is up, at 3 charges, or to apply plagues with Blightburst; Death and Decay at 2+ targets; Soul Reaper; Festering Scythe; Necrotic Coil at 3 targets or fewer, Graveyard at 4+; Epidemic at 3+; Vampiric Strike under 7 Essence stacks; Festering Strike with no stacks; Scourge Strike with stacks. [L3 med | method-unholy-playstyle]
- Forbidden Knowledge (Apex talent): for 30 seconds after Army of the Dead, Death Coil becomes Necrotic Coil and Epidemic becomes Graveyard. Spend Necrotic Coil as soon as possible. [L3 high | wowhead-unholy-rotation, method-unholy-talents, simc-unholy-apl]
- Epidemic over Death Coil: 3 or more targets, 4 or more during Forbidden Knowledge (the SimulationCraft list and Method; Wowhead says 3 or more). Bicepspump's 12.1 video (27 August: 4 targets, 6 inside the Army window) is outdated: the list's Epidemic target count changed on 6 September. [L3 high | simc-unholy-apl, wowhead-unholy-talents, method-unholy-talents, bicepspump-rotation-12-1@7:36]
- In Forbidden Knowledge, Method moves Necrotic Coil to Graveyard at 4+ targets in the San'layn build and 5+ in the Rider AoE build. [L3 med | method-unholy-talents, simc-unholy-apl]
- Below 3 targets, play the single-target list: Death Coil, not Epidemic. Death Coil stays the Runic Power spender. [L3 high | wowhead-unholy-mplus, method-unholy-playstyle, simc-unholy-apl]
- Death and Decay is not worth pressing for its damage. Press it for the Grip of the Dead slow, or with Cycle of Death for the Putrefy cooldown reduction. [L3 high | wowhead-unholy-abilities, wowhead-unholy-mplus, method-unholy-playstyle, simc-unholy-apl]
- With Cycle of Death, the SimulationCraft list casts Death and Decay at 3 or more targets (Putrefy below full charges, the fight or adds lasting 75% of its duration); that wins over Method's 2 or more. Wowhead's "if the targets will stay inside" is a placement rule the list does not model and still applies: cast it when the tank is still. [L3 high | simc-unholy-apl, method-unholy-playstyle, wowhead-unholy-rotation]
- Cycle of Death plan: with 3 Putrefy charges entering the window, spend them, then drop Death and Decay to get them back during the window. With fewer, drop Death and Decay before the window to reach 3. [L3 med P12.1 | bicepspump-rotation-12-1@8:33]
- Single-target opener in Wowhead and Method: Outbreak, Festering Strike, Festering Scythe, then Army of the Dead and Dark Transformation with the on-use trinket and potion. [L3 high | wowhead-unholy-rotation, method-unholy-playstyle]

## Cooldowns and alignment
<!-- kind: cooldowns -->

- Dark Transformation has a 45-second cooldown and is off the global cooldown. Army of the Dead has 90 seconds. Press both together every second Dark Transformation and never let them drift apart; if they do, wait and realign. [L3 high | wowhead-unholy-rotation, method-unholy-playstyle, simc-dk-spelldata, bicepspump-rotation-12-1@2:55]
- Macro Dark Transformation into Army of the Dead so one press does both; Dark Transformation is off the global cooldown. [L3 high | wowhead-unholy-rotation, method-unholy-talents]
- Method's playstyle page still says Army of the Dead summons 6 ghouls for 6 seconds. Blizzard's 12.1 notes and Wowhead say 30 seconds, so read Method's numbers there with care. [L3 med | method-unholy-playstyle, wow-12-1-notes, wowhead-unholy-overview]
- Use cooldowns on cooldown. Wowhead calls cooldown setup and execution the highest priority, and Method says to stack them with other cooldowns and buffs. The exception is Voidbound (see below). [L3 high | wowhead-unholy-rotation, method-unholy-playstyle]
- With Outnumber, time Dark Transformation with add spawns: the Lesser Ghouls' Sweeping Claws are a major part of AoE damage. [L3 high | wowhead-unholy-rotation]
- Putrefy: the SimulationCraft AoE list spends charges inside the Dark Transformation window or at full charges (3), as Method does; that wins over Bicepspump's "inside the window only" (12.1 video, 27 August). [L3 high | simc-unholy-apl, method-unholy-playstyle, bicepspump-rotation-12-1@4:17]
- With Soul Reaper and Reaping talented, Method banks one Putrefy charge for when Dark Transformation comes off cooldown, and spends at 2 charges because a second banked charge is wasted. [L3 high | method-unholy-playstyle]
- Soul Reaper is free from Dark Transformation (with Reaping) and usable under 35% health. [L3 high | wowhead-unholy-rotation, method-unholy-playstyle, simc-dk-module, bicepspump-rotation-12-1@4:51]
- Soul Reaper after Dark Transformation (San'layn): within 7 seconds (cooldown under 38 of 45) in the SimulationCraft list, Wowhead and Method; Bicepspump's 10 seconds (12.1 video) is outdated. He presses it at the start of Dark Transformation with Rider. [L3 high | simc-unholy-apl, wowhead-unholy-rotation, method-unholy-playstyle, bicepspump-rotation-12-1@5:08]
- Blightfall (San'layn Blightfall build): after Dark Transformation, the ability becomes Blightfall, which consumes all plagues within 40 yards for their remaining damage. Use it about 15 seconds into Dark Transformation or just before trinket buffs end, then Putrefy. [L3 high | wowhead-unholy-rotation, method-unholy-talents, bicepspump-rotation-12-1@5:48]
- Blightfall timing: the SimulationCraft list casts it when Dark Transformation, a damage trinket's buff or, on a boss or up to 3 targets, the Soul Reaper debuff is within 2 global cooldowns of ending, or Dark Transformation is under 3 seconds from ready; that wins. Wowhead and Bicepspump's "about 15 seconds into Dark Transformation (or just before a trinket buff ends)" is a rule of thumb that diverges. A podcast panelist's practice, which the list does not model: wait until the plagues peak, about 20 seconds in, with Soul Reaper about 8 seconds before. [L3 high | simc-unholy-apl, wowhead-unholy-rotation, bicepspump-rotation-12-1@5:48, dk-state-podcast-2026-10@34:52]
- A podcast panelist estimates that a fixed formula (Blightfall at 19 seconds, Soul Reaper at 15) loses under 0.5% DPS against perfect timing. It is a guess, not a measurement. [L3 low P12.1 | dk-state-podcast-2026-10@36:11]
- Line up on-use trinkets, racial and potion with Army of the Dead and Dark Transformation; the SimulationCraft list also uses Power Infusion while Army, Forbidden Knowledge or Dark Transformation is up. [L3 high | wowhead-unholy-rotation, method-unholy-playstyle, simc-unholy-apl]
- Voidbound affix: keep single-target cooldowns for the Void Emissary when it is about to spawn. [L3 high | wowhead-unholy-mplus]

## Defensives and when to press them
<!-- kind: defensives -->

- Anti-Magic Shell: absorbs magic damage and blocks magic debuffs and DoTs applied while it is up, for 5 seconds on a 60-second base cooldown. Magic damage absorbed gives Runic Power. [L3 high | wowhead-unholy-abilities, method-unholy-playstyle, simc-dk-spelldata]
- Anti-Magic Shell does not remove debuffs already on you, unless you take Unyielding Will. Press it before the debuff or the ground effect, not after. [L3 high | wowhead-unholy-abilities, method-unholy-playstyle, wowhead-unholy-mplus]
- Anti-Magic Barrier: 40% more duration and absorb on Anti-Magic Shell and 20 seconds off its cooldown, so 40 seconds. Both M+ builds on Wowhead take it. [L3 high | wowhead-unholy-abilities, wowhead-unholy-talents, wowhead-unholy-mplus]
- Altar of Fangs: pre-cast Anti-Magic Shell for the DoTs of Rav'i (Triple Shot) and The Writhing Coil (Synchronized Venom). [L3 high | wowhead-unholy-mplus]
- Icebound Fortitude: reduces damage taken for 8 seconds and gives stun immunity. 2-minute cooldown. The SimulationCraft spell data says 30% less damage. [L3 high | wowhead-unholy-abilities, method-unholy-playstyle, simc-dk-spelldata]
- Death Strike heals 25% of the damage taken in the last 5 seconds, or 7% of max health if higher. It costs 45 Runic Power, 10 less with Improved Death Strike, which also raises its healing by 60%. [L3 high | wowhead-unholy-abilities, simc-dk-spelldata]
- Method: use Death Strike after a heavy hit when out of Refreshing Healing Potions and Healthstones. [L3 high | method-unholy-playstyle]
- Lichborne: 10 seconds, 2-minute cooldown. +6% leech, immune to charm, fear and sleep and breaks them if already applied. Death Coil heals you while it is up. Method calls it niche. [L3 high | wowhead-unholy-abilities, method-unholy-playstyle, simc-dk-spelldata]
- Anti-Magic Zone: 15% less magic damage for 6 seconds to everyone inside, 4-minute base cooldown. Zones do not stack. Use it when a lot of magic damage is coming in a short time. [L3 high | wowhead-unholy-abilities, wowhead-unholy-mplus, simc-dk-spelldata]
- Death Pact: heals 50% of max health but adds a heal absorb of 30% of max health for 15 seconds. [L3 high | wowhead-unholy-abilities, simc-dk-spelldata]
- Passive defence: Gloom Ward raises the absorbs on you, Anti-Magic Shell and Anti-Magic Zone included. Method calls it a must-take. [L3 high | wowhead-unholy-abilities, method-unholy-talents]
- Subduing Grasp: pulling an enemy with Death Grip lowers the damage it deals to you for 6 seconds. [L3 high | wowhead-unholy-abilities]
- Death's Advance gives immunity to knockbacks and forced movement. [L3 high | wowhead-unholy-abilities, method-unholy-playstyle, simc-dk-spelldata]

## Interrupts and utility
<!-- kind: interrupts_utility -->

- Mind Freeze is the interrupt: 15 yards, 15-second cooldown. Wowhead says to use it to stop enemy casts. [L3 high | wowhead-unholy-mplus, wowhead-unholy-abilities, simc-dk-spelldata]
- Coldthirst: a Mind Freeze that interrupts a cast gives 10 Runic Power and 3 seconds off its cooldown. [L3 high | wowhead-unholy-abilities, simc-dk-spelldata]
- Blinding Sleet: a 5-second blind that interrupts casts, then a 6-second slow. the spell data (build 12.1.7.71586) says a 90-degree cone of 12 yards in front of you, so Wowhead's "everything within 12 yards" is wrong about the shape. [L3 high | simc-dk-spelldata, wowhead-unholy-abilities]
- Asphyxiate: a 5-second single-target stun, 20 yards, 45-second cooldown. Wowhead names it as the swap talent for the Ascendant affix. [L3 high | wowhead-unholy-abilities, wowhead-unholy-mplus, simc-dk-spelldata]
- Death Grip groups mobs and is Wowhead's main source of enemy control. Method says it also stops a cast, even an uninterruptible one, because it counts as crowd control and not as an interrupt. [L3 high | wowhead-unholy-mplus, method-unholy-playstyle]
- Raise Ally is an instant combat resurrection for 30 Runic Power, sharing its cooldown with other battle resurrections. [L3 high | wowhead-unholy-mplus, simc-dk-spelldata]
- Grip of the Dead turns Death and Decay into a slow, to help a tank that kites. Method prefers it to Chains of Ice on several targets. [L3 high | wowhead-unholy-mplus, method-unholy-playstyle]
- Chains of Ice costs a rune. Use it only when needed, or you starve for runes. [L3 high | method-unholy-playstyle]
- Control Undead: Wowhead says never use it as Unholy because it costs your main ghoul; Method still lists it among the situational swap talents. [L3 low | wowhead-unholy-abilities, method-unholy-talents]
- Death's Advance is the only mobility spell unless Wraith Walk is taken. Death Charge (Rider) raises its speed bonus to 100% from 35%. [L3 high | method-unholy-playstyle]
- Affix Xal'atath's Bargain: Ascendant: Mind Freeze is the easiest answer, with Blinding Sleet, Asphyxiate and Death Grip as backup. [L3 high | wowhead-unholy-mplus]
- Affix Pulsar: soak the orbs with Death's Advance; no talent swap needed. Affix Devour: Anti-Magic Shell stops the application but also skips the buff, so it is a last resort; otherwise Death Strike helps the healer remove it. [L3 high | wowhead-unholy-mplus]

## For the group
<!-- kind: group_brief -->

- Anti-Magic Zone: 15% less magic damage for 6 seconds to everyone inside, 4-minute base cooldown, zones do not stack. [L3 high | wowhead-unholy-abilities, simc-dk-spelldata]
- Interrupt: Mind Freeze, 15 yards, 15-second cooldown; Coldthirst takes 3 seconds off it on a kick. [L3 high | wowhead-unholy-abilities, simc-dk-spelldata]
- Stops: Asphyxiate 45 seconds (5-second stun, 20 yards); Blinding Sleet (5-second blind that interrupts casts, 12-yard cone); Death Grip groups mobs and stops casts. [L3 high | wowhead-unholy-abilities, simc-dk-spelldata, method-unholy-playstyle]
- Raise Ally: instant battle resurrection, shares its cooldown with other battle resurrections. [L3 high | wowhead-unholy-mplus, simc-dk-spelldata]

## Hero talents in M+
<!-- kind: talents -->

- Wowhead marks the San'layn M+ build as best and says San'layn is almost always the better pick. [L3 high | wowhead-unholy-talents]
- Wowhead: in higher M+ the 45-second San'layn cycle usually wins, but it needs steady build-up. Rider needs less setup and is easier to learn. [L3 high | wowhead-unholy-overview]
- Method lists one San'layn build (Blightfall) and two Rider builds (Cleave, AoE) for M+, without ranking them. [L3 med | method-unholy-talents]
- San'layn's selling points are self-healing and party utility: Vampiric Speed for movement, Vampiric Aura for 4% leech to allies during Lichborne. Rider's is mobility. [L3 high | wowhead-unholy-overview, method-unholy-talents]
- San'layn: keep Essence of the Blood Queen from falling to 0. It stacks to 7 with Vampiric Strike. On the first pull, Method focuses Vampiric Strike up to 7 stacks without wasting Runic Power. The SimulationCraft list presses Vampiric Strike first when the buff is about to fall. [L3 high | method-unholy-talents, simc-unholy-apl]
- Both Wowhead M+ builds take Menacing Magus, Cycle of Death, Lord of the Dead, Anti-Magic Zone and Anti-Magic Barrier. [L3 high | wowhead-unholy-mplus, wowhead-unholy-talents]
- Swap Wraith Walk, Grip of the Dead and Coldthirst for Anti-Magic Zone, Asphyxiate, Vestigial Shell or Control Undead when the key calls for it. [L3 med | method-unholy-talents]
- San'layn Blightfall asks for more tracking than the other builds: Essence of the Blood Queen stacks, Soul Reaper, plague durations, the trinket buff, and the targets carrying plagues, since a target that dies before Blightfall loses its stored damage. [L3 med P12.1 | dk-state-podcast-2026-10@34:10]
- Gorefiend's Grasp is a Blood spec talent in the game data, not an Unholy one, so Unholy cannot take it. [L4 med | simc-dk-spelldata, simc-dk-module]

## Common mistakes
<!-- kind: mistakes -->

- Pressing Scourge Strike with no Lesser Ghoul stack. [L3 high | method-unholy-talents, bicepspump-rotation-12-1@1:53]
- Letting Dark Transformation and Army of the Dead drift apart. [L3 high | bicepspump-rotation-12-1@3:06, wowhead-unholy-rotation]
- Not using cooldowns on cooldown. [L3 high | wowhead-unholy-rotation, method-unholy-playstyle]
- Wasting Sudden Doom procs. [L3 high | wowhead-unholy-rotation, bicepspump-rotation-12-1@2:05]
- Spending Putrefy charges outside the Dark Transformation window, on Bicepspump's advice. [L3 med P12.1 | bicepspump-rotation-12-1@4:17]
- Casting Death and Decay where targets will not stay in it, or on a moving tank, when you want the Cycle of Death cooldown reduction. [L3 high | method-unholy-playstyle]
- Using Anti-Magic Shell before Devour lands, which skips the buff. [L3 high | wowhead-unholy-mplus]
- Taking Control Undead and losing your main ghoul. [L3 high | wowhead-unholy-abilities]

## Log checks (hypotheses, not sourced)
<!-- kind: log_checks -->

- Dark Transformation casts should be about 45 seconds apart and Army of the Dead about 90 seconds apart; long gaps point to held cooldowns. [L5 low]
- Sudden Doom procs that expired or were overwritten, and low uptime of the Festering Scythe buff or Dread Plague, should be visible in the log. [L5 low]
- An Anti-Magic Shell that absorbed nothing and blocked no debuff was probably wasted. [L5 low]
- Enemy casts that finished while Mind Freeze was ready are missed interrupts. [L5 low]

## Not covered
<!-- kind: gaps -->

Dungeon-by-dungeon plans, trinkets and gear. The copy of the 12.1.7 notes that was fetched has no Unholy entry.
