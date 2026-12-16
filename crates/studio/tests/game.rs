use studio::{Game, Importance, MarkerKind, Outcome, VideoStream};

#[test]
fn every_game_round_trips_through_its_id() {
    for game in Game::ALL {
        assert_eq!(game.as_str().parse::<Game>(), Ok(game));
        assert_eq!(serde_json::to_value(game).unwrap(), game.as_str());
    }
    assert!("wow".parse::<Game>().is_err());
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
            "-vf",
            "scale=w=-2:h='min(ih,1080)'",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "libopus",
            "-b:a",
            "96k",
            "-movflags",
            "+faststart"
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
