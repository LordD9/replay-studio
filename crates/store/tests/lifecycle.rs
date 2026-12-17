use sha2::{Digest, Sha256};
use store::{MediaKind, MediaRequest, MediaStage, MediaState, MediaStep, Sha256Hex, StepOutput, Store};
use studio::{Game, VideoStream};
use tempfile::TempDir;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const RAW: &[u8] = b"raw recording bytes";
const CUT: &[u8] = b"cut bytes";
const COMPRESSED: &[u8] = b"small";

fn sha(bytes: &[u8]) -> Result<Sha256Hex> {
    Ok(Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect::<String>().parse()?)
}

fn uploaded(bytes: &[u8]) -> Result<(Store, TempDir, Sha256Hex)> {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    let req = MediaRequest {
        game: Game::Dow4,
        match_id: "A".into(),
        kind: MediaKind::Recording,
        sha256: sha(bytes)?,
        size: bytes.len() as u64,
        match_start_offset_s: None,
    };
    store.begin_media(&req)?;
    store.append_media(&req.sha256, 0, bytes)?;
    Ok((store, dir, req.sha256))
}

fn video(codec: &str, fps: f64, bitrate_bps: u64) -> VideoStream {
    VideoStream { codec: codec.into(), fps, bitrate_bps, width: 1920, height: 1080 }
}

fn h264() -> VideoStream {
    video("h264", 60.0, 20_000_000)
}

fn run_step(store: &mut Store, bytes: &[u8], duration_s: f64, video: VideoStream) -> Result<store::MediaJob> {
    let job = store.next_media_job()?.ok_or("no job")?;
    std::fs::write(&job.output, bytes)?;
    store.finish_media_step(&job, &StepOutput { sha256: sha(bytes)?, duration_s, video })?;
    Ok(job)
}

#[test]
fn partial_uploads_are_not_listed_nor_processed() -> Result {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    let req = MediaRequest {
        game: Game::Dow4,
        match_id: "A".into(),
        kind: MediaKind::Recording,
        sha256: sha(RAW)?,
        size: RAW.len() as u64,
        match_start_offset_s: None,
    };
    store.begin_media(&req)?;
    store.append_media(&req.sha256, 0, &RAW[..4])?;
    assert_eq!(store.match_media(Game::Dow4, "A")?, []);
    assert_eq!(store.next_media_job()?, None);
    assert_eq!(store.media_file(&req.sha256)?, None);
    Ok(())
}

#[test]
fn a_complete_upload_is_raw_then_cut_then_compressed() -> Result {
    let (mut store, _dir, id) = uploaded(RAW)?;
    let media = store.match_media(Game::Dow4, "A")?;
    assert_eq!(media.len(), 1);
    assert_eq!(
        (&media[0].sha256, &media[0].state, media[0].size, media[0].duration_s, media[0].match_start_offset_s),
        (&id, &MediaState::Raw, 19, None, 0.0)
    );

    let cut = run_step(&mut store, CUT, 3.0, h264())?;
    assert_eq!((cut.step, &cut.input), (MediaStep::Cut, &store.media_path(Game::Dow4, &id)));
    assert!(!cut.input.exists(), "the raw file is deleted once the cut is committed");
    assert_eq!(store.media_file(&id)?, Some(store.media_path(Game::Dow4, &sha(CUT)?)));
    let media = &store.match_media(Game::Dow4, "A")?[0];
    assert_eq!((&media.state, media.size, media.duration_s), (&MediaState::Cut, 9, Some(3.0)));
    assert_eq!(media.video, Some(h264()));

    let compress = run_step(&mut store, COMPRESSED, 2.5, video("av1", 30.0, 2_000_000))?;
    assert_eq!((compress.step, &compress.input), (MediaStep::Compress, &store.media_path(Game::Dow4, &sha(CUT)?)));
    assert!(!compress.input.exists());
    assert_eq!(std::fs::read(store.media_file(&id)?.ok_or("no file")?)?, COMPRESSED);
    let media = &store.match_media(Game::Dow4, "A")?[0];
    assert_eq!((&media.state, media.size, media.duration_s), (&MediaState::Compressed, 5, Some(2.5)));
    assert_eq!(media.video, Some(video("av1", 30.0, 2_000_000)));
    assert_eq!(store.next_media_job()?, None);
    Ok(())
}

#[test]
fn a_cut_that_meets_the_game_target_is_final() -> Result {
    let (mut store, _dir, id) = uploaded(RAW)?;
    run_step(&mut store, CUT, 3.0, video("av1", 30.0, 12_000_000))?;

    assert_eq!(store.next_media_job()?, None);
    let media = &store.match_media(Game::Dow4, "A")?[0];
    assert_eq!((&media.state, media.size), (&MediaState::Copied, 9));
    assert_eq!(store.media_file(&id)?, Some(store.media_path(Game::Dow4, &sha(CUT)?)));
    Ok(())
}

#[test]
fn a_failed_step_keeps_the_previous_file_and_runs_again_after_a_retry() -> Result {
    let (mut store, _dir, id) = uploaded(RAW)?;
    run_step(&mut store, CUT, 3.0, h264())?;
    let job = store.next_media_job()?.ok_or("no job")?;
    std::fs::write(&job.output, b"half written")?;
    store.fail_media_step(&job, "ffmpeg exited with 1")?;

    assert!(!job.output.exists());
    assert_eq!(std::fs::read(&job.input)?, CUT);
    assert_eq!(store.media_file(&id)?, Some(job.input.clone()));
    let state = &store.match_media(Game::Dow4, "A")?[0].state;
    assert_eq!(state, &MediaState::Failed { kept: MediaStage::Cut, reason: "ffmpeg exited with 1".into() });
    assert_eq!(store.next_media_job()?, None);

    assert_eq!(store.retry_failed_media()?, 1);
    assert_eq!(store.next_media_job()?, Some(job));
    Ok(())
}

#[test]
fn media_state_serializes_with_its_stage_tag() -> Result {
    let failed = MediaState::Failed { kept: MediaStage::Raw, reason: "ffmpeg not found".into() };
    assert_eq!(
        serde_json::to_value(failed)?,
        serde_json::json!({ "stage": "failed", "kept": "raw", "reason": "ffmpeg not found" })
    );
    assert_eq!(serde_json::to_value(MediaState::Compressed)?, serde_json::json!({ "stage": "compressed" }));
    Ok(())
}
