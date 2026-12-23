//! The WoW adapter on the real Blinding Vale key of the `wow` crate's fixtures (anonymized there, see its README).

use std::io::Read;

use studio::{Game, GameDetails, Importance, MarkerKind, MatchScope, Outcome, ParsedMatch, parse_wow_log};

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn the_key() -> R<ParsedMatch> {
    let mut log = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../../wow/tests/fixtures/the-blinding-vale-10.txt.gz")[..])
        .read_to_end(&mut log)?;
    let mut parsed = parse_wow_log(&log)?;
    assert_eq!(parsed.len(), 1);
    Ok(parsed.remove(0))
}

#[test]
fn a_key_over_the_timer_is_a_loss_on_its_dungeon() -> R {
    let m = the_key()?.summary;
    assert_eq!(m.id, "2026-08-19T20:00:50-584");
    assert_eq!(m.started_at.as_deref(), Some("2026-08-19T20:00:50"));
    assert_eq!((m.map.as_deref(), m.mode.as_deref()), (Some("the_blinding_vale"), Some("mythic_plus_10")));
    assert_eq!((m.outcome, m.duration_s), (Outcome::Loss, 2551.34));
    assert_eq!(m.details, GameDetails::Wow {});
    Ok(())
}

#[test]
fn players_carry_their_class_and_spec_as_role() -> R {
    let m = the_key()?.summary;
    let roles: Vec<_> = m.players.iter().map(|p| (p.role.as_str(), p.is_local)).collect();
    assert_eq!(
        roles,
        [
            ("shaman_elemental", true),
            ("druid_balance", false),
            ("death_knight_blood", false),
            ("unknown", false),
            ("priest_holy", false)
        ]
    );
    Ok(())
}

#[test]
fn the_bosses_are_fight_markers() -> R {
    let m = the_key()?.summary;
    let markers: Vec<_> = m
        .markers
        .iter()
        .filter(|k| k.kind == MarkerKind::Fight)
        .map(|k| (k.kind, k.importance, k.start_s, k.end_s, k.label.as_str()))
        .collect();
    assert_eq!(
        markers,
        [
            (MarkerKind::Fight, Importance::High, 230.379, 453.066, "encounter 3201, killed"),
            (MarkerKind::Fight, Importance::High, 922.127, 1237.11, "encounter 3202, killed"),
        ]
    );
    Ok(())
}

#[test]
fn each_finding_is_a_marker_at_its_moment_in_time_order() -> R {
    let m = the_key()?.summary;
    let findings: Vec<_> = m
        .markers
        .iter()
        .filter(|k| k.kind == MarkerKind::Finding)
        .map(|k| (k.start_s, k.end_s, k.importance, k.label.as_str()))
        .collect();
    assert_eq!(
        findings,
        [
            (6.039, 14.238, Importance::Low, "not casting in a fight, 5.7 s"),
            (66.335, 85.564, Importance::High, "death by spell 1242138, 24.2 s lost"),
            (172.33, 177.556, Importance::Low, "not casting in a fight, 1.9 s"),
            (267.601, 267.601, Importance::Medium, "missed interrupt on spell 1239821"),
            (541.654, 548.873, Importance::Low, "not casting in a fight, 3.5 s"),
            (765.418, 765.418, Importance::Medium, "missed interrupt on spell 1301834"),
            (916.304, 923.804, Importance::Low, "not casting in a fight, 11.3 s"),
        ]
    );
    // Bosses and findings share the timeline, in order.
    assert!(m.markers.windows(2).all(|w| w[0].start_s <= w[1].start_s));
    assert_eq!(m.markers.len(), 9);
    Ok(())
}

#[test]
fn the_summary_selects_the_dungeon_notes_and_the_specs_with_notes() -> R {
    let files: Vec<_> = studio::Game::Wow
        .knowledge()
        .select_for(&MatchScope::for_match(&the_key()?.summary))
        .docs
        .iter()
        .map(|d| d.file)
        .collect();
    assert!(files.contains(&"dungeon-the-blinding-vale.md"), "{files:?}");
    assert!(files.contains(&"druid-balance.md") && files.contains(&"death-knight-blood.md"), "{files:?}");
    assert!(!files.contains(&"dungeon-murder-row.md"), "{files:?}");
    Ok(())
}

#[test]
fn the_detail_is_the_whole_run() -> R {
    let d = the_key()?.detail;
    assert_eq!(d["dungeon"]["slug"], "the_blinding_vale");
    assert_eq!(d["ended"]["kind"], "completed");
    assert_eq!(d["log_start"]["kind"], "mid_key");
    assert_eq!(d["local"]["interrupts"].as_array().map(Vec::len), Some(6));
    Ok(())
}

#[test]
fn a_log_with_advanced_logging_off_says_so() -> R {
    let Err(err) = parse_wow_log(include_bytes!("../../wow/tests/fixtures/advanced-logging-off-synthetic.txt")) else {
        return Err("parsed a log with advanced logging off".into());
    };
    assert!(err.to_string().contains("advanced combat logging"), "{err}");
    Ok(())
}

#[test]
fn the_game_reads_a_wow_log_from_its_bytes() -> R {
    let mut log = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../../wow/tests/fixtures/the-blinding-vale-10.txt.gz")[..])
        .read_to_end(&mut log)?;
    let ids: Vec<String> = Game::Wow.parse_log(&log)?.into_iter().map(|m| m.summary.id).collect();
    assert_eq!(ids, ["2026-08-19T20:00:50-584"]);
    Ok(())
}

#[test]
fn the_game_refuses_a_wow_log_with_advanced_logging_off_in_words() {
    let err = Game::Wow.parse_log(include_bytes!("../../wow/tests/fixtures/advanced-logging-off-synthetic.txt"));
    assert_eq!(
        err.err().map(|e| e.to_string()).as_deref(),
        Some("advanced combat logging was off: turn it on in the game's network settings")
    );
}
