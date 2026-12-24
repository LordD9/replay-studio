---
patch: "12.1.7"
season: "Midnight Season 2"
dungeons: [ruby_life_pools]
topics: [mythic-plus, timer, season-2-changes, bosses, trash, avoidable-damage, interrupts, dispels, mechanics, spell-ids, dps]
---

# Ruby Life Pools in Mythic+

Retail patch 12.1.7, Midnight Season 2. Ruby Life Pools is a Dragonflight dungeon in the Waking Shores, back in the rotation with design and quality-of-life updates; three bosses: Melidrussa Chillworn, Kokia Blazehoof, Kyrakka and Erkhart Stormvein. Blizzard tuned it more than any other dungeon of this file: the 18 and 25 August hotfixes and the 13 October (12.1.5) hotfix are written as official below, and the mechanics lines from guides written before the October hotfix carry the P12.1 tag. The Method guide of 14 October is the newest guide read (P12.1.5). Spell ids are the ones the combat log carries.

## Timer
<!-- kind: timer -->

- Keystone timer 28 minutes (1680 s). [L1 high | dgb-wago-challenge-mode, dgb-raiderio-static]
- The +2 limit is 22:24 (1344 s) and the +3 limit is 16:48 (1008 s) in the game table; one data site only, Raider.IO does not carry them. [L4 med | dgb-wago-challenge-mode]
- Wowhead's guide also says 28 minutes. [L4 high P12.1 | rlp-wowhead-guide]
- The trash count needs almost everything in the dungeon: all but one of the dragon minibosses and some trash in the first room. A door in front of the first boss opens only once Defier Draghar is dead. [L4 med P12.1 | rlp-wowhead-first-look, rlp-wowhead-guide]

## Season 2 changes (official)
<!-- kind: tuning -->

- Blizzard lists Ruby Life Pools among the returning dungeons with design and quality-of-life updates for Season 2. [L1 high P12.1 | wow-12-1-notes]
- PTR notes before launch: the final explosion location of Kokia's Molten Boulder is shown as soon as the cast begins; Kyrakka gets more time after landing for the final phase before she attacks. [L1 high P12.1 | dgb-wowhead-qol-ptr]
- Hotfix 18 August: Melidrussa's Hailburst cast time raised to 3 seconds (was 2); Flaming Embers radius cut to 5 yards (was 7) with a less random spawn pattern; Kyrakka no longer starts casting right after she lands for the final phase and moves faster when she does; the Earthbound's Imprint debuff can no longer overlap with itself. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 25 August: the Flashfrost Chillweaver nearest Defier Draghar was replaced by a Deepstone Earthshaper and an Earthbound Guardian was moved next to it (enemy forces adjusted to keep the routing); Deepstone Earthshaper health down 8% and Tectonic Strike's vulnerability cut to 25% (was 35%); Flashfrost Chillweaver health down 10%; Primalist Cinderweaver's Living Bomb periodic and explosion damage down 10%. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfixes 14, 19 and 20 August: Thunderhead's Electrical Discharge sometimes failed to hit; Erkhart could Stormslam an unexpected player; the breath spells of Thunderhead and Flamegullet could cancel unexpectedly; all fixed. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 17 September: Blazebound Destroyers and Primalist Flamedancers could fail to count toward enemy forces if nobody was on their threat table when they died; fixed, and their count no longer shows on the default tooltip. [L1 high P12.1 | dgb-hotfixes-12-1]
- Hotfix 13 October (12.1.5): Earthbound's Imprint impact damage down 21% and periodic damage down 13%; Defier Draghar health down 27%; Primalist Cinderweaver's Living Bomb can be dispelled and then does not explode; Storm Warrior's Thunderous Stomp damage down 18%; High Channeler Ryvati's Tempest Stormshield absorbs 15% of maximum health (was 20%); Infused Whelp's Cold Claws cooldown raised (no number given). [L1 high P12.1.5 | dgb-hotfixes-12-1-5]
- Hotfix 13 October (12.1.5): Kokia's Blazebound Firestorm health down 12.5%, its Inferno impact damage down 18% and its periodic damage down 14%. [L1 high P12.1.5 | dgb-hotfixes-12-1-5]
- Wowhead's preview adds, on the PTR: Frigid Shard is now interruptible; Chillstorm deals damage more slowly for longer with a weaker pull; Flamegullet's damage stacks are capped; the Winds of Change push less far; trash to the last boss is easier with no important kicks left. [L4 low P12.1 | rlp-wowhead-first-look]

## Bosses
<!-- kind: avoidable -->

### Melidrussa Chillworn
<!-- kind: boss:2609 -->

