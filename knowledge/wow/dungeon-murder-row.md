---
patch: "12.1.7"
season: "Midnight Season 2"
dungeons: [murder_row]
topics: [mythic-plus, timer, bosses, trash, interrupts, avoidable-damage, dps-notes]
---

# Murder Row in Mythic+

Retail patch 12.1.7, Midnight Season 2. Murder Row is the four-boss smuggling dungeon under Silvermoon City. Spell names and ids come from the Dungeon Journal text and spell data on Wowhead, checked against the 12.1.7 spell-name table from wago.tools. Pack and boss advice comes from Tactyks (Method), whose Murder Row guide was last updated on 18 August 2026, and from a Wowhead guide. Tactyks' own video guide, read through speech recognition with timestamps, adds detail to the written guide; both come from one author. Tag `P12.1` marks a claim whose newest source predates 12.1.7. Blizzard tuned the dungeon on 17 August, 25 August and 13 October 2026, so the pack list below may differ from the live one.

## Timer and pack count
<!-- kind: timer -->

- The Mythic+ timer is 34:00, the longest of the season. The +2 threshold is 27:12 and the +3 threshold is 20:24. [L1 high | da-wago-challengemode, da-thewowdb-season2]
- Wowhead's season overview, written from the PTR, agrees: 34:00. [L4 high P12.1 | da-wowhead-s2-overview]
- Blizzard's 17 August notes lowered the required enemy forces to 655 from 690 and removed the pack of one Corrupted Warlock and two Wrathguard Flayers before Xathuux the Annihilator. [L1 high P12.1 | da-hotfix-0817]

## Spell ids
<!-- kind: spell_ids -->

- This file writes 66 distinct spell ids next to ability names. A script compared each id with the 12.1.7 spell-name table and found the written name for every one. No name differs. Where several ids carry one name and text, they are variants of the same ability and the combat log may carry any of them. [L1 high | da-wago-spellname, mr-wh-journal]

## Interrupts and stops
<!-- kind: interrupts_and_stops -->

- Fel Missiles (spell 1216570), Felonious Mage: use spare interrupts or crowd control to stop the channel. A purge removes Fel Crazed (spell 1229433). [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-spells]
- Seduction (spell 1201554), Seductive Sayaad: a channelled disorient on a random player. Interrupt or crowd-control it. A Magic dispel removes it. [L3 high P12.1 | mr-method, mr-wh-journal]
- Fel Rage (spell 1214922), Wrathguard Flayer: a large damage reduction and crowd-control immunity for the mob. Wowhead's tip says to interrupt it, and its dispel list shows it as an enrage to soothe. [L4 high P12.1 | mr-wh-journal, mr-wh-guide]
- Health Funnel (spell 1214980), Fel Invoker: a channel that heals a target and drains the caster. Use spare interrupts or crowd control. [L3 high P12.1 | mr-method, mr-wh-journal]
- Felfire Burst (spell 1223204): the Unleashed Imps and the Wild Imps of Lithiel cast it on random players. Use spare interrupts. [L3 high P12.1 | mr-method, mr-wh-journal]
- Doom Bolt (spell 1258420), Doomguard: spare interrupts on its random-target bolt. [L3 med P12.1 | mr-method, mr-wh-spells]
- Chaos Bolt (spell 474375), Lithiel Cinderfury: keep an interrupt rotation on every cast. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Mirror Images (spell 1264095), Kystia: five copies each cast Felstorm (spell 1264106). Interrupt or crowd-control the copies. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Scathing Review (spell 1257877), Influential Reviewer in the cantina event: any player can interrupt or crowd-control the cast. The mob then leaves. [L3 high P12.1 | mr-method, mr-wh-spells]
- Death Knight tools: Mind Freeze for the kick rotation on Chaos Bolt and Fel Missiles. Death Grip, Asphyxiate or Blinding Sleet for channels such as Health Funnel and Seduction. Untested. [L5 low]

## Avoidable damage and dangerous mechanics
<!-- kind: avoidable -->

### Before Kystia
<!-- kind: boss:3101 -->

