---
patch: "12.1.7"
season: "Midnight Season 2"
dungeons: [the_blinding_vale]
topics: [mythic-plus, timer, bosses, trash, interrupts, avoidable-damage, dps-notes]
---

# The Blinding Vale in Mythic+

Retail patch 12.1.7, Midnight Season 2. The Blinding Vale is the four-boss dungeon in Harandar, where the Lightbloom has overgrown the rutaani. Spell names and ids come from the Dungeon Journal text and spell data on Wowhead, checked against the 12.1.7 spell-name table from wago.tools. Pack and boss advice comes from Tactyks (Method, updated 14 October 2026), a Wowhead guide and a French video by Oonolive. Tag `P12.1.5` marks a claim whose newest source predates 12.1.7 but follows the 12.1.5 update; tag `P12.1` marks a claim from before it.

## Timer and pack count
<!-- kind: timer -->

- The Mythic+ timer is 30:00. The +2 threshold is 24:00 and the +3 threshold is 18:00. [L1 high | da-wago-challengemode, da-thewowdb-season2]
- Wowhead's Blinding Vale page and its PTR-based season overview print 31:00. That is an older value. The client data above, from the live 12.1.7 build and from 12.1.5, shows 30:00. [L4 low P12.1 | bv-wh-guide, da-wowhead-s2-overview]
- Blizzard's 25 August hotfix raised the required enemy forces to 686 from 655, removed one Radiant Spellsower before Ziekket and thinned the spawns in the last area. The Potatoad Matriarch now counts for 60 forces, up from 30. [L1 high P12.1 | da-hotfix-0825]

## Spell ids
<!-- kind: spell_ids -->

- This file writes 68 distinct spell ids next to ability names. A script compared each id with the 12.1.7 spell-name table and found the written name for every one. No name differs. Where several ids carry one name and text, they are variants of the same ability and the combat log may carry any of them. [L1 high | da-wago-spellname, bv-wh-journal]

## Interrupts and stops
<!-- kind: interrupts_and_stops -->

- Light Bolt Volley (spell 1301834), Radiant Spellsower: interrupt every cast. Its Light Bolt gets spare interrupts. At low health it casts Call the Grove (spell 1267029) to wake nearby Dormant Lashers: crowd-control and focus it. [L3 high P12.1.5 | bv-method, bv-wh-journal, bv-wh-spells]
- Disorienting Screech (spell 1238294), Lightfeather Petalwing: interrupt every cast. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- Light Bolt (spell 1235616), Kezkitt of the Lightblossom Trinity: keep an interrupt rotation on this random-target cast. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- Warden's Wrath (spell 1239821), Lightwarden Ruia in Moonkin form: it replaces his melee attacks. Keep interrupts on it to cut tank damage. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- Lightspore Shot (spell 1247669), Lightspawn Lashers on Ziekket: use interrupts and crowd control to cut the number of casts. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- Seed Shot (spell 1238232), Leafy Grovecrawler: spare interrupts. [L3 high P12.1.5 | bv-method, bv-wh-spells]
- Death Knight tools: Mind Freeze for rotating kicks. Asphyxiate or Blinding Sleet on the Petalwing's Screech. Untested. [L5 low]

## Avoidable damage and dangerous mechanics
<!-- kind: avoidable -->

### Start and the choice of wing
<!-- kind: route -->

- The route splits at the start: left goes to the Lightblossom Trinity, right to Ikuzz the Light Hunter. Both bosses are killed before the group flies to Ruia. [L3 high P12.1.5 | bv-method, bv-wh-guide]
- Left holds the Light-Starved Blossom, which Paladins, Priests and Herbalists with 25 Midnight skill can use for Flourishing Stride: 20% speed and 5% haste for 2 minutes. Right holds the Baby Grovecrawler, which Hunters and Druids free for a minute of combat help. Tactyks recommends left. yumytv (PTR) also took only the left, because the right side had demonic trash that needed many kicks. [L3 med P12.1.5 | bv-method, hlr-yumytv-s2-dungeons@1:40:30, hlr-yumytv-s2-dungeons@1:40:59]
- Oonolive says the right wing suits a physical group because of the key kick on the Petalwing's screech, and the left wing is constant clicking plus an add that slows the pull by creating an absorb. On the right he also lists a buff from a mob that gives 5% haste and movement speed per stack for 2 minutes, which does not match Method's Flourishing Stride on the left. [L4 low P12.1 | bv-oonolive@1:05, bv-oonolive@4:31]

