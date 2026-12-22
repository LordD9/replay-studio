//! An excerpt of a real +9 Den of Nalorakk (build 12.1.0, 2026-08-20): the headers, the key's lines and a few
//! hundred events around the boss pulls, the reconnect and a death. The client reloaded at 00:33 and wrote a second
//! `CHALLENGE_MODE_START` for the same key. Anonymized, see `fixtures/README.md`.

mod common;

use wow::*;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn the_run() -> R<Run> {
    let mut runs = parse(&common::gunzip(include_bytes!("fixtures/den-of-nalorakk-9-excerpt.txt.gz"))?)?;
    assert_eq!(runs.len(), 1);
    Ok(runs.remove(0))
}

#[test]
fn the_reconnect_continues_the_same_key() -> R {
    let r = &the_run()?;
    assert_eq!((r.dungeon.slug, r.level, r.affixes.as_slice()), (Some("den_of_nalorakk"), 9, &[162, 10][..]));
    assert_eq!(r.started_at.iso(), "2026-08-20T00:20:29");
    Ok(())
}

#[test]
fn the_reset_line_before_the_start_marks_a_key_that_begins_in_the_log() -> R {
    let r = &the_run()?;
    assert_eq!(r.log_start, LogStart::KeyStart);
    assert_eq!(r.ended, RunEnd::Completed { duration_ms: 1_569_498, in_time: Some(true) });
    Ok(())
}

#[test]
fn all_three_bosses_are_killed_across_the_reconnect() -> R {
    let r = &the_run()?;
    let bosses: Vec<_> = r.bosses.iter().map(|b| (b.encounter_id, b.killed)).collect();
    assert_eq!(bosses, [(3207, true), (3208, true), (3209, true)]);
    assert_eq!(r.bosses[1].start_ms, 888_473);
    Ok(())
}

#[test]
fn the_group_has_five_players_with_their_specs() -> R {
    let r = &the_run()?;
    let roles: Vec<_> = r.players.iter().map(|p| (p.role(), p.local)).collect();
    assert_eq!(
        roles,
        [
            (Some("druid_balance"), false),
            (Some("paladin_retribution"), false),
            (Some("priest_holy"), false),
            (Some("monk_brewmaster"), false),
            (Some("shaman_elemental"), true),
        ]
    );
    Ok(())
}

#[test]
fn the_death_has_its_recap() -> R {
    let l = &the_run()?.local;
    assert_eq!(l.deaths.len(), 1);
    assert_eq!((l.deaths[0].t_ms, l.deaths[0].recap.len()), (1_417_608, 7));
    Ok(())
}
