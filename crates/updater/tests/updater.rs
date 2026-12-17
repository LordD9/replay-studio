use std::collections::HashMap;
use std::env::consts::EXE_SUFFIX;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use updater::{Outcome, Program, Repo, Updater, Verdict, VerifyingKey, compare, target, verify};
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
    for installer in ["replay-studio-setup-0.3.1-x64.exe", "replay-studio-setup-0.3.1-x64.exe.sig"] {
        assert!(!Program::Cli.is_archive_for(installer, windows));
        assert!(!Program::Desktop.is_archive_for(installer, windows));
    }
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

const RELEASES: &str = "/repos/LordD9/replay-studio-releases/releases";

/// Answers fixed paths, as the GitHub API would. Returns the paths asked, query strings cut.
fn serve(listener: TcpListener, routes: HashMap<String, Vec<u8>>) -> Arc<Mutex<Vec<String>>> {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(&stream);
            let mut request = String::new();
            let mut header = String::new();
            if reader.read_line(&mut request).is_err() {
                continue;
            }
            while reader.read_line(&mut header).is_ok_and(|n| n > 2) {
                header.clear();
            }
            let target = request.split_whitespace().nth(1).unwrap_or_default();
            let path = target.split('?').next().unwrap_or_default().to_owned();
            let (status, body) = match routes.get(&path) {
                Some(body) => ("200 OK", body.as_slice()),
                None => ("404 Not Found", &b"{}"[..]),
            };
            let mut out = &stream;
            let head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            if out.write_all(head.as_bytes()).and_then(|()| out.write_all(body)).is_err() {
                continue;
            }
            if let Ok(mut log) = log.lock() {
                log.push(path);
            }
        }
    });
    asked
}

fn release_json(base: &str, version: &str, assets: &[String]) -> Vec<u8> {
    let assets = assets
        .iter()
        .map(|name| format!(r#"{{"name":"{name}","url":"{base}/assets/{name}"}}"#))
        .collect::<Vec<_>>()
        .join(",");
    format!(r#"{{"tag_name":"v{version}","created_at":"2026-12-17T00:00:00Z","assets":[{assets}]}}"#).into_bytes()
}

fn exe_zip(bin: &str, content: &[u8]) -> Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(format!("{bin}{EXE_SUFFIX}"), zip::write::SimpleFileOptions::default())?;
    zip.write_all(content)?;
    Ok(zip.finish()?.into_inner())
}

/// The feed after a `v0.0.0-test.2` release as `release.yml` builds it, plus a newer pre-release
/// `v0.0.0-test.3`. The desktop archive of test.2 is signed by `desktop_key`, everything else by `key`.
struct Feed {
    base: String,
    asked: Arc<Mutex<Vec<String>>>,
    desktop: String,
    _signed: tempfile::TempDir,
}

fn feed(key: &SigningKey, desktop_key: &SigningKey) -> Result<Feed> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let base = format!("http://{}", listener.local_addr()?);
    let signed_dir = tempfile::tempdir()?;
    let target = target();
    let cli = format!("replay-studio-0.0.0-test.2-{target}.zip");
    let desktop = format!("replay-studio-desktop-0.0.0-test.2-{target}.zip");
    let next = format!("replay-studio-desktop-0.0.0-test.3-{target}.zip");
    let names = [
        cli.clone(),
        desktop.clone(),
        "replay-studio-setup-0.0.0-test.2-x64.exe".to_owned(),
        "replay-studio-setup-0.0.0-test.2-x64.exe.sig".to_owned(),
        "SHA256SUMS".to_owned(),
    ];
    let mut routes = HashMap::new();
    for (name, bin, content, signer) in [
        (&cli, "replay-studio", &b"cli 0.0.0-test.2"[..], key),
        (&desktop, "replay-studio-desktop", &b"desktop 0.0.0-test.2"[..], desktop_key),
        (&next, "replay-studio-desktop", &b"desktop 0.0.0-test.3"[..], key),
    ] {
        let path = signed(signed_dir.path(), name, &exe_zip(bin, content)?, signer)?;
        routes.insert(format!("/assets/{name}"), fs::read(path)?);
    }
    routes.insert("/assets/replay-studio-setup-0.0.0-test.2-x64.exe".to_owned(), b"MZ setup".to_vec());
    let test_2 = release_json(&base, "0.0.0-test.2", &names);
    let test_3 = release_json(&base, "0.0.0-test.3", std::slice::from_ref(&next));
    let listing = [&b"["[..], &test_3[..], &b","[..], &test_2[..], &b"]"[..]].concat();
    routes.insert(format!("{RELEASES}/latest"), test_2.clone());
    routes.insert(format!("{RELEASES}/tags/v0.0.0-test.2"), test_2);
    routes.insert(format!("{RELEASES}/tags/v0.0.0-test.3"), test_3);
    routes.insert(RELEASES.to_owned(), listing);
    let asked = serve(listener, routes);
    Ok(Feed { base, asked, desktop, _signed: signed_dir })
}

fn installed(dir: &Path) -> Result<PathBuf> {
    let path = dir.join(format!("replay-studio-desktop{EXE_SUFFIX}"));
    fs::write(&path, "desktop 0.0.0-test.1")?;
    Ok(path)
}

#[test]
fn a_desktop_app_at_test_1_installs_its_own_archive_of_test_2() -> Result<()> {
    let key = signing_key(1);
    let feed = feed(&key, &key)?;
    let dir = tempfile::tempdir()?;
    let exe = installed(dir.path())?;

    let outcome = Updater::new(Repo::default(), Program::Desktop, "0.0.0-test.1", public(&key))
        .api(&feed.base)
        .install_to(&exe)
        .check_and_install()?;

    assert_eq!(outcome, Outcome::Installed { version: "0.0.0-test.2".to_owned() });
    assert_eq!(fs::read_to_string(&exe)?, "desktop 0.0.0-test.2");
    let downloads: Vec<String> =
        feed.asked.lock().map_err(|e| e.to_string())?.iter().filter(|p| p.starts_with("/assets/")).cloned().collect();
    assert_eq!(downloads, [format!("/assets/{}", feed.desktop)]);
    Ok(())
}

#[test]
fn a_newer_release_with_a_bad_signature_is_refused() -> Result<()> {
    let feed = feed(&signing_key(1), &signing_key(2))?;
    let dir = tempfile::tempdir()?;
    let exe = installed(dir.path())?;

    let outcome = Updater::new(Repo::default(), Program::Desktop, "0.0.0-test.1", public(&signing_key(1)))
        .api(&feed.base)
        .install_to(&exe)
        .check_and_install();

    let error = outcome.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(error.starts_with("SignatureError: "), "{error}");
    assert_eq!(fs::read_to_string(&exe)?, "desktop 0.0.0-test.1");
    Ok(())
}

#[test]
fn the_latest_release_is_kept() -> Result<()> {
    let key = signing_key(1);
    let feed = feed(&key, &key)?;
    let dir = tempfile::tempdir()?;
    let exe = installed(dir.path())?;

    let outcome = Updater::new(Repo::default(), Program::Desktop, "0.0.0-test.2", public(&key))
        .api(&feed.base)
        .install_to(&exe)
        .check_and_install()?;

    assert_eq!(outcome, Outcome::Kept { latest: "0.0.0-test.2".to_owned(), verdict: Verdict::Same });
    assert_eq!(fs::read_to_string(&exe)?, "desktop 0.0.0-test.1");
    Ok(())
}
