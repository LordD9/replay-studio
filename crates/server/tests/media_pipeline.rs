//! Videos are generated with FFmpeg by the tests that need one. Without `ffmpeg` and `ffprobe` on
//! `PATH` those tests print a note and pass.
mod common;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use common::{TOKEN, app, log_a_b, state};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use server::{Ffmpeg, Gate, router, spawn_media_worker};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const BYTES: &[u8] = b"0123456789abcdefghij";

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Reply {
    fn header(&self, name: header::HeaderName) -> &str {
        self.headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or_default()
    }

    fn json(&self) -> Result<Value> {
        Ok(serde_json::from_slice(&self.body)?)
    }
}

async fn call(app: &Router, method: Method, uri: &str, headers: &[(&str, &str)], body: Vec<u8>) -> Result<Reply> {
    let mut req = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    let res = app.clone().oneshot(req.body(Body::from(body))?).await?;
    let (parts, body) = res.into_parts();
    Ok(Reply { status: parts.status, headers: parts.headers, body: body.collect().await?.to_bytes().to_vec() })
}

fn bearer() -> String {
    format!("Bearer {TOKEN}")
}

async fn get(app: &Router, uri: &str, headers: &[(&str, &str)]) -> Result<Reply> {
    call(app, Method::GET, uri, headers, Vec::new()).await
}

fn sha_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Ingests matches A and B, then uploads `bytes` as the recording of A in two chunks.
async fn upload(app: &Router, bytes: &[u8]) -> Result<String> {
    let auth = bearer();
    let auth = [("authorization", auth.as_str())];
    assert_eq!(call(app, Method::POST, "/api/v1/logs/dow4", &auth, log_a_b()).await?.status, StatusCode::OK);
    let sha = sha_hex(bytes);
    let begin = json!({ "game": "dow4", "match_id": "A", "kind": "recording", "sha256": sha, "size": bytes.len() });
    let headers = [auth[0], ("content-type", "application/json")];
    let reply = call(app, Method::POST, "/api/v1/media", &headers, begin.to_string().into_bytes()).await?;
    assert_eq!(reply.status, StatusCode::OK);
    let half = bytes.len() / 2;
    for (offset, chunk) in [(0, &bytes[..half]), (half, &bytes[half..])] {
        let offset = offset.to_string();
        let headers = [auth[0], ("upload-offset", offset.as_str())];
        let reply = call(app, Method::PATCH, &format!("/api/v1/media/{sha}"), &headers, chunk.to_vec()).await?;
        assert_eq!(reply.status, StatusCode::OK);
    }
    Ok(sha)
}

async fn media_of(app: &Router, id: &str) -> Result<Value> {
    let auth = bearer();
    let reply = get(app, &format!("/api/v1/matches/dow4/{id}"), &[("authorization", auth.as_str())]).await?;
    Ok(reply.json()?["media"].clone())
}

