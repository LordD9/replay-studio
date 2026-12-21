//! Synthetic DoW4 logs and fake media bytes, aged by a fake clock. The real FFmpeg run is in
//! `crates/server/tests/media_pipeline.rs`.
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use sha2::{Digest, Sha256};
use store::{
    Clock, GlobalStorageReport, MediaKind, MediaRequest, MediaState, PlannedStep, RetentionAction, RetentionCut,
    RetentionJob, RetentionOutput, RetentionReason, Sha256Hex, StepOutput, Store,
};
use studio::{Game, GlobalStoragePolicy, Importance, RetentionPolicy, Span, VideoStream};
use tempfile::TempDir;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const T0: i64 = 1_800_000_000;
const DAY: i64 = 86_400;

fn ev(name: &str, sid: &str, json: &str) -> String {
    format!("[Telemetry] Telemetry Event sent: {name}\n{{\"GameSessionId\":\"{sid}\",{json}}}\n")
}

fn killed(sid: &str, t: u32, rating: u32) -> String {
    ev(
        "multiplayer_unit_killed",
        sid,
        &format!(r#""MissionGameTime":{t},"Identifier":"unit_nec_warrior_gaussflayer_default","Rating":{rating}"#),
    )
}

/// 600 s matches with three fights: low (86 to 108 s), medium (186 to 218 s), high (386 to 423 s).
fn log(sessions: &[&str]) -> Vec<u8> {
    sessions
        .iter()
        .map(|sid| {
            [
                ev("multiplayer_game_started", sid, r#""Timestamp":"12/01/2026 10:00:00","Players":[]"#),
                killed(sid, 100, 6),
                killed(sid, 200, 3),
                killed(sid, 210, 3),
                killed(sid, 400, 1),
                killed(sid, 405, 1),
                killed(sid, 410, 1),
                killed(sid, 415, 1),
                ev("match_result", sid, r#""MissionGameTime":600,"player_match_outcome":"Win""#),
            ]
            .concat()
        })
        .collect::<String>()
        .into_bytes()
}

struct Fixture {
    store: Store,
    dir: TempDir,
    now: Arc<AtomicI64>,
}

impl Fixture {
    fn new(sessions: &[&str]) -> Result<Self> {
        let dir = tempfile::tempdir()?;
        let now = Arc::new(AtomicI64::new(T0));
        let clock = Arc::clone(&now);
        let mut store = Store::open_with_clock(dir.path(), Clock::new(move || clock.load(Ordering::SeqCst)))?;
        store.ingest_log(Game::Dow4, &log(sessions))?;
        Ok(Self { store, dir, now })
    }

    fn at(&self, t: i64) {
        self.now.store(t, Ordering::SeqCst);
    }

    /// Uploads a recording of `match_id` and cuts it into a 600 s file that meets the DoW4 target, so it is final.
    fn recorded(&mut self, match_id: &str, cut_bytes: &[u8]) -> Result<Sha256Hex> {
        self.recorded_from(match_id, cut_bytes, None)
    }

    /// Like `recorded`, with match second 0 at video second `match_start_offset_s`.
    fn recorded_from(
        &mut self,
        match_id: &str,
        cut_bytes: &[u8],
        match_start_offset_s: Option<f64>,
    ) -> Result<Sha256Hex> {
        let raw = format!("raw {match_id}").into_bytes();
        let req = MediaRequest {
            game: Game::Dow4,
            match_id: match_id.into(),
            kind: MediaKind::Recording,
            sha256: sha(&raw)?,
            size: raw.len() as u64,
            match_start_offset_s,
        };
        self.store.begin_media(&req)?;
        self.store.append_media(&req.sha256, 0, &raw)?;
        let job = self.store.next_media_job()?.ok_or("no cut job")?;
        std::fs::write(&job.output, cut_bytes)?;
        self.store.finish_media_step(&job, &StepOutput { sha256: sha(cut_bytes)?, duration_s: 600.0, video: av1() })?;
        Ok(req.sha256)
    }

    fn state(&self, match_id: &str) -> Result<MediaState> {
        Ok(self.store.match_media(Game::Dow4, match_id)?.first().ok_or("no media")?.state.clone())
    }

    /// Does what the worker does, with fake bytes for every output.
    fn run(&mut self, job: &RetentionJob) -> Result {
        let mut thumbnails = Vec::new();
        for shot in &job.thumbnails {
            let bytes = format!("frame {} {}", job.sha256, shot.match_s).into_bytes();
            std::fs::write(&shot.output, &bytes)?;
            thumbnails.push((shot.match_s, sha(&bytes)?));
        }
        let thinned = match &job.cut {
            RetentionCut::Thin { segments, output, .. } => {
                let bytes = format!("thinned {} {segments:?}", job.sha256).into_bytes();
                std::fs::write(output, &bytes)?;
                let duration_s = segments.iter().map(|(a, b)| b - a).sum();
                Some(StepOutput { sha256: sha(&bytes)?, duration_s, video: av1() })
            }
            RetentionCut::Drop => None,
        };
        self.store.finish_retention(job, &RetentionOutput { thinned, thumbnails })?;
        Ok(())
    }

    fn run_all(&mut self) -> Result<Vec<(String, RetentionAction, RetentionReason)>> {
        let mut done = Vec::new();
        while let Some(job) = self.store.next_retention_job()? {
            let action =
                if matches!(job.cut, RetentionCut::Drop) { RetentionAction::Drop } else { RetentionAction::Thin };
            done.push((job.match_id.clone(), action, job.reason));
            self.run(&job)?;
        }
        Ok(done)
    }

    fn set_quota(&mut self, quota_bytes: Option<u64>) -> Result {
        let policy = RetentionPolicy { quota_bytes, ..Game::Dow4.retention_defaults() };
        Ok(self.store.set_retention_policy(Game::Dow4, &policy)?)
    }

    fn set_global_quota(&mut self, quota_bytes: Option<u64>) -> Result {
        Ok(self.store.set_global_storage_policy(&GlobalStoragePolicy { quota_bytes })?)
    }

    /// One upload that is the video of both matches, cut into a file of its own for each.
    fn recorded_together(&mut self, raw: &[u8], cuts: [(&str, &[u8]); 2]) -> Result {
        for (match_id, _) in cuts {
            let req = MediaRequest {
                game: Game::Dow4,
                match_id: match_id.into(),
                kind: MediaKind::Recording,
                sha256: sha(raw)?,
                size: raw.len() as u64,
                match_start_offset_s: None,
            };
            self.store.begin_media(&req)?;
        }
        self.store.append_media(&sha(raw)?, 0, raw)?;
        for (_, bytes) in cuts {
            let job = self.store.next_media_job()?.ok_or("no cut job")?;
            std::fs::write(&job.output, bytes)?;
            self.store.finish_media_step(&job, &StepOutput { sha256: sha(bytes)?, duration_s: 600.0, video: av1() })?;
        }
        Ok(())
    }

    fn log_files(&self) -> Result<usize> {
        let mut n = 0;
        for fan in std::fs::read_dir(self.dir.path().join("games/dow4/logs"))? {
            n += std::fs::read_dir(fan?.path())?.count();
        }
        Ok(n)
    }
}

fn sha(bytes: &[u8]) -> Result<Sha256Hex> {
    Ok(Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect::<String>().parse()?)
}

fn av1() -> VideoStream {
    VideoStream { codec: "av1".into(), fps: 30.0, bitrate_bps: 4_000_000, width: 1920, height: 1080 }
}

fn span(start_s: f64, end_s: f64) -> Result<Span> {
    Ok(Span::new(start_s, end_s)?)
}

fn steps(report: &[PlannedStep]) -> Vec<(&str, RetentionAction, RetentionReason, u64)> {
    report.iter().map(|s| (s.match_id.as_str(), s.action, s.reason, s.frees_bytes)).collect()
}

#[test]
fn the_defaults_keep_seven_days_whole_then_medium_and_high_fights_then_nothing() {
    assert_eq!(
        Game::Dow4.retention_defaults(),
        RetentionPolicy {
            full_days: 7,
            spans_days: 90,
            spans_importance: Importance::Medium,
            late_importance: None,
            quota_bytes: None,
        }
    );
}

#[test]
fn a_recording_is_whole_for_7_days_then_thinned_to_its_fights_then_dropped_at_90() -> Result {
    let mut f = Fixture::new(&["A"])?;
    let id = f.recorded("A", &[b'a'; 6000])?;
    assert_eq!(f.state("A")?, MediaState::Copied);

    f.at(T0 + 7 * DAY - 1);
    assert_eq!(f.store.next_retention_job()?, None);

    f.at(T0 + 7 * DAY);
    let job = f.store.next_retention_job()?.ok_or("no job at 7 days")?;
    assert_eq!((job.sha256.clone(), job.reason), (id.clone(), RetentionReason::Age { days: 7 }));
    let RetentionCut::Thin { segments, kept, .. } = &job.cut else { return Err("not a thin step".into()) };
    assert_eq!(segments, &[(186.0, 218.0), (386.0, 423.0)]);
    assert_eq!(kept.as_slice(), [span(186.0, 218.0)?, span(386.0, 423.0)?]);
    assert_eq!(job.thumbnails.iter().map(|t| (t.match_s, t.video_s)).collect::<Vec<_>>(), [(97.0, 97.0)]);
    assert_eq!(job.frees_bytes, 5310);
    f.run(&job)?;

    let media = &f.store.match_media(Game::Dow4, "A")?[0];
    assert_eq!(media.state, MediaState::Thinned);
    assert_eq!(media.kept, Some(vec![span(186.0, 218.0)?, span(386.0, 423.0)?]));
    assert_eq!(media.duration_s, Some(69.0));
    assert_eq!(media.thumbnails.iter().map(|t| t.match_s).collect::<Vec<_>>(), [97.0]);
    assert!(f.store.media_file(&id)?.is_some_and(|p| p.exists()));

    f.at(T0 + 90 * DAY - 1);
    assert_eq!(f.store.next_retention_job()?, None);

    f.at(T0 + 90 * DAY);
    let job = f.store.next_retention_job()?.ok_or("no job at 90 days")?;
    assert_eq!((&job.cut, job.reason), (&RetentionCut::Drop, RetentionReason::Age { days: 90 }));
    assert_eq!(
        job.thumbnails.iter().map(|t| (t.match_s, t.video_s)).collect::<Vec<_>>(),
        [(202.0, 16.0), (404.5, 50.5)]
    );
    let input = job.input.clone();
    f.run(&job)?;

    let media = &f.store.match_media(Game::Dow4, "A")?[0];
    assert_eq!((&media.state, media.size, &media.kept), (&MediaState::Dropped, 0, &Some(vec![])));
    assert_eq!(media.thumbnails.iter().map(|t| t.match_s).collect::<Vec<_>>(), [97.0, 202.0, 404.5]);
    for t in &media.thumbnails {
        assert!(f.store.thumbnail_file(&id, &t.sha256)?.is_some_and(|p| p.exists()));
    }
    assert!(!input.exists());
    assert_eq!(f.store.media_file(&id)?, None);
    assert_eq!(f.store.next_retention_job()?, None);
    assert_eq!(f.log_files()?, 1);
    assert!(f.store.get_match(Game::Dow4, "A")?.is_some());
    Ok(())
}

#[test]
fn lengthening_a_delay_brings_nothing_back_and_shortening_it_applies_at_the_next_pass() -> Result {
    let mut f = Fixture::new(&["A"])?;
    f.recorded("A", &[b'a'; 6000])?;
    f.at(T0 + 3 * DAY);
    assert_eq!(f.store.next_retention_job()?, None);

    let short = RetentionPolicy { full_days: 2, ..Game::Dow4.retention_defaults() };
    f.store.set_retention_policy(Game::Dow4, &short)?;
    assert_eq!(f.run_all()?, [("A".to_owned(), RetentionAction::Thin, RetentionReason::Age { days: 3 })]);

    let long = RetentionPolicy { full_days: 30, spans_days: 365, ..Game::Dow4.retention_defaults() };
    f.store.set_retention_policy(Game::Dow4, &long)?;
    assert_eq!(f.store.retention_policy(Game::Dow4)?, long);
    assert_eq!(f.store.next_retention_job()?, None);
    assert_eq!(f.state("A")?, MediaState::Thinned);
    Ok(())
}

#[test]
fn a_pinned_span_survives_age_and_quota() -> Result {
    let mut f = Fixture::new(&["A"])?;
    let id = f.recorded("A", &[b'a'; 6000])?;
    let pin = f.store.add_pin(Game::Dow4, "A", Some(span(390.0, 400.0)?))?;
    f.set_quota(Some(0))?;

    f.at(T0 + 3 * DAY);
    assert_eq!(
        f.run_all()?,
        [
            ("A".to_owned(), RetentionAction::Thin, RetentionReason::Quota { quota_bytes: 0 }),
            ("A".to_owned(), RetentionAction::Thin, RetentionReason::Quota { quota_bytes: 0 }),
        ]
    );
    let media = &f.store.match_media(Game::Dow4, "A")?[0];
    assert_eq!((&media.state, &media.kept), (&MediaState::Thinned, &Some(vec![span(390.0, 400.0)?])));

    f.at(T0 + 1000 * DAY);
    assert_eq!(f.store.next_retention_job()?, None);
    let report = f.store.storage_report(Game::Dow4)?;
    assert_eq!((report.next_pass.len(), report.over_quota), (0, true));
    assert!(f.store.media_file(&id)?.is_some_and(|p| p.exists()));
    assert_eq!(f.store.get_match(Game::Dow4, "A")?.ok_or("no match")?.pins, [pin]);
    Ok(())
}

#[test]
fn the_second_thinning_maps_match_seconds_into_the_thinned_file() -> Result {
    let mut f = Fixture::new(&["A"])?;
    f.recorded("A", &[b'a'; 6000])?;
    f.store.add_pin(Game::Dow4, "A", Some(span(390.0, 400.0)?))?;
    f.at(T0 + 7 * DAY);
    let first = f.store.next_retention_job()?.ok_or("no job at 7 days")?;
    f.run(&first)?;

    f.at(T0 + 90 * DAY);
    let job = f.store.next_retention_job()?.ok_or("no job at 90 days")?;
    let RetentionCut::Thin { segments, kept, .. } = &job.cut else { return Err("not a thin step".into()) };
    assert_eq!((segments.as_slice(), kept.as_slice()), ([(36.0, 46.0)].as_slice(), [span(390.0, 400.0)?].as_slice()));
    assert_eq!(
        job.thumbnails.iter().map(|t| (t.match_s, t.video_s)).collect::<Vec<_>>(),
        [(202.0, 16.0), (404.5, 50.5)]
    );
    Ok(())
}

#[test]
fn a_pinned_match_and_a_coached_span_are_never_thinned_below_their_pins() -> Result {
    let mut f = Fixture::new(&["A", "B"])?;
    f.recorded("A", &[b'a'; 6000])?;
    f.recorded("B", &[b'b'; 6000])?;
    let whole = f.store.add_pin(Game::Dow4, "A", None)?;
    assert_eq!(f.store.add_pin(Game::Dow4, "A", None)?, whole);
    let coaching = serde_json::from_value(serde_json::json!({
        "summary": "One chapter.",
        "chapters": [{ "start_s": 100, "end_s": 120, "title": "Skirmish", "tone": "info", "note": "Look." }]
    }))?;
    f.store.save_coaching(Game::Dow4, "B", &coaching)?;
    f.set_quota(Some(0))?;

    f.at(T0 + 1000 * DAY);
    f.run_all()?;
    assert_eq!(f.state("A")?, MediaState::Copied);
    assert_eq!(f.store.match_media(Game::Dow4, "B")?[0].kept, Some(vec![span(100.0, 120.0)?]));
    Ok(())
}

#[test]
fn over_the_quota_the_oldest_unpinned_recording_goes_first() -> Result {
    let mut f = Fixture::new(&["A", "B", "C"])?;
    for (n, id) in ["A", "B", "C"].into_iter().enumerate() {
        f.at(T0 + n as i64 * DAY);
        f.recorded(id, &[id.as_bytes()[0]; 1000])?;
    }
    f.at(T0 + 3 * DAY);
    let usage = f.store.storage_report(Game::Dow4)?.usage_bytes;
    let thin = |id| (id, RetentionAction::Thin, RetentionReason::Quota { quota_bytes: 0 }, 885);

    f.set_quota(Some(usage - 500))?;
    let report = f.store.storage_report(Game::Dow4)?;
    let quota = RetentionReason::Quota { quota_bytes: usage - 500 };
    assert_eq!(steps(&report.next_pass), [("A", RetentionAction::Thin, quota, 885)]);
    assert_eq!((report.frees_bytes, report.over_quota), (885, false));

    f.set_quota(Some(usage - 2700))?;
    let quota = RetentionReason::Quota { quota_bytes: usage - 2700 };
    let report = f.store.storage_report(Game::Dow4)?;
    assert_eq!(
        steps(&report.next_pass),
        [
            ("A", RetentionAction::Thin, quota, 885),
            ("B", RetentionAction::Thin, quota, 885),
            ("C", RetentionAction::Thin, quota, 885),
            ("A", RetentionAction::Drop, quota, 115),
        ]
    );

    f.set_quota(Some(0))?;
    let report = f.store.storage_report(Game::Dow4)?;
    assert_eq!(
        steps(&report.next_pass),
        [
            thin("A"),
            thin("B"),
            thin("C"),
            ("A", RetentionAction::Drop, RetentionReason::Quota { quota_bytes: 0 }, 115),
            ("B", RetentionAction::Drop, RetentionReason::Quota { quota_bytes: 0 }, 115),
            ("C", RetentionAction::Drop, RetentionReason::Quota { quota_bytes: 0 }, 115),
        ]
    );
    assert!(report.over_quota, "the match log stays");
    Ok(())
}

#[test]
fn the_quota_never_deletes_a_match_log() -> Result {
    let mut f = Fixture::new(&["A", "B"])?;
    f.recorded("A", &[b'a'; 1000])?;
    f.recorded("B", &[b'b'; 1000])?;
    f.set_quota(Some(0))?;
    f.run_all()?;

    assert_eq!((f.state("A")?, f.state("B")?), (MediaState::Dropped, MediaState::Dropped));
    assert_eq!(f.log_files()?, 1);
    let report = f.store.storage_report(Game::Dow4)?;
    assert_eq!((report.next_pass.len(), report.over_quota), (0, true));
    assert!(report.usage_bytes > 0);
    assert_eq!(f.store.list_matches(Some(Game::Dow4), 10)?.len(), 2);
    Ok(())
}

#[test]
fn a_failed_step_keeps_the_file_and_the_media_waits_for_the_next_start() -> Result {
    let mut f = Fixture::new(&["A"])?;
    let id = f.recorded("A", &[b'a'; 6000])?;
    f.at(T0 + 7 * DAY);
    let job = f.store.next_retention_job()?.ok_or("no job")?;
    let RetentionCut::Thin { output, .. } = &job.cut else { return Err("not a thin step".into()) };
    std::fs::write(output, b"half written")?;
    f.store.fail_retention(&job, "ffmpeg failed")?;

    assert!(!output.exists());
    assert_eq!(f.state("A")?, MediaState::Failed { kept: store::MediaStage::Cut, reason: "ffmpeg failed".into() });
    assert_eq!(f.store.media_file(&id)?, Some(job.input.clone()));
    assert!(job.input.exists());
    assert_eq!(f.store.next_retention_job()?, None);
    assert_eq!(f.store.retry_failed_media()?, 1);
    assert!(f.store.next_retention_job()?.is_some());
    Ok(())
}

#[test]
fn pins_need_a_known_match_and_a_span_inside_it() -> Result {
    let mut f = Fixture::new(&["A"])?;
    assert!(matches!(f.store.add_pin(Game::Dow4, "nope", None), Err(store::Error::UnknownMatch { .. })));
    assert!(matches!(
        f.store.add_pin(Game::Dow4, "A", Some(span(590.0, 610.0)?)),
        Err(store::Error::PinOutsideMatch { .. })
    ));
    let pin = f.store.add_pin(Game::Dow4, "A", Some(span(10.0, 40.0)?))?;
    assert_eq!(pin.span, Some(span(10.0, 40.0)?));
    assert!(matches!(f.store.remove_pin(Game::Dow4, "B", pin.id), Err(store::Error::UnknownPin)));
    f.store.remove_pin(Game::Dow4, "A", pin.id)?;
    assert_eq!(f.store.pins(Game::Dow4, "A")?, []);
    assert!(matches!(f.store.remove_pin(Game::Dow4, "A", pin.id), Err(store::Error::UnknownPin)));
    Ok(())
}

#[test]
fn a_frame_is_cut_at_the_video_second_of_the_match_second() -> Result {
    let mut f = Fixture::new(&["A", "B", "C"])?;
    let whole = f.recorded("A", &[b'a'; 6000])?;
    let late = f.recorded_from("B", &[b'b'; 6000], Some(30.0))?;
    let file = |id: &Sha256Hex| -> Result<std::path::PathBuf> { Ok(f.store.media_file(id)?.ok_or("no file")?) };

    assert_eq!(f.store.frame_source(Game::Dow4, "A", 100.0)?, Some((file(&whole)?, 100.0)));
    assert_eq!(f.store.frame_source(Game::Dow4, "A", 599.5)?, Some((file(&whole)?, 599.5)));
    assert_eq!(f.store.frame_source(Game::Dow4, "A", 600.0)?, None);

    assert_eq!(f.store.frame_source(Game::Dow4, "B", 100.0)?, Some((file(&late)?, 130.0)));
    assert_eq!(f.store.frame_source(Game::Dow4, "B", 569.5)?, Some((file(&late)?, 599.5)));
    assert_eq!(f.store.frame_source(Game::Dow4, "B", 570.0)?, None);

    assert_eq!(f.store.frame_source(Game::Dow4, "C", 10.0)?, None);
    assert_eq!(f.store.frame_source(Game::Dow4, "nope", 10.0)?, None);
    Ok(())
}

#[test]
fn a_frame_of_a_thinned_recording_counts_only_the_kept_spans() -> Result {
    let mut f = Fixture::new(&["A"])?;
    let id = f.recorded("A", &[b'a'; 6000])?;
    f.at(T0 + 7 * DAY);
    f.run_all()?;
    let thinned = f.store.media_file(&id)?.ok_or("no file")?;

    for (match_s, video_s) in [(186.0, 0.0), (210.0, 24.0), (217.5, 31.5), (386.0, 32.0), (400.0, 46.0)] {
        assert_eq!(f.store.frame_source(Game::Dow4, "A", match_s)?, Some((thinned.clone(), video_s)));
    }
    for match_s in [0.0, 100.0, 185.5, 218.0, 300.0, 423.0, 599.0] {
        assert_eq!(f.store.frame_source(Game::Dow4, "A", match_s)?, None, "match second {match_s}");
    }

    f.at(T0 + 90 * DAY);
    f.run_all()?;
    assert_eq!(f.store.frame_source(Game::Dow4, "A", 210.0)?, None);
    Ok(())
}

#[test]
fn a_frame_of_a_recording_no_step_has_probed_has_no_end() -> Result {
    let mut f = Fixture::new(&["A"])?;
    let raw = b"raw A".to_vec();
    let req = MediaRequest {
        game: Game::Dow4,
        match_id: "A".into(),
        kind: MediaKind::Recording,
        sha256: sha(&raw)?,
        size: raw.len() as u64,
        match_start_offset_s: Some(5.0),
    };
    f.store.begin_media(&req)?;
    f.store.append_media(&req.sha256, 0, &raw)?;
    let file = f.store.media_file(&req.sha256)?.ok_or("no file")?;

    assert_eq!(f.store.frame_source(Game::Dow4, "A", 1000.0)?, Some((file, 1005.0)));
    Ok(())
}

fn global(f: &Fixture) -> Result<GlobalStorageReport> {
    Ok(f.store.global_storage_report()?)
}

#[test]
fn there_is_no_global_quota_until_the_user_sets_one() -> Result {
    let mut f = Fixture::new(&["A"])?;
    assert_eq!(f.store.global_storage_policy()?, GlobalStoragePolicy { quota_bytes: None });
    let report = global(&f)?;
    assert_eq!((report.frees_bytes, report.over_quota), (0, false));
    assert_eq!(report.usage_bytes, f.store.usage(Game::Dow4)?);

    f.set_global_quota(Some(5_000_000_000))?;
    assert_eq!(f.store.global_storage_policy()?, GlobalStoragePolicy { quota_bytes: Some(5_000_000_000) });
    assert_eq!(f.store.retention_policy(Game::Dow4)?, Game::Dow4.retention_defaults());
    f.set_global_quota(None)?;
    assert_eq!(f.store.global_storage_policy()?, GlobalStoragePolicy { quota_bytes: None });
    Ok(())
}

#[test]
fn over_the_global_quota_the_oldest_unpinned_recording_goes_first() -> Result {
    let mut f = Fixture::new(&["A", "B", "C"])?;
    for (n, id) in ["A", "B", "C"].into_iter().enumerate() {
        f.at(T0 + n as i64 * DAY);
        f.recorded(id, &[id.as_bytes()[0]; 1000])?;
    }
    f.at(T0 + 3 * DAY);
    let usage = f.store.storage_report(Game::Dow4)?.usage_bytes;

    f.set_global_quota(Some(usage - 500))?;
    let quota = RetentionReason::GlobalQuota { quota_bytes: usage - 500 };
    let report = f.store.storage_report(Game::Dow4)?;
    assert_eq!(steps(&report.next_pass), [("A", RetentionAction::Thin, quota, 885)]);
    assert_eq!((report.frees_bytes, report.over_quota), (885, false));
    let report = global(&f)?;
    assert_eq!((report.usage_bytes, report.frees_bytes, report.over_quota), (usage, 885, false));
    assert_eq!(f.store.next_retention_job()?.ok_or("no job")?.reason, quota);

    f.set_global_quota(Some(usage - 2700))?;
    let quota = RetentionReason::GlobalQuota { quota_bytes: usage - 2700 };
    let report = f.store.storage_report(Game::Dow4)?;
    assert_eq!(
        steps(&report.next_pass),
        [
            ("A", RetentionAction::Thin, quota, 885),
            ("B", RetentionAction::Thin, quota, 885),
            ("C", RetentionAction::Thin, quota, 885),
            ("A", RetentionAction::Drop, quota, 115),
        ]
    );
    assert_eq!(global(&f)?.frees_bytes, 2770);
    Ok(())
}

#[test]
fn a_game_quota_runs_first_and_the_global_quota_thins_what_is_left() -> Result {
    let mut f = Fixture::new(&["A", "B", "C"])?;
    for (n, id) in ["A", "B", "C"].into_iter().enumerate() {
        f.at(T0 + n as i64 * DAY);
        f.recorded(id, &[id.as_bytes()[0]; 1000])?;
    }
    f.at(T0 + 3 * DAY);
    let usage = f.store.storage_report(Game::Dow4)?.usage_bytes;
    f.set_quota(Some(usage - 500))?;
    f.set_global_quota(Some(usage - 1800))?;

    let game = RetentionReason::Quota { quota_bytes: usage - 500 };
    let all = RetentionReason::GlobalQuota { quota_bytes: usage - 1800 };
    let report = f.store.storage_report(Game::Dow4)?;
    assert_eq!(
        steps(&report.next_pass),
        [
            ("A", RetentionAction::Thin, game, 885),
            ("B", RetentionAction::Thin, all, 885),
            ("C", RetentionAction::Thin, all, 885),
        ]
    );
    assert_eq!(global(&f)?.frees_bytes, 1770);
    assert!(!report.over_quota);
    Ok(())
}

#[test]
fn the_global_quota_never_goes_below_a_pin_and_reports_what_it_cannot_free() -> Result {
    let mut f = Fixture::new(&["A", "B"])?;
    f.recorded("A", &[b'a'; 6000])?;
    f.at(T0 + DAY);
    f.recorded("B", &[b'b'; 6000])?;
    f.store.add_pin(Game::Dow4, "A", None)?;
    f.store.add_pin(Game::Dow4, "B", Some(span(390.0, 400.0)?))?;
    f.set_global_quota(Some(0))?;

    f.at(T0 + 2 * DAY);
    let quota = RetentionReason::GlobalQuota { quota_bytes: 0 };
    assert_eq!(
        f.run_all()?,
        [("B".to_owned(), RetentionAction::Thin, quota), ("B".to_owned(), RetentionAction::Thin, quota)]
    );
    assert_eq!((f.state("A")?, f.state("B")?), (MediaState::Copied, MediaState::Thinned));
    assert_eq!(f.store.match_media(Game::Dow4, "B")?[0].kept, Some(vec![span(390.0, 400.0)?]));

    let report = global(&f)?;
    assert_eq!((report.frees_bytes, report.over_quota), (0, true));
    assert!(report.usage_bytes > 0);
    let game = f.store.storage_report(Game::Dow4)?;
    assert_eq!((game.next_pass.len(), game.over_quota), (0, false));
    assert_eq!(f.log_files()?, 1);
    Ok(())
}

#[test]
fn the_global_quota_never_deletes_a_match_log() -> Result {
    let mut f = Fixture::new(&["A"])?;
    f.recorded("A", &[b'a'; 1000])?;
    f.set_global_quota(Some(0))?;
    f.run_all()?;

    assert_eq!(f.state("A")?, MediaState::Dropped);
    assert_eq!(f.log_files()?, 1);
    assert!(global(&f)?.over_quota);
    assert_eq!(f.store.list_matches(Some(Game::Dow4), 10)?.len(), 1);
    Ok(())
}

#[test]
fn a_file_uploaded_for_two_matches_counts_once_in_the_bytes_uploaded_and_kept() -> Result {
    let mut f = Fixture::new(&["A", "B", "C"])?;
    assert_eq!(f.store.storage_report(Game::Dow4)?.uploaded_bytes, 0);

    f.recorded_together(&[b'r'; 1000], [("A", &[b'a'; 600]), ("B", &[b'b'; 300])])?;
    f.recorded("C", &[b'c'; 200])?;
    let report = f.store.storage_report(Game::Dow4)?;
    assert_eq!((report.uploaded_bytes, report.recordings_bytes), (1000 + 5, 600 + 300 + 200));
    Ok(())
}

#[test]
fn bytes_kept_follow_the_thinning_and_a_dropped_recording_keeps_only_its_frames() -> Result {
    let mut f = Fixture::new(&["A", "B"])?;
    f.recorded_together(&[b'r'; 1000], [("A", &[b'a'; 600]), ("B", &[b'b'; 300])])?;
    let before = f.store.storage_report(Game::Dow4)?;
    assert_eq!((before.uploaded_bytes, before.recordings_bytes), (1000, 900));

    f.set_quota(Some(0))?;
    f.run_all()?;
    assert_eq!((f.state("A")?, f.state("B")?), (MediaState::Dropped, MediaState::Dropped));
    let mut frames = 0;
    for id in ["A", "B"] {
        for media in f.store.match_media(Game::Dow4, id)? {
            for t in media.thumbnails {
                frames +=
                    std::fs::metadata(f.store.thumbnail_file(&media.sha256, &t.sha256)?.ok_or("no frame")?)?.len();
            }
        }
    }
    assert!(frames > 0);
    let after = f.store.storage_report(Game::Dow4)?;
    assert_eq!((after.uploaded_bytes, after.recordings_bytes), (1000, frames));
    Ok(())
}
