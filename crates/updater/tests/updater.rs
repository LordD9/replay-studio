use std::fs::{self, File};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use updater::{Program, Repo, Verdict, VerifyingKey, compare, verify};
use zipsign_api::SigningKey;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const RELEASE_KEY: &[u8] = include_bytes!("../../replay-studio/release-key.pub");

fn signing_key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

fn public(key: &SigningKey) -> VerifyingKey {
    key.verifying_key().to_bytes()
}

fn tar_gz() -> Result<Vec<u8>> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default()));
    let bin = b"#!/bin/sh\necho replay-studio 0.3.1\n";
    let mut header = tar::Header::new_gnu();
    header.set_size(bin.len() as u64);
    header.set_mode(0o755);
    tar.append_data(&mut header, "replay-studio", &bin[..])?;
    Ok(tar.into_inner()?.finish()?)
}

fn zip() -> Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("replay-studio.exe", zip::write::SimpleFileOptions::default())?;
    zip.write_all(b"MZ replay-studio 0.3.1")?;
    Ok(zip.finish()?.into_inner())
}

/// Signs `archive` as `dir/name`, the name being part of what is signed.
fn signed(dir: &Path, name: &str, archive: &[u8], key: &SigningKey) -> Result<PathBuf> {
    let path = dir.join(name);
    let mut out = File::options().read(true).write(true).create(true).truncate(true).open(&path)?;
    let context = Some(name.as_bytes());
    if name.ends_with(".zip") {
        zipsign_api::sign::copy_and_sign_zip(&mut Cursor::new(archive), &mut out, std::slice::from_ref(key), context)?;
    } else {
        zipsign_api::sign::copy_and_sign_tar(&mut Cursor::new(archive), &mut out, std::slice::from_ref(key), context)?;
    }
    Ok(path)
}

fn flip_byte(path: &Path, at: usize) -> Result<()> {
    let mut bytes = fs::read(path)?;
    bytes[at] ^= 0xff;
    Ok(fs::write(path, bytes)?)
}

#[test]
fn versions_compare_as_semver() -> Result<()> {
    assert_eq!(compare("0.3.0", "0.3.1")?, Verdict::Upgrade);
    assert_eq!(compare("0.3.0", "v0.10.0")?, Verdict::Upgrade);
    assert_eq!(compare("0.3.0", "v0.3.0")?, Verdict::Same);
    assert_eq!(compare("0.3.0", "0.2.9")?, Verdict::Downgrade);
    assert_eq!(compare("0.3.0", "0.3.0-beta.1")?, Verdict::Downgrade);
    assert_eq!(compare("0.3.0-beta.1", "0.3.0")?, Verdict::Upgrade);
    assert!(compare("0.3.0", "latest").is_err());
    Ok(())
}

#[test]
fn the_release_repository_is_owner_slash_name() -> Result<()> {
    assert_eq!(Repo::default().to_string(), "LordD9/replay-studio-releases");
    assert_eq!("someone/fork.of-it".parse::<Repo>()?.to_string(), "someone/fork.of-it");
    for bad in ["", "replay-studio", "/replay-studio", "LordD9/", "a/b/c", "a b/c", "https://github.com/a/b"] {
        assert!(bad.parse::<Repo>().is_err(), "{bad:?}");
    }
    Ok(())
}

#[test]
fn each_program_takes_only_its_own_archive() {
    let windows = "x86_64-pc-windows-msvc";
    let linux = "x86_64-unknown-linux-gnu";
    let cli = "replay-studio-0.3.1-x86_64-pc-windows-msvc.zip";
    let desktop = "replay-studio-desktop-0.3.1-x86_64-pc-windows-msvc.zip";
    assert!(Program::Cli.is_archive_for(cli, windows));
    assert!(!Program::Cli.is_archive_for(desktop, windows));
    assert!(Program::Desktop.is_archive_for(desktop, windows));
    assert!(!Program::Desktop.is_archive_for(cli, windows));
    assert!(Program::Cli.is_archive_for("replay-studio-0.3.1-x86_64-unknown-linux-gnu.tar.gz", linux));
    assert!(!Program::Cli.is_archive_for(cli, linux));
    assert!(!Program::Cli.is_archive_for("SHA256SUMS", windows));
    assert_eq!(Program::Desktop.bin(), "replay-studio-desktop");
}

#[test]
fn the_committed_release_key_is_an_ed25519_public_key() -> Result<()> {
    let key: VerifyingKey = RELEASE_KEY.try_into()?;
    zipsign_api::VerifyingKey::from_bytes(&key)?;
    Ok(())
}

#[test]
fn a_signed_archive_passes() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let key = signing_key(1);
    verify(
        &signed(dir.path(), "replay-studio-0.3.1-x86_64-unknown-linux-gnu.tar.gz", &tar_gz()?, &key)?,
        &public(&key),
    )?;
    verify(&signed(dir.path(), "replay-studio-0.3.1-x86_64-pc-windows-msvc.zip", &zip()?, &key)?, &public(&key))?;
    Ok(())
}

#[test]
fn a_tampered_archive_is_refused() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let key = signing_key(1);
    let tar = signed(dir.path(), "replay-studio-0.3.1-x86_64-unknown-linux-gnu.tar.gz", &tar_gz()?, &key)?;
    flip_byte(&tar, 20)?;
    assert!(verify(&tar, &public(&key)).is_err());

    let zip = signed(dir.path(), "replay-studio-0.3.1-x86_64-pc-windows-msvc.zip", &zip()?, &key)?;
    let len = fs::metadata(&zip)?.len() as usize;
    flip_byte(&zip, len / 2)?;
    assert!(verify(&zip, &public(&key)).is_err());
    Ok(())
}

#[test]
fn an_archive_signed_by_another_key_is_refused() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let tar = signed(dir.path(), "replay-studio-0.3.1-aarch64-apple-darwin.tar.gz", &tar_gz()?, &signing_key(2))?;
    assert!(verify(&tar, &public(&signing_key(1))).is_err());
    Ok(())
}

#[test]
fn a_renamed_or_unsigned_archive_is_refused() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let key = signing_key(1);
    let tar = signed(dir.path(), "replay-studio-0.3.1-x86_64-unknown-linux-gnu.tar.gz", &tar_gz()?, &key)?;
    let renamed = dir.path().join("replay-studio-9.9.9-x86_64-unknown-linux-gnu.tar.gz");
    fs::rename(&tar, &renamed)?;
    assert!(verify(&renamed, &public(&key)).is_err());

    let unsigned = dir.path().join("replay-studio-0.3.1-aarch64-apple-darwin.tar.gz");
    fs::write(&unsigned, tar_gz()?)?;
    assert!(verify(&unsigned, &public(&key)).is_err());
    Ok(())
}
