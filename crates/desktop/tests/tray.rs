use agent::{Activity, FailingPart, Failure, UploadJob, UploadState, Uploads};
use desktop::services::Report;
use desktop::tray::{TrayState, TrayText, tray_text};
use store::Sha256Hex;
use studio::{Game, Language};

const IDLE: Activity = Activity {
    game_running: false,
    match_live: false,
    logs_unsent: 0,
    recording: false,
    recordings_queued: 0,
    failures: Vec::new(),
};

fn job(match_id: &str, size: u64, sent: Option<u64>, state: UploadState) -> UploadJob {
    UploadJob {
        id: Sha256Hex::of(match_id.as_bytes()),
        game: Game::Dow4,
        match_id: match_id.into(),
        file: format!("C:/Videos/{match_id}.mp4").into(),
        size,
        sent,
        state,
    }
}

fn report(activity: Activity) -> Report {
    Report { activity: Some(activity), error: None }
}

#[test]
fn the_tray_counts_the_upload_its_bytes_and_the_time_left() {
    let uploads = Uploads {
        paused: false,
        jobs: vec![
            job("B", 13_318_858_635, Some(12_200_000_000), UploadState::Uploading { rate_bps: None, eta_s: Some(225) }),
            job("A", 3_600_000_000, Some(3_600_000_000), UploadState::Done),
        ],
    };
    let busy = report(Activity { recordings_queued: 1, ..IDLE });
    assert_eq!(
        tray_text(&busy, Some(&uploads), Language::Fr),
        TrayText {
            state: TrayState::Uploading,
            tooltip: "Replay Studio\u{a0}: Envoi 2/2 — 12,2 / 13,3 Go — 4 min".into(),
            line: "Envoi 2/2 — 12,2 / 13,3 Go — 4 min".into(),
            opens: "/uploads",
        }
    );
    assert_eq!(tray_text(&busy, Some(&uploads), Language::En).line, "Upload 2/2 — 12.2 / 13.3 GB — 4 min");

    let slow = Uploads {
        paused: false,
        jobs: vec![job("C", 900_000_000, Some(0), UploadState::Uploading { rate_bps: None, eta_s: Some(3_900) })],
    };
    assert_eq!(tray_text(&busy, Some(&slow), Language::En).line, "Upload 1/1 — 0 / 900 MB — 1 h 05");
    let unknown = Uploads {
        paused: false,
        jobs: vec![job("C", 900_000_000, None, UploadState::Uploading { rate_bps: None, eta_s: None })],
    };
    assert_eq!(tray_text(&busy, Some(&unknown), Language::En).line, "Upload 1/1 — 0 / 900 MB");
}

#[test]
fn the_tray_says_why_uploads_wait() {
    let waiting = |paused, state: UploadState| Uploads {
        paused,
        jobs: vec![job("A", 10, None, state.clone()), job("B", 10, None, state)],
    };
    let game = report(Activity { game_running: true, recordings_queued: 2, ..IDLE });
    let text = tray_text(&game, Some(&waiting(false, UploadState::WaitingForGame)), Language::Fr);
    assert_eq!(
        (text.state, text.tooltip.as_str(), text.line.as_str()),
        (
            TrayState::Idle,
            "Replay Studio\u{a0}: 2 envois attendent la fermeture du jeu",
            "2 envois attendent la fermeture du jeu"
        )
    );
    let paused = tray_text(&game, Some(&waiting(true, UploadState::Paused)), Language::En);
    assert_eq!(paused.line, "Uploads paused — 2 waiting");

    let recording = report(Activity { game_running: true, match_live: true, recording: true, ..IDLE });
    let text = tray_text(&recording, Some(&Uploads { paused: false, jobs: Vec::new() }), Language::En);
    assert_eq!((text.tooltip.as_str(), text.line.as_str()), ("Replay Studio: recording", "Uploads"));
    assert_eq!(tray_text(&report(IDLE), None, Language::Fr).tooltip, "Replay Studio\u{a0}: en attente d’une partie");
}

#[test]
fn a_failure_is_named_and_leads_to_where_it_shows() {
    let failing = |part, error: &str| {
        report(Activity { recordings_queued: 1, failures: vec![Failure { part, error: error.into() }], ..IDLE })
    };
    let queue = tray_text(&failing(FailingPart::Queue, "server answered 507: disk full"), None, Language::Fr);
    assert_eq!(
        queue,
        TrayText {
            state: TrayState::Error,
            tooltip: "Replay Studio\u{a0}: L’envoi d’un enregistrement a échoué\u{a0}: server answered 507: disk full"
                .into(),
            line: "L’envoi d’un enregistrement a échoué\u{a0}: server answered 507: disk full".into(),
            opens: "/uploads",
        }
    );
    let recorder = tray_text(&failing(FailingPart::Recorder, "recording lost"), None, Language::En);
    assert_eq!((recorder.line.as_str(), recorder.opens), ("Recording failed: recording lost", "/settings"));

    let long = tray_text(&failing(FailingPart::LogUpload, &"x".repeat(300)), None, Language::En);
    assert_eq!(long.tooltip.chars().count(), 127);
    assert!(long.tooltip.ends_with("x…"));
    let stopped = Report { activity: None, error: Some("port 17420 taken".into()) };
    assert_eq!(tray_text(&stopped, None, Language::En).line, "Replay Studio stopped: port 17420 taken");
}
