use studio::{Game, Importance, MarkerKind, Outcome};

#[test]
fn every_game_round_trips_through_its_id() {
    for game in Game::ALL {
        assert_eq!(game.as_str().parse::<Game>(), Ok(game));
        assert_eq!(serde_json::to_value(game).unwrap(), game.as_str());
    }
    assert!("wow".parse::<Game>().is_err());
}

#[test]
fn dow4_compresses_to_browser_ready_h264_at_most_1080p() {
    assert_eq!(
        Game::Dow4.encode_profile().ffmpeg_args(),
        [
            "-map",
            "0:v:0",
            "-map",
            "0:a?",
            "-c:v",
            "libx264",
            "-crf",
            "28",
            "-preset",
            "veryfast",
            "-vf",
            "scale=w=-2:h='min(ih,1080)'",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "96k",
            "-movflags",
            "+faststart"
        ]
    );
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
    let parsed = Game::Dow4.parse_log(&log).unwrap();
    let m = &parsed[0].summary;
    assert_eq!((m.id.as_str(), m.outcome, m.mode.as_deref()), ("S1", Outcome::Win, Some("domination")));
    assert_eq!(m.started_at.as_deref(), Some("2026-12-14T19:44:00"));
    assert_eq!(m.players[0].role, "necrons");
    assert!(m.players[0].is_local);
    assert_eq!(m.markers.len(), 1);
    assert_eq!((m.markers[0].kind, m.markers[0].importance), (MarkerKind::Fight, Importance::Medium));
    assert_eq!(parsed[0].detail["session_id"], "S1");
}
