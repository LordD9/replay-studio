//! Synthetic logs, written for #155. The real ones are `blinding_vale.rs` and `nalorakk_reconnect.rs`.

use wow::*;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

const ME: &str = "Player-1-AAAAAAAA";
const MATE: &str = "Player-1-BBBBBBBB";
/// The 19 fields advanced logging adds to a combat line.
const ADV: &str = "Player-1-AAAAAAAA,0000000000000000,100,100,0,0,0,0,0,0,0,0,0,0,1.0,1.0,1,1.0,80";

fn header(advanced: u8, build: &str) -> String {
    format!(
        "1/2/2027 10:00:00.0000  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,{advanced},BUILD_VERSION,{build},PROJECT_ID,1"
    )
}

fn at(sec: u32, rest: &str) -> String {
    format!("1/2/2027 10:{:02}:{:02}.5000  {rest}", sec / 60, sec % 60)
}

fn start(sec: u32, challenge_mode_id: u32, map_id: u32, level: u8) -> String {
    at(sec, &format!("CHALLENGE_MODE_START,\"Dungeon\",{map_id},{challenge_mode_id},{level},[9,10]"))
}

fn end(sec: u32, map_id: u32, success: u8, level: u8, total_ms: u32) -> String {
    at(sec, &format!("CHALLENGE_MODE_END,{map_id},{success},{level},{total_ms},0.000000,0.000000"))
}

fn reset(sec: u32) -> String {
    end(sec, 2859, 0, 0, 0)
}

fn me_casts(sec: u32, spell: u32) -> String {
    at(
        sec,
        &format!(
            "SPELL_CAST_SUCCESS,{ME},\"Me-R-EU\",0x511,0x80000000,0000000000000000,nil,0x80000000,0x80000000,{spell},\"S\",0x1,{ADV}"
        ),
    )
}

fn hits_me(sec: u32, spell: u32, amount: u32, overkill: i32) -> String {
    at(
        sec,
        &format!(
            "SPELL_DAMAGE,Creature-0-1-2-3-4-5,\"Boss\",0xa48,0x80000000,{ME},\"Me-R-EU\",0x511,0x80000000,{spell},\"X\",0x1,{ADV},{amount},{amount},{overkill},1,0,0,0,nil,nil,nil,ST"
        ),
    )
}

fn me_dies(sec: u32, unconscious: u8) -> String {
    at(
        sec,
        &format!(
            "UNIT_DIED,0000000000000000,nil,0x80000000,0x80000000,{ME},\"Me-R-EU\",0x511,0x80000000,{unconscious}"
        ),
    )
}

fn combatant(sec: u32, guid: &str, spec: &str) -> String {
    at(
        sec,
        &format!(
            "COMBATANT_INFO,{guid},0,1,2,3,4,0,0,0,0,5,5,5,0,6,7,7,7,8,9,10,10,10,11,{spec},[(1,2,3)],(0,0,0,0),[],[]"
        ),
    )
}

fn mate_acts(sec: u32) -> String {
    at(
        sec,
        &format!(
            "SPELL_CAST_SUCCESS,{MATE},\"Mate-R-EU\",0x512,0x80000000,0000000000000000,nil,0x80000000,0x80000000,5,\"S\",0x1,{ADV}"
        ),
    )
}

fn log(lines: &[String]) -> Vec<u8> {
    let mut s = lines.join("\r\n");
    s.push_str("\r\n");
    s.into_bytes()
}

fn only_run(lines: &[String]) -> R<Run> {
    let mut runs = parse(&log(lines))?;
    assert_eq!(runs.len(), 1);
    Ok(runs.remove(0))
}

#[test]
fn a_key_with_advanced_logging_off_is_an_error() -> R {
    let bytes = include_bytes!("fixtures/advanced-logging-off-synthetic.txt");
    assert_eq!(parse(bytes), Err(ParseError::AdvancedLoggingOff));
    assert!(ParseError::AdvancedLoggingOff.to_string().contains("advanced combat logging"));
    Ok(())
}

#[test]
fn a_log_with_no_key_has_no_run_and_no_error() -> R {
    assert_eq!(parse(b""), Ok(Vec::new()));
    assert_eq!(parse(&log(&[header(0, "12.1.7"), at(1, "ZONE_CHANGE,0,\"Town\",0")])), Ok(Vec::new()));
    Ok(())
}

#[test]
fn a_key_before_any_header_is_an_error() -> R {
    assert_eq!(parse(&log(&[start(1, 584, 2859, 10)])), Err(ParseError::MissingHeader));
    Ok(())
}

#[test]
fn a_mixed_log_keeps_the_keys_with_advanced_logging_and_counts_the_rest() -> R {
    let lines = [
        header(0, "12.1.7"),
        start(1, 584, 2859, 5),
        me_casts(2, 100),
        end(3, 2859, 1, 5, 900_000),
        header(1, "12.1.7"),
        reset(4),
        start(5, 586, 2825, 6),
        me_casts(6, 100),
        end(7, 2825, 1, 6, 900_000),
    ];
    let parsed = parse_report(&log(&lines))?;
    assert_eq!(parsed.runs.len(), 1);
    assert_eq!(parsed.runs[0].dungeon.slug, Some("den_of_nalorakk"));
    assert_eq!(parsed.skipped, Skipped { without_advanced_logging: 1, without_local_player: 0 });
    Ok(())
}

