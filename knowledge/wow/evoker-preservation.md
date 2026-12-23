---
patch: "12.1.7"
season: "Midnight Season 2"
specs: [evoker_preservation]
topics: [mythic-plus, healing, cooldowns, defensives, interrupts, utility, hero-talents, gear, mistakes]
---

# Preservation Evoker in Mythic+

Retail patch 12.1.7, Midnight Season 2. Two recognised Preservation authors carry this file, and they are independent of each other. Voulk writes the Wowhead guides (healing theorycrafter, author of the QE Live gearing app). Cryve writes the Method guide (raider.io Cryve, Twisting Nether EU: 4,067.8 Mythic+ score in Season 1, rank 10 in the world and 4 in EU among Preservation Evokers; 3,445.6 in Season 2). SimulationCraft has no Preservation priority list and does not model healing, so it is cited only for spell data: ids, base cooldowns, durations and the talent tree. Where the sources differ, Wowhead is written first and both values are given at low confidence. Tag `P12.1` or `P12.1.5` marks a claim whose newest source predates 12.1.7. No video source is used: see the end of the file.

## Patch and season
<!-- kind: patch -->

- Method dates its Preservation guide 2 December 2026 for patch 12.1.7 and says 12.1.7 has no Preservation class changes, so Flameshaper stays the default for raid and Mythic+. [L3 med | prv-method-intro]
- Wowhead's Preservation pages were updated 17 December 2026 for Midnight Season 2 and print no patch number. 12.1.7 has been live since 1 December. [L3 med | prv-wh-overview, prv-wh-mplus]
- SimulationCraft at the 12.1.7 commit has Evoker priority lists for Devastation and Augmentation only. There is no Preservation list, so no simulator ranks Preservation healing. [L4 high | prv-simc-evoker-apls]
- SimulationCraft's spell data for 12.1.7 (build 12.1.7.71586) lists 81 Preservation talent entries. That list is the reference for which abilities exist this patch. [L4 med | prv-simc-evoker-spelldata]

## Role in Mythic+
<!-- kind: role -->

- Wowhead calls Preservation generally not a top-tier Mythic+ spec: strong damage, flexible healing and a lot of crowd control, but no good group buff like Mark of the Wild (spell 1126), so throughput has to make up for it. It adds that several Preservation players finish in the top 0.1% every season. [L3 high | prv-wh-mplus]
- Wowhead strengths in Mythic+: Rewind (spell 363534), Dream Breath (spell 355936) and Zephyr (spell 374227) are among the strongest healing spells in the game; broad utility; strong mobility; a short-cooldown damage spell in Fire Breath (spell 357208); and Obsidian Scales (spell 363916) against one-shot abilities in high keys. [L3 high | prv-wh-mplus]
- Wowhead weaknesses in Mythic+: limited range, a weak group buff in Blessing of the Bronze (spell 364342), and spec mechanics that need several spells combined just to move health bars. [L3 high | prv-wh-mplus]
- Wowhead: Preservation excels at damage you know is coming and has fewer answers to sharp damage on one player. [L3 high | prv-wh-rotation]
- Method describes the spec as a highly mobile, HoT-focused, preparation-based healer that is at its best when the group is stacked. Wowhead agrees that its strong healing casts prefer a stacked group and that healing lacks when the group is spread. [L3 high | prv-method-intro, prv-wh-overview]
- All Preservation spells have a 30-yard range, the shortest of any healing spec. Wowhead says it matters little in some fights and a lot in others, and calls it an occasional annoyance in Mythic+. Ask party members to stay a little closer so Dream Breath hits them. [L3 high | prv-wh-rotation, prv-method-intro]
- Wowhead's answer to range: stand centrally, use Hover (spell 358267), Verdant Embrace (spell 360995), Rescue (spell 370665) and Zephyr, and put a HoT or an Echo on a priority target before they leave range. [L3 med | prv-wh-rotation]
- Group utility: Zephyr, Time Dilation (spell 357170), Time Spiral (spell 374968) and Blessing of the Bronze, plus Fury of the Aspects (spell 390386) as a Bloodlust. [L3 high | prv-method-intro, prv-wh-abilities]
- Fury of the Aspects shares its lockout with Heroism and Bloodlust; its base cooldown is 300 seconds and it lasts 40 seconds. [L3 high | prv-wh-abilities, prv-simc-evoker-spelldata]
- Preservation has no combat resurrection. Return (spell 361227) works only outside combat. [L3 med | prv-wh-abilities]
- Mastery: Life-Binder raises healing on targets with a lower health percentage than the Evoker, so staying healthy keeps Mastery up. Wowhead calls it a pass or fail mechanic; the simulator applies it as a bonus against targets below the Evoker's health percentage. [L3 high | prv-wh-stats, prv-method-stats, prv-simc-evoker-module]
- Method names Leech and Avoidance as very strong for the same reason, and prefers a piece with them over a slightly higher item level piece without a tertiary. [L3 med | prv-method-stats]

## Resources and core loop
<!-- kind: core_loop -->

