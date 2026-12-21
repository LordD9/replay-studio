use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use studio::Game;

use crate::{Error, MediaStage, Result, Sha256Hex};

/// Every path of the data folder. One folder per game, so a game's disk use is the size of its folder.
#[derive(Debug, Clone)]
pub(crate) struct Layout {
    root: PathBuf,
}

impl Layout {
    pub(crate) fn new(root: &Path) -> Self {
        Self { root: root.to_owned() }
    }

    pub(crate) fn db(&self) -> PathBuf {
        self.root.join("studio.db")
    }

    pub(crate) fn log(&self, game: Game, sha256: &str) -> PathBuf {
        fanned(&self.game(game).join("logs"), sha256)
    }

    pub(crate) fn media(&self, game: Game, sha256: &Sha256Hex) -> PathBuf {
        fanned(&self.game(game).join("media"), sha256.as_str())
    }

    pub(crate) fn partial(&self, game: Game, sha256: &Sha256Hex) -> PathBuf {
        self.partial_dir(game).join(sha256.as_str())
    }

    pub(crate) fn partial_dir(&self, game: Game) -> PathBuf {
        self.game(game).join("media").join("partial")
    }

    pub(crate) fn work_dir(&self, game: Game) -> PathBuf {
        self.game(game).join("media").join("work")
    }

    pub(crate) fn work_output(&self, game: Game, sha256: &Sha256Hex, target: MediaStage) -> PathBuf {
        self.work_dir(game).join(format!("{sha256}.{}.mp4", target.as_str()))
    }

    pub(crate) fn work_file(&self, game: Game, name: &str) -> PathBuf {
        self.work_dir(game).join(name)
    }

    pub(crate) fn frame_cache(&self) -> PathBuf {
        self.root.join("frame-cache")
    }

    pub(crate) fn game_dir(&self, game: Game) -> PathBuf {
        self.game(game)
    }

    fn game(&self, game: Game) -> PathBuf {
        self.root.join("games").join(game.as_str())
    }

    /// Moves the files of the flat layout (`sources/`, `media/`) into the per-game tree.
    /// One rename per file, so a crash leaves each file at one place or the other and the next open resumes.
    pub(crate) fn relocate_legacy(&self, db: &Connection) -> Result<()> {
        let sources = self.root.join("sources");
        let media = self.root.join("media");
        if !sources.exists() && !media.exists() {
            return Ok(());
        }

        let mut stmt = db.prepare("SELECT sha256, game FROM sources")?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (sha256, game) = row?;
            move_if_present(&fanned(&sources, &sha256), &self.log(game.parse()?, &sha256))?;
        }

        let mut stmt = db.prepare("SELECT sha256, game, file_sha256 FROM media")?;
        for row in stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?)))?
        {
            let (sha256, game, file) = row?;
            let game: Game = game.parse()?;
            let sha256 = parse_sha(&sha256)?;
            move_if_present(&media.join("partial").join(sha256.as_str()), &self.partial(game, &sha256))?;
            for hash in [Some(sha256), file.as_deref().map(parse_sha).transpose()?].into_iter().flatten() {
                move_if_present(&fanned(&media, hash.as_str()), &self.media(game, &hash))?;
            }
        }

        remove_dir_if_present(&media.join("work"))?;
        remove_empty_tree(&sources)?;
        remove_empty_tree(&media)
    }
}

fn fanned(dir: &Path, sha256: &str) -> PathBuf {
    dir.join(&sha256[..2]).join(sha256)
}

fn parse_sha(s: &str) -> Result<Sha256Hex> {
    s.parse().map_err(|_| Error::Corrupt("invalid media hash"))
}

/// Content-addressed: a file already at `to` holds the same bytes.
fn move_if_present(from: &Path, to: &Path) -> Result<()> {
    if !from.exists() {
        return Ok(());
    }
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    Ok(fs::rename(from, to)?)
}

/// Step outputs in progress. The worker writes them again.
fn remove_dir_if_present(dir: &Path) -> Result<()> {
    match fs::remove_dir_all(dir) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Removes the directories left empty. A file no row knows stays where it is, with its parents.
fn remove_empty_tree(dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            remove_empty_tree(&path)?;
        }
    }
    if fs::read_dir(dir)?.next().is_none() {
        fs::remove_dir(dir)?;
    }
    Ok(())
}
