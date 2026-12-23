//! `KeyCutter` on synthetic logs, written for #156. Each cut must parse into one run on its own.

use wow::*;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

const ME: &str = "Player-1-AAAAAAAA";
/// The 19 fields advanced logging adds to a combat line.
const ADV: &str = "Player-1-AAAAAAAA,0000000000000000,100,100,0,0,0,0,0,0,0,0,0,0,1.0,1.0,1,1.0,80";

fn at(sec: u32, rest: &str) -> String {
    format!("1/2/2027 10:{:02}:{:02}.5000  {rest}\r\n", sec / 60, sec % 60)
}

fn header(sec: u32) -> String {
    at(sec, "COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.7,PROJECT_ID,1")
}

fn zone(sec: u32) -> String {
    at(sec, "ZONE_CHANGE,2859,\"Dungeon\",8")
}

fn start(sec: u32, challenge_mode_id: u32, map_id: u32, level: u8) -> String {
    at(sec, &format!("CHALLENGE_MODE_START,\"Dungeon\",{map_id},{challenge_mode_id},{level},[9,10]"))
}

fn end(sec: u32, map_id: u32, success: u8, level: u8, total_ms: u32) -> String {
    at(sec, &format!("CHALLENGE_MODE_END,{map_id},{success},{level},{total_ms},0.000000,0.000000"))
}

fn casts(sec: u32, spell: u32) -> String {
    at(
        sec,
        &format!(
            "SPELL_CAST_SUCCESS,{ME},\"Me-R-EU\",0x511,0x80000000,0000000000000000,nil,0x80000000,0x80000000,{spell},\"S\",0x1,{ADV}"
        ),
    )
}

/// What a raid or the open world writes: combat lines of a player that is not in a key.
fn raid(sec: u32) -> String {
    casts(sec, 999)
}

fn cut(chunks: &[&[u8]]) -> Vec<Cut> {
    let mut cutter = KeyCutter::new(1 << 20);
    chunks.iter().flat_map(|c| cutter.push(c)).collect()
}

fn text(log: &[u8]) -> R<Vec<String>> {
    Ok(String::from_utf8(log.to_vec())?
        .lines()
        .map(|l| l.split_once("  ").map_or(l, |(_, rest)| rest).to_owned())
        .collect())
}

fn two_keys_around_a_raid() -> String {
    [
        header(0),
        zone(0),
        raid(1),
        raid(2),
        header(10),
        zone(10),
        at(11, "MAP_CHANGE,2514,\"Dungeon\",1.0,2.0,3.0,4.0"),
        raid(12),
        end(20, 2859, 0, 0, 0),
        start(21, 584, 2859, 10),
        casts(22, 100),
        end(40, 2859, 1, 10, 1_700_000),
        raid(41),
        raid(42),
        header(50),
        start(51, 586, 2825, 9),
        casts(52, 200),
        end(70, 2825, 0, 9, 0),
        raid(71),
    ]
    .concat()
}

#[test]
fn a_raid_between_two_keys_is_dropped_and_each_key_is_a_log_of_its_own() -> R {
    let cuts = cut(&[two_keys_around_a_raid().as_bytes()]);
    assert_eq!(cuts.len(), 4);
    let (Cut::Started { at: first }, Cut::Ended { log: a, how: a_end, truncated: false }) = (&cuts[0], &cuts[1]) else {
        return Err(format!("{cuts:?}").into());
    };
    assert_eq!(first.iso(), "2027-01-02T10:00:21");
    assert_eq!(*a_end, KeyEnd::Ended);
    assert_eq!(
        text(a)?.iter().map(|l| l.split(',').next().unwrap_or_default()).collect::<Vec<_>>(),
        [
            "COMBAT_LOG_VERSION",
            "ZONE_CHANGE",
            "MAP_CHANGE",
            "CHALLENGE_MODE_END",
            "CHALLENGE_MODE_START",
            "SPELL_CAST_SUCCESS",
            "CHALLENGE_MODE_END"
        ]
    );
    let runs = parse(a)?;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].log_start, LogStart::KeyStart);
    assert_eq!(runs[0].ended, RunEnd::Completed { duration_ms: 1_700_000, in_time: Some(true) });

    let Cut::Ended { log: b, how: KeyEnd::Ended, .. } = &cuts[3] else { return Err(format!("{cuts:?}").into()) };
    let runs = parse(b)?;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].log_start, LogStart::MidKey { unlogged_ms: None });
    assert_eq!(runs[0].level, 9);
    Ok(())
}