### Trinity trash
<!-- kind: boss:3199,3200 -->

- Lasher: its melee leaves a Spore Spines DoT (spells 1238084 and 1238085) on the tank. Use defensives, freedom effects or Magic dispels. yumytv (PTR): one stack on a DPS does not justify a dispel global. Yoda (Blood DK, 12.1) says Freedom and Tiger's Lust do not remove the slow, and that the stacks are highest at the start of a pull of 5 to 12 Lashers, so a Dwarf or Anti-Magic Shell is what works. [L3 high P12.1.5 | bv-method, bv-wh-spells, hlr-yumytv-s2-dungeons@1:38:07, hlr-yumytv-s2-dungeons@1:38:11, hlr-yumytv-s2-dungeons@1:38:17, bv-yoda-tank@0:16, bv-yoda-tank@0:20, bv-yoda-tank@0:27, bv-yoda-tank@0:45, bv-yoda-tank@0:48]
- Radiant Spellsower: when you see one, a Lightgorged Lasher is empowered; Oonolive says the adds around it then cannot be stunned or kicked and it heals 5% every 2 seconds, so break its shield and focus it first. He also says the small Lashers stack a slowing DoT (he reached 30 stacks and took heavy damage), so dispel early; he calls it a disease, Method says Magic dispels. [L4 low P12.1 | bv-oonolive@1:37, bv-oonolive@2:00, bv-oonolive@4:17, bv-oonolive@3:01, bv-oonolive@3:21]
- The grove overseer mini-boss, which matches the Virid Grovekeeper: a heavy hit and puddle on the tank, then a knockback on everyone. After the knockback pick up the adds it summoned again. [L4 med P12.1 | bv-oonolive@2:31, bv-oonolive@4:53, bv-oonolive@5:06]
- Lightgorged Lasher: kill the shield it gets from Lightbloom Pollination (spell 1238158). While the shield holds it is immune to crowd control. [L3 high P12.1.5 | bv-method, bv-wh-spells, bv-wh-guide]
- Underbrush Stalker: Thornblade (spell 1235640) hits a random player. Focus healing on them and use a defensive or a bleed cleanse. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- Virid Grovekeeper (immune to crowd control): Earthrupture Strike (spells 1237855 and 1237856) is a tank hit that leaves a puddle: place it away from the group. Uproot (spell 1255205) hits the group and knocks it back. yumytv (PTR) says Uproot is not a high-damage event but catches a healer off guard when bleeds and the knockback overlap. [L3 high P12.1.5 | bv-method, bv-wh-spells, hlr-yumytv-s2-dungeons@1:38:17, hlr-yumytv-s2-dungeons@1:38:24]
- Sporeblight Belcher (immune to crowd control, dangerous): Spouting Floret (spells 1271385 and 1263628) pulses damage, so healers need cooldowns. Avoid the circles of Belch Spores (spells 1263636, 1263637, 1263639, 1263642). [L3 high P12.1.5 | bv-method, bv-wh-guide, bv-wh-spells]
- The pull with the Belcher, a Raptor, the Grovekeeper and the Petalwing is the hardest of the dungeon: the AoE comes early, with several bleeds, the Raptor's frontal, swirlies, a bird to kick and an uproot. yumytv (PTR) spends every healing cooldown on it, syncs them with the AoE caster's cast, tracks who has the bleeds and uses Bloodlust here if it is up; also keep your cooldowns for the overlap of a knockback mob and the big AoE mob if the route is aggressive. [L3 med P12.1 | hlr-yumytv-s2-dungeons@1:40:30, hlr-yumytv-s2-dungeons@1:42:57, hlr-yumytv-s2-dungeons@1:43:33, hlr-yumytv-s2-dungeons@1:43:46]
- Oonolive describes the Belcher as an aura that damages everyone every second plus a big poison on the ground that you must dodge, and says the poison hurts a lot. [L4 med P12.1 | bv-oonolive@3:54, bv-oonolive@4:03]
- Thorny Saptor: avoid its random-target Hunting Leap frontal channel or crowd-control it. [L3 high P12.1.5 | bv-method]
- Lightfeather Petalwing: Oonolive says the right-side packs matter only for this bird, whose screech you must kick. The three birds are linked, so pulling one pulls all three. He warns that being knocked back by the grove overseer while the birds screech can kill, and the recogniser wrote 'fir' where he probably said fear. [L4 low P12.1 | bv-oonolive@8:39, bv-oonolive@8:52, bv-oonolive@22:03]
- Overgrown Hydra (immune to crowd control): Lightmaw Beams (spells 1238368 and 1238463) channel onto three random players. Avoid your allies and use a defensive or combat drop. Avoid the lines of Bullet Seeds (spells 1238638 and 1238642). [L3 high P12.1.5 | bv-method, bv-wh-spells]
- Spineshield Beetle: its Spiny Shield (spells 1238588 and 1238581) hurts attackers. [L3 med P12.1.5 | bv-method, bv-wh-spells]

