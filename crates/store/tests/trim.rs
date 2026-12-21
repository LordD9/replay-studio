//! Synthetic DoW4 logs and fake media bytes. The real FFmpeg run is in `crates/server/tests/media_pipeline.rs`.
use sha2::{Digest, Sha256};
use store::{MediaKind, MediaRequest, MediaStep, OnExisting, Sha256Hex, StepOutput, Store, Trim};
use studio::{Game, VideoStream};
use tempfile::TempDir;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const RAW: &[u8] = b"raw recording bytes";
const CUT: &[u8] = b"cut bytes";

fn sha(bytes: &[u8]) -> Result<Sha256Hex> {
    Ok(Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect::<String>().parse()?)
}

/// Matches A and B, 20 s long each by their `MissionGameTime`.
fn log() -> Vec<u8> {
    ["A", "B"]
        .iter()
        .map(|sid| {
            format!(
                "x Telemetry Event sent: multiplayer_game_started\n\
                 {{\"GameSessionId\":\"{sid}\",\"Timestamp\":\"12/01/2026 10:00:00\",\"Players\":[]}}\n\
                 x Telemetry Event sent: match_result\n\
                 {{\"GameSessionId\":\"{sid}\",\"player_match_outcome\":\"Win\",\"MissionGameTime\":20}}\n"
            )
        })
        .collect::<String>()
        .into_bytes()
}

fn request(match_id: &str, match_start_offset_s: Option<f64>) -> Result<MediaRequest> {
    Ok(MediaRequest {
        game: Game::Dow4,
        match_id: match_id.into(),
        kind: MediaKind::Recording,
        sha256: sha(RAW)?,
        size: RAW.len() as u64,
        match_start_offset_s,
    })
}

fn store() -> Result<(Store, TempDir)> {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    store.ingest_log(Game::Dow4, &log())?;
    Ok((store, dir))
}

/// Meets the DoW4 recording target, so a cut is final.
fn av1() -> VideoStream {
    VideoStream { codec: "av1".into(), fps: 30.0, bitrate_bps: 10_000_000, width: 1920, height: 1080 }
}

fn h264() -> VideoStream {
    VideoStream { codec: "h264".into(), fps: 60.0, bitrate_bps: 20_000_000, width: 1920, height: 1080 }
}

#[test]
fn a_single_match_with_an_offset_is_trimmed_around_it() -> Result {
    let (mut store, _dir) = store()?;
    let req = request("A", Some(100.0))?;
    store.begin_media(&req)?;
    store.append_media(&req.sha256, 0, RAW)?;

    let job = store.next_media_job()?.ok_or("no job")?;
    assert_eq!((job.step, job.trim), (MediaStep::Cut, Some(Trim { start_s: 70.0, end_s: 150.0 })));

    std::fs::write(&job.output, CUT)?;
    store.finish_media_step(&job, &StepOutput { sha256: sha(CUT)?, duration_s: 80.0, video: h264() })?;
    assert_eq!(store.match_media(Game::Dow4, "A")?[0].match_start_offset_s, 30.0);
    assert_eq!(store.next_media_job()?.ok_or("no compress job")?.trim, None);
    Ok(())
}

#[test]
fn a_match_that_starts_within_the_padding_is_trimmed_from_the_first_second() -> Result {
    let (mut store, _dir) = store()?;
    let req = request("A", Some(10.0))?;
    store.begin_media(&req)?;
    store.append_media(&req.sha256, 0, RAW)?;

    let job = store.next_media_job()?.ok_or("no job")?;
    assert_eq!(job.trim, Some(Trim { start_s: 0.0, end_s: 60.0 }));
    std::fs::write(&job.output, CUT)?;
    store.finish_media_step(&job, &StepOutput { sha256: sha(CUT)?, duration_s: 60.0, video: h264() })?;
    assert_eq!(store.match_media(Game::Dow4, "A")?[0].match_start_offset_s, 10.0);
    Ok(())
}

#[test]
fn a_single_match_without_an_offset_is_not_trimmed() -> Result {
    let (mut store, _dir) = store()?;
    let req = request("A", None)?;
    store.begin_media(&req)?;
    store.append_media(&req.sha256, 0, RAW)?;

    let job = store.next_media_job()?.ok_or("no job")?;
    assert_eq!((job.step, job.trim), (MediaStep::Cut, None));
    Ok(())
}

#[test]
fn an_offset_of_zero_that_the_agent_sent_counts_as_known() -> Result {
    let (mut store, _dir) = store()?;
    let req = request("A", Some(0.0))?;
    store.begin_media(&req)?;
    store.append_media(&req.sha256, 0, RAW)?;

    let job = store.next_media_job()?.ok_or("no job")?;
    assert_eq!(job.trim, Some(Trim { start_s: 0.0, end_s: 50.0 }));
    Ok(())
}

#[test]
fn a_video_attached_with_an_offset_is_trimmed_and_without_one_is_not() -> Result {
    for (offset, trim) in [(Some(100.0), Some(Trim { start_s: 70.0, end_s: 150.0 })), (None, None)] {
        let (mut store, _dir) = store()?;
        let req = request("A", offset)?;
        store.attach_media(&req, OnExisting::Refuse)?;
        store.append_media(&req.sha256, 0, RAW)?;
        assert_eq!(store.next_media_job()?.ok_or("no job")?.trim, trim);
    }
    Ok(())
}

#[test]
fn a_recording_shared_by_several_matches_is_trimmed_to_each_whatever_its_offsets() -> Result {
    let (mut store, _dir) = store()?;
    for (id, offset) in [("A", Some(5.0)), ("B", None)] {
        store.begin_media(&request(id, offset)?)?;
    }
    store.append_media(&sha(RAW)?, 0, RAW)?;

    let mut trims = Vec::new();
    while let Some(job) = store.next_media_job()? {
        trims.push(job.trim);
        let bytes = [CUT, job.sha256.as_str().as_bytes()].concat();
        std::fs::write(&job.output, &bytes)?;
        store.finish_media_step(&job, &StepOutput { sha256: sha(&bytes)?, duration_s: 60.0, video: av1() })?;
    }
    assert_eq!(trims, [Some(Trim { start_s: 0.0, end_s: 55.0 }), Some(Trim { start_s: 0.0, end_s: 50.0 })]);
    Ok(())
}
