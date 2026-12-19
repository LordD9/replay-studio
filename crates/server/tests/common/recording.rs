//! A synthetic recording and its upload.

use std::path::Path;
use std::process::Command;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use serde_json::json;
use sha2::{Digest, Sha256};
use tower::ServiceExt;

pub fn ffmpeg_on_path() -> bool {
    let found = Command::new("ffmpeg").arg("-version").output().is_ok_and(|o| o.status.success());
    if !found {
        eprintln!("note: ffmpeg is not on PATH, skipping this test");
    }
    found
}

/// A `secs` long 1920x1080 test pattern.
pub fn test_video(dir: &Path, secs: u32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let path = dir.join("pattern.mkv");
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg(format!("testsrc=size=1920x1080:rate=10:duration={secs}"))
        .args(["-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p"])
        .arg(&path)
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    Ok(std::fs::read(&path)?)
}

/// Uploads `bytes` as the recording of `match_id`, with `bearer` when the server asks for a token.
pub async fn upload(
    router: &Router,
    match_id: &str,
    bytes: &[u8],
    bearer: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let sha: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
    let send = |method: Method, uri: String, headers: Vec<(&str, String)>, body: Vec<u8>| {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(token) = bearer {
            req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        for (name, value) in headers {
            req = req.header(name, value);
        }
        req.body(Body::from(body))
    };
    let begin =
        json!({ "game": "dow4", "match_id": match_id, "kind": "recording", "sha256": sha, "size": bytes.len() });
    let req = send(
        Method::POST,
        "/api/v1/media".into(),
        vec![("content-type", "application/json".into())],
        begin.to_string().into_bytes(),
    )?;
    assert_eq!(router.clone().oneshot(req).await?.status(), StatusCode::OK);
    let req = send(Method::PATCH, format!("/api/v1/media/{sha}"), vec![("upload-offset", "0".into())], bytes.to_vec())?;
    assert_eq!(router.clone().oneshot(req).await?.status(), StatusCode::OK);
    Ok(())
}
