use sha2::{Digest, Sha256};
use store::{Error, InvalidSha256, MediaKind, MediaRequest, Sha256Hex, Store};
use studio::Game;

fn sha(bytes: &[u8]) -> Result<Sha256Hex, InvalidSha256> {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect::<String>().parse()
}

fn request(bytes: &[u8]) -> Result<MediaRequest, InvalidSha256> {
    Ok(MediaRequest {
        game: Game::Dow4,
        match_id: "A".into(),
        kind: MediaKind::Recording,
        sha256: sha(bytes)?,
        size: bytes.len() as u64,
        match_start_offset_s: None,
    })
}

const VIDEO: &[u8] = b"0123456789abcdefghij";

#[test]
fn chunked_upload_resumes_after_reopen_and_completes() {
    let dir = tempfile::tempdir().unwrap();
    let req = request(VIDEO).unwrap();
    {
        let mut store = Store::open(dir.path()).unwrap();
        assert_eq!(store.begin_media(&req).unwrap().offset, 0);
        assert_eq!(store.append_media(&req.sha256, 0, &VIDEO[..8]).unwrap().offset, 8);
    }
    let mut store = Store::open(dir.path()).unwrap();
    let resumed = store.begin_media(&req).unwrap();
    assert_eq!((resumed.offset, resumed.complete), (8, false));

    let done = store.append_media(&req.sha256, 8, &VIDEO[8..]).unwrap();
    assert_eq!((done.offset, done.complete), (20, true));
    assert_eq!(std::fs::read(store.media_path(Game::Dow4, &req.sha256)).unwrap(), VIDEO);
    assert_eq!(store.begin_media(&req).unwrap(), done);
}

#[test]
fn wrong_offset_reports_where_to_resume() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    let req = request(VIDEO).unwrap();
    store.begin_media(&req).unwrap();
    store.append_media(&req.sha256, 0, &VIDEO[..5]).unwrap();

    let err = store.append_media(&req.sha256, 2, &VIDEO[2..]).unwrap_err();
    assert!(matches!(err, Error::OffsetMismatch { expected: 5 }));
    let err = store.append_media(&req.sha256, 5, &[0; 16]).unwrap_err();
    assert!(matches!(err, Error::MediaOverflow { size: 20 }));
}

#[test]
fn corrupted_bytes_are_discarded_and_restart_at_zero() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    let req = request(VIDEO).unwrap();
    store.begin_media(&req).unwrap();

    let err = store.append_media(&req.sha256, 0, &[0; 20]).unwrap_err();
    assert!(matches!(err, Error::ChecksumMismatch));
    assert_eq!(store.media_status(&req.sha256).unwrap().unwrap().offset, 0);
    assert!(store.append_media(&req.sha256, 0, VIDEO).unwrap().complete);
}

#[test]
fn same_hash_with_another_size_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    let req = request(VIDEO).unwrap();
    store.begin_media(&req).unwrap();
    let err = store.begin_media(&MediaRequest { size: 3, ..req }).unwrap_err();
    assert!(matches!(err, Error::MediaSizeConflict { known: 20, announced: 3 }));
}

#[test]
fn hashes_are_validated_so_they_cannot_escape_the_media_dir() {
    assert!("../../etc/passwd".parse::<Sha256Hex>().is_err());
    assert!("A".repeat(64).parse::<Sha256Hex>().is_err());
    assert!("a".repeat(64).parse::<Sha256Hex>().is_ok());
}