#[test]
fn the_chunks_may_cut_a_line_anywhere() {
    let log = two_keys_around_a_raid();
    let whole = cut(&[log.as_bytes()]);
    for size in [1, 7, 64, 1000] {
        let chunks: Vec<&[u8]> = log.as_bytes().chunks(size).collect();
        assert_eq!(cut(&chunks), whole, "chunks of {size} bytes");
    }
}

#[test]
fn a_reconnect_into_the_same_key_stays_in_its_log() -> R {
    let log = [
        header(0),
        end(1, 2859, 0, 0, 0),
        start(2, 584, 2859, 10),
        casts(3, 100),
        header(20),
        zone(20),
        start(21, 584, 2859, 10),
        casts(22, 100),
        end(40, 2859, 1, 10, 1_700_000),
    ]
    .concat();
    let cuts = cut(&[log.as_bytes()]);
    assert_eq!(cuts.len(), 2);
    let Cut::Ended { log: bytes, how: KeyEnd::Ended, .. } = &cuts[1] else { return Err(format!("{cuts:?}").into()) };
    assert_eq!(bytes, log.as_bytes());
    assert_eq!(parse(bytes)?.len(), 1);
    Ok(())
}

#[test]
fn a_reset_is_not_the_end_of_a_key() {
    let log =
        [header(0), end(1, 2859, 0, 0, 0), start(2, 584, 2859, 10), end(3, 2859, 0, 0, 0), casts(4, 100)].concat();
    let mut cutter = KeyCutter::new(1 << 20);
    assert_eq!(cutter.push(log.as_bytes()).len(), 1);
    assert!(cutter.is_open());
}

#[test]
fn a_start_for_another_key_abandons_the_one_before_it() -> R {
    let log = [
        header(0),
        end(1, 2859, 0, 0, 0),
        start(2, 584, 2859, 10),
        casts(3, 100),
        header(30),
        end(31, 2825, 0, 0, 0),
        start(32, 586, 2825, 9),
        casts(33, 200),
        end(50, 2825, 1, 9, 900_000),
    ]
    .concat();
    let cuts = cut(&[log.as_bytes()]);
    assert_eq!(cuts.len(), 4);
    let (Cut::Ended { log: abandoned, how: KeyEnd::Abandoned, .. }, Cut::Ended { log: done, how: KeyEnd::Ended, .. }) =
        (&cuts[1], &cuts[3])
    else {
        return Err(format!("{cuts:?}").into());
    };
    let runs = parse(abandoned)?;
    assert_eq!((runs.len(), runs[0].level), (1, 10));
    assert!(matches!(runs[0].ended, RunEnd::Abandoned { .. }));
    let runs = parse(done)?;
    assert_eq!((runs.len(), runs[0].level, runs[0].log_start), (1, 9, LogStart::KeyStart));
    Ok(())
}

#[test]
fn the_end_of_the_log_abandons_the_open_key_and_starts_afresh() -> R {
    let mut cutter = KeyCutter::new(1 << 20);
    assert!(cutter.end_of_log().is_none());
    cutter.push([header(0), start(1, 584, 2859, 10), casts(2, 100)].concat().as_bytes());
    let Some(Cut::Ended { log, how: KeyEnd::Abandoned, .. }) = cutter.end_of_log() else {
        return Err("no abandoned key".into());
    };
    assert_eq!(parse(&log)?.len(), 1);
    assert!(!cutter.is_open());
    Ok(())
}

#[test]
fn a_key_past_the_limit_loses_combat_lines_but_keeps_its_end() -> R {
    let mut lines = vec![header(0), start(1, 584, 2859, 10)];
    lines.extend((0..200).map(|n| casts(2, n)));
    lines.push(end(30, 2859, 1, 10, 1_700_000));
    let mut cutter = KeyCutter::new(8_000);
    let cuts = cutter.push(lines.concat().as_bytes());
    let Some(Cut::Ended { log, how: KeyEnd::Ended, truncated: true }) = cuts.get(1) else {
        return Err(format!("{cuts:?}").into());
    };
    assert!(log.len() < 8_000 + 600, "{} bytes", log.len());
    assert_eq!(parse(log)?[0].ended, RunEnd::Completed { duration_ms: 1_700_000, in_time: Some(true) });
    Ok(())
}

#[test]
fn a_line_still_being_written_waits_for_its_end() {
    let log = [header(0), start(1, 584, 2859, 10), end(5, 2859, 1, 10, 1_700_000)].concat();
    let (before, after) = log.as_bytes().split_at(log.len() - 10);
    let mut cutter = KeyCutter::new(1 << 20);
    assert_eq!(cutter.push(before).len(), 1);
    assert_eq!(cutter.push(after).len(), 1);
}