- Mana and Essence are the two resources. Echo (spell 364343) costs 2 Essence, Emerald Blossom (spell 355913) 3 and Disintegrate (spell 356995) is the damage spender. [L4 high | prv-simc-evoker-spelldata, prv-method-playstyle]
- Essence Burst (spell 369297) makes the next Essence spell free, in Essence and in mana. Method: Reversion (spell 367364) gives a 15% chance per cast (also on echoed copies) and Living Flame (spell 361469) 20%. Wowhead names the same two sources. [L3 high | prv-method-playstyle, prv-wh-rotation]
- Empowered spells (Dream Breath, Fire Breath) do the same total healing or damage at every rank; a higher rank puts more of it up front. Cast Dream Breath at rank 1 unless you need the extra up-front healing. [L3 high | prv-method-playstyle, prv-wh-abilities, prv-wh-stats]
- Cast Fire Breath at the maximum rank in Mythic+; it gives Leaping Flames (spell 369939). [L3 high | prv-wh-rotation, prv-method-playstyle]
- Echo puts a buff on an ally. The next healing spell you cast on any target is duplicated onto every Echo target. Echo duplicates the talents of the spell it copies. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Only Living Flame, Verdant Embrace, Reversion and Dream Breath consume Echo buffs. Emerald Blossom does not, and Essence spells cannot be echoed. [L3 high | prv-wh-rotation, prv-simc-evoker-spelldata]
- Lifebind (spell 373270) does not echo. Verdant Embrace bonds you with an ally for 8 seconds so that your healing on either of you heals the other for 60% of the amount. [L3 high | prv-wh-rotation, prv-method-playstyle, prv-simc-evoker-spelldata]
- Echo's copy strength: Method says Temporal Anomaly's Echoes copy at about half strength. Wowhead's ability page says 30%, or 45% with two ranks of Time Lord (spell 372527), through Resonating Sphere, a talent that is not in the 12.1.7 tree. [L3 low | prv-method-playstyle, prv-wh-abilities, prv-simc-evoker-spelldata]
- Temporal Anomaly (spell 373861): a vortex that sends a shield and Echoes down a line, up to 5 targets for Echo. Base cooldown 15 seconds, 1.5-second cast, 7.5% base mana. [L3 high | prv-wh-overview, prv-method-playstyle, prv-simc-evoker-spelldata]
- Reversion extends itself by 2 seconds on a critical heal and holds two charges. Golden Hour (spell 378196) adds a heal of recent damage taken (15% in Wowhead's text). Grace Period (spell 376239) gives 10% more healing on Reversion targets, 21% with two. [L3 high | prv-wh-abilities, prv-wh-rotation, prv-method-playstyle]
- Merithra's Blessing (spells 1256577, 1256581): Essence spells have a 20% chance to upgrade your next Reversion into it. It heals the target, then bounces 4 more times to the lowest-health allies, and each Reversion also reduces damage taken by 1% (2% when doubled by Echo) and heals that amount. Dream Breath always procs it. [L3 high | prv-method-talents, prv-method-playstyle, prv-wh-rotation, prv-wh-abilities]
- The Merithra's Blessing buff (spell 1256579) lasts 30 seconds. [L1 high | prv-wow-12-1-5-notes, prv-simc-evoker-spelldata]
- Living Flame is a filler for damage and for healing. Cast on an enemy it refunds a lot of mana; Ancient Flame (spell 369990) shortens its cast after Emerald Blossom or Verdant Embrace. [L3 high | prv-wh-rotation, prv-wh-abilities, prv-method-playstyle]
- Twin Echoes (spell 1242031): Emerald Blossom gives your next Echo an extra target, and the buff stacks to 2. Emerald Blossom is therefore the Essence spell to weave into an Echo ramp. [L3 high | prv-wh-rotation, prv-method-playstyle, prv-method-talents]

## Changes since Season 1 that old advice misses
<!-- kind: tuning -->

- Dream Breath's up-front healing was cut by 50% and its periodic healing raised by 118%, so it is a HoT spell first. [L1 high P12.1 | prv-wow-12-1-notes]
- Wowhead says the Season 2 buff to the Dream Breath HoT (with a smaller up-front heal) fits next to Verdant Embrace and Merithra's Blessing, which are the burst heals. [L3 high | prv-wh-overview]
- The Apex talent Merithra's Blessing now raises all Dream Breath healing by 60% (was 250%, and applied to the instant part only). [L1 high P12.1 | prv-wow-12-1-notes]
- Font of Magic (spell 375783) now also cuts the empower time of Dream Breath and Fire Breath by 20%. [L1 high P12.1 | prv-wow-12-1-notes]
- Wowhead calls Font of Magic (spell 375783) still very niche after the Season 2 change. [L3 med | prv-wh-overview]
- Spiritual Clarity (spell 376150) takes 6 seconds off Dream Breath's cooldown (was 10). Temporal Barrier (spell 1291636) absorbs 30% more. Inner Flame (spell 1242745) raises periodic healing by 50% (was 60%). [L1 high P12.1 | prv-wow-12-1-notes]
- Fluttering Seedlings (spell 359793) healing is now raised by Titan's Gift (spell 443264). [L1 high P12.1 | prv-wow-12-1-notes]
- Flameshaper values at 12.1.0: Consume Flame (spell 444088) heals for 240% of the amount consumed (was 200%); Expanded Lungs (spell 444845) gives 20% (was 30%); Conduit of Flame (spell 444843) gives 10% critical chance (was 15%); Fulminous Roar (spell 1218447) gives 15% (was 20%); Twin Flame (spell 1265979) is 20% weaker. Fluttering Seedlings can trigger Consume Flame. [L1 high P12.1 | prv-wow-12-1-notes]
- 12.1.5 cut Merithra's Blessing duration to 30 seconds (was 1 minute) and stopped Consume Flame from double dipping on healing increases already on the target. [L1 high P12.1.5 | prv-wow-12-1-5-notes]
- Wowhead's current recommendation in all content is Flameshaper. It says this is a change from Season 1. [L3 high | prv-wh-rotation]
- Wowhead's rotation page says Midnight removed several buttons. In the 12.1.7 spell data Preservation's tree has no Spiritbloom (spell 367226) entry and Emerald Communion (spell 370960) is not in the Evoker dump. [L3 med | prv-wh-rotation, prv-simc-evoker-spelldata]
- Emerald Communion: a Blizzard hotfix of 27 August 2026 fixed its visual, but no 12.1.7 guide mentions it and the 12.1.7 spell data does not list it. Its state on 12.1.7 is not settled here. [L4 low | prv-wow-hotfixes-12-1, prv-simc-evoker-spelldata, prv-method-playstyle]
- Spiritbloom: Wowhead's Mythic+ page still tells you to save "bursty group heals like Spiritbloom" for the Devour affix. The 12.1.7 spell data gives Spiritbloom no Preservation talent entry, and no other 12.1.7 Wowhead or Method Preservation page names it. [L3 low | prv-wh-mplus, prv-simc-evoker-spelldata, prv-wh-rotation, prv-method-playstyle]

## Healing priority
<!-- kind: priority -->

- Preservation heals by preparing first and cashing in the preparation when damage hits. A ramp is a set of Echoes placed before damage, then consumed by one strong spell. [L3 high | prv-method-playstyle, prv-wh-rotation]
- Method splits Mythic+ healing in two layers. Layer 1 is maintenance: Reversion on the whole group (double on important targets), Dream Breath HoTs on before damage, Fire Breath on enemies. Layer 2 answers damage with the other spells. [L3 med | prv-method-playstyle]
- Open a pull with Temporal Anomaly then Reversion. Wowhead: this gives 100% Reversion uptime on the group and a frequent shield. Method: even though the Echoes are about half strength, the Grace Period amp and Merithra's Blessing's passive keep full value. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Temporal Anomaly timing in Mythic+: Wowhead casts the Temporal Anomaly and Reversion pair on cooldown. Method keeps Temporal Anomaly for Reversion coverage while the blanket needs refreshing, uses its Echoes with Dream Breath or Verdant Embrace once the blanket is up, and with Nozdormu's Teachings (spell 376237) fits one Temporal Anomaly between Dream Breath and Fire Breath. [L3 med | prv-wh-rotation, prv-method-playstyle]
- Cast Temporal Anomaly a few seconds before the pull so the fight opens with Echoes. [L3 med | prv-wh-rotation]
- Before heavy damage, put Dream Breath on the group, then follow with Emerald Blossom. Wowhead: this heals a lot even when the group is not stacked, through Consume Flame; handle most dangerous mechanics with several Emerald Blossoms in a row. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Consume Flame (spell 444088) is the Flameshaper mechanic: Emerald Blossom and Verdant Embrace turn part of an active Dream Breath HoT into immediate healing. [L3 high | prv-method-talents, prv-wh-overview, prv-wh-rotation]
- Spend Essence Burst on Emerald Blossom, which costs more and gains more from being free, unless you already hold 2 Twin Echoes; then spend it on Echo. In Mythic+, if there is nothing to heal, spend it on Disintegrate (spell 356995). Spend existing Bursts before casting spells that make more. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Echo follow-up in Mythic+: Method's order is Dream Breath for most group healing, Merithra's Blessing right after a big hit, and Verdant Embrace for strong single-target healing. Wowhead's example for a spot heal is Echo on one ally then Verdant Embrace on another. Both agree that Echo then Reversion is the mini-heal after damage. [L3 high | prv-method-playstyle, prv-wh-rotation]
- Raid ramps: do not use Dream Breath to finish Echoes. Cast it after you have consumed them, and use it to start the next ramp, because it hands you a Merithra's Blessing proc to consume them with. In Mythic+ Method does use Dream Breath as the Echo follow-up for group healing (line above). [L3 high | prv-wh-rotation, prv-method-playstyle]
- To farm Merithra's Blessing procs while nobody needs healing, cast Disintegrate (Method) or Living Flame on the boss (Wowhead, for Essence Burst). [L3 med | prv-method-playstyle, prv-wh-rotation]
- Spot healing after a missed interrupt or a tank hit: Reversion at once (Golden Hour gives back the damage just taken), or Echo then Reversion if you have the global. Then Verdant Embrace, Time Dilation, or Living Flame if all else is down. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Single target default: Echo then Reversion gives double Reversion and 21% more healing from Grace Period. Do it unless the target would die first; then stabilise with a strong heal and apply it after. [L3 high | prv-method-playstyle, prv-wh-abilities]
- Tank healing: keep double Reversion; keep Lifebind through Verdant Embrace (optional); keep Dream Breath rolling (optional); layer spot heals on top. [L3 med | prv-method-playstyle]
- Lifespark (spell 443177): Reversion ticks can make the next Living Flame instant and stronger. Method calls it a strong single-target talent, Wowhead adds that it is much more prominent in dungeons. [L3 high | prv-method-playstyle, prv-wh-abilities, prv-wh-rotation]
- Stasis (spell 370537) window: with Inner Flame, pressing Stasis starts a 15-second window of 50% stronger HoTs, and Method calls Stasis "two cooldowns in one" when you use that window first and keep the release for later. In its raid section Wowhead says to cast as many Emerald Blossoms as possible in the window and cast Merithra's Blessing to refill Bursts, and to release Stasis once you are out of Bursts and have spent your Merithra's Blessing proc. [L3 med | prv-wh-rotation, prv-method-playstyle]
- Mana: line casts up with the boss's or pack's damage rather than casting Temporal Anomaly on cooldown all the time. Energy Loop (spell 372233) is the only active mana talent: Disintegrate returns mana. Method makes it the default whenever mana is a concern, especially in Mythic+. Wowhead says it costs about 2% healing. [L3 high | prv-wh-rotation, prv-method-talents, prv-wh-abilities]
- Positioning: Dream Breath is a cone and Temporal Anomaly a straight line, so aim them through melee and still clip the ranged. Verdant Embrace moves you, so stay close to the group. Dream Simulacrum (spell 1241669) stops the movement. [L3 high | prv-method-playstyle, prv-wh-abilities]
- The record cannot show the position of the group or the damage you saw coming. Whether a ramp was placed in time needs the replay or the log timeline, not this file. [L5 low]

## Cooldowns and when to press them
<!-- kind: cooldowns -->

- Wowhead: plan cooldowns for the most dangerous moments instead of keeping them back "just in case", which costs mana and raises the chance of a death. Method: in Mythic+ you plan them yourself, shorter ones first, medium next, the longest last. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Rewind (spell 363534): one of the strongest healing cooldowns in the game and a top 3, per Wowhead. Press it right after a heavy hit or burst when the last 5 seconds hold the most damage, not early in a long channel. It can also stabilise a tank in Mythic+ if you will not need it for the next couple of minutes. Common mistakes: light chip damage and pressing too soon. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Rewind's base cooldown is 240 seconds, 40-yard range, and the cooldown resets when an encounter ends. [L4 med | prv-simc-evoker-spelldata]
- Rewind heals a share of the damage taken in the last 5 seconds as a HoT. The share and the dungeon bonus differ: Wowhead says 33% and doubled in dungeon content; Method says three times as strong in Mythic+; the spell data says 30% and an increase of 200% when not in a raid. [L3 low | prv-wh-rotation, prv-method-playstyle, prv-simc-evoker-spelldata]
- Temporal Artificer (spell 381922) shortens Rewind's cooldown. Method: it is the default raid pick if it lines Rewind up, but in Mythic+ take it only for boss timing or an extra use. [L3 med | prv-wh-abilities, prv-method-talents]
- Stasis or Dream Flight: one talent node holds both. Wowhead calls Stasis the default in Mythic+. Method makes Stasis the default in raid too, with Dream Flight better when the group is stacked. [L3 high | prv-wh-abilities, prv-wh-talents, prv-method-playstyle]
- Stasis stores the next 3 helpful spells at no cost and no cooldown, releases them in the order stored, and its base cooldown is 90 seconds. It does not store Dream Flight or Rewind, and it cannot be a damage cooldown. [L3 high | prv-wh-rotation, prv-method-playstyle, prv-simc-evoker-spelldata]
- Stasis details: after the third spell you have 30 seconds to release; targeted spells go to the original targets and ignore range and line of sight; empowered spells keep their rank. [L3 high | prv-method-playstyle, prv-wh-rotation, prv-wh-abilities]
- Mythic+ Stasis combo: store Temporal Anomaly and at least one Dream Breath at rank 1, with the third slot flexible (Merithra's Blessing in Wowhead's example, Verdant Embrace in Method's). Dream Breath gives a Merithra's Blessing proc, Temporal Anomaly spreads Echoes, Verdant Embrace adds Lifebind. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Flameshaper in Mythic+ with Echoes already placed: Method has the Echoed Dream Breath first, then Emerald Blossom to consume part of it, then Temporal Anomaly, and Merithra's Blessing after the release. [L3 med | prv-method-playstyle]
- Do not load Stasis at full health just to have it ready: it wastes globals. Load it in a real healing window and release it for the next damage event. [L3 high | prv-method-playstyle]
- Stasis dispel tricks: Cauterizing Flame (spell 374251) does not go on cooldown if it removes nothing, so three stored casts can clear a group. Store it twice on one target to dispel three applications in a row. [L3 med | prv-wh-rotation, prv-method-playstyle]
- Dream Flight (spell 359816): a flight of 15 to 50 yards that heals everyone under you with a large HoT, on a 120-second cooldown. You absorb damage up to your health while in the air and lose it on landing. Put HoTs on first, aim for a stacked group, and check the line and landing spot. [L3 high | prv-wh-rotation, prv-method-playstyle, prv-simc-evoker-spelldata]
- Tip the Scales (spell 370553): base cooldown 120 seconds. Alone it only makes the next empowered spell instant at max rank; Method calls that minor. [L3 high | prv-wh-abilities, prv-method-playstyle, prv-simc-evoker-spelldata]
- Chronowarden turns Tip the Scales into a throughput cooldown through Temporal Burst (spell 431695): haste, movement speed and cooldown recovery that decay over 30 seconds. Chronoboon (spell 1260484) takes 30 seconds off, about 90 seconds. Start the HoTs first, press it as damage starts, and cast an Empower at once so it goes on cooldown. [L3 high | prv-wh-abilities, prv-method-playstyle]
- Time Dilation (spell 357170): single-target external, 8 seconds, 60-second recharge, 50% of damage deferred over its duration. Wowhead: low cooldown, so use it regularly on a target about to take a big hit, often the tank. Just in Time (spell 376204) adds a second charge. [L3 high | prv-wh-rotation, prv-method-playstyle, prv-simc-evoker-spelldata]
- Zephyr (spell 374227): 120-second cooldown, 8 seconds, 20% less area damage taken for you and the nearest allies. Cast before AoE damage; Wowhead says to take it in every dungeon and lists effects it reduces in each Season 2 dungeon. [L3 high | prv-wh-mplus, prv-wh-rotation, prv-simc-evoker-spelldata]

## Damage contribution
<!-- kind: damage -->

- Wowhead says Preservation adds decent damage; Method says healer damage is tuned very low in Midnight, so Mastery's lack of damage matters little. Method's rule: convert free globals into damage without hurting healing. [L3 med | prv-wh-mplus, prv-method-stats, prv-method-playstyle]
- Method's damage order: Fire Breath on cooldown, Deep Breath (spell 357210) when it hits 2 or more targets, then Disintegrate (with Energy Loop) or Living Flame as fillers. [L3 high | prv-method-playstyle]
- Fire Breath is the main damage button: 30-second charge, a DoT on the target, and Wowhead calls it a key cast that also heals the party. Its total damage does not change with rank. [L3 high | prv-wh-abilities, prv-wh-rotation, prv-method-playstyle, prv-simc-evoker-spelldata]
- Leaping Flames (spell 369939): a rank 3 Fire Breath makes the next Living Flame hit 3 more targets, for damage or a group heal. Wowhead calls it the most powerful damage talent, and Method treats it as mandatory. [L3 high | prv-wh-abilities, prv-method-talents]
- Other damage talents: Chrono Flame (spell 431442), Scarlet Adaptation (spell 372469) and Lifeforce Mender (spell 376179) give Wowhead's "great damage outside Fire Breath". [L3 med | prv-wh-mplus, prv-method-playstyle]
- Disintegrate: do not cast it without Energy Loop in raid (Method). In Mythic+ it is the Essence sink when no healing is needed. [L3 med | prv-method-playstyle]
- Azure Strike (spell 362969): instant, low damage, a slow and a mobility filler. Wowhead calls its damage poor. [L3 high | prv-wh-abilities, prv-method-playstyle]
- Voidbound affix: swap to the priority add since Preservation adds decent damage. If the group struggles, hold Fire Breath for it, which should rarely be needed. [L3 high | prv-wh-mplus]
- Deep Breath with Terror of the Skies (spell 371032) is an area stun; Stretch Time (spell 410352) makes Deep Breath stagger damage taken. [L3 high | prv-wh-abilities, prv-method-talents, prv-wh-mplus]

## Defensives
<!-- kind: defensives -->

- Obsidian Scales (spell 363916): 30% less damage taken for 12 seconds, 90-second recharge. Obsidian Bulwark (spell 375406) adds a second charge; the charges recharge one after the other. [L3 high | prv-method-playstyle, prv-wh-abilities, prv-simc-evoker-spelldata]
- Renewing Blaze (spell 374348): heals back over time the damage Obsidian Scales prevented (heal over 8 seconds, spell 374349). Method says to effectively always take it; Wowhead says it makes Obsidian Scales one of the strongest defensives in the game. Foci of Life (spell 375574) speeds the healing up. [L3 high | prv-method-playstyle, prv-wh-abilities, prv-method-talents, prv-simc-evoker-spelldata]
- Press defensives before the hit. Method: the spec survives damage it expects far better than damage it reacts to late. [L3 high | prv-method-playstyle]
- Merithra's Blessing gives passive damage reduction while Reversion is on you, so keep Reversion on yourself in dangerous moments. [L3 high | prv-method-playstyle, prv-wh-abilities]
- Other self-protection: Time Dilation on yourself in an emergency, Temporal Anomaly's small shield (not a main defensive), Zephyr, and Stretch Time during Deep Breath. [L3 med | prv-method-playstyle, prv-wh-abilities]
- Passive survivability: Draconic Legacy (spell 376166) gives more health, which raises your chance of staying above your targets for Mastery, and Inherent Resistance (spell 375544) gives damage reduction. [L3 high | prv-wh-abilities, prv-method-playstyle]
- Panacea (spell 387761) heals you when you cast Emerald Blossom or Verdant Embrace. [L3 med | prv-wh-abilities]
- Time of Need (spell 368412) summons a copy that heals an ally who drops below 30%. Wowhead says its tree points are valuable; Method says it is too unreliable to take in competitive content. [L3 med | prv-wh-abilities, prv-method-talents]
- Chronowarden has Warp (spell 429483, Hover as a short blink) and Temporality (spell 431873) as extra defensive tools; Temporality's damage reduction decays fast, so time it for a single heavy blow. [L3 high | prv-wh-abilities, prv-method-talents]
- Flameshaper's Lifecinders (spell 444322) shares Obsidian Scales with an ally as an extra external, which Method calls very valuable in Mythic+. Draconic Instincts (spell 445958) is the passive alternative. [L3 high | prv-method-playstyle, prv-method-talents]

## Interrupts and utility
<!-- kind: interrupts_utility -->

- Wowhead's affix table and Ascendant paragraph tell you to interrupt with Quell (spell 351338), but the 12.1.7 spell data lists Quell only in the Devastation and Augmentation trees. Check in game before relying on it. [L3 low | prv-wh-mplus, prv-simc-evoker-spelldata]
- Backup stops: Sleep Walk (spell 360806) works as a backup interrupt on most enemies, and Wowhead names Tail Swipe (spell 368970), Wing Buffet (spell 357214) and Terror of the Skies as ways to stop casts. [L3 high | prv-wh-mplus, prv-wh-abilities]
- Tail Swipe: knocks enemies up, 4 seconds, base 180-second cooldown. Wing Buffet knocks enemies back in front of you. Both are Dracthyr racials. Heavy Wingbeats (spell 368838) and Clobbering Sweep (spell 375443) are the cooldown talents Wowhead lists for Ascendant weeks. [L3 high | prv-wh-abilities, prv-wh-mplus, prv-simc-evoker-spelldata]
- Sleep Walk: a 20-second disorient with a 1.7-second cast that does not put you in combat and makes the target walk to you. It is Wowhead's and Method's route for skips. [L3 high | prv-wh-abilities, prv-method-talents, prv-simc-evoker-spelldata]
- Oppressing Roar (spell 372048): a cone roar that lengthens the next crowd control on enemies, 120-second cooldown. With Overawe (spell 374346) it also soothes enrage effects. Landslide (spell 355689) is the root. [L3 high | prv-wh-abilities, prv-method-talents, prv-simc-evoker-spelldata]
- Cauterizing Flame (spell 374251): a 60-second dispel for Bleed, Poison, Curse and Disease that also heals, and Wowhead says it does not go on cooldown if it removes nothing. It cannot remove magic. [L3 high | prv-wh-mplus, prv-wh-abilities, prv-simc-evoker-spelldata]
- Wowhead lists, dungeon by dungeon, what Cauterizing Flame and Overawe clear. Examples: Muro'jin's Flanking Spear (spell 1266480) and Nekraxx's Infected Pinions (spell 1246666) in The Blinding Vale; Cursed Voidcaller's Creeping Void (spell 1281636) in Den of Nalorakk; Overawe removes Frenzied Berserker's Blood Frenzy (spell 1255765) there. Altar of Fangs has no major debuff for Cauterizing Flame. [L3 med | prv-wh-mplus]
- Rescue (spell 370665): picks up an ally and flies to a spot, 60-second cooldown, 30 yards; it does not interrupt the ally's casts. Method takes it for a teammate who stands wrong and needs dragging back, and Wowhead lists it for the Devour week and the orb week. [L3 high | prv-wh-abilities, prv-method-talents, prv-wh-mplus, prv-simc-evoker-spelldata]
- Time Spiral (spell 374968): lets you and allies in range use their main movement ability once, even on cooldown. 120-second cooldown. Wowhead's talent row for the orb week is Time Spiral, Spatial Paradox (spell 406732) and Rescue. [L3 high | prv-wh-abilities, prv-wh-mplus, prv-simc-evoker-spelldata]
- Mobility: Hover (spell 358267) is the go-to (6 seconds), then Verdant Embrace, Rescue, Zephyr. Wowhead calls the second charge of Hover from Aerial Mastery (spell 365933) near essential. [L3 high | prv-wh-rotation, prv-wh-abilities, prv-simc-evoker-spelldata]
- Affix Xal'atath's Bargain: Ascendant: stop the small orbs with Tail Swipe and Wing Buffet, with Heavy Wingbeats, Clobbering Sweep and Terror of the Skies talented; Wowhead adds Quell (see above). [L3 med | prv-wh-mplus]
- Affix Devour: dispel the absorb with your dispel and Cauterizing Flame, or ask the group to help. Removing it grants a critical strike buff, so Wowhead says to take it off fast on a hard pull. [L3 high | prv-wh-mplus]
- Orb affix (Wowhead prints no name for it): walk into the orbs of other players within 15 seconds, since the orbs orbit players; it is a fairly easy affix. Affix Voidbound needs no talent. [L3 high | prv-wh-mplus]
- Zephyr applies in Altar of Fangs against Animated Codex's Arcane Volley (spell 1244985), Spellwoven Familiar's Blink (spell 1279992) and Runic Spellbreaker's Runic Glaive (spell 1244907). [L3 high | prv-wh-mplus]
- Zephyr applies in The Blinding Vale against Hulking Juggernaut's Deafening Roar (spell 1256047) and Zil'jan's Ritual Drums (spell 1259887), and in Den of Nalorakk against Null Sentinel's Dreadbellow (spell 1252406) and Lightwrought's Burning Radiance (spell 1277557). [L3 high | prv-wh-mplus]

## Hero talents in M+
<!-- kind: talents -->

- Both authors recommend Flameshaper for Mythic+. Method lists two Flameshaper builds, one for +11 and lower and one for +12 and higher, and Chronowarden as a viable alternative. The difference between the two Flameshaper builds was not decoded. [L3 high | prv-wh-talents, prv-wh-rotation, prv-method-talents]
- Wowhead: Flameshaper handles low and medium keys well because the buffed Dream Breath and Reversion HoTs absorb much of the unavoidable damage. It also brings two Obsidian Scales charges, two Time Dilation charges and an extra Dream Breath charge. [L3 high | prv-wh-talents]
- Wowhead: Flameshaper trades burst for steady healing and is easier because mana matters less; Chronowarden has an extra healing cooldown through Tip the Scales and bigger burst with Verdant Embrace, but a numerically weaker tree. [L3 high | prv-wh-talents, prv-wh-overview]
- Flameshaper identity: Legacy of the Lifebinder (spell 1264269) gives Dream Breath and Fire Breath an extra charge; Burning Adrenaline (spell 444020), Deep Exhalation (spell 1264321), Expanded Lungs, Fulminous Roar and Essence Well (spell 1265993) all feed Dream Breath. [L3 high | prv-method-talents, prv-wh-talents]
- Expanded Lungs over Enkindle (spell 444016) is Method's default because of Consume Flame; Trailblazer (spell 444849) or Shape of Flame (spell 445074) is the first choice node, and Shape of Flame can help in Mythic+ because Tail Swipe and Wing Buffet make trash miss their next melee swing. [L3 med | prv-method-talents]
- Flameshaper's crit package: Conduit of Flame raises critical chance on healthier targets, and Titanic Precision (spell 445625) lets Living Flame crits give Essence Burst. It fits the tier set. [L3 high | prv-method-talents, prv-method-gearing, prv-wh-abilities]
- Chronowarden identity: Primacy (spell 431657) gives haste from Verdant Embrace, Reverberations (spell 431615) adds a HoT to it, Nozdormu Adept (spell 431715) cuts Temporal Anomaly's cooldown and cost, Afterimage (spell 431875) sends Chrono Flame from Empowers and Instability Matrix (spell 431484) shortens Empower cooldowns. [L3 high | prv-method-talents, prv-wh-talents, prv-wh-abilities]
- Chronowarden choice nodes in Mythic+: Method prefers Motes of Acceleration (spell 432008) to Temporality unless you need the defensive, and Time Convergence (spell 431984) to Double-time (spell 431874), because Dream Breath returns fast enough to refresh. [L3 med | prv-method-talents]
- Chronowarden Primacy lasts 15 seconds; Wowhead aims for 70 to 80% uptime. [L3 med | prv-wh-rotation]
- Class tree basics: Method calls the core picks mandatory in every build, including Leaping Flames, and leaves 9 points for content. In Mythic+ those go on Oppressing Roar with Overawe, Sleep Walk, or Rescue. Source of Magic (spell 369459) and Potent Mana (spell 418101) are raid picks, since Source of Magic cannot be cast on yourself. [L3 high | prv-method-talents, prv-wh-abilities]
- Spec tree: always take Unshakable (spell 1239581), Spiritual Clarity, Call of Ysera (spell 373834), Temporal Anomaly with either Temporal Barrier (simpler) or Nozdormu's Teachings, Grace Period and Golden Hour. Pick Stasis or Dream Flight, then the bottom branches. [L3 high | prv-method-talents]
- Bottom of the spec tree: Renewing Breath (spell 371257) is very important and leads to Wings of Liberty (spell 1241704) or Dream Simulacrum. Wings of Liberty gives 2 Verdant Embrace charges for multi-target Lifebind; Dream Simulacrum removes the flight and raises healing by 30%. [L3 high | prv-method-talents, prv-wh-abilities]
- Titan's Gift is stronger in Mythic+ and Tempo Charged (spell 1237978) in raid. Timeless Magic (spell 376240) and Energy Loop are the mana choices; Twin Echoes is the Echo-heavy choice. [L3 med | prv-method-talents]
- Wowhead: many Preservation talent nodes are close in value, so five or more can be traded for little change in healing or playstyle. Spiritual Clarity is very powerful but the path to it runs through two fairly weak nodes, Lifebind among them. [L3 med | prv-wh-talents]

## Stats, gear and trinkets
<!-- kind: gear -->

- Stat priority in Mythic+ is not agreed. Wowhead's stat page: Intellect, Crit, Haste, Mastery, Versatility. Wowhead's overview: Haste above Mastery and Crit, then Versatility, with item level mattering more than the optimum. Method, healing focus: Intellect, Mastery, Crit, Haste, Versatility; damage focus: Intellect, Crit, Haste, Mastery, Versatility. [L3 low | prv-wh-stats, prv-wh-overview, prv-method-stats]
- Method: about 20% Haste is a comfortable point in Mythic+ (smoother, shorter Temporal Anomaly, Verdant Embrace and Reversion cooldowns), not a hard breakpoint; after that and about 1380 Mastery rating, add Crit. [L3 med | prv-method-stats]
- Diminishing returns start at 1380 rating for Critical Strike and Mastery, 1320 for Haste and 1620 for Versatility, each 10% weaker per step. [L3 med | prv-wh-stats]
- Crit extends Reversion, powers Exhilarating Burst (spell 377100, which raises the crit multiplier from 2 to 2.6) and, for Flameshaper, Titanic Precision. Crit does not raise absorbs such as Temporal Anomaly or Rewind. [L3 high | prv-wh-stats, prv-method-stats]
- Haste shortens Reversion's, Verdant Embrace's and Temporal Anomaly's cooldowns. Dream Breath scales the same with Haste at any rank. [L3 high | prv-method-stats, prv-wh-stats]
- Versatility has lost value because damage in Midnight shifted from one-shots to sustained damage; its main use is staying healthy for Mastery. [L3 med | prv-method-stats]
- Tier set for Season 2 is shared by both hero trees. Two pieces: spending an Essence Burst casts a Living Flame at 100% effectiveness on your target or a nearby injured ally. Four pieces: green spells heal 5% more and Verdant Embrace always grants an Essence Burst. [L3 high | prv-method-gearing]
- Method's default trinkets are Soulcoiler Ritual Vessel (best active) and Gebbo's Bottomless Bag (best passive). Wavecaller's Seastone and Lightspire Core are alternatives, and Freightrunner's Flask if you do not raid. [L3 high | prv-method-gearing]
- Method's best Mythic+ gear drops from Season 2 dungeons: Lightspire Core from The Blinding Vale, Freightrunner's Flask and Signet of Snarling Servitude from Murder Row, Nibbles' Training Rod from Murder Row and Polished Lightwood Channeler from Altar of Fangs. The raid list has the overall best items. [L3 med | prv-method-gearing]
- Crafted gear: Method's first craft is the Aln'hara Lantern off-hand with Darkmoon Sigil: Hunt, then Farstrider's Plated Bracers and Farstrider's Razor Talons with Arcanoweave Lining. [L3 med | prv-method-gearing]
- Omnium Folio in Mythic+: Method uses Rune of Overload instead of Rune of Echoes because the healing lands at once. 12.1.7 added Rune of Empowerment and Rune of Critical Mass. [L3 med | prv-method-gearing, prv-method-intro]

## Common mistakes
<!-- kind: mistakes -->

- Using Rewind on light chip damage or too early in a long channel. [L3 high | prv-method-playstyle, prv-wh-rotation]
- Keeping cooldowns "just in case" and then running short on mana or dying. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Pressing Tip the Scales for the Temporal Burst window and delaying the Empower, so it never goes on cooldown. [L3 high | prv-method-playstyle]
- Casting Dream Breath to finish an Echo ramp instead of before it. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Spending Essence Burst on Echo while holding no Twin Echoes, when it would be worth more on Emerald Blossom. [L3 high | prv-wh-rotation, prv-method-playstyle]
- Using Dream Flight with a bad line that clips few players, or landing in danger. [L3 high | prv-method-playstyle]
- Casting Verdant Embrace along a long blind flight path. Method: stay fairly close to the group, and Dream Simulacrum removes the risk. [L3 med | prv-method-playstyle]
- Loading Stasis at full health without a damage event to release it into. [L3 high | prv-method-playstyle]
- Casting Disintegrate without Energy Loop in raid. [L3 med | prv-method-playstyle]

## Log checks (hypotheses, not sourced)
<!-- kind: log_checks -->

- Temporal Anomaly should be cast about every 15 seconds in busy pulls and roughly before each pull. Long gaps point to mana or positioning problems. [L5 low]
- Essence Burst procs that expire, or Echo casts made with a Burst available and no 2 Twin Echoes, should show in the log. [L5 low]
- Rewind casts should land after large damage, not at the start of a pull. Check damage taken in the 5 seconds before each cast. [L5 low]
- A Stasis cast should have three stored spells and a release inside 30 seconds. [L5 low]
- Obsidian Scales charges that stayed full through a dangerous key mechanic, and tank hits taken without Reversion on them, are missed defensives. [L5 low]
- Interrupt and stop casts (Tail Swipe, Wing Buffet, Sleep Walk) against enemy casts that finished are missed stops. [L5 low]

## Not covered
<!-- kind: gaps -->

Dungeon-by-dungeon plans: Wowhead's Preservation pages still say "will release soon" for all eight Season 2 dungeons, so only the utility lines Wowhead gives per dungeon are used. No video source is used: the YouTube searches for Cryve and other Preservation players waited behind other workers on the shared lock and did not return in time, so Cryve's Method guide stands in for his playstyle (his credentials are in the first paragraph). The Wyrmrest Temple and Evoker Discords are linked by Method and were not read. Wowhead's best-in-slot page did not load in a readable form, so the gear lines come from Method only. Emerald Communion, Spiritbloom and Quell on 12.1.7 are open (see above). Mana cost per ramp and the values of talents that the 12.1 notes do not list are not sourced.
