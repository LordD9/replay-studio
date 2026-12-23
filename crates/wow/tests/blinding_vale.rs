//! A real +10 Blinding Vale (build 12.1.0, 2026-08-19). The log opens inside the key, after a client reload, so it
//! holds two of the dungeon's four bosses. Other players are anonymized, see `fixtures/README.md`.

mod common;

use std::sync::OnceLock;

use wow::*;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn load() -> R<Run> {
    let mut runs = parse(&common::gunzip(include_bytes!("fixtures/the-blinding-vale-10.txt.gz"))?)?;
    assert_eq!(runs.len(), 1);
    Ok(runs.remove(0))
}

/// Parsed once for all the tests of this file.
fn the_run() -> R<Run> {
    static RUN: OnceLock<Result<Run, String>> = OnceLock::new();
    RUN.get_or_init(|| load().map_err(|e| e.to_string())).clone().map_err(Into::into)
}

#[test]
fn reads_the_key_header() -> R {
    let r = the_run()?;
    assert_eq!((r.dungeon.challenge_mode_id, r.dungeon.map_id, r.dungeon.slug), (584, 2859, Some("the_blinding_vale")));
    assert_eq!((r.level, r.affixes.as_slice()), (10, &[162, 10, 9][..]));
    assert_eq!((r.build.major, r.build.minor, r.build.patch), (12, 1, 0));
    assert_eq!(r.started_at.iso(), "2026-08-19T20:00:50");
    Ok(())
}

#[test]
fn a_completed_key_over_the_timer_that_the_log_joins_mid_key() -> R {
    let r = the_run()?;
    assert_eq!(r.ended, RunEnd::Completed { duration_ms: 2_551_340, in_time: Some(false) });
    // 42:31 of key time against 20:37 of log: the first 21:53 are not in the file.
    assert_eq!(r.log_start, LogStart::MidKey { unlogged_ms: Some(1_313_849) });
    Ok(())
}

#[test]
fn lists_the_group_with_the_specs_the_log_gives() -> R {
    let r = the_run()?;
    let players: Vec<_> =
        r.players.iter().map(|p| (p.guid.as_str(), p.name.as_deref(), p.spec_id, p.role(), p.local)).collect();
    assert_eq!(
        players,
        [
            ("Player-1390-0D72A411", Some("Taurïn-Hyjal-EU"), Some(262), Some("shaman_elemental"), true),
            ("Player-0000-00000001", Some("Player1-Realm-EU"), Some(102), Some("druid_balance"), false),
            ("Player-0000-00000002", Some("Player2-Realm-EU"), Some(250), Some("death_knight_blood"), false),
            // Left the group before the first boss: no COMBATANT_INFO, so no spec.
            ("Player-0000-00000003", Some("Player3-Realm-EU"), None, None, false),
            ("Player-0000-00000004", Some("Player4-Realm-EU"), Some(257), Some("priest_holy"), false),
        ]
    );
    Ok(())
}

#[test]
fn finds_the_two_bosses_killed_in_the_log() -> R {
    let r = the_run()?;
    assert_eq!(
        r.bosses,
        [
            Boss { encounter_id: 3201, start_ms: 230_379, end_ms: 453_066, killed: true },
            Boss { encounter_id: 3202, start_ms: 922_127, end_ms: 1_237_110, killed: true },
        ]
    );
    Ok(())
}

#[test]
fn counts_what_the_local_player_did() -> R {
    let l = the_run()?.local;
    assert_eq!(l.guid.as_str(), "Player-1390-0D72A411");
    assert_eq!(l.casts.len(), 797);
    assert_eq!((l.casts[0].t_ms, l.casts[0].spell_id), (6039, 462_854));
    assert_eq!(l.interrupts.len(), 6);
    assert!(l.interrupts.iter().all(|i| i.spell_id == 57_994));
    assert_eq!((l.interrupts[0].t_ms, l.interrupts[0].interrupted_spell_id), (274_338, 1_239_821));
    Ok(())
}

