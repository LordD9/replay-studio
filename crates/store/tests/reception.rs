//! Fake media bytes received over a fake clock.
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use store::{
    Clock, Error, MediaKind, MediaRequest, PendingStep, Reception, ReceptionState, Role, Sha256Hex, Store, WorkKind,
};
use studio::Game;
use tempfile::TempDir;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const T0: i64 = 1_800_000_000;
const DAY: i64 = 86_400;

struct Fixture {
    store: Store,
    _dir: TempDir,
    now: Arc<AtomicI64>,
}

impl Fixture {
    fn new() -> Result<Self> {
        let dir = tempfile::tempdir()?;
        let now = Arc::new(AtomicI64::new(T0));
        let clock = Arc::clone(&now);
        let store = Store::open_with_clock(dir.path(), Clock::new(move || clock.load(Ordering::SeqCst)))?;
        Ok(Self { store, _dir: dir, now })
    }

    fn at(&self, t: i64) {
        self.now.store(T0 + t, Ordering::SeqCst);
    }

    fn only(&self) -> Result<Reception> {
        let mut all = self.store.receptions()?;
        assert_eq!(all.len(), 1);
        Ok(all.remove(0))
    }
}

fn file(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8).collect()
}

fn request(match_id: &str, bytes: &[u8]) -> MediaRequest {
    MediaRequest {
        game: Game::Dow4,
        match_id: match_id.into(),
        kind: MediaKind::Recording,
        sha256: Sha256Hex::of(bytes),
        size: bytes.len() as u64,
        match_start_offset_s: None,
    }
}

#[test]
fn an_upload_shows_its_device_bytes_and_rate_then_completes() -> Result {
    let mut f = Fixture::new()?;
    let account = f.store.create_first_account("taurine", "hash", Role::Admin)?;
    let device = f.store.create_device(account.id, "PC de Taurine", &Sha256Hex::of(b"token"))?;
    let bytes = file(3000);
    let req = request("A", &bytes);

    f.store.begin_media(&req)?;
    f.store.note_sender(&req.sha256, device.id)?;
    f.at(10);
    f.store.append_media(&req.sha256, 0, &bytes[..1000])?;
    f.at(20);
    f.store.append_media(&req.sha256, 1000, &bytes[1000..2000])?;

    let receiving = f.only()?;
    assert_eq!(
        receiving,
        Reception {
            sha256: req.sha256.clone(),
            game: Game::Dow4,
            match_ids: vec!["A".into()],
            device: Some("PC de Taurine".into()),
            size: 3000,
            received: 2000,
            rate_bps: Some(100),
            started_at: T0,
            last_chunk_at: Some(T0 + 20),
            finished_at: None,
            state: ReceptionState::Receiving { idle_s: 0, stalled: false },
        }
    );

    f.at(25);
    f.store.append_media(&req.sha256, 2000, &bytes[2000..])?;
    let done = f.only()?;
    assert_eq!(
        (done.received, done.rate_bps, done.finished_at, done.state),
        (3000, None, Some(T0 + 25), ReceptionState::Complete)
    );
    Ok(())
}

#[test]
fn an_upload_with_no_chunk_for_two_minutes_is_stalled() -> Result {
    let mut f = Fixture::new()?;
    let bytes = file(3000);
    let req = request("A", &bytes);
    f.store.begin_media(&req)?;
    f.store.append_media(&req.sha256, 0, &bytes[..1000])?;

    f.at(119);
    assert_eq!(f.only()?.state, ReceptionState::Receiving { idle_s: 119, stalled: false });
    f.at(120);
    assert_eq!((f.only()?.device, f.only()?.state), (None, ReceptionState::Receiving { idle_s: 120, stalled: true }));

    f.at(30 * DAY);
    assert_eq!(f.only()?.state, ReceptionState::Receiving { idle_s: 2_592_000, stalled: true });
    Ok(())
}

#[test]
fn a_checksum_failure_shows_until_the_next_chunk_and_old_ones_leave_after_7_days() -> Result {
    let mut f = Fixture::new()?;
    let bytes = file(2000);
    let req = MediaRequest { sha256: Sha256Hex::of(b"other bytes"), ..request("A", &bytes) };
    f.store.begin_media(&req)?;
    f.at(5);
    assert!(matches!(f.store.append_media(&req.sha256, 0, &bytes), Err(Error::ChecksumMismatch)));
    let failed = f.only()?;
    assert_eq!(
        (failed.received, failed.state),
        (
            0,
            ReceptionState::Failed {
                reason: "uploaded bytes do not match the announced SHA-256, upload restarts at 0".into()
            }
        )
    );

    f.at(5 + 7 * DAY);
    assert_eq!(f.store.receptions()?.len(), 1);
    f.at(6 + 7 * DAY);
    assert_eq!(f.store.receptions()?, []);

    f.store.append_media(&req.sha256, 0, &bytes[..500])?;
    assert_eq!(f.only()?.state, ReceptionState::Receiving { idle_s: 0, stalled: false });
    Ok(())
}

#[test]
fn the_processing_queue_lists_the_steps_left_oldest_first() -> Result {
    let mut f = Fixture::new()?;
    let (a, b) = (file(10), file(20));
    for (id, bytes) in [("A", &a), ("B", &b)] {
        let req = request(id, bytes);
        f.store.begin_media(&req)?;
        f.store.append_media(&req.sha256, 0, bytes)?;
    }
    let job = f.store.next_media_job()?.ok_or("no job")?;
    f.store.fail_media_step(&job, "ffmpeg not found")?;

    assert_eq!(
        f.store.processing_queue()?,
        [
            PendingStep {
                sha256: Sha256Hex::of(&a),
                game: Game::Dow4,
                match_id: "A".into(),
                step: Some(WorkKind::Cut),
                failure: Some("ffmpeg not found".into()),
            },
            PendingStep {
                sha256: Sha256Hex::of(&b),
                game: Game::Dow4,
                match_id: "B".into(),
                step: Some(WorkKind::Cut),
                failure: None,
            },
        ]
    );
    assert_eq!(f.store.media_match(&Sha256Hex::of(&b))?, Some("B".into()));
    Ok(())
}