### Lightblossom Trinity
<!-- kind: boss:3199 -->

- Meittik, Lekshi and Kezkitt share all damage taken (Thicket's Trinity, spell 1253028). [L1 high | bv-wh-journal, da-wago-spellname]
- Bedrock Slam (spell 1234753) hits the tank hard and leaves three patches of Fertile Loam (spell 1234782). In Mythic+ it also causes Bedrock Surge (spell 1276586), periodic damage on the group. Tanks need a defensive. Position the bosses near one of the circles and avoid the Lightsower Dash (spell 1234850) line that crosses all three. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- When Lightblossom Beam (spell 1235564) is cast, the circles become soaks. Step into them at once, the tank and two others, so the Lightblossom does not gain Light-Gorged (spell 1235729) stacks and cast Lightbloom Overgrowth (spell 1235751) on the group. After the channel the circles turn into Light-Scorched Earth (spell 1235814): reposition before the next Bedrock Slam. Wowhead says to step into the flower, not stand in front of it. [L3 high P12.1.5 | bv-method, bv-wh-journal, bv-wh-guide]
- Thornblade (spell 1235640) targets a random player and Lekshi jumps to them. Move away from allies first, then leave the area. In Mythic+ Fan of Thorns (spell 1261011) follows at once. Use a defensive or a bleed cleanse. yumytv (PTR) says the scariest part is the player who gets the big circle and then a bleed: group damage is mild but that one is hit very hard, so press the major healing cooldowns, spot heal and have the player use a defensive; it kills in high keys. A soak can be taken from the edge of the circle. [L3 high P12.1.5 | bv-method, bv-wh-journal, bv-wh-guide, hlr-yumytv-s2-dungeons@1:41:05, hlr-yumytv-s2-dungeons@1:41:17, hlr-yumytv-s2-dungeons@1:41:27, hlr-yumytv-s2-dungeons@1:41:57]
- Boss one, Oonolive: pull everything together, kick Kezkitt (the only one you can kick), keep melee next to the boss and casters further out, and stay out of the line between the flowers where Lightsower Dash crosses. At a high key an unkicked Light Bolt can one-shot and an unsoaked Lightblossom beam wipes the group, since the flowers stay and keep damaging: soak them (damage every 2 seconds per soak; new flowers appear after the old ones explode). [L4 med P12.1 | bv-oonolive@5:58, bv-oonolive@6:51, bv-oonolive@7:04, bv-oonolive@7:51, bv-oonolive@8:00, bv-oonolive@7:16]

### Ikuzz the Light Hunter
<!-- kind: boss:3200 -->

- Bloodthorn Roots (spell 1236658) root players until the roots are destroyed. Cleave them or use freedom effects. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- Verdant Stomp (spell 1236746) knocks the group back and, after a short delay, roots appear under every player in Mythic+. Group near the boss so the roots are easy to cleave, or use a freedom effect, and do not get pushed into an existing root. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- Roots, crowd control: Oonolive says stuns, Blessing of Freedom, Tiger's Lust, a druid form change or Mass Dispel clear them, and to stand so that no root is behind you for the next Verdant Stomp. yumytv (PTR) says a stun does not work and only a disorient does (Blinding Sleet, Blinding Flash), besides freedom effects and Way of the Crane; a Mage's Barrier does not, because it is a root, not a slow. The two disagree on stuns. The root DoTs are nasty, the stomp into the root does more damage than it looks, and being knocked into a root gives the debuff. [L4 low P12.1 | bv-oonolive@10:27, bv-oonolive@11:06, bv-oonolive@12:44, hlr-yumytv-s2-dungeons@1:43:56, hlr-yumytv-s2-dungeons@1:44:14, hlr-yumytv-s2-dungeons@1:44:33, hlr-yumytv-s2-dungeons@1:45:16]
- Oonolive's Bloodthirsty Gaze plan: the fixated player kites him through roots so he absorbs them, and nobody gets eaten, since being caught is a one-shot. After 50% a damaging aura is added and a defensive is usually needed at the roar. [L4 med P12.1 | bv-oonolive@11:29, bv-oonolive@12:14, bv-oonolive@12:29]
- Bloodthirsty Gaze (spell 1237090) fixates a random player for 10 seconds. Run, and kite him over existing roots to destroy them. Incise (spell 1237166) bleeds the player and Crunched (spell 1272290) stuns them for 5 seconds. yumytv (PTR) says it can be shadow-melded and he does not remember it landing on a healer. [L3 high P12.1.5 | bv-method, bv-wh-journal, hlr-yumytv-s2-dungeons@1:45:16]
- Thorncaller Roar (spell 1236709) pulses group damage. Lightcrazed Frenzy (spell 1237073) starts at 50% health and makes roots especially dangerous. yumytv (PTR) found its casting order odd: it sometimes waits and can overlap a knockback, so follow your boss mods and expect damage at once after a knockback. The frenzy pulses AoE together with the tantrum, so use defensives and healing cooldowns for the rest of the fight; spend them before 50%, let them come back for the first half, which is mild, and a healer Bloodlust below 50% may be needed. [L3 high P12.1.5 | bv-method, bv-wh-journal, hlr-yumytv-s2-dungeons@1:44:45, hlr-yumytv-s2-dungeons@1:45:16, hlr-yumytv-s2-dungeons@1:46:16, hlr-yumytv-s2-dungeons@1:46:46]

### Ruia trash and Lightwarden Ruia
<!-- kind: boss:3201 -->

- After both first bosses a bird flies the group to Ruia's area. Many mobs there carry Lightwarden's Blight (spell 1242200): they explode on death and leave a puddle. yumytv (PTR): the packs after Ikuzz mix the big AoE mob with dodges, hunters that deny space and mobs that explode when they die or when their shield breaks, so some groups skipped the sides of the room; the puddles they leave last long, so tank them away from the boss when chaining into it. [L3 high P12.1.5 | bv-method, bv-wh-spells, hlr-yumytv-s2-dungeons@1:47:16, hlr-yumytv-s2-dungeons@1:47:35, hlr-yumytv-s2-dungeons@1:47:55, hlr-yumytv-s2-dungeons@1:48:06]
- Luminous Thornmaw (immune to crowd control): Grievous Gash (spell 1242135) hits the tank with a bleed, so use bleed removals or self-healing. Avoid the random-target frontal of Solar Breath (spell 1242138). [L3 high P12.1.5 | bv-method, bv-wh-spells]
- Oonolive adds that the Thornmaw's bleed on the tank is removed once the tank is at full health. Small adds in Ruia's area leave a puddle on death, and the Saptors charge and use frontals as at Kings' Rest. [L4 med P12.1 | bv-oonolive@13:35, bv-oonolive@13:41, bv-oonolive@14:20, bv-oonolive@14:24]
- Ruia is a Moonkin until 70% health: interrupt Warden's Wrath and avoid the circles of Lightfall (spell 1240098). Lightfire (spell 1239824) debuffs three players, who should stack so the tornadoes that shoot out when it ends are easy to dodge. Lightfire Beams (spell 1239830) silence. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- From 70% to 40% he is a bear with Mangling Claws (spell 1272265). Grievous Thrash (spell 1241058) leaves a bleed that lasts until the player is at full health, so heal them up. Pulverizing Strikes (spell 1240210) locks cones on three players: spread so the cones do not cleave allies. Wowhead says the cones cannot be dodged: stand still when it is on you. yumytv (PTR): the form change at about 66% to 70% puts a bleed on everyone at once, which only goes away when the player is topped, and it is the main damage event of the fight; the debuffs from Lightfire can arrive just before it. Pulverizing Strikes then adds three more. [L3 high P12.1.5 | bv-method, bv-wh-journal, bv-wh-guide, hlr-yumytv-s2-dungeons@1:48:59, hlr-yumytv-s2-dungeons@1:49:11, hlr-yumytv-s2-dungeons@1:49:39, hlr-yumytv-s2-dungeons@1:49:54]
- Below 40% he is Haranir: Spirits of the Vale (spell 1241067) casts Lightfire, Grievous Thrash, Lightfall and Pulverizing Strikes every 8 seconds until he dies. yumytv (PTR): in the last phase both mechanics overlap, with Lightfire debuffs into the bleed, then Starfall and the frontal; send the big healing cooldowns and defensives as the lights tick, so that both the ticks and the first big bleed are covered, then top up and wait. [L3 high P12.1.5 | bv-method, bv-wh-journal, hlr-yumytv-s2-dungeons@1:50:30, hlr-yumytv-s2-dungeons@1:50:41, hlr-yumytv-s2-dungeons@1:50:51, hlr-yumytv-s2-dungeons@1:50:55]
- Ruia phases, Oonolive: kick Warden's Wrath, spread the orb players so the orbs do not reach others (they damage and silence), move at once for the falling light, heal everyone to full to clear the bleed at each form change, and stay toward the middle for Pulverizing Strikes, whose damage taken doubles per strike; defensives belong at the orbs in the last phase. He says all phases run together below 35%, not 40%, which probably reflects an older PTR build. [L4 med P12.1 | bv-oonolive@17:13, bv-oonolive@17:21, bv-oonolive@17:42, bv-oonolive@17:49, bv-oonolive@18:51, bv-oonolive@18:14, bv-oonolive@19:40]
- Oonolive used Bloodlust, potions and cooldowns in the first phase of Ruia, where there is only a kick and stepping out, and kept them for the last phase in very high keys. He first says the puddles of the small adds stay until the end, then that they disappear after about three minutes: do not kill adds in the middle of the room. [L4 low P12.1 | bv-oonolive@20:00, bv-oonolive@15:10]

### Ziekket trash and Ziekket
<!-- kind: boss:3202 -->

- Potatoad Matriarch (immune to crowd control): Tongue Toss (spell 1250100) launches the tank, so mind positioning. Toxic Spew (spell 1250937) is a group DoT, so use Poison dispels. Kill the eggs from Toadspawn (spells 1250199 and 1250200) before they hatch into Newborn Potadpoles, whose Potad-Toss (spells 1250831 and 1250829) knocks a random player back. yumytv (PTR): Blizzard kept adding triggers that make her pull, so expect to fight her; her poison volley can be removed and its knockback comes with the big AoE mob's AoE back to back, so press healing cooldowns at once. She is often fought in water, where the swirlies are hard to see; there is a way to walk round on the left without pulling her. [L3 high P12.1.5 | bv-method, bv-wh-spells, hlr-yumytv-s2-dungeons@1:51:29, hlr-yumytv-s2-dungeons@1:52:24, hlr-yumytv-s2-dungeons@1:52:38, hlr-yumytv-s2-dungeons@1:53:28]
- Oonolive says the packs before Ziekket are linked, a knockback mob and the birds with their screech, and tells the group to stay on the right edge. The Overgrown Hydra targets three players with damage every second and casts a large frontal. A final pack of casters needs the Light Bolt Volley kicked. [L4 med P12.1 | bv-oonolive@21:18, bv-oonolive@22:34, bv-oonolive@23:04, bv-oonolive@23:13]
- On 25 August Blizzard cut the Matriarch's health by 10% and the initial Toxic Spew damage by 50%, and made the Toadspawn eggs finish hatching even if she is dead. [L1 high P12.1 | da-hotfix-0825]
- Oozing Xylem (spell 1247377) pulses damage on the group for the whole fight. [L3 high P12.1.5 | bv-method, bv-wh-journal]
- Ziekket, Oonolive: stack in melee and let the tank pick up the Lashers, stun and kick them, then take the orbs; the scaling damage is terrifying in very high keys. His untested 'min-max': each orb gives 12 seconds and taking another resets the timer, so a coordinated group takes one orb, a second as soon as possible, waits and takes the others late, since the orbs travel to the boss; the 12 seconds then cover the burst window at the full 40%, and the healer gains 10% healing per orb. [L4 low P12.1 | bv-oonolive@23:35, bv-oonolive@23:49, bv-oonolive@24:01, bv-oonolive@26:56, bv-oonolive@27:25, bv-oonolive@27:41, bv-oonolive@29:18, bv-oonolive@26:19]
- Each orb stack gives 10% damage and healing and damage over time. At key 15 a DPS can take 4 stacks, in very high keys 4 stacks may one-shot. An orb that touches Ziekket is a wipe, Oonolive says. yumytv (PTR) found Ziekket the hardest boss of the season in high keys: he pulses damage all the time and sets out about ten orbs, two per player on average; a healer takes one (the healing buff is small) and a DPS should not take more than two without a strong defensive. Healing cooldowns go at the moment the orbs are soaked, every 30 to 45 seconds, when the stacking DoT makes the damage enormous, and the fight needs the most healing of any in the season. Oonolive's four stacks were at key 15 and Mythic 0. [L4 med P12.1 | bv-oonolive@24:15, bv-oonolive@24:34, bv-oonolive@25:37, hlr-yumytv-s2-dungeons@1:53:46, hlr-yumytv-s2-dungeons@1:54:11, hlr-yumytv-s2-dungeons@1:54:32, hlr-yumytv-s2-dungeons@1:55:13]
- Tank plan for the Lightbeam: use a big defensive and stand in front of the dead adds so the frontal kills them and leaves a puddle, then leave the beam. [L4 med P12.1 | bv-oonolive@28:15, bv-oonolive@28:38]
- Awaken the Lightbloom (spell 1246372) grows Lightspawn Lashers. At 1% health a Lasher goes Dormant (spell 1246379) and later wakes with Vicious Regrowth (spell 1253320): faster, more damage, immune to interrupts and crowd control. Hit the Dormant bodies with the frontal Concentrated Lightbeam (spell 1246607) to destroy them for good. That leaves Lightsap (spell 1246660), so move the fight to the edge of the platform. [L3 high P12.1.5 | bv-method, bv-wh-journal, bv-wh-guide]
- Vicious Regrowth was 30% in the Dungeon Journal text read on 22 December; Blizzard's hotfix of 13 October cut its haste and damage buff to 20%. [L1 high P12.1.5 | dgb-hotfixes-12-1-5, bv-wh-journal, da-pullwise-1012]
- Lightbloom's Essence (spell 1246858): soak the orbs before they reach Ziekket, spreading them out. A soaked orb gives Lightbloom's Might (spell 1247052): 10% more damage and healing, with stacking damage over time. An orb that reaches him causes Fluorescent Outburst (spell 1247039) on the group and gives him a shield. [L3 high P12.1.5 | bv-method, bv-wh-journal, bv-wh-guide]
- Thornspike (spell 1247685) is a tank hit with knockback and a bleed. Use a defensive or a bleed cleanse. [L3 high P12.1.5 | bv-method, bv-wh-journal]

## For an Unholy Death Knight
<!-- kind: for_spec:death_knight_unholy -->

- Blizzard cut Lightbloom's Essence periodic damage by 25% on 17 August. [L1 high P12.1 | da-hotfix-0817]
- Priority targets: the Radiant Spellsower, shielded Lightgorged Lashers, the Sporeblight Belcher's pulses, and the Potatoad Matriarch's eggs. [L3 med P12.1.5 | bv-method, bv-wh-guide]
- Align the orb stacks and Army of the Dead or Dark Transformation windows on Ziekket, as Oonolive suggests for burst specs such as Arcane mage. This is an untested adaptation. [L5 low]
- Wowhead lists Lightgorged Lashers and Sporeblight Belchers as the dangerous trash. [L4 high P12.1 | bv-wh-guide]
## For a Blood Death Knight
<!-- kind: for_spec:death_knight_blood -->

- First area: Lashers stack Spore Spines on the tank and the stacks are highest at the start of a pull, so use Anti-Magic Shell then and relax once the flowers are dead; the Grovekeeper's Uproot knockback costs globals (Death's Advance counters it) and its Earthrupture Strike is a physical hit with a nature puddle, so keep something ready for it on top of Lasher stacks. Yoda (12.1). [L3 med P12.1 | bv-yoda-tank@0:45, bv-yoda-tank@0:53, bv-yoda-tank@0:59, bv-yoda-tank@1:03, bv-yoda-tank@1:18, bv-yoda-tank@1:25, bv-yoda-tank@1:33, bv-yoda-tank@1:41, bv-yoda-tank@1:58]
- Bosses: Bedrock Slam is the only first-boss hit that could kill a tank without a cooldown; on Thorncaller the Verdant Stomp root plus boss auto-attacks is the danger, so do not waste cooldowns while it fixates someone else or casts; on the last boss most tanks handle the Thorn Spike (hit plus bleed) easily and spending a cooldown on it is a trap, since the scary part is the adds, where aggro is the problem. Yoda (12.1). [L3 med P12.1 | bv-yoda-tank@2:16, bv-yoda-tank@2:23, bv-yoda-tank@2:44, bv-yoda-tank@2:51, bv-yoda-tank@3:13, bv-yoda-tank@3:18, bv-yoda-tank@5:38]
- Lightwarden Rula's area: Luminous Thornmaw's Grievous Gash is physical damage plus a bleed that stays until you are topped, so top yourself or ask the healer; Rula's bear form melee hits hard when other damage overlaps, so have a cooldown for it. Yoda (12.1). [L3 med P12.1 | bv-yoda-tank@3:28, bv-yoda-tank@3:42, bv-yoda-tank@3:54, bv-yoda-tank@4:08]
- The Potatoad pool is the most dangerous for a tank, mostly the first seconds of the version with the Stalkers and the Grovekeeper: a swarm of Lashers, aggro on all of them, extra adds from the toad and its Tongue Toss, which throws you into melee hits or costs globals; Death's Advance or an immunity stops the first knockback, and the Stalkers must be pulled or awaited to get aggro on the flowers that run in from far away. Yoda (12.1). [L3 med P12.1 | bv-yoda-tank@4:18, bv-yoda-tank@4:28, bv-yoda-tank@4:34, bv-yoda-tank@4:45, bv-yoda-tank@4:53, bv-yoda-tank@5:03, bv-yoda-tank@5:14, bv-yoda-tank@5:22]


