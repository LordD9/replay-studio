//! Pins, storage settings and the retention pass, through the HTTP API, with a fake clock. The FFmpeg
//! tests generate their video and print a note and pass when `ffmpeg` or `ffprobe` is not on `PATH`.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
const TOKEN: &str = "s3cret";
use http_body_util::BodyExt;
use serde_json::{Value, json};
use server::{AppState, Ffmpeg, Gate, router, spawn_media_worker};
use sha2::{Digest, Sha256};
use store::{Clock, Store};
use tempfile::TempDir;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const T0: i64 = 1_800_000_000;
const DAY: i64 = 86_400;

fn ev(name: &str, json: &str) -> String {
    format!("[Telemetry] Telemetry Event sent: {name}\n{{\"GameSessionId\":\"A\",{json}}}\n")
}

/// An 80 s match: a medium fight from 0 to 20 s and a low one from 46 to 68 s.
fn log() -> Vec<u8> {
    let killed = |t: u32, rating: u32| {
        ev(
            "multiplayer_unit_killed",
            &format!(r#""MissionGameTime":{t},"Identifier":"unit_nec_warrior_gaussflayer_default","Rating":{rating}"#),
        )
    };
    [
        ev("multiplayer_game_started", r#""Timestamp":"12/01/2026 10:00:00","Players":[]"#),
        killed(10, 3),
        killed(12, 3),
        killed(60, 6),
        ev("match_result", r#""MissionGameTime":80,"player_match_outcome":"Win""#),
    ]
    .concat()
    .into_bytes()
}

struct Server {
    app: Router,
    state: AppState,
    now: Arc<AtomicI64>,
    _data: TempDir,
}

impl Server {
    fn new() -> Result<Self> {
        let data = tempfile::tempdir()?;
        let now = Arc::new(AtomicI64::new(T0));
        let clock = Arc::clone(&now);
        let store = Store::open_with_clock(data.path(), Clock::new(move || clock.load(Ordering::SeqCst)))?;
        let state = AppState::new(store, Some(TOKEN.to_owned()))?;
        Ok(Self { app: router(state.clone()), state, now, _data: data })
    }

    async fn call(&self, method: Method, uri: &str, body: Option<Value>) -> Result<(StatusCode, Vec<u8>)> {
        let mut req = Request::builder().method(method).uri(uri).header("authorization", format!("Bearer {TOKEN}"));
        let body = match body {
            Some(json) => {
                req = req.header("content-type", "application/json");
                Body::from(json.to_string())
            }
            None => Body::empty(),
        };
        let res = self.app.clone().oneshot(req.body(body)?).await?;
        let status = res.status();
        Ok((status, res.into_body().collect().await?.to_bytes().to_vec()))
    }

    async fn json(&self, method: Method, uri: &str, body: Option<Value>) -> Result<(StatusCode, Value)> {
        let (status, bytes) = self.call(method, uri, body).await?;
        Ok((status, if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes)? }))
    }

    async fn upload(&self, bytes: &[u8]) -> Result<String> {
        let res = self.app.clone().oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/logs/dow4")
                .header("authorization", format!("Bearer {TOKEN}"))
                .body(Body::from(log()))?,
        );
        assert_eq!(res.await?.status(), StatusCode::OK);
        let sha: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
        let begin = json!({ "game": "dow4", "match_id": "A", "kind": "recording", "sha256": sha, "size": bytes.len() });
        assert_eq!(self.json(Method::POST, "/api/v1/media", Some(begin)).await?.0, StatusCode::OK);
        let res = self.app.clone().oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri(format!("/api/v1/media/{sha}"))
                .header("authorization", format!("Bearer {TOKEN}"))
                .header("upload-offset", "0")
                .body(Body::from(bytes.to_vec()))?,
        );
        assert_eq!(res.await?.status(), StatusCode::OK);
        Ok(sha)
    }

    async fn media(&self) -> Result<Value> {
        Ok(self.json(Method::GET, "/api/v1/matches/dow4/A", None).await?.1["media"][0].clone())
    }

    async fn settled(&self, stage: &str) -> Result<Value> {
        for _ in 0..1200 {
            let media = self.media().await?;
            if media["state"]["stage"] == stage {
                return Ok(media);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err(format!("media of A never reached `{stage}`: {}", self.media().await?).into())
    }
}

fn defaults() -> Value {
    json!({ "full_days": 7, "spans_days": 90, "spans_importance": "medium", "late_importance": null, "quota_bytes": null })
}

#[tokio::test]
async fn pins_are_added_listed_and_removed() -> Result {
    let server = Server::new()?;
    server.upload(b"some bytes").await?;
    let (status, moment) = server
        .json(Method::POST, "/api/v1/matches/dow4/A/pins", Some(json!({ "span": { "start_s": 5, "end_s": 35 } })))
        .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!((&moment["id"], &moment["span"]), (&json!(1), &json!({ "start_s": 5.0, "end_s": 35.0 })));
    let (status, whole) =
        server.json(Method::POST, "/api/v1/matches/dow4/A/pins", Some(json!({ "span": null }))).await?;
    assert_eq!((status, &whole["span"]), (StatusCode::CREATED, &Value::Null));

    let pins = &server.json(Method::GET, "/api/v1/matches/dow4/A", None).await?.1["pins"];
    assert_eq!(pins.as_array().map(Vec::len), Some(2));
    assert_eq!(server.call(Method::DELETE, "/api/v1/matches/dow4/A/pins/1", None).await?.0, StatusCode::NO_CONTENT);
    assert_eq!(server.call(Method::DELETE, "/api/v1/matches/dow4/A/pins/1", None).await?.0, StatusCode::NOT_FOUND);
    let pins = &server.json(Method::GET, "/api/v1/matches/dow4/A", None).await?.1["pins"];
    assert_eq!(pins[0]["id"], json!(2));

    let refused = [
        (json!({ "span": { "start_s": 70, "end_s": 90 } }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "span": { "start_s": 9, "end_s": 1 } }), StatusCode::UNPROCESSABLE_ENTITY),
    ];
    for (body, status) in refused {
        assert_eq!(server.call(Method::POST, "/api/v1/matches/dow4/A/pins", Some(body)).await?.0, status);
    }
    let unknown = server.call(Method::POST, "/api/v1/matches/dow4/B/pins", Some(json!({ "span": null }))).await?;
    assert_eq!(unknown.0, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn storage_settings_start_at_the_game_defaults_and_refuse_a_late_rule_that_keeps_more() -> Result {
    let server = Server::new()?;
    let (status, reports) = server.json(Method::GET, "/api/v1/storage", None).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reports[0]["game"], "dow4");
    assert_eq!(reports[0]["policy"], defaults());
    assert_eq!((&reports[0]["next_pass"], &reports[0]["over_quota"]), (&json!([]), &json!(false)));

    let mut policy = defaults();
    policy["late_importance"] = json!("low");
    assert_eq!(
        server.call(Method::PUT, "/api/v1/storage/dow4", Some(policy)).await?.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let mut policy = defaults();
    policy["full_days"] = json!(1);
    policy["quota_bytes"] = json!(1_000_000_000);
    let (status, report) = server.json(Method::PUT, "/api/v1/storage/dow4", Some(policy.clone())).await?;
    assert_eq!((status, &report["policy"]), (StatusCode::OK, &policy));
    assert_eq!(server.json(Method::GET, "/api/v1/storage", None).await?.1[0]["policy"], policy);
    Ok(())
}

#[tokio::test]
async fn the_global_quota_starts_unset_and_is_saved_next_to_the_game_routes() -> Result {
    let server = Server::new()?;
    let (status, report) = server.json(Method::GET, "/api/v1/storage/global", None).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["policy"], json!({ "quota_bytes": null }));
    assert_eq!((&report["frees_bytes"], &report["over_quota"]), (&json!(0), &json!(false)));
    assert!(report["usage_bytes"].is_u64());

    let (status, report) =
        server.json(Method::PUT, "/api/v1/storage/global", Some(json!({ "quota_bytes": 5_000_000_000_u64 }))).await?;
    assert_eq!((status, &report["policy"]), (StatusCode::OK, &json!({ "quota_bytes": 5_000_000_000_u64 })));
    let (_, again) = server.json(Method::GET, "/api/v1/storage/global", None).await?;
    assert_eq!(again["policy"], json!({ "quota_bytes": 5_000_000_000_u64 }));

    let (status, reports) = server.json(Method::GET, "/api/v1/storage", None).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reports[0]["policy"], defaults());
    assert_eq!((&reports[0]["uploaded_bytes"], &reports[0]["recordings_bytes"]), (&json!(0), &json!(0)));

    let (status, report) =
        server.json(Method::PUT, "/api/v1/storage/global", Some(json!({ "quota_bytes": null }))).await?;
    assert_eq!((status, &report["policy"]), (StatusCode::OK, &json!({ "quota_bytes": null })));
    assert_eq!(
        server.call(Method::PUT, "/api/v1/storage/global", Some(json!({ "quota_bytes": -1 }))).await?.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    Ok(())
}

#[tokio::test]
async fn the_worker_waits_while_the_game_runs() -> Result {
    let server = Server::new()?;
    let (game_running, gate) = tokio::sync::watch::channel(true);
    let tools = TempDir::new()?;
    let worker =
        spawn_media_worker(server.state.clone(), Ffmpeg::new(tools.path().join("ffmpeg")), Gate::game_running(gate));

    server.upload(b"0123456789").await?;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(server.media().await?["state"], json!({ "stage": "raw" }));
    game_running.send_replace(false);
    let media = server.settled("failed").await?;
    worker.abort();
    assert_eq!(media["state"]["kept"], "raw");
    Ok(())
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

/// 80 s of AV1 at 30 fps with a tone: it meets the DoW4 target, so the pipeline only cuts it.
fn av1_video(dir: &Path) -> Result<Vec<u8>> {
    let path = dir.join("match.mkv");
    run(Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=320x240:rate=30:duration=80"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=80"])
        .args(["-c:v", "libsvtav1", "-preset", "12", "-crf", "50", "-pix_fmt", "yuv420p", "-c:a", "aac", "-shortest"])
        .arg(&path))?;
    Ok(std::fs::read(&path)?)
}

