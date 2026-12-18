use std::path::PathBuf;
use std::time::{Duration, Instant};

use agent::{Job, Origin, UploadMonitor, UploadState};
use store::{MediaKind, Sha256Hex};
use studio::Game;

const MIB: u64 = 1024 * 1024;

fn job(match_id: &str, size: u64) -> Job {
    Job {
        game: Game::Dow4,
        match_id: match_id.to_owned(),
        kind: MediaKind::Recording,
        file: PathBuf::from(format!("C:/Videos/{match_id}.mp4")),
        sha256: Sha256Hex::of(match_id.as_bytes()),
        size,
        match_start_offset_s: None,
        origin: Origin::Recorder,
    }
}

#[test]
fn the_job_in_flight_shows_its_offset_rate_and_time_left() {
    let monitor = UploadMonitor::default();
    let (a, b) = (job("A", 100 * MIB), job("B", 40 * MIB));
    let start = Instant::now();
    monitor.sent(&a, 0, start);
    monitor.sent(&a, 8 * MIB, start + Duration::from_secs(4));
    monitor.sent(&a, 16 * MIB, start + Duration::from_secs(8));

    let uploads = monitor.snapshot(vec![a.clone(), b.clone()], false, false);
    let states: Vec<_> = uploads.jobs.iter().map(|j| (j.match_id.as_str(), j.sent, j.state.clone())).collect();
    assert_eq!(
        states,
        [
            ("A", Some(16 * MIB), UploadState::Uploading { rate_bps: Some(2 * MIB), eta_s: Some(42) }),
            ("B", None, UploadState::Queued),
        ]
    );
    assert_eq!(uploads.jobs[0].id, a.id());
}

#[test]
fn a_job_that_gave_way_waits_for_the_game_or_the_user() {
    let monitor = UploadMonitor::default();
    let a = job("A", 100 * MIB);
    monitor.sent(&a, 8 * MIB, Instant::now());
    monitor.idle();
    let state = |paused, game_running| monitor.snapshot(vec![a.clone()], paused, game_running).jobs[0].clone();
    assert_eq!((state(false, true).sent, state(false, true).state), (Some(8 * MIB), UploadState::WaitingForGame));
    assert_eq!(state(true, true).state, UploadState::Paused);
    assert!(monitor.snapshot(vec![a.clone()], true, false).paused);
}

#[test]
fn a_failure_shows_until_retried_and_a_done_job_moves_to_the_end() {
    let monitor = UploadMonitor::default();
    let (a, b) = (job("A", 10 * MIB), job("B", 20 * MIB));
    monitor.failed(&a, "server answered 507: disk full".to_owned());
    assert_eq!(
        monitor.snapshot(vec![a.clone()], false, false).jobs[0].state,
        UploadState::Failed { reason: "server answered 507: disk full".to_owned() }
    );
    assert!(!monitor.take_retry());
    assert!(!monitor.retry(&b.id()));
    assert!(monitor.retry(&a.id()));
    assert!(monitor.take_retry());
    assert!(!monitor.take_retry());

    monitor.finished(&b);
    let uploads = monitor.snapshot(vec![a.clone()], false, false);
    let states: Vec<_> = uploads.jobs.iter().map(|j| (j.match_id.as_str(), j.sent, j.state.clone())).collect();
    assert_eq!(states, [("A", None, UploadState::Queued), ("B", Some(20 * MIB), UploadState::Done)]);
}
