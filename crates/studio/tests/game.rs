use studio::{Game, GameDetails, Importance, MarkerKind, Milestone, Outcome, Progression, TierReached, VideoStream};

#[test]
fn every_game_round_trips_through_its_id() {
    for game in Game::ALL {
        assert_eq!(game.as_str().parse::<Game>(), Ok(game));
        assert_eq!(serde_json::to_value(game).unwrap(), game.as_str());
    }
    assert!("chess".parse::<Game>().is_err());
}

#[test]
fn dow4_compresses_to_av1_at_30_fps_and_at_most_1080p() {
    assert_eq!(
        Game::Dow4.encode_profile().ffmpeg_args(),
        [
            "-map",
            "0:v:0",
            "-map",
            "0:a?",
            "-c:v",
            "libsvtav1",
            "-preset",
            "8",
            "-crf",
            "35",
            "-g",
            "240",
            "-r",
            "30",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "libopus",
            "-b:a",
            "96k",
            "-movflags",
            "+faststart",
            "-vf",
            "scale=w=-2:h='min(ih,1080)'"
        ]
    );
}

#[test]
fn dow4_keeps_av1_recordings_up_to_31_fps_and_12_mbits() {
    let video = |codec: &str, fps: f64, bitrate_bps: u64| VideoStream {
        codec: codec.to_owned(),
        fps,
        bitrate_bps,
        width: 2560,
        height: 1440,
    };
    let target = Game::Dow4.recording_target();
    let verdicts: Vec<bool> = [
        video("av1", 30.0, 12_000_000),
        video("av1", 31.0, 8_000_000),
        video("av1", 60.0, 8_000_000),
        video("av1", 30.0, 12_000_001),
        video("h264", 30.0, 8_000_000),
        video("hevc", 30.0, 8_000_000),
    ]
    .iter()
    .map(|v| target.is_met_by(v))
    .collect();
    assert_eq!(verdicts, [true, true, false, false, false, false]);
}

#[test]
fn dow4_log_becomes_a_summary_with_fight_markers() {
    let s = r#""GameSessionId":"S1","PlayerId":"me""#;
    let log = format!(
        r#"x Telemetry Event sent: multiplayer_game_started
{{{s},"Timestamp":"12/14/2026 19:44:00","Players":[{{"UserId":"me","Properties":{{"Team":1,"Faction":3}}}}]}}
x Telemetry Event sent: multiplayer_unit_killed
{{{s},"MissionGameTime":100,"Identifier":"unit_a","Rating":12}}
x Telemetry Event sent: match_result
{{{s},"player_match_outcome":"Win","game_mode":2}}
"#
    );
    let parsed = Game::Dow4.parse_log(log.as_bytes()).unwrap();
    let m = &parsed[0].summary;
    assert_eq!((m.id.as_str(), m.outcome, m.mode.as_deref()), ("S1", Outcome::Win, Some("domination")));
    assert_eq!(m.started_at.as_deref(), Some("2026-12-14T19:44:00"));
    assert_eq!(m.players[0].role, "necrons");
    assert!(m.players[0].is_local);
    assert_eq!(m.markers.len(), 1);
    assert_eq!((m.markers[0].kind, m.markers[0].importance), (MarkerKind::Fight, Importance::Medium));
    assert_eq!(parsed[0].detail["session_id"], "S1");
}

fn dow4_progression(
    faction: u8,
    built: &[(u32, &str)],
    upgraded: &str,
) -> Result<Vec<Option<Progression>>, studio::LogError> {
    let s = r#""GameSessionId":"S1","PlayerId":"me""#;
    let structures: String = built
        .iter()
        .map(|(t, id)| {
            format!(
                "x Telemetry Event sent: multiplayer_structure_built\n{{{s},\"MissionGameTime\":{t},\"Identifier\":\"{id}\"}}\n"
            )
        })
        .collect();
    let log = format!(
        r#"x Telemetry Event sent: multiplayer_game_started
{{{s},"Players":[{{"UserId":"me","Properties":{{"Team":1,"Faction":{faction}}}}}]}}
{structures}x Telemetry Event sent: multiplayer_upgrade_finished
{{{s},"MissionGameTime":300,"Identifier":"{upgraded}"}}
"#
    );
    Ok(Game::Dow4
        .parse_log(log.as_bytes())?
        .into_iter()
        .map(|p| match p.summary.details {
            GameDetails::Dow4 { progression } => progression,
            GameDetails::Wow {} | GameDetails::Lol {} => None,
        })
        .collect())
}