/// Waits until the only media of match `id` reaches `stage`.
async fn settled(app: &Router, id: &str, stage: &str) -> Result<Value> {
    for _ in 0..1200 {
        let media = media_of(app, id).await?;
        if media[0]["state"]["stage"] == stage {
            assert_eq!(media.as_array().map(Vec::len), Some(1));
            return Ok(media[0].clone());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(format!("media of {id} never reached `{stage}`: {}", media_of(app, id).await?).into())
}

fn tool_runs(name: &str) -> bool {
    Command::new(name).arg("-version").output().is_ok_and(|o| o.status.success())
}

fn ffmpeg_on_path() -> bool {
    let found = tool_runs("ffmpeg") && tool_runs("ffprobe");
    if !found {
        eprintln!("note: ffmpeg or ffprobe is not on PATH, skipping this test");
    }
    found
}

fn run(cmd: &mut Command) -> Result<String> {
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(format!("{cmd:?}: {}", String::from_utf8_lossy(&out.stderr)).into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

const H264: &[&str] = &["-c:v", "libx264", "-preset", "ultrafast"];
const AV1: &[&str] = &["-c:v", "libsvtav1", "-preset", "12", "-crf", "50"];

/// A `secs` long test pattern with a tone, AAC in Matroska, as a recorder might write it.
fn test_video(dir: &Path, video: &[&str], width: u32, height: u32, fps: u32, secs: u32) -> Result<Vec<u8>> {
    let path = dir.join(format!("{}-{width}x{height}-{fps}.mkv", video[1]));
    run(Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg(format!("testsrc=size={width}x{height}:rate={fps}:duration={secs}"))
        .args(["-f", "lavfi", "-i"])
        .arg(format!("sine=frequency=440:duration={secs}"))
        .args(video)
        .args(["-pix_fmt", "yuv420p", "-c:a", "aac", "-shortest"])
        .arg(&path))?;
    Ok(std::fs::read(&path)?)
}

/// `(codec, height, duration_s)` of the first video stream.
fn probe(path: &Path) -> Result<(String, u64, f64)> {
    let out = run(Command::new("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=codec_name,height:format=duration"])
        .args(["-of", "json"])
        .arg(path))?;
    let v: Value = serde_json::from_str(&out)?;
    let stream = &v["streams"][0];
    Ok((
        stream["codec_name"].as_str().unwrap_or_default().to_owned(),
        stream["height"].as_u64().unwrap_or_default(),
        v["format"]["duration"].as_str().unwrap_or_default().parse()?,
    ))
}

/// Every stored media file, leaving out unfinished uploads and step outputs.
fn media_files(data: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for dir in std::fs::read_dir(data.join("games/dow4/media"))? {
        let dir = dir?.path();
        if dir.file_name().is_some_and(|n| n == "partial" || n == "work") {
            continue;
        }
        for file in std::fs::read_dir(dir)? {
            files.push(file?.path());
        }
    }
    Ok(files)
}

fn stored_path(data: &Path, sha: &str) -> PathBuf {
    data.join("games/dow4/media").join(&sha[..2]).join(sha)
}

#[tokio::test]
async fn an_upload_is_cut_then_compressed_and_the_raw_deleted() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = test_video(videos.path(), H264, 1920, 1440, 60, 2)?;
    let (state, data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let worker = spawn_media_worker(state, Ffmpeg::new("ffmpeg"), Gate::open());

    let id = upload(&app, &raw).await?;
    let media = settled(&app, "A", "compressed").await?;
    worker.abort();

    assert_eq!((&media["sha256"], &media["kind"]), (&json!(id), &json!("recording")));
    assert_eq!((&media["state"], &media["match_start_offset_s"]), (&json!({ "stage": "compressed" }), &json!(0.0)));
    let duration = media["duration_s"].as_f64().ok_or("no duration")?;
    assert!((duration - 2.0).abs() <= 1.0, "duration {duration}");
    let video = &media["video"];
    assert_eq!(
        (&video["codec"], &video["fps"], &video["width"], &video["height"]),
        (&json!("av1"), &json!(30.0), &json!(1440), &json!(1080))
    );
    assert!(video["bitrate_bps"].as_u64().is_some_and(|b| b > 0), "{video}");

    let files = media_files(data.path())?;
    assert_eq!(files.len(), 1, "only the compressed file is left: {files:?}");
    assert!(!stored_path(data.path(), &id).exists());
    assert_eq!(std::fs::read_dir(data.path().join("games/dow4/media/work"))?.count(), 0);
    assert_eq!(media["size"], json!(std::fs::metadata(&files[0])?.len()));

    let auth = bearer();
    let reply = get(&app, &format!("/api/v1/media/{id}/content"), &[("authorization", auth.as_str())]).await?;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!((reply.header(header::CONTENT_TYPE), reply.header(header::ACCEPT_RANGES)), ("video/mp4", "bytes"));
    let played = videos.path().join("played.mp4");
    std::fs::write(&played, &reply.body)?;
    let (codec, height, secs) = probe(&played)?;
    assert_eq!((codec.as_str(), height), ("av1", 1080));
    assert!((secs - 2.0).abs() <= 1.0, "duration {secs}");
    Ok(())
}

#[tokio::test]
async fn an_upload_that_meets_the_target_is_only_cut() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = test_video(videos.path(), AV1, 640, 360, 30, 2)?;
    let (state, data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let worker = spawn_media_worker(state, Ffmpeg::new("ffmpeg"), Gate::open());

    let id = upload(&app, &raw).await?;
    let media = settled(&app, "A", "copied").await?;
    worker.abort();

    let video = &media["video"];
    assert_eq!(
        (&video["codec"], &video["fps"], &video["width"], &video["height"]),
        (&json!("av1"), &json!(30.0), &json!(640), &json!(360))
    );
    let files = media_files(data.path())?;
    assert_eq!(files.len(), 1, "only the cut file is left: {files:?}");
    assert!(!stored_path(data.path(), &id).exists());
    let (codec, height, _) = probe(&files[0])?;
    assert_eq!((codec.as_str(), height), ("av1", 360));
    Ok(())
}

#[tokio::test]
async fn an_unreadable_recording_fails_and_keeps_the_raw_file() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (state, data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let worker = spawn_media_worker(state, Ffmpeg::new("ffmpeg"), Gate::open());

    let id = upload(&app, BYTES).await?;
    let media = settled(&app, "A", "failed").await?;
    worker.abort();

    assert_eq!(media["state"]["kept"], "raw");
    let reason = media["state"]["reason"].as_str().unwrap_or_default();
    assert!(reason.starts_with("input unreadable, ffprobe cannot read a video: "), "{reason}");
    assert_eq!(std::fs::read(stored_path(data.path(), &id))?, BYTES);
    let auth = bearer();
    let reply = get(&app, &format!("/api/v1/media/{id}/content"), &[("authorization", auth.as_str())]).await?;
    assert_eq!((reply.status, reply.body.as_slice()), (StatusCode::OK, BYTES));
    Ok(())
}

/// `dir/ffmpeg`, an executable with the shell script `body`, next to the real ffprobe.
#[cfg(unix)]
fn ffmpeg_script(dir: &Path, body: &str) -> Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let real_ffprobe = run(Command::new("sh").args(["-c", "command -v ffprobe"]))?;
    std::os::unix::fs::symlink(real_ffprobe.trim(), dir.join("ffprobe"))?;
    let ffmpeg = dir.join("ffmpeg");
    std::fs::write(&ffmpeg, format!("#!/bin/sh\n{body}"))?;
    std::fs::set_permissions(&ffmpeg, std::fs::Permissions::from_mode(0o755))?;
    Ok(ffmpeg)
}

/// A stand-in FFmpeg that exits 0 but writes garbage, next to the real ffprobe.
#[cfg(unix)]
fn lying_ffmpeg(dir: &Path) -> Result<PathBuf> {
    ffmpeg_script(
        dir,
        "[ \"$1\" = -version ] && { echo 'ffmpeg version lying'; exit 0; }\n\
         for a; do out=$a; done\nprintf 'not a video' > \"$out\"\n",
    )
}

/// A stand-in FFmpeg that runs the real one, then overwrites 400 bytes at a quarter, a half and three quarters
/// of every AV1 output. The file still has a length and a header, so only a decode finds the damage.
#[cfg(unix)]
fn corrupting_ffmpeg(dir: &Path) -> Result<PathBuf> {
    let real_ffmpeg = run(Command::new("sh").args(["-c", "command -v ffmpeg"]))?;
    ffmpeg_script(
        dir,
        &format!(
            "{} \"$@\" || exit $?\nfor a; do out=$a; done\n\
             case \" $* \" in *libsvtav1*) size=$(wc -c < \"$out\")\n\
             for n in 1 2 3; do yes 'not a video frame' | head -c 400 |\n\
             dd of=\"$out\" bs=1 seek=$((size * n / 4)) conv=notrunc 2>/dev/null; done;; esac\n",
            real_ffmpeg.trim()
        ),
    )
}

#[cfg(unix)]
#[tokio::test]
async fn the_raw_file_is_deleted_only_after_the_output_is_checked() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let tools = TempDir::new()?;
    let raw = test_video(tools.path(), H264, 320, 240, 30, 1)?;
    let (state, data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let worker = spawn_media_worker(state, Ffmpeg::new(lying_ffmpeg(tools.path())?), Gate::open());

    let id = upload(&app, &raw).await?;
    let media = settled(&app, "A", "failed").await?;
    worker.abort();

    assert_eq!(media["state"]["kept"], "raw");
    let reason = media["state"]["reason"].as_str().unwrap_or_default();
    assert!(reason.starts_with("output unreadable, ffprobe cannot read a video: "), "{reason}");
    assert_eq!(std::fs::read(stored_path(data.path(), &id))?, raw);
    assert_eq!(std::fs::read_dir(data.path().join("games/dow4/media/work"))?.count(), 0);
    let auth = bearer();
    let reply = get(&app, &format!("/api/v1/media/{id}/content"), &[("authorization", auth.as_str())]).await?;
    assert_eq!(reply.header(header::CONTENT_TYPE), "video/x-matroska");
    Ok(())
}

#[tokio::test]
async fn without_ffmpeg_the_media_stays_raw_and_playable() -> Result {
    let tools = TempDir::new()?;
    let missing = tools.path().join("ffmpeg");
    let (state, data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let worker = spawn_media_worker(state, Ffmpeg::new(&missing), Gate::open());

    let id = upload(&app, BYTES).await?;
    let media = settled(&app, "A", "failed").await?;
    worker.abort();

    let reason = format!(
        "ffmpeg not found at `{}`: set REPLAY_STUDIO_FFMPEG or put ffmpeg on PATH, then restart",
        missing.display()
    );
    assert_eq!(media["state"], json!({ "stage": "failed", "kept": "raw", "reason": reason }));
    assert_eq!((&media["size"], &media["duration_s"]), (&json!(20), &Value::Null));
    assert_eq!(std::fs::read(stored_path(data.path(), &id))?, BYTES);
    let auth = bearer();
    let reply = get(&app, &format!("/api/v1/media/{id}/content"), &[("authorization", auth.as_str())]).await?;
    assert_eq!((reply.status, reply.body.as_slice()), (StatusCode::OK, BYTES));
    Ok(())
}

#[tokio::test]
async fn content_answers_byte_ranges() -> Result {
    let (app, _data) = app(Some(TOKEN))?;
    let id = upload(&app, BYTES).await?;
    let uri = format!("/api/v1/media/{id}/content");
    let auth = bearer();
    let auth = ("authorization", auth.as_str());

    let whole = get(&app, &uri, &[auth]).await?;
    assert_eq!((whole.status, whole.body.as_slice()), (StatusCode::OK, BYTES));
    assert_eq!(
        (whole.header(header::ACCEPT_RANGES), whole.header(header::CONTENT_LENGTH), whole.header(header::CONTENT_TYPE)),
        ("bytes", "20", "application/octet-stream")
    );

    let part = get(&app, &uri, &[auth, ("range", "bytes=10-14")]).await?;
    assert_eq!((part.status, part.body.as_slice()), (StatusCode::PARTIAL_CONTENT, b"abcde".as_slice()));
    assert_eq!(part.header(header::CONTENT_RANGE), "bytes 10-14/20");

    let tail = get(&app, &uri, &[auth, ("range", "bytes=-3")]).await?;
    assert_eq!((tail.status, tail.body.as_slice()), (StatusCode::PARTIAL_CONTENT, b"hij".as_slice()));

    let past = get(&app, &uri, &[auth, ("range", "bytes=30-40")]).await?;
    assert_eq!(past.status, StatusCode::RANGE_NOT_SATISFIABLE);

    let unknown = get(&app, &format!("/api/v1/media/{}/content", "0".repeat(64)), &[auth]).await?;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn the_token_in_the_query_is_accepted_only_by_the_content_route() -> Result {
    let (app, _data) = app(Some(TOKEN))?;
    let id = upload(&app, BYTES).await?;

    let content = get(&app, &format!("/api/v1/media/{id}/content?token={TOKEN}"), &[]).await?;
    assert_eq!((content.status, content.body.as_slice()), (StatusCode::OK, BYTES));
    let mut refused = Vec::new();
    for uri in [
        format!("/api/v1/media/{id}/content?token=wrong"),
        format!("/api/v1/media/{id}/content"),
        format!("/api/v1/media/{id}?token={TOKEN}"),
        format!("/api/v1/matches?token={TOKEN}"),
        format!("/api/v1/matches/dow4/A?token={TOKEN}"),
    ] {
        refused.push(get(&app, &uri, &[]).await?.status);
    }
    assert_eq!(refused, [StatusCode::UNAUTHORIZED; 5]);
    Ok(())
}

/// Matches A and B, 20 s long each by their `MissionGameTime`.
fn log_two_20_s_matches() -> Vec<u8> {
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

/// The first video frame shown from `at` seconds, as 8-bit gray pixels.
fn frame(path: &Path, at: f64) -> Result<Vec<u8>> {
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-ss", &format!("{at:.3}"), "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "gray", "-"])
        .output()?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err(
            format!("no frame at {at} s of {}: {}", path.display(), String::from_utf8_lossy(&out.stderr)).into()
        );
    }
    Ok(out.stdout)
}

#[tokio::test]
async fn one_recording_of_two_matches_is_cut_into_one_file_per_match() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = test_video(videos.path(), AV1, 320, 240, 10, 120)?;
    let input = videos.path().join("libsvtav1-320x240-10.mkv");
    let (state, data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let auth = bearer();
    let auth = ("authorization", auth.as_str());
    let reply = call(&app, Method::POST, "/api/v1/logs/dow4", &[auth], log_two_20_s_matches()).await?;
    assert_eq!(reply.status, StatusCode::OK);

    let sha = sha_hex(&raw);
    for (id, offset) in [("A", 5.0), ("B", 60.0)] {
        let body = json!({ "kind": "recording", "sha256": sha, "size": raw.len(), "match_start_offset_s": offset });
        let uri = format!("/api/v1/matches/dow4/{id}/media");
        let reply = call(
            &app,
            Method::POST,
            &uri,
            &[auth, ("content-type", "application/json")],
            body.to_string().into_bytes(),
        )
        .await?;
        assert_eq!(reply.status, StatusCode::OK);
    }
    let reply =
        call(&app, Method::PATCH, &format!("/api/v1/media/{sha}"), &[auth, ("upload-offset", "0")], raw).await?;
    assert_eq!(reply.json()?["complete"], json!(true));

    let worker = spawn_media_worker(state, Ffmpeg::new("ffmpeg"), Gate::open());
    let a = settled(&app, "A", "copied").await?;
    let b = settled(&app, "B", "copied").await?;
    worker.abort();

    for (media, cut_from, offset, length) in [(&a, 0.0, 5.0, 55.0), (&b, 30.0, 30.0, 80.0)] {
        assert_eq!(media["match_start_offset_s"], json!(offset));
        let duration = media["duration_s"].as_f64().ok_or("no duration")?;
        assert!((duration - length).abs() <= 1.0, "duration {duration}, expected {length}");
        let id = media["sha256"].as_str().ok_or("no id")?;
        let reply = get(&app, &format!("/api/v1/media/{id}/content"), &[auth]).await?;
        let served = videos.path().join(format!("{id}.mp4"));
        std::fs::write(&served, &reply.body)?;
        let (_, _, secs) = probe(&served)?;
        assert!((secs - length).abs() <= 1.0, "served {secs} s, expected {length}");
        let shown = offset + 0.05;
        assert!(frame(&served, shown)? == frame(&input, cut_from + shown)?, "match start of {id} moved");
    }
    let files = media_files(data.path())?;
    assert_eq!(files.len(), 2, "one cut per match, the recording deleted: {files:?}");
    assert!(!stored_path(data.path(), &sha).exists());
    Ok(())
}

/// Ingests matches A and B, then announces and uploads `raw` as the recording of A alone, with match second 0
/// at video second `offset`, when given.
async fn upload_one_match(app: &Router, raw: &[u8], offset: Option<f64>) -> Result<String> {
    let auth = bearer();
    let auth = ("authorization", auth.as_str());
    let reply = call(app, Method::POST, "/api/v1/logs/dow4", &[auth], log_two_20_s_matches()).await?;
    assert_eq!(reply.status, StatusCode::OK);
    let sha = sha_hex(raw);
    let mut body = json!({ "kind": "recording", "sha256": sha, "size": raw.len() });
    if let Some(offset) = offset {
        body["match_start_offset_s"] = json!(offset);
    }
    let headers = [auth, ("content-type", "application/json")];
    let uri = "/api/v1/matches/dow4/A/media";
    assert_eq!(call(app, Method::POST, uri, &headers, body.to_string().into_bytes()).await?.status, StatusCode::OK);
    let uri = format!("/api/v1/media/{sha}");
    let reply = call(app, Method::PATCH, &uri, &[auth, ("upload-offset", "0")], raw.to_vec()).await?;
    assert_eq!(reply.json()?["complete"], json!(true));
    Ok(sha)
}

#[tokio::test]
async fn a_recording_of_one_match_with_an_offset_is_cut_to_its_window() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = test_video(videos.path(), AV1, 320, 240, 10, 120)?;
    let input = videos.path().join("libsvtav1-320x240-10.mkv");
    let auth = bearer();
    let auth = ("authorization", auth.as_str());

    // The window is 20 s to 100 s, from the offset 50 less 30 s to the offset plus 20 s and 30 s. The second
    // case starts at 0 and runs past the 120 s file.
    for (offset, cut_from, length, moved) in
        [(50.0, 20.0, 80.0, 30.0), (100.0, 70.0, 50.0, 30.0), (10.0, 0.0, 60.0, 10.0)]
    {
        let (state, data) = state(Some(TOKEN))?;
        let app = router(state.clone());
        let sha = upload_one_match(&app, &raw, Some(offset)).await?;
        let worker = spawn_media_worker(state, Ffmpeg::new("ffmpeg"), Gate::open());
        let media = settled(&app, "A", "copied").await?;
        worker.abort();

        assert_eq!(media["match_start_offset_s"], json!(moved), "offset {offset}");
        let duration = media["duration_s"].as_f64().ok_or("no duration")?;
        assert!((duration - length).abs() <= 1.0, "offset {offset}: duration {duration}, expected {length}");
        let id = media["sha256"].as_str().ok_or("no id")?;
        let reply = get(&app, &format!("/api/v1/media/{id}/content"), &[auth]).await?;
        let served = videos.path().join(format!("{id}-{offset}.mp4"));
        std::fs::write(&served, &reply.body)?;
        let (_, _, secs) = probe(&served)?;
        assert!((secs - length).abs() <= 1.0, "offset {offset}: served {secs} s, expected {length}");
        let shown = moved + 0.05;
        assert!(frame(&served, shown)? == frame(&input, cut_from + shown)?, "match start moved at offset {offset}");
        assert_eq!(media_files(data.path())?.len(), 1, "the recording is deleted once cut");
        assert!(!stored_path(data.path(), &sha).exists());
    }
    Ok(())
}

#[tokio::test]
async fn a_recording_of_one_match_without_an_offset_is_kept_whole() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = test_video(videos.path(), AV1, 320, 240, 10, 120)?;
    let (state, _data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    upload_one_match(&app, &raw, None).await?;
    let worker = spawn_media_worker(state, Ffmpeg::new("ffmpeg"), Gate::open());
    let media = settled(&app, "A", "copied").await?;
    worker.abort();

    assert_eq!(media["match_start_offset_s"], json!(0.0));
    let duration = media["duration_s"].as_f64().ok_or("no duration")?;
    assert!((duration - 120.0).abs() <= 1.0, "duration {duration}");
    Ok(())
}

#[tokio::test]
async fn an_offset_past_the_end_of_the_recording_fails_the_cut_and_keeps_the_raw_file() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = test_video(videos.path(), H264, 320, 240, 30, 2)?;
    let (state, data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let sha = upload_one_match(&app, &raw, Some(500.0)).await?;
    let worker = spawn_media_worker(state, Ffmpeg::new("ffmpeg"), Gate::open());
    let media = settled(&app, "A", "failed").await?;
    worker.abort();

    assert_eq!(media["state"]["kept"], "raw");
    let reason = media["state"]["reason"].as_str().unwrap_or_default();
    assert!(reason.starts_with("the match window, 470 s to 550 s, is outside the recording"), "{reason}");
    assert_eq!(std::fs::read(stored_path(data.path(), &sha))?, raw);
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn a_compressed_output_that_does_not_decode_fails_the_step_and_keeps_the_cut() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let tools = TempDir::new()?;
    let raw = test_video(tools.path(), H264, 320, 240, 30, 10)?;
    let (state, data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let worker = spawn_media_worker(state, Ffmpeg::new(corrupting_ffmpeg(tools.path())?), Gate::open());

    let id = upload(&app, &raw).await?;
    let media = settled(&app, "A", "failed").await?;
    worker.abort();

    assert_eq!(media["state"]["kept"], "cut");
    let reason = media["state"]["reason"].as_str().unwrap_or_default();
    assert!(reason.starts_with("output does not decode ("), "{reason}");
    assert!(!stored_path(data.path(), &id).exists(), "the cut replaced the raw file");
    let files = media_files(data.path())?;
    assert_eq!(files.len(), 1, "only the cut is kept: {files:?}");
    assert_eq!(std::fs::read_dir(data.path().join("games/dow4/media/work"))?.count(), 0);
    let auth = bearer();
    let reply = get(&app, &format!("/api/v1/media/{id}/content"), &[("authorization", auth.as_str())]).await?;
    assert_eq!((reply.status, reply.header(header::CONTENT_TYPE)), (StatusCode::OK, "video/mp4"));
    Ok(())
}

#[tokio::test]
async fn a_clean_compressed_output_passes_the_decode() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = test_video(videos.path(), H264, 320, 240, 30, 10)?;
    let (state, _data) = state(Some(TOKEN))?;
    let app = router(state.clone());
    let worker = spawn_media_worker(state, Ffmpeg::new("ffmpeg"), Gate::open());

    upload(&app, &raw).await?;
    let media = settled(&app, "A", "compressed").await?;
    worker.abort();

    assert_eq!(media["video"]["codec"], "av1");
    Ok(())
}