fn duration_s(path: &Path) -> Result<f64> {
    let out = run(Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1"])
        .arg(path))?;
    Ok(out.trim().parse()?)
}

#[tokio::test]
async fn after_seven_days_the_recording_is_thinned_to_its_medium_fight_with_ffmpeg() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = av1_video(videos.path())?;
    let server = Server::new()?;
    let worker = spawn_media_worker(server.state.clone(), Ffmpeg::new("ffmpeg"), Gate::open());
    let id = server.upload(&raw).await?;
    server.settled("copied").await?;

    server.now.store(T0 + 8 * DAY, Ordering::SeqCst);
    let (status, report) = server.json(Method::PUT, "/api/v1/storage/dow4", Some(defaults())).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["next_pass"][0]["action"], "thin");
    assert_eq!(report["next_pass"][0]["reason"], json!({ "rule": "age", "days": 8 }));
    let media = server.settled("thinned").await?;
    worker.abort();

    assert_eq!(media["kept"], json!([{ "start_s": 0.0, "end_s": 20.0 }]));
    let duration = media["duration_s"].as_f64().ok_or("no duration")?;
    assert!((duration - 20.0).abs() <= 1.0, "stored duration {duration}");
    let (status, played) = server.call(Method::GET, &format!("/api/v1/media/{id}/content"), None).await?;
    assert_eq!(status, StatusCode::OK);
    let file = videos.path().join("thinned.mp4");
    std::fs::write(&file, played)?;
    let played_s = duration_s(&file)?;
    assert!((played_s - 20.0).abs() <= 1.0, "played duration {played_s}");

    assert_eq!(media["thumbnails"].as_array().map(Vec::len), Some(1));
    assert_eq!(media["thumbnails"][0]["match_s"], json!(57.0));
    let thumb = media["thumbnails"][0]["sha256"].as_str().ok_or("no thumbnail")?;
    let res = server
        .app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/media/{id}/thumbnails/{thumb}"))
                .header("authorization", format!("Bearer {TOKEN}"))
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!((res.status(), res.headers()[header::CONTENT_TYPE].to_str()?), (StatusCode::OK, "image/jpeg"));
    let jpeg = res.into_body().collect().await?.to_bytes();
    assert_eq!(jpeg.get(..2), Some([0xff, 0xd8].as_slice()));
    Ok(())
}