#[test]
fn reads_the_loadout_of_the_local_player_at_their_latest_pull() -> R {
    let loadout = the_run()?.local.loadout.ok_or("no loadout")?;
    assert_eq!(loadout.talents.len(), 80);
    assert_eq!(loadout.talents[0], TalentPick { node_id: 80978, entry_id: 101844, rank: 1 });
    assert_eq!(loadout.talents[79], TalentPick { node_id: 94888, entry_id: 117485, rank: 1 });
    assert_eq!(loadout.talents.iter().filter(|t| t.rank == 2).count(), 4);

    // The log's equipment list has 18 entries: the shirt (3), the off hand (16) and nothing else is empty, and the
    // tabard (17) is not read, so 15 items remain.
    let worn: Vec<_> = loadout.items.iter().map(|i| (i.slot, i.item_id, i.item_level)).collect();
    assert_eq!(
        worn,
        [
            (Slot::Head, 251_220, 292),
            (Slot::Neck, 251_234, 292),
            (Slot::Shoulder, 249_977, 266),
            (Slot::Chest, 249_982, 289),
            (Slot::Waist, 49_810, 266),
            (Slot::Legs, 249_978, 289),
            (Slot::Feet, 249_377, 272),
            (Slot::Wrist, 249_304, 276),
            (Slot::Hands, 249_980, 276),
            (Slot::Finger1, 256_986, 279),
            (Slot::Finger2, 151_308, 276),
            (Slot::Trinket1, 274_496, 295),
            (Slot::Trinket2, 274_493, 295),
            (Slot::Back, 193_763, 311),
            (Slot::MainHand, 251_123, 292),
        ]
    );
    // Nothing is enchanted or gemmed, and the main hand carries Flametongue (5400) as a temporary enchant.
    assert!(loadout.items.iter().all(|i| i.enchant.is_none() && i.gems.is_empty()));
    let temporary: Vec<_> = loadout.items.iter().filter_map(|i| Some((i.slot, i.temp_enchant?))).collect();
    assert_eq!(temporary, [(Slot::MainHand, 5400)]);
    Ok(())
}

#[test]
fn the_death_carries_the_last_ten_seconds() -> R {
    let l = the_run()?.local;
    assert_eq!(l.deaths.len(), 1);
    let d = &l.deaths[0];
    assert_eq!(d.t_ms, 66_335);
    assert_eq!(d.recap.len(), 9);
    assert!(d.recap.iter().all(|e| matches!(e, RecapEvent::Heal { t_ms, .. } | RecapEvent::Damage { t_ms, .. } if (56_335..=66_335).contains(t_ms))));
    let Some(RecapEvent::Damage { cause, amount, overkill, .. }) = d.recap.last() else {
        panic!("the last event is the hit")
    };
    assert_eq!((cause, *amount, *overkill), (&Cause::Spell { spell_id: 1_242_138 }, 716_563, 87_883));
    Ok(())
}

#[test]
fn sums_the_damage_taken_by_spell_and_source() -> R {
    let l = the_run()?.local;
    assert_eq!(l.damage_taken.iter().map(|d| d.hits).sum::<u32>(), 404);
    let top = &l.damage_taken[0];
    assert_eq!(top.cause, Cause::Spell { spell_id: 1_247_644 });
    assert_eq!(top.source.as_ref().map(Guid::as_str), Some("Creature-0-3891-2859-48556-247676-000005EA4C"));
    assert_eq!((top.amount, top.absorbed, top.hits), (10_548_002, 339_855, 104));
    Ok(())
}

#[test]
fn keeps_every_aura_window_of_the_player() -> R {
    let l = the_run()?.local;
    assert_eq!(l.auras.len(), 933);
    let first = &l.auras[0];
    assert_eq!(
        (first.spell_id, first.kind, first.start_ms, first.end_ms),
        (1_235_111, AuraKind::Buff, Some(7), 1_237_491)
    );
    Ok(())
}