- Frigid Shard (372808): an interruptible tank hit; keeping it interrupted cuts the tank's damage. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- Hailburst (396044): a frost wave on everyone and a Hailbomb (384024) under each player that knocks up and gives -50% haste for 20 seconds if touched. Stay grouped so the ice lands in one spot, then rotate around the room as it fills. Its cast is 3 seconds since 18 August. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1]
- Chillstorm (372851): a tornado on a random player that pulls players in and pulses frost damage for 7.5 seconds, then explodes and pushes away. If targeted, drop it away from the group, fight the pull and use healing or defensive cooldowns; do not get knocked into a Hailbomb at the end. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- At 66% and 33% health Awaken Whelps (373046) summons Infused Whelps (npc 189893; 10 of them in Method's tracker) for the tanks to pick up, and Melidrussa channels Frost Overload (373680) inside an Ice Bulwark (372988, an absorb of 10% of her health). Each tick makes everyone take 5% more damage from it; break the shield quickly, so save damage for it. yumytv (PTR) spends all his cooldowns and defensives in this intermission and almost none in the rest of the fight (the tornado is much easier than in Dragonflight); when the Whelps spawn he runs behind the tank so that the tank picks them up. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, hlr-yumytv-s2-dungeons@3:56, hlr-yumytv-s2-dungeons@4:26, hlr-yumytv-s2-dungeons@4:32]
- The Whelps' Cold Claws (1305233 in the journal, 1305234 in the tracker) stack a 2% slow and freeze a player (Frozen Solid, 373593) for 5 seconds at 20 stacks: dispel or use freedom before 20. The Cold Claws cooldown was raised on 13 October. yumytv (PTR) says the stacks only matter when many Whelps are out and the stun lands on the tank, and that the dispel is the one healers forget. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1-5, hlr-yumytv-s2-dungeons@4:42, hlr-yumytv-s2-dungeons@4:52]

### Kokia Blazehoof
<!-- kind: boss:2606 -->

- Ritual of Blazebinding (372863): at 100 energy a 12-yard fire AoE on a random player that summons a Blazebound Firestorm (npc 189886) there. Move to an accessible spot that does not cleave the group, then kill the add. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- The Firestorm casts Blaze Volley (373017), which must be interrupted, and Inferno (384823), a raid hit and a stacking 8-second DoT the healer prepares for; on death it explodes in a 20-yard Burnout (373087). Its health and damage were cut on 13 October. yumytv (PTR): it has two AoE casts, one interruptible and one not, and casts Inferno as soon as it spawns; alone it is not scary but the damage adds up in high keys. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1-5, hlr-yumytv-s2-dungeons@9:44]
- Molten Boulder (372107): a boulder that rolls up to 40 yards and explodes where it hits terrain, knocking back and hurting anyone it touches. Bait it away from your path and kite slowly around an area so there is room to move; the explosion spot shows from the start of the cast. yumytv (PTR): the target cannot steer the boulder, so while healing he rotates to the back of the boss to leave room. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, dgb-wowhead-qol-ptr, hlr-yumytv-s2-dungeons@10:30]
- Searing Blows (372858): four tank hits, each adding a stacking fire DoT (Searing Wounds 372860); tank defensive on every cast. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- Scorched Earth (372820): fire on the ground that hurts every second. [L4 med P12.1 | rlp-wowhead-guide]

### Kyrakka and Erkhart Stormvein
<!-- kind: boss:2623 -->