- Row Hooligan: Cutpurse (spell 1216300) leaps to a random player and leaves a bleed. Use a defensive or a bleed cleanse. [L3 high P12.1 | mr-method, mr-wh-spells]
- Felwyrm: avoid the on-death explosion of Fel Infused (spell 1214966). [L3 high P12.1 | mr-method, mr-wh-spells]
- Bribed Guard and Bribed Captain (immune to crowd control): Shield Bash (spell 1216529) hits the tank and raises the physical damage the tank takes, so watch the stacks and use a defensive. Glaive Toss (spell 1295035) hits the tank and bounces to nearby players. [L3 high P12.1 | mr-method, mr-wh-spells]
- Kill the Bribed Captain first: it buffs nearby mobs with Deep Corruption (spell 1256276), which raises their damage and cuts the area damage they take. [L3 high P12.1 | mr-method, mr-wh-spells]
- Street Sneak: the tank should watch the stacking Heartstop Poison buff and use a defensive or a Poison dispel. [L3 high P12.1 | mr-method]
- Massive Felwyrm (immune to crowd control): Over-Infused (spell 1256299) pulses damage and bursts on death, so avoid the death circle. Corroding Spittle (spell 1217633) is a stacking Magic DoT on a random player. Summon Wyrms (spell 1258537) makes small Felwyrms that the tank must pick up. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-spells]

### Kystia Manaheart
<!-- kind: boss:3101 -->