#[test]
fn reads_the_fights_enemy_casts_hits_and_healing() -> R {
    let r = the_run()?;
    assert_eq!(r.log_end_ms, 1_237_491);
    // The log opens in a fight and the two bosses sit inside the fights around them.
    assert_eq!(
        r.combat,
        [
            Span { start_ms: 39, end_ms: 224_095 },
            Span { start_ms: 230_379, end_ms: 453_066 },
            Span { start_ms: 501_258, end_ms: 605_894 },
            Span { start_ms: 613_613, end_ms: 823_989 },
            Span { start_ms: 839_218, end_ms: 1_237_110 },
        ]
    );
    assert_eq!((r.local.hits.len(), r.local.healing_taken), (404, 38_116_155));
    assert_eq!(
        r.local.hits.iter().map(|h| u64::from(h.amount)).sum::<u64>(),
        r.local.damage_taken.iter().map(|d| d.amount).sum::<u64>()
    );
    assert_eq!(r.enemy_casts.len(), 437);
    // The 6 interrupts of the player stopped casts; Warden's Wrath (1239821) was stopped 5 times in all, by the group.
    let stopped = |spell: u32| {
        r.enemy_casts.iter().filter(|c| c.spell_id == spell && c.outcome == CastOutcome::Interrupted).count()
    };
    assert_eq!((stopped(1_239_821), stopped(1_238_294), stopped(1_301_834)), (5, 8, 3));
    Ok(())
}

#[test]
fn the_findings_of_the_key_are_one_death_two_missed_kicks_and_idle_time() -> R {
    let r = the_run()?;
    let list = findings(&r);
    let seen: Vec<_> = list.iter().map(|f| (f.kind(), f.cost.as_millis(), f.at_ms)).collect();
    assert_eq!(
        seen,
        [
            (FindingKind::Death, 24_229, 66_335),
            (FindingKind::IdleInCombat, 11_336, 916_304),
            (FindingKind::IdleInCombat, 5664, 6039),
            (FindingKind::IdleInCombat, 3476, 541_654),
            (FindingKind::IdleInCombat, 1902, 172_330),
            (FindingKind::MissedInterrupt, 1500, 267_601),
            (FindingKind::MissedInterrupt, 1500, 765_418),
        ]
    );
    Ok(())
}

#[test]
fn the_death_at_1_06_was_solar_breath_an_avoidable_frontal_with_no_defensive_ready() -> R {
    let r = the_run()?;
    let death = findings(&r).into_iter().find(|f| f.kind() == FindingKind::Death).ok_or("a death")?;
    let Evidence::Death { dead_ms, penalty_ms, cause, last_seconds, defensives_ready } = death.evidence else {
        return Err("a death".into());
    };
    // Back at the next cast, 19.2 s later.
    assert_eq!((dead_ms, penalty_ms), (19_229, 5000));
    let DeathCause::KillingBlow { cause, source, amount, overkill, avoidable } = cause else {
        return Err("a blow".into());
    };
    assert_eq!(
        (cause, source.map(|g| g.as_str().to_owned()), amount, overkill, avoidable),
        (
            Cause::Spell { spell_id: 1_242_138 },
            Some("Creature-0-3891-2859-48556-246871-000085EA4C".to_owned()),
            716_563,
            87_883,
            true
        )
    );
    assert_eq!(last_seconds.iter().map(|d| (d.damage, d.hits)).collect::<Vec<_>>(), [(716_563, 1)]);
    // Astral Shift, a 120 s cooldown, was cast at 5:49 of the log: known, but not ready 66 s in, as far as the log
    // knows.
    assert_eq!(defensives_ready, []);
    Ok(())
}

#[test]
fn the_missed_kicks_went_through_close_to_the_player_while_wind_shear_was_ready() -> R {
    let r = the_run()?;
    let missed: Vec<_> = findings(&r)
        .into_iter()
        .filter_map(|f| match f.evidence {
            Evidence::MissedInterrupt { enemy_spell_id, distance_yd, ready_by_base_cooldown_since_ms, .. } => {
                Some((f.at_ms, enemy_spell_id, distance_yd, ready_by_base_cooldown_since_ms))
            }
            _ => None,
        })
        .collect();
    // Warden's Wrath at 4:27 and Light Bolt Volley at 12:45, both 17 yards off.
    assert_eq!(missed, [(267_601, 1_239_821, 17, 246_592), (765_418, 1_301_834, 17, 690_314)]);
    Ok(())
}