- Priority: kill the dragon, Kyrakka, whenever it is in range, because she puts the fire circles on players. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide]
- Phase one: Kyrakka flies. Inferno Spit (381602, 381607 or 381862 in the journal) is a 6-second fire DoT on two players that explodes when it ends and leaves Flaming Embers (384773); move out of the group to drop the puddles. Roaring Firebreath (381525): Kyrakka lands near a random player and breathes a frontal; step out of it. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- Erkhart stays on the ground. Stormslam (381512) is a tank hit that stacks +100% nature damage taken for 30 seconds and is a magic debuff: dispel the tank before the next cast. Interrupting Cloudburst (381516) is a raid AoE that interrupts casting for 2 seconds: stop casting when it comes. yumytv (PTR) calls the shout the big killer of the fight: a healer who is casting when it goes off cannot heal the players with debuffs; the base game plays a sound for it and an add-on can remind you. He dispelled the Stormslam debuff on the tank without being sure how deadly it is. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, hlr-yumytv-s2-dungeons@13:10, hlr-yumytv-s2-dungeons@13:24, hlr-yumytv-s2-dungeons@13:31, hlr-yumytv-s2-dungeons@13:34, hlr-yumytv-s2-dungeons@13:41, hlr-yumytv-s2-dungeons@13:45]
- Winds of Change (381517): a wind for 8 seconds that pushes players and the puddles. Method gives the order: first towards the north-west (the balcony), then south-west, south-east, north-east, and repeat; place your Inferno Spit puddles so the next wind pushes them away from the group. The puddles need only be mostly out of the way. yumytv (PTR) says the winds always turn counterclockwise seen from the entrance, so drop the puddles where the next wind carries them away from the group, and do not get cut off from the team by bad drops. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker, rlp-wowhead-first-look, hlr-yumytv-s2-dungeons@12:23, hlr-yumytv-s2-dungeons@12:37, hlr-yumytv-s2-dungeons@12:56, hlr-yumytv-s2-dungeons@13:05, hlr-yumytv-s2-dungeons@14:39]
- Phase two: Erkhart mounts Kyrakka and Inferno Spit hits three players until they die. Method puts the switch after one boss reaches 50% health, Wowhead's journal at 40%. Pool damage, healing and defensives. yumytv (PTR) is unsure between 40% and 50%, starts his cooldowns when the boss jumps on the dragon and finds the healing heavier from then on, with three players on the debuffs instead of two. [L4 low P12.1.5 | rlp-method-guide, rlp-wowhead-guide, hlr-yumytv-s2-dungeons@13:49, hlr-yumytv-s2-dungeons@14:19]

## Trash before Melidrussa
<!-- kind: boss:2609 -->

- Primal Juggernaut (lieutenant, immune to CC): Excavating Blast (1305201) is an AoE with an 8-second DoT and circles under two random players; Crushing Smash (372730) is a tank hit: defensive. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker]
- The first pull of the dungeon (the earth pack) is the most dangerous for the healer: AoE blasts arrive together with single-target debuffs on one player, so send nearly all your cooldowns in the first minute; yumytv (PTR, Preservation Evoker) used the shield trinket on the first global and the external on the debuffed player, and says a healer who has not spent most of them has probably played it wrong. [L3 med P12.1 | hlr-yumytv-s2-dungeons@1:35, hlr-yumytv-s2-dungeons@1:40, hlr-yumytv-s2-dungeons@1:46, hlr-yumytv-s2-dungeons@1:56, hlr-yumytv-s2-dungeons@2:26]
- Deepstone Earthshaper: Tectonic Strike (1305225) stacks damage taken on the tank (25% for 8 seconds since 25 August, was 35%); tank defensive, short internal cooldown of about 16 seconds. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1]
- Earthbound Guardian: Earthbound's Imprint (1307205) is an 8-second nature DoT on a random player; focus healing on the target and use defensives if two overlap (the debuff no longer overlaps with itself, and was cut 21% and 13% on 13 October). [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1-5]
- Flashfrost Chillweaver: interrupt Ice Shield (372743), a channelled absorb on a random ally that also makes it immune to CC for 15 seconds, or CC the cast; spare interrupts on Frostbolt (371984). [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- Infused Whelp: Cold Claws (1305234) stacks a 2% magic slow that freezes at 20; dispel or freedom before 20. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- Defier Draghar (lieutenant, immune to CC): Steel Barrage (372047) is a channel on the tank that pulses fire AoE and spawns circles; defensive and dodge the circles. Blazing Rush (372087) charges in a line through a random player: bait it toward a wall and step out; it bleeds 10 seconds. He must die to open the door to Melidrussa. yumytv (PTR) adds that the healer stands so that the charge does not run through casters the tank left alone, since the charge pulls them anyway and can go through the wall onto the DPS. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1-5, hlr-yumytv-s2-dungeons@2:56, hlr-yumytv-s2-dungeons@3:26]
- Scorchling: Fiery Demise (1307372) leaves a puddle on death. [L4 med P12.1.5 | rlp-method-tracker]

## Trash before Kokia
<!-- kind: boss:2606 -->