#[test]
fn a_start_with_no_reset_before_it_is_mid_key_and_one_with_a_reset_is_not() -> R {
    let body = |first: Vec<String>| -> R<Run> {
        let mut lines = vec![header(1, "12.1.7")];
        lines.extend(first);
        lines.extend([start(10, 584, 2859, 10), me_casts(20, 100), end(100, 2859, 1, 10, 1_700_000)]);
        only_run(&lines)
    };
    assert_eq!(body(vec![])?.log_start, LogStart::MidKey { unlogged_ms: Some(1_700_000 - 90_000) });
    assert_eq!(body(vec![reset(9)])?.log_start, LogStart::KeyStart);
    Ok(())
}

#[test]
fn a_second_start_for_the_same_key_continues_it() -> R {
    let lines = [
        header(1, "12.1.7"),
        reset(1),
        start(2, 584, 2859, 10),
        me_casts(3, 100),
        at(4, "ENCOUNTER_START,3201,\"Boss\",8,5,2859"),
        me_casts(5, 100),
        header(1, "12.1.7"),
        start(60, 584, 2859, 10),
        me_casts(61, 100),
        end(100, 2859, 1, 10, 100_000),
    ];
    let r = only_run(&lines)?;
    assert_eq!(r.casts_len(), 3);
    // The pull the reload broke has no end: it is closed unkilled where the log broke off.
    assert_eq!(r.bosses, [Boss { encounter_id: 3201, start_ms: 2000, end_ms: 3000, killed: false }]);
    assert_eq!(r.ended, RunEnd::Completed { duration_ms: 100_000, in_time: Some(true) });
    Ok(())
}

trait CastsLen {
    fn casts_len(&self) -> usize;
}

impl CastsLen for Run {
    fn casts_len(&self) -> usize {
        self.local.casts.len()
    }
}

#[test]
fn a_different_key_started_over_an_unfinished_one_abandons_it() -> R {
    let lines = [
        header(1, "12.1.7"),
        reset(1),
        start(2, 584, 2859, 10),
        me_casts(30, 100),
        reset(40),
        start(41, 586, 2825, 8),
        me_casts(42, 100),
        end(90, 2825, 1, 8, 49_000),
    ];
    let runs = parse(&log(&lines))?;
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].ended, RunEnd::Abandoned { at_ms: 38_000 });
    assert_eq!(runs[1].dungeon.slug, Some("den_of_nalorakk"));
    Ok(())
}

#[test]
fn a_log_that_stops_inside_a_key_ends_it_abandoned_and_a_failed_end_does_too() -> R {
    let cut = [header(1, "12.1.7"), reset(1), start(2, 584, 2859, 10), me_casts(30, 100)];
    assert_eq!(only_run(&cut)?.ended, RunEnd::Abandoned { at_ms: 28_000 });
    let left = [header(1, "12.1.7"), reset(1), start(2, 584, 2859, 10), me_casts(30, 100), end(31, 2859, 0, 10, 0)];
    assert_eq!(only_run(&left)?.ended, RunEnd::Abandoned { at_ms: 29_000 });
    Ok(())
}

#[test]
fn a_reset_inside_a_key_does_not_end_it() -> R {
    let lines = [
        header(1, "12.1.7"),
        reset(1),
        start(2, 584, 2859, 10),
        me_casts(3, 100),
        reset(4),
        me_casts(5, 100),
        end(9, 2859, 1, 10, 7000),
    ];
    assert_eq!(only_run(&lines)?.local.casts.len(), 2);
    Ok(())
}

#[test]
fn an_unknown_dungeon_has_no_slug_and_no_verdict_on_the_timer() -> R {
    let lines = [header(1, "12.1.7"), reset(1), start(2, 9999, 1234, 10), me_casts(3, 100), end(9, 1234, 1, 10, 7000)];
    let r = only_run(&lines)?;
    assert_eq!((r.dungeon.slug, r.dungeon.challenge_mode_id), (None, 9999));
    assert_eq!(r.ended, RunEnd::Completed { duration_ms: 7000, in_time: None });
    Ok(())
}

#[test]
fn the_timer_of_an_older_build_gives_no_verdict_near_the_line() -> R {
    let run = |build: &str, total: u32| -> R<RunEnd> {
        Ok(only_run(&[
            header(1, build),
            reset(1),
            start(2, 584, 2859, 10),
            me_casts(3, 100),
            end(9, 2859, 1, 10, total),
        ])?
        .ended)
    };
    assert_eq!(run("12.1.7", 1_830_000)?, RunEnd::Completed { duration_ms: 1_830_000, in_time: Some(false) });
    assert_eq!(run("12.1.0", 1_830_000)?, RunEnd::Completed { duration_ms: 1_830_000, in_time: None });
    Ok(())
}

