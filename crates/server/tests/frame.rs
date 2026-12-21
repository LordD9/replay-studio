#[path = "common/recording.rs"]
mod recording;
#[path = "common/synthetic.rs"]
mod synthetic;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use recording::{ffmpeg_on_path, test_video, upload};
use server::{AppState, Ffmpeg, router};
use store::Store;
use synthetic::match_log;
use tempfile::TempDir;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Answer {
    status: StatusCode,
    content_type: Option<String>,
    cache_control: Option<String>,
    body: Vec<u8>,
}

async fn get(app: &Router, uri: &str, bearer: Option<&str>) -> Result<Answer> {
    let mut request = Request::builder().uri(uri);
    if let Some(token) = bearer {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let response = app.clone().oneshot(request.body(Body::empty())?).await?;
    let header = |name| response.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let (status, content_type, cache_control) =
        (response.status(), header(header::CONTENT_TYPE), header(header::CACHE_CONTROL));
    let body = response.into_body().collect().await?.to_bytes().to_vec();
    Ok(Answer { status, content_type, cache_control, body })
}

/// Match `R` (20 s), recorded when `recorded`, and match `N` (20 s) never recorded.
async fn studio(recorded: bool, bootstrap: Option<&str>) -> Result<(Router, TempDir)> {
    let dir = tempfile::tempdir()?;
    let app = router(AppState::new(Store::open(dir.path())?, bootstrap.map(str::to_owned))?);
    for id in ["R", "N"] {
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/logs/dow4")
            .header(header::AUTHORIZATION, format!("Bearer {}", bootstrap.unwrap_or_default()))
            .body(Body::from(match_log(id, 20, &[(4, 3)])))?;
        assert_eq!(app.clone().oneshot(request).await?.status(), StatusCode::OK);
    }
    if recorded {
        upload(&app, "R", &test_video(dir.path(), 20)?, bootstrap).await?;
    }
    Ok((app, dir))
}

/// Width and height from the first start-of-frame marker of a JPEG.
fn jpeg_size(jpeg: &[u8]) -> Option<(u16, u16)> {
    let at = jpeg.windows(2).position(|w| w == [0xff, 0xc0])?;
    let sof = jpeg.get(at + 5..at + 9)?;
    Some((u16::from_be_bytes([sof[2], sof[3]]), u16::from_be_bytes([sof[0], sof[1]])))
}

const R: &str = "/api/v1/matches/dow4/R/frame";

#[tokio::test]
async fn the_route_returns_the_whole_screen_as_a_jpeg_kept_a_day_by_the_browser() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true, None).await?;

    let answer = get(&app, &format!("{R}?t=5"), None).await?;

    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.content_type.as_deref(), Some("image/jpeg"));
    assert_eq!(answer.cache_control.as_deref(), Some("private, max-age=86400"));
    assert_eq!(answer.body[..2], [0xff, 0xd8]);
    assert_eq!(jpeg_size(&answer.body), Some((1280, 720)));
    Ok(())
}

#[tokio::test]
async fn a_second_without_recording_is_404_whatever_the_reason() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true, None).await?;
    for uri in [
        format!("{R}?t=25"),
        "/api/v1/matches/dow4/N/frame?t=5".to_owned(),
        "/api/v1/matches/dow4/X/frame?t=5".to_owned(),
    ] {
        assert_eq!(get(&app, &uri, None).await?.status, StatusCode::NOT_FOUND, "{uri}");
    }
    Ok(())
}

#[tokio::test]
async fn a_bad_t_is_refused_before_anything_is_cut() -> Result {
    let (app, _dir) = studio(false, None).await?;
    for (query, status) in [
        ("", StatusCode::BAD_REQUEST),
        ("?t=soon", StatusCode::BAD_REQUEST),
        ("?t=-1", StatusCode::UNPROCESSABLE_ENTITY),
        ("?t=NaN", StatusCode::UNPROCESSABLE_ENTITY),
        ("?t=inf", StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        assert_eq!(get(&app, &format!("{R}{query}"), None).await?.status, status, "{query}");
    }
    assert_eq!(get(&app, "/api/v1/matches/chess/R/frame?t=5", None).await?.status, StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn the_second_call_for_the_same_tenth_comes_from_the_cache_without_ffmpeg() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, dir) = studio(true, None).await?;
    let first = get(&app, &format!("{R}?t=5.04"), None).await?;
    assert_eq!(first.status, StatusCode::OK);
    let cached = std::fs::read_dir(dir.path().join("frame-cache"))?
        .map(|d| Ok(d?.path()))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path()))
        .collect::<Vec<_>>();
    assert_eq!(cached.len(), 1, "{cached:?}");
    assert_eq!(cached[0].extension().and_then(|e| e.to_str()), Some("jpg"));

    let without_ffmpeg = AppState::new(Store::open(dir.path())?, None)?.with_ffmpeg(Ffmpeg::new("/nonexistent/ffmpeg"));
    let broken = router(without_ffmpeg);
    let again = get(&broken, &format!("{R}?t=5.0"), None).await?;

    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(again.body, first.body);
    assert_eq!(get(&broken, &format!("{R}?t=9"), None).await?.status, StatusCode::INTERNAL_SERVER_ERROR);
    Ok(())
}

#[tokio::test]
async fn the_route_wants_the_same_credentials_as_the_other_match_reads() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true, Some("secret")).await?;
    let uri = format!("{R}?t=5");
    assert_eq!(get(&app, &uri, None).await?.status, StatusCode::UNAUTHORIZED);
    assert_eq!(get(&app, &uri, Some("wrong")).await?.status, StatusCode::UNAUTHORIZED);
    assert_eq!(get(&app, &uri, Some("secret")).await?.status, StatusCode::OK);
    Ok(())
}
