use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use store::{MediaKind, MediaRequest, Sha256Hex, Store};
use studio::Game;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const LOG: &[u8] = b"x Telemetry Event sent: multiplayer_game_started\n{\"GameSessionId\":\"A\",\"Timestamp\":\"12/01/2026 10:00:00\",\"Players\":[]}\n";
const VIDEO: &[u8] = b"0123456789abcdefghij";
const PARTIAL: &[u8] = b"half uploaded recording";

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn request(bytes: &[u8]) -> Result<MediaRequest> {
    Ok(MediaRequest {
        game: Game::Dow4,
        match_id: "A".into(),
        kind: MediaKind::Recording,
        sha256: sha(bytes).parse::<Sha256Hex>()?,
        size: bytes.len() as u64,
        match_start_offset_s: None,
    })
}

/// A log ingested, a recording uploaded, a second recording half uploaded.
fn filled(dir: &Path) -> Result {
    let mut store = Store::open(dir)?;
    store.ingest_log(Game::Dow4, LOG)?;
    let video = request(VIDEO)?;
    store.begin_media(&video)?;
    store.append_media(&video.sha256, 0, VIDEO)?;
    let partial = request(PARTIAL)?;
    store.begin_media(&partial)?;
    store.append_media(&partial.sha256, 0, &PARTIAL[..4])?;
    Ok(())
}

/// Every file under `dir`, relative, with `/` separators, sorted.
fn files(dir: &Path) -> Result<Vec<String>> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(root, &path, out)?;
            } else {
                let rel = path.strip_prefix(root)?.components();
                out.push(rel.map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out)?;
    out.sort();
    Ok(out)
}

fn game_files() -> Vec<String> {
    let (log, video, partial) = (sha(LOG), sha(VIDEO), sha(PARTIAL));
    let mut files = vec![
        format!("games/dow4/logs/{}/{log}", &log[..2]),
        format!("games/dow4/media/{}/{video}", &video[..2]),
        format!("games/dow4/media/partial/{partial}"),
    ];
    files.sort();
    files
}

fn without_db(files: Vec<String>) -> Vec<String> {
    files.into_iter().filter(|f| !f.starts_with("studio.db")).collect()
}

fn move_file(from: &Path, to: &Path) -> Result {
    fs::create_dir_all(to.parent().ok_or("no parent")?)?;
    Ok(fs::rename(from, to)?)
}

/// Puts the files of a new-layout folder back where the flat layout kept them.
fn to_legacy(dir: &Path, media_too: bool) -> Result {
    let (log, video, partial) = (sha(LOG), sha(VIDEO), sha(PARTIAL));
    let game = dir.join("games/dow4");
    move_file(&game.join("logs").join(&log[..2]).join(&log), &dir.join("sources").join(&log[..2]).join(&log))?;
    if media_too {
        let media = game.join("media");
        move_file(&media.join(&video[..2]).join(&video), &dir.join("media").join(&video[..2]).join(&video))?;
        move_file(&media.join("partial").join(&partial), &dir.join("media/partial").join(&partial))?;
        fs::create_dir_all(dir.join("media/work"))?;
        fs::write(dir.join("media/work/interrupted.cut.mp4"), b"half written step")?;
    }
    Ok(())
}

fn assert_readable(dir: &Path) -> Result {
    let mut store = Store::open(dir)?;
    assert_eq!(store.reparse_all()?, 1);
    let media = store.get_match(Game::Dow4, "A")?.ok_or("no match")?.media;
    assert_eq!(media.len(), 1);
    assert_eq!(fs::read(store.media_file(&media[0].sha256)?.ok_or("no file")?)?, VIDEO);
    let partial = request(PARTIAL)?;
    assert_eq!(store.begin_media(&partial)?.offset, 4);
    assert!(store.append_media(&partial.sha256, 4, &PARTIAL[4..])?.complete);
    Ok(())
}

#[test]
fn every_file_of_a_game_is_under_its_folder() -> Result {
    let dir = tempfile::tempdir()?;
    filled(dir.path())?;

    let all = files(dir.path())?;
    assert!(all.iter().any(|f| f == "studio.db"), "{all:?}");
    assert_eq!(without_db(all), game_files());
    Ok(())
}

#[test]
fn opening_a_flat_layout_moves_its_files_into_the_game_folder() -> Result {
    let dir = tempfile::tempdir()?;
    filled(dir.path())?;
    to_legacy(dir.path(), true)?;
    let legacy: Vec<PathBuf> = ["sources", "media"].iter().map(|d| dir.path().join(d)).collect();
    assert!(legacy.iter().all(|d| d.exists()));

    drop(Store::open(dir.path())?);
    assert_eq!(without_db(files(dir.path())?), game_files());
    assert!(legacy.iter().all(|d| !d.exists()), "the flat folders are removed once empty");

    drop(Store::open(dir.path())?);
    assert_eq!(without_db(files(dir.path())?), game_files());
    assert_readable(dir.path())
}

#[test]
fn a_move_interrupted_halfway_finishes_at_the_next_open() -> Result {
    let dir = tempfile::tempdir()?;
    filled(dir.path())?;
    to_legacy(dir.path(), false)?;

    drop(Store::open(dir.path())?);
    assert_eq!(without_db(files(dir.path())?), game_files());
    assert_readable(dir.path())
}

#[test]
fn a_file_no_row_knows_stays_in_the_flat_folder() -> Result {
    let dir = tempfile::tempdir()?;
    filled(dir.path())?;
    let stray = dir.path().join("media/ff/unknown");
    fs::create_dir_all(stray.parent().ok_or("no parent")?)?;
    fs::write(&stray, b"not in the database")?;

    drop(Store::open(dir.path())?);
    assert_eq!(fs::read(&stray)?, b"not in the database");
    Ok(())
}