- Primalist Cinderweaver: interrupt Cinderbolt (384194). Living Bomb (373693) is a 6-second magic DoT; dispel it, which no longer triggers the explosion since 13 October, and avoid cleaving allies if it will go off. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1-5]
- Ashseer Flamelasher: Flaming Barrage (385536) is a 10-second channel on the tank: stop it with crowd control. On death Blaze of Glory (373972) gives a magic absorb and CC immunity and puts circles for 15 seconds: avoid the swirlies or purge it to end the cast. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- Blazebound Destroyer (lieutenant, immune to CC): Inferno (373692) is a party hit with a 5-second DoT: defensive, heal through it. Interrupt Fiery Blast (1305955) when spare. On death Burnout (373614) explodes in 20 yards after 5 seconds: leave. It summons three Scorchlings (384139). yumytv (PTR) says players usually did not kick Fiery Blast, a tank hit that was healed through, and wants one Cinder caster at most in a pull. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, hlr-yumytv-s2-dungeons@5:33, hlr-yumytv-s2-dungeons@5:40, hlr-yumytv-s2-dungeons@5:44]
- When a Flamelasher's fire debuff lands on a player just before the big caster's AoE, that player lost about half his health per tick even with many HoTs and defensives: yumytv (PTR) sends the external on him the moment the debuff goes on and ramps AoE healing, so be ready before the tank pulls such a pack. [L3 med P12.1 | hlr-yumytv-s2-dungeons@5:48, hlr-yumytv-s2-dungeons@6:18, hlr-yumytv-s2-dungeons@6:33, hlr-yumytv-s2-dungeons@8:14]
- Flamegullet (lieutenant, immune to CC): Flame Breath (391723) is a frontal on a random player; Fire Maw (392394) is a tank hit and 6-second DoT; at 50% health Molten Blood (392569) gives AoE fire hits every 3 seconds, each 15% stronger up to 150%: save offensive and defensive cooldowns for that point. yumytv (PTR) says he does little before 50% and can be pulled with other packs, so the healer saves cooldowns for that point, above all when the group lacks damage. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker, hlr-yumytv-s2-dungeons@7:14]
- Method recommends avoiding two Lieutenants near this area: Thunderhead and Ruinous Stormbringer. [L4 med P12.1.5 | rlp-method-guide]
- Thunderhead (lieutenant, immune to CC): Storm Breath (391726) frontal on a random player; Thunder Jaw (392395) tank hit with a large knockback; Rolling Thunder (392641) is a 45-second magic DoT on two players that does an AoE nature hit and a 10-second DoT when removed or when it ends, so stagger the dispels. yumytv (PTR) dispels one of its two debuffs, presses a healing cooldown, then dispels the other and presses another, because each dispel puts a heavy DoT on the whole group and two of them stack; most PTR groups skipped it by running past behind a tree. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker, hlr-yumytv-s2-dungeons@8:14, hlr-yumytv-s2-dungeons@8:44, hlr-yumytv-s2-dungeons@9:14]
- Ruinous Stormbringer (lieutenant, immune to CC): interrupt Storm Bolt (385310); Lightning Rod (385313) is a 6-second DoT ending in a large nature hit: defensive; Thunderstorm (385311) at 100 energy is a 20-yard AoE and knockback. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker]

## Trash before Kyrakka and Erkhart
<!-- kind: boss:2623 -->

- Storm Warrior: Thunder Stomper (1307476) now and then makes an AoE nature hit, with a 16-second internal cooldown; its damage was cut 18% on 13 October. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1-5]
- Primal Thundercloud: Stormcloud Barrier (391031) is a magic absorb of 85% of its health; purging it triggers Stormcloud Detonation (392399), which charges the furthest player and destroys the cloud. Many clouds losing their shield together make heavy damage. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide, rlp-method-tracker]
- Tempest Channeler (lieutenant, immune to CC): Thunder Blast (392576) on the tank, spare interrupts; Lightning Torrent (1306366) is a 7-second channel on a random player: defensive; Summon Thunderclouds (1307502) adds two Primal Thunderclouds. yumytv (PTR): the Storm Warriors pulse AoE with each stomp and the beam hurts one player a lot, so use the external and press defensives when you are in such a pull. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker, hlr-yumytv-s2-dungeons@11:05, hlr-yumytv-s2-dungeons@11:15, hlr-yumytv-s2-dungeons@11:33, hlr-yumytv-s2-dungeons@11:38]
- High Channeler Ryvati (lieutenant, immune to CC): Lightning Torrent as above; Tempest Stormshield (1310355) is an absorb of 15% of her health that pulses damage and ends in an AoE and a 4-second stun if it is not burned down in time; Summon Thunderclouds (1307511) adds four Primal Thunderclouds. [L4 high P12.1.5 | rlp-method-guide, rlp-method-tracker, dgb-hotfixes-12-1-5]

## Casts to interrupt or stop (ids)
<!-- kind: interrupts_and_stops -->