## Tuning since the dungeon went live
<!-- kind: tuning -->

- 17 August: Ziekket's Lightbloom's Essence periodic damage cut by 25% and the Thorny Saptor leap marker improved. [L1 high P12.1 | da-hotfix-0817]
- Hotfix 13 October (12.1.5): Sporeblight Belcher health down 11%, Spouting Floret periodic damage down 16%, Belch Sore damage down 16% and 3 projectiles per tick (was 5); Radiant Spellsower's Light Bolt Volley down 16%; Lightwarden Ruia's Lightfire periodic damage down 15% and Pulverizing Strikes down 12%; Ziekket's Lightspawn Lasher health down 10%, Lightspore Shot and Oozing Xylem damage down 16%, Vicious Regrowth buff 20% (was 30%). [L1 high P12.1.5 | dgb-hotfixes-12-1-5, da-pullwise-1012]

## Gaps
<!-- kind: gaps -->

No unambiguous spell id was found for the Radiant Spellsower's own Light Bolt cast or for the Thorny Saptor's Hunting Leap. Oonolive and Method disagree on the dispel type of Spore Spines, and Oonolive's pre-launch numbers (35% for the last Ruia phase, the right-wing haste buff) differ from Method's.
Oonolive's video was uploaded on 24 August on a Mythic 0 run, in French, and read through speech recognition.