#[test]
fn a_summary_stored_before_progression_reads_without_one() {
    let stored = r#"{"game":"dow4","id":"S1","started_at":null,"duration_s":10.0,"outcome":"win","mode":null,"map":null,"players":[],"markers":[]}"#;
    let summary: studio::MatchSummary = serde_json::from_str(stored).unwrap();
    assert_eq!(summary.details, GameDetails::Dow4 { progression: None });
    assert_eq!(summary.game(), Game::Dow4);
}

#[test]
fn a_dow4_summary_keeps_its_json_shape() {
    let stored = r#"{"game":"dow4","id":"S1","started_at":null,"duration_s":10.0,"outcome":"win","mode":null,"map":null,"players":[],"markers":[],"progression":{"kind":"tiers","reached":[{"tier":2,"t_s":90.0}]}}"#;
    let summary: studio::MatchSummary = serde_json::from_str(stored).unwrap();
    assert_eq!(
        summary.details,
        GameDetails::Dow4 {
            progression: Some(Progression::Tiers { reached: vec![TierReached { tier: 2, t_s: 90.0 }] })
        }
    );
    assert_eq!(serde_json::to_value(&summary).unwrap(), serde_json::from_str::<serde_json::Value>(stored).unwrap());
}

#[test]
fn a_wow_summary_serializes_with_its_game_at_the_top() {
    let stored = r#"{"game":"wow","id":"K1","started_at":null,"duration_s":10.0,"outcome":"loss","mode":null,"map":null,"players":[],"markers":[]}"#;
    let summary: studio::MatchSummary = serde_json::from_str(stored).unwrap();
    assert_eq!(summary.details, GameDetails::Wow {});
    assert_eq!(summary.game(), Game::Wow);
    assert_eq!(serde_json::to_value(&summary).unwrap(), serde_json::from_str::<serde_json::Value>(stored).unwrap());
}

#[test]
fn a_wow_log_with_no_key_has_no_match() {
    assert!(Game::Wow.parse_log(b"anything").unwrap().is_empty());
}

#[test]
fn dow4_space_marines_get_build_milestones_and_necrons_get_tiers() {
    assert_eq!(
        dow4_progression(1, &[(60, "bdg_spm_production3_s1")], "upg_spm_production2_upgrade1").unwrap(),
        [Some(Progression::Milestones { built: vec![Milestone { t_s: 60.0, building: "sanctum".into() }] })]
    );
    assert_eq!(
        dow4_progression(3, &[(60, "bdg_nec_production1_s1")], "upg_nec_hq_upgrade1").unwrap(),
        [Some(Progression::Tiers { reached: vec![TierReached { tier: 2, t_s: 300.0 }] })]
    );
}

#[test]
fn space_marine_buildings_keep_their_name_whatever_the_build_order() {
    let built = [(60, "bdg_spm_production1"), (414, "bdg_spm_production3_s1"), (761, "bdg_spm_production2")];
    assert_eq!(
        dow4_progression(1, &built, "upg_spm_production2_upgrade1").unwrap(),
        [Some(Progression::Milestones {
            built: vec![
                Milestone { t_s: 60.0, building: "chapel_barracks".into() },
                Milestone { t_s: 414.0, building: "sanctum".into() },
                Milestone { t_s: 761.0, building: "armoury".into() },
            ]
        })]
    );
}

#[test]
fn a_building_without_a_known_name_keeps_the_stem_of_its_blueprint() {
    assert_eq!(
        dow4_progression(2, &[(60, "bdg_ork_production2_s1"), (90, "bdg_ork_researchcenter")], "upg_ork_x").unwrap(),
        [Some(Progression::Milestones {
            built: vec![
                Milestone { t_s: 60.0, building: "production2".into() },
                Milestone { t_s: 90.0, building: "researchcenter".into() },
            ]
        })]
    );
}