- Wowhead's interrupt table: Ice Shield (372743, Flashfrost Chillweaver), Frigid Shard (372808, Melidrussa), Fiery Blast (1305955, Blazebound Destroyer), Blaze Volley (373017, Kokia's Firestorm). [L4 high P12.1 | rlp-wowhead-guide]
- Wowhead's dispel and purge table: Cold Claws (1305234, magic), Rolling Thunder (392641, magic), Stormslam (381515 in the table, 381512 in the journal; magic), Blaze of Glory (373972, purge), Stormcloud Barrier (391031, purge). [L4 high P12.1 | rlp-wowhead-guide]
- Method's tracker adds spare kicks on Frostbolt (371984), Cinderbolt (384194), Storm Bolt (385310) and Thunder Blast (392576), and stops on Flaming Barrage (385536) and Ice Shield. [L4 med P12.1.5 | rlp-method-tracker]

## Spell ids checked against the game files
<!-- kind: spell_ids -->

- Melidrussa: Frigid Shard 372808, Hailburst 396044, Hailbombs 384024, Chillstorm 372851, Storm's Eye 372963, Awaken Whelps 373046, Frost Overload 373680, Ice Bulwark 372988, Cold Claws 1305233 and 1305234, Frozen Solid 373593. [L1 high | rlp-wowhead-spells, dgb-wago-spellname]
- Kokia: Ritual of Blazebinding 372863, Blaze Volley 373017, Inferno 384823, Burnout 373087, Scorched Earth 372820, Molten Boulder 372107, Searing Blows 372858, Searing Wounds 372860. [L1 high | rlp-wowhead-spells, dgb-wago-spellname]
- Kyrakka and Erkhart: Inferno Spit 381602, 381607 and 381862, Flaming Embers 384773, Roaring Firebreath 381525, Winds of Change 381517, Interrupting Cloudburst 381516, Stormslam 381512 and 381515. [L1 high | rlp-wowhead-spells, dgb-wago-spellname]
- Trash to interrupt, purge or dispel: Ice Shield 372743, Frostbolt 371984, Cinderbolt 384194, Living Bomb 373693, Fiery Blast 1305955, Storm Bolt 385310, Thunder Blast 392576, Blaze of Glory 373972, Rolling Thunder 392641, Stormcloud Barrier 391031, Flaming Barrage 385536. [L1 high | rlp-wowhead-spells, dgb-wago-spellname]
- Other trash: Crushing Smash 372730, Excavating Blast 1305201, Tectonic Strike 1305225, Earthbound's Imprint 1307205, Steel Barrage 372047, Blazing Rush 372087, Fiery Demise 1307372, Inferno 373692, Burnout 373614, Summon Scorchlings 384139, Flame Breath 391723, Fire Maw 392394, Molten Blood 392569, Storm Breath 391726, Thunder Jaw 392395, Lightning Rod 385313, Thunderstorm 385311, Thunder Stomper 1307476, Stormcloud Detonation 392399, Lightning Torrent 1306366, Summon Thunderclouds 1307502 and 1307511, Tempest Stormshield 1310355. [L1 high | rlp-wowhead-spells, dgb-wago-spellname]

## For an Unholy Death Knight
<!-- kind: for_spec:death_knight_unholy -->

- Wowhead's Unholy page says nothing Death Knight specific can be done in Ruby Life Pools. [L3 med | wowhead-unholy-mplus]
- Mind Freeze is the Unholy kick for Ice Shield, Frigid Shard, Fiery Blast and Blaze Volley; Death Knights bring no purge or dispel, so Blaze of Glory, Stormcloud Barrier, Cold Claws, Living Bomb, Rolling Thunder and Stormslam need other classes. [L5 low]
- Priority targets: Kyrakka whenever in range; Kokia's Blazebound Firestorm add; the Ice Bulwark of Melidrussa when Frost Overload starts; the Primal Thunderclouds only after their shields are purged. [L4 high P12.1.5 | rlp-wowhead-guide, rlp-method-guide]
- Cooldown windows the guides give: burst Melidrussa's Ice Bulwark at 66% and 33%; use offensive and defensive cooldowns when Flamegullet reaches 50% health; pool damage, healing and defensives for the second phase of Kyrakka and Erkhart. [L4 high P12.1.5 | rlp-method-guide]

## Gaps
<!-- kind: gaps -->

The Oonolive channel has no Ruby Life Pools guide in its last 300 videos, so its only video source is yumytv's healer walk-through of the 12.1 PTR (Preservation Evoker, +19 and +20 keys), which predates the 13 October tuning; Tactyks' YouTube guide to the dungeon is the same author as the Method guide and was not transcribed. Method's Ruby Life Pools tracker page carries no date on the cached copy; the guide page says 14 October. A 29-minute timer figure was not found in any allowed source read; the game files and Raider.IO both say 28.