/// A stand-in FFmpeg that runs the real one, then overwrites 400 bytes at a quarter, a half and three quarters
/// of every AV1 output. The file still has a length and a header, so only a decode finds the damage.
#[cfg(unix)]
fn corrupting_ffmpeg(dir: &Path) -> Result<std::path::PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let real_ffmpeg = run(Command::new("sh").args(["-c", "command -v ffmpeg"]))?;
    let real_ffprobe = run(Command::new("sh").args(["-c", "command -v ffprobe"]))?;
    std::os::unix::fs::symlink(real_ffprobe.trim(), dir.join("ffprobe"))?;
    let ffmpeg = dir.join("ffmpeg");
    std::fs::write(
        &ffmpeg,
        format!(
            "#!/bin/sh\n{} \"$@\" || exit $?\nfor a; do out=$a; done\n\
             case \" $* \" in *libsvtav1*) size=$(wc -c < \"$out\")\n\
             for n in 1 2 3; do yes 'not a video frame' | head -c 400 |\n\
             dd of=\"$out\" bs=1 seek=$((size * n / 4)) conv=notrunc 2>/dev/null; done;; esac\n",
            real_ffmpeg.trim()
        ),
    )?;
    std::fs::set_permissions(&ffmpeg, std::fs::Permissions::from_mode(0o755))?;
    Ok(ffmpeg)
}

#[cfg(unix)]
#[tokio::test]
async fn a_thinned_output_that_does_not_decode_fails_the_step_and_keeps_the_file() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let videos = TempDir::new()?;
    let raw = av1_video(videos.path())?;
    let server = Server::new()?;
    let worker = spawn_media_worker(server.state.clone(), Ffmpeg::new(corrupting_ffmpeg(videos.path())?), Gate::open());
    let id = server.upload(&raw).await?;
    let cut = server.settled("copied").await?;

    server.now.store(T0 + 8 * DAY, Ordering::SeqCst);
    let (status, _) = server.json(Method::PUT, "/api/v1/storage/dow4", Some(defaults())).await?;
    assert_eq!(status, StatusCode::OK);
    let media = server.settled("failed").await?;
    worker.abort();

    assert_eq!(media["state"]["kept"], "cut");
    let reason = media["state"]["reason"].as_str().unwrap_or_default();
    assert!(reason.contains("output does not decode ("), "{reason}");
    assert_eq!((media["kept"].clone(), media["size"].clone()), (Value::Null, cut["size"].clone()));
    let (status, played) = server.call(Method::GET, &format!("/api/v1/media/{id}/content"), None).await?;
    assert_eq!((status, played.len() as u64), (StatusCode::OK, cut["size"].as_u64().ok_or("no size")?));
    Ok(())
}
