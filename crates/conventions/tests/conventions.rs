use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const GAME_CRATE_TAG: &str = "[package.metadata.replay-studio]\nkind = \"game\"";
const LINTS_OPT_IN: &str = "[lints]\nworkspace = true";

fn read(path: &Path) -> io::Result<String> {
    Ok(fs::read_to_string(path)?.replace("\r\n", "\n"))
}

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn crate_dirs() -> io::Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(crates_dir())? {
        let path = entry?.path();
        if path.join("Cargo.toml").is_file() {
            dirs.push(path);
        }
    }
    Ok(dirs)
}

#[test]
fn no_deferred_work_markers_in_code() -> io::Result<()> {
    let markers = ["TODO", "FIXME", "XXX", "HACK", "ponytail"];
    let mut files = Vec::new();
    rust_files(&crates_dir(), &mut files)?;
    let mut hits = Vec::new();
    for f in files.iter().filter(|f| !f.ends_with("conventions/tests/conventions.rs")) {
        for (n, line) in read(f)?.lines().enumerate() {
            if markers.iter().any(|m| line.contains(m)) {
                hits.push(format!("{}:{}: {}", f.display(), n + 1, line.trim()));
            }
        }
    }
    assert!(hits.is_empty(), "track deferred work in a GitHub issue, not in the code:\n{}", hits.join("\n"));
    Ok(())
}

#[test]
fn every_crate_carries_the_workspace_license() -> io::Result<()> {
    let mut missing = Vec::new();
    for dir in crate_dirs()? {
        if !read(&dir.join("Cargo.toml"))?.contains("license.workspace = true") {
            missing.push(dir);
        }
    }
    assert!(missing.is_empty(), "add `license.workspace = true` to: {missing:?}");
    Ok(())
}

#[test]
fn every_crate_uses_workspace_lints() -> io::Result<()> {
    let mut missing = Vec::new();
    for dir in crate_dirs()? {
        if !read(&dir.join("Cargo.toml"))?.contains(LINTS_OPT_IN) {
            missing.push(dir);
        }
    }
    assert!(missing.is_empty(), "add `{LINTS_OPT_IN}` to: {missing:?}");
    Ok(())
}

#[test]
fn game_crates_ban_io() -> io::Result<()> {
    let mut games = Vec::new();
    for dir in crate_dirs()? {
        if read(&dir.join("Cargo.toml"))?.contains(GAME_CRATE_TAG) {
            games.push(dir);
        }
    }
    assert!(games.iter().any(|d| d.ends_with("dow4")), "dow4 must carry `{GAME_CRATE_TAG}`");
    let reference = read(&crates_dir().join("dow4/clippy.toml"))?;
    for dir in games {
        assert_eq!(read(&dir.join("clippy.toml"))?, reference, "{} must copy crates/dow4/clippy.toml", dir.display());
    }
    Ok(())
}