- Tactyks says Felshield is four stacks, 80% damage reduction. After each Destabilized window she regains the shield with one stack fewer: 60% reduction on the second burn, 40% on the third. [L3 med P12.1 | mr-tactyks-video@3:07, mr-tactyks-video@3:33]
- Kystia starts behind four stacks of Felshield (spell 1217989), 20% less damage each. Kill Nibbles instead: at 20% health Nibbles turns friendly and stuns Kystia with Destabilized (spell 1265412). [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Destabilized stuns Kystia for 20 seconds and she takes 115% more damage, but the group takes pulsing damage every second. Healers need a cooldown, DPS should save theirs for this window. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Tactyks says the five mirrors pulse area damage until they are interrupted or crowd-controlled, so spread and stop them as soon as possible. [L3 high P12.1 | mr-tactyks-video@4:21]
- Nibbles' Corroding Spittle (spell 1228198) is a Magic DoT on random players. Dispel it. If you carry it into Mirror Images, use a defensive. [L3 high P12.1 | mr-method, mr-wh-journal]
- Fel Spray (spell 1253811) is Nibbles' rotating frontal, so tanks face her away from the group. Step out of Fel Nova (spell 1223906). [L3 high P12.1 | mr-method, mr-wh-journal]
- Chaos Barrage (spell 1230298) hits the tank and jumps to other players. It is most dangerous while the Mirror Images are out. [L3 high P12.1 | mr-method, mr-wh-journal]
- Illicit Infusion (spell 1230289) keeps Nibbles hostile while she is above 20% health. Light Infusion (spell 1230304) is what she uses to stun Kystia. [L1 high | mr-wh-journal, da-wago-spellname]

### Cantina event
<!-- kind: boss:3102 -->

- After Kystia the group must clock in at the bar. Each player gets a random role: server, entertainer, cleaner or bouncer. A completed shift gives the Five Star Review buff of 10% damage and healing for 5 minutes. [L3 high P12.1 | mr-method, da-hotfix-0817]
- Tactyks' video, made before Blizzard's 17 August notes, says the buff is 10% damage and healing for four minutes. The notes raised the duration to five. [L3 high P12.1 | mr-tactyks-video@5:15, da-hotfix-0817]
- Tasks: server brings wine, steak or cheese from the bar to patrons. Entertainer soaks the music notes on the stage in order. Cleaner sweeps puddles with the broom. Bouncer clicks Rowdy Patrons out of the bar. [L3 high P12.1 | mr-method]

### Zaen Bladesorrow
<!-- kind: boss:3102 -->

- Murder in a Row (spells 1218347 and 474740): at 100 energy Zaen shoots every player in his line of sight. Each player hides behind a barrel of their own. The shot is a physical hit and a heavy bleed. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- On pull Tactyks lists the Murder in a Row rules: the boss jumps to one side and marks all five players, and a bullet that hits a barrel destroys it instead of reaching the player. If Fire Bombs have destroyed too many barrels, the tank or a player with an immunity stands in the open and takes the hit alone. Make sure the second Fel-Infused Freight is one that gets hit. [L3 high P12.1 | mr-tactyks-video@6:29, mr-tactyks-video@6:40, mr-tactyks-video@6:54]
- Each time Zaen throws barrels, one is Fel-Infused and pulses raid damage every 3 seconds until destroyed. Two players get Fire Bomb: one takes it to the Fel-Infused Freight, the other must not hit the normal barrels, which the group needs to hide behind. [L3 high P12.1 | mr-tactyks-video@6:00, mr-tactyks-video@6:09, mr-tactyks-video@6:14]
- Same-Day Delivery (spell 474765) throws Forbidden Freight barrels that knock players away. Avoid the barrels. [L3 high P12.1 | mr-method, mr-wh-journal]
- Fire Bomb (spell 1214357) explodes after 6 seconds and destroys barrels it hits. If you are targeted, make sure the Fel-Infused Freight (spell 1201553) is destroyed, since it deals group damage until then: Method says to cleave it, and the journal says the blast destroys freight in range. Wowhead's tip is to use the first Fire Bombs on the first Fel barrel and to keep the second one to hide behind. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Killing Spree (spell 474478) is a three-second channel of damage on all players. Healers should prepare, mainly when a Fel-Infused Freight is still alive. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Envenom (spell 1222795) hits the tank hard and applies Heartstop Poison (spell 474515), which cuts maximum health by 30%. Use a tank defensive and a Poison dispel. [L3 high P12.1 | mr-method, mr-wh-journal]
- Blizzard's 12.1.5 patch notes fixed Murder in a Row assigning a player's safe spot to a barrel they were not hiding behind. [L1 high P12.1.5 | da-notes-12-1-5]

### Xathuux the Annihilator trash
<!-- kind: boss:3103 -->

- Shivan Punisher (immune to crowd control): Punishing Might (spell 1297676) adds physical damage after a miss. At 50% health Demonic Frenzy (spells 1294770 and 1294774) raises its haste and pulses heavy fire damage, so DPS should focus it then and healers prepare. Avoid its Whirlwind. [L3 high P12.1 | mr-method, mr-wh-spells]
- Wrathguard Flayer: Fel Rage is a large damage reduction and crowd-control immunity and also an enrage, so soothe it and keep interrupts for other casts. It also bleeds a random player with Flay. [L3 high P12.1 | mr-tactyks-video@7:53, mr-tactyks-video@8:00, mr-tactyks-video@8:05]
- Corrupted Warlock: Drain Life is a channel that cannot be interrupted, so use a defensive or leave combat. A Curse of Doom soak kills a player if the group does not share it. Dark Pact shields the mob and it can live a long time with several shields. [L3 high P12.1 | mr-tactyks-video@8:39, mr-tactyks-video@8:49, mr-tactyks-video@9:04]
- Fel Invoker: avoid the circles of Felfire Bombardment (spells 1297693 and 1297695). [L3 high P12.1 | mr-method, mr-wh-spells]
- Demon Fly: Fel Dash (spells 1293022 and 1293023) is extra random-target damage. [L3 high P12.1 | mr-method, mr-wh-spells]
- Trained Felhunter: Shadow Bite (spells 1217881 and 1293101) boosts its melee hits, so tanks should watch for it. Do not pull too many at once. [L3 high P12.1 | mr-method, mr-wh-spells]
- Corrupted Warlock (immune to crowd control): Curse of Doom (spell 1217973) is a Curse on a random player. Dispel it, or stack the group in it to split the damage. If a player dies to it, a Doomguard is summoned. Drain Life targets a random player: use a defensive or leave combat. At 50% health Dark Pact (spells 1297686 and 1297684) gives it a shield. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-spells]
- Wowhead News called the Corrupted Warlocks after the second and third bosses some of the tankiest lieutenants in the game, because they heal and shield, and said Blizzard made them slightly less tanky on 24 August. [L4 med P12.1 | mr-wh-news-0824]
- Felmaster Lucsei (immune to crowd control): Blade Dance (spell 1302007) stacks a DoT on the group. Healers use defensives or raid cooldowns. Tanks point the Eye Beam away from the group and step out. [L3 high P12.1 | mr-method, mr-wh-spells]
- Blizzard's 17 August notes gave Felmaster Lucsei's Blade Dance a 2-second cast time and 10% less impact damage. [L1 high P12.1 | da-hotfix-0817]

### Xathuux the Annihilator
<!-- kind: boss:3103 -->