#[test]
fn the_spec_is_read_where_the_build_puts_it() -> R {
    let line = |build: &str, spec: &str| -> R<Vec<Option<u32>>> {
        let combatant = if build.starts_with("11") {
            // Before 12.0 there is no field after intellect, so the spec id is one earlier.
            combatant(5, MATE, spec).replacen(",0,0,0,0,5,5,5", ",0,0,0,5,5,5", 1)
        } else {
            combatant(5, MATE, spec)
        };
        Ok(only_run(&[
            header(1, build),
            reset(1),
            start(2, 584, 2859, 10),
            me_casts(3, 100),
            mate_acts(4),
            combatant,
            end(9, 2859, 1, 10, 7000),
        ])?
        .players
        .iter()
        .map(|p| p.spec_id)
        .collect())
    };
    assert_eq!(line("12.1.7", "63")?, [None, Some(63)]);
    assert_eq!(line("11.2.0", "63")?, [None, Some(63)]);
    Ok(())
}

#[test]
fn a_spec_this_parser_does_not_know_keeps_its_id_and_has_no_role() -> R {
    let lines = [
        header(1, "12.1.7"),
        reset(1),
        start(2, 584, 2859, 10),
        me_casts(3, 100),
        mate_acts(4),
        combatant(5, MATE, "9999"),
        end(9, 2859, 1, 10, 7000),
    ];
    let p = &only_run(&lines)?.players[1];
    assert_eq!((p.spec_id, p.role()), (Some(9999), None));
    Ok(())
}

#[test]
fn a_death_keeps_ten_seconds_and_a_feigned_one_is_no_death() -> R {
    let lines = [
        header(1, "12.1.7"),
        reset(1),
        start(10, 584, 2859, 10),
        hits_me(11, 111, 50, -1),
        hits_me(25, 222, 70, -1),
        hits_me(29, 222, 30, 5),
        me_dies(30, 0),
        me_dies(31, 1),
        end(60, 2859, 1, 10, 50_000),
    ];
    let l = only_run(&lines)?.local;
    assert_eq!(l.deaths.len(), 1);
    let recap: Vec<_> = l.deaths[0]
        .recap
        .iter()
        .map(|e| match e {
            RecapEvent::Damage { t_ms, cause: Cause::Spell { spell_id }, amount, overkill, .. } => {
                (*t_ms, *spell_id, *amount, *overkill)
            }
            other => panic!("{other:?}"),
        })
        .collect();
    // The hit 19 s earlier is out; overkill -1 reads as 0.
    assert_eq!(recap, [(15_000, 222, 70, 0), (19_000, 222, 30, 5)]);
    assert_eq!(l.damage_taken.len(), 2);
    assert_eq!(
        (l.damage_taken[0].cause.clone(), l.damage_taken[0].amount, l.damage_taken[0].hits),
        (Cause::Spell { spell_id: 222 }, 100, 2)
    );
    Ok(())
}

#[test]
fn auras_open_close_and_carry_over() -> R {
    let aura = |sec: u32, ev: &str, spell: u32| {
        at(
            sec,
            &format!(
                "{ev},{MATE},\"Mate-R-EU\",0x512,0x80000000,{ME},\"Me-R-EU\",0x511,0x80000000,{spell},\"A\",0x1,BUFF"
            ),
        )
    };
    let lines = [
        header(1, "12.1.7"),
        reset(1),
        start(10, 584, 2859, 10),
        me_casts(11, 100),
        aura(12, "SPELL_AURA_REMOVED", 7),
        aura(13, "SPELL_AURA_APPLIED", 8),
        aura(14, "SPELL_AURA_REFRESH", 8),
        aura(20, "SPELL_AURA_REMOVED", 8),
        aura(21, "SPELL_AURA_APPLIED", 9),
        end(30, 2859, 1, 10, 20_000),
    ];
    let a: Vec<_> = only_run(&lines)?.local.auras.iter().map(|a| (a.spell_id, a.start_ms, a.end_ms)).collect();
    assert_eq!(a, [(7, None, 2000), (8, Some(3000), 10_000), (9, Some(11_000), 20_000)]);
    Ok(())
}

#[test]
fn counts_the_lines_it_cannot_read_and_skips_events_it_does_not_know() -> R {
    let lines = [
        header(1, "12.1.7"),
        reset(1),
        start(2, 584, 2859, 10),
        me_casts(3, 100),
        "no timestamp here".to_owned(),
        at(4, "SPELL_DAMAGE,short"),
        at(5, "COMBATANT_INFO,Player-1-BBBBBBBB,0"),
        at(6, "SOME_NEW_EVENT,1,2,3"),
        end(9, 2859, 1, 10, 7000),
    ];
    let parsed = parse_report(&log(&lines))?;
    assert_eq!((parsed.runs.len(), parsed.malformed_lines), (1, 3));
    Ok(())
}

#[test]
fn a_key_without_a_local_player_is_skipped() -> R {
    let lines = [header(1, "12.1.7"), reset(1), start(2, 584, 2859, 10), mate_acts(3), end(9, 2859, 1, 10, 7000)];
    let parsed = parse_report(&log(&lines))?;
    assert!(parsed.runs.is_empty());
    assert_eq!(parsed.skipped.without_local_player, 1);
    Ok(())
}
