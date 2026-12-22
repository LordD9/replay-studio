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