- Legion Strike (spell 473898) is a frontal on the tank that also cuts healing received by 80% for 8 seconds. Tank at the edge of the arena, facing out. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Axe Toss (spells 1214663 and 1214637) drops an axe on a random player. Move beside the boss so the axe lands in cleave range, then every DPS swaps to it at once: until it dies, Fel Lightning (spell 1214650) stacks damage on all players. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Infernal Crush (spell 1295455): spread loosely and use a defensive. It overlaps with the large hit of Demonic Rage (spell 474197). [L3 high P12.1 | mr-method, mr-wh-journal]
- Demonic Rage: Xathuux gains 75% attack speed and takes 30% more damage for 15 seconds, and leaves Burning Steps (spell 474234) pools. Tanks kite him slowly along the arena edge, using under half the room per cast. DPS save cooldowns for this window. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Tactyks says the Burning Steps puddles last two minutes, so the puddles of the first Demonic Rage start to expire at the third one. Move the boss slowly and overlap puddles so under half the room is covered each time. [L3 high P12.1 | mr-tactyks-video@10:44, mr-tactyks-video@11:01]
- Legion Strike: plan a defensive that covers the full 8 seconds of reduced healing. [L3 high P12.1 | mr-tactyks-video@10:00]

### Lithiel Cinderfury
<!-- kind: boss:3105 -->

- Summon Infernal (spell 1220899): an Infernal that cannot be killed and fixates the tank until Lithiel dies. Keep the boss far from it and keep it out of the way of the gateways. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Summon Vilefiend (spell 474408): tanks pick it up. Kill it before Malefic Wave reaches it. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Fingers of Gul'dan (spells 474457 and 474462): spread out with overlapping circles. Each hit creates Wild Imps that cast Felfire Burst. Since 25 August it targets 4 players, not 5, prefers non-tank players, and each target gets 4 imps, not 3. [L1 high P12.1 | mr-method, mr-wh-journal, da-hotfix-0825]
- Tactyks says to overlap the Fingers of Gul'dan circles so the imps cluster in melee range of the boss, lock them down with area crowd control and cleave them fast. Chaos Bolt is a higher priority kick than the imps' casts. [L3 high P12.1 | mr-tactyks-video@12:27, mr-tactyks-video@12:48]
- Malefic Wave raises Fire damage taken for a minute. Dodge it with a personal teleport or blink, or take the gateway once the wave has passed its other end. [L3 high P12.1 | mr-tactyks-video@13:09, mr-tactyks-video@13:28]
- Demonic Gateway (spell 1214675) and Malefic Wave (spells 1217384 and 1217345): when Lithiel teleports away, wait for the wave to finish its cast, then take the gateway when its far end is on the safe side. Passing through the gateway protects from the first hit and the Fire vulnerability. [L3 high P12.1 | mr-method, mr-wh-journal, mr-wh-guide]
- Cleave every add down before Malefic Wave touches it, or it gains Malefic Empowerment (spell 1226469), 100% haste. [L3 high P12.1 | mr-method, mr-wh-journal]
- Searing Fel Flame (spell 1216945) pulses damage on the group all fight. Healers should expect constant damage. [L3 high P12.1 | mr-method, mr-wh-journal]
- Defiled Golem before the boss (immune to crowd control): prepare for the channelled Defiled Slam (spells 1294824 and 1294827) and avoid the Fel Beam lines and puddles. [L3 high P12.1 | mr-method, mr-wh-spells]
- Blizzard's 25 August hotfix fixed Malefic Wave sometimes failing to hit players. [L1 high P12.1 | da-hotfix-0825]

## For an Unholy Death Knight
<!-- kind: for_spec:death_knight_unholy -->

- Save the big cooldowns for Destabilized on Kystia and Demonic Rage on Xathuux: both give a damage amplification window of 20 and 15 seconds. [L3 high P12.1 | mr-method, mr-wh-journal]
- Kystia is a target-swap fight: Nibbles first, then Kystia while she is stunned. [L3 high P12.1 | mr-method, mr-wh-guide]
- Priority targets on trash: the Bribed Captain, the Shivan Punisher once it reaches 50% health, and the Corrupted Warlock, which shields itself at 50%. [L3 med P12.1 | mr-method, mr-wh-news-0824]

## Gaps
<!-- kind: gaps -->

Oonolive has no Murder Row guide in his channel listing read on 22 December. The one video used is Tactyks' own guide, read through English speech recognition, which spells some names wrongly.
Spell ids for Drain Life, Fel Beam, Whirlwind, the Eye Beam of Felmaster Lucsei and the Street Sneak's Heartstop Poison buff were not found with an unambiguous mob.
The 13 October Murder Row damage cut is known only from a third-party summary that does not say which ability.
