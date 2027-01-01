mod common;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use common::{TOKEN, app, log_a_b};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use server::{AppState, router};
use store::Store;
use tower::ServiceExt;

/// Sha-256 of `log_a_b()`.
const SHA_A_B: &str = "2cd69bbeeedfa7626d695a5e3352011631107c59d89dd0fe0dcfd9cf1feb4d3e";

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Vec<u8>,
) -> Result<(StatusCode, Value)> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let res = app.clone().oneshot(req.body(Body::from(body))?).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    let json =
        serde_json::from_slice(&bytes).unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    Ok((status, json))
}

async fn get(app: &Router, uri: &str) -> Result<(StatusCode, Value)> {
    call(app, Method::GET, uri, None, Vec::new()).await
}

async fn ingest(app: &Router) -> Result<(StatusCode, Value)> {
    call(app, Method::POST, "/api/v1/logs/dow4", None, log_a_b()).await
}

fn ids(list: &Value) -> Vec<&str> {
    list.as_array().map(|a| a.iter().filter_map(|m| m["id"].as_str()).collect()).unwrap_or_default()
}

#[tokio::test]
async fn healthz_answers_ok() -> Result {
    let (app, _dir) = app(None)?;
    assert_eq!(get(&app, "/healthz").await?, (StatusCode::OK, json!("ok")));
    Ok(())
}

#[tokio::test]
async fn ingest_twice_returns_the_same_sha_and_ids() -> Result {
    let (app, _dir) = app(None)?;
    let expected = (StatusCode::OK, json!({ "sha256": SHA_A_B, "match_ids": ["A", "B"] }));

    assert_eq!(ingest(&app).await?, expected);
    assert_eq!(ingest(&app).await?, expected);
    assert_eq!(ids(&get(&app, "/api/v1/matches").await?.1), ["B", "A"]);
    Ok(())
}

#[tokio::test]
async fn matches_list_newest_first_and_clamp_the_limit() -> Result {
    let (app, _dir) = app(None)?;
    ingest(&app).await?;

    let (status, all) = get(&app, "/api/v1/matches?game=dow4").await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ids(&all), ["B", "A"]);
    assert_eq!(all[0]["started_at"], "2026-12-02T10:00:00");
    assert_eq!(all[0]["outcome"], "loss");
    assert_eq!(ids(&get(&app, "/api/v1/matches?limit=1").await?.1), ["B"]);
    assert_eq!(ids(&get(&app, "/api/v1/matches?limit=0").await?.1), ["B"]);
    assert_eq!(ids(&get(&app, "/api/v1/matches?limit=-7").await?.1), ["B"]);
    assert_eq!(ids(&get(&app, "/api/v1/matches?limit=100000").await?.1), ["B", "A"]);
    Ok(())
}

#[tokio::test]
async fn a_match_comes_with_its_detail() -> Result {
    let (app, _dir) = app(None)?;
    ingest(&app).await?;

    let (status, body) = get(&app, "/api/v1/matches/dow4/A").await?;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["summary"]["id"], "A");
    assert_eq!(body["summary"]["outcome"], "win");
    assert_eq!(body["detail"]["session_id"], "A");
    Ok(())
}

#[tokio::test]
async fn a_missing_match_is_404() -> Result {
    let (app, _dir) = app(None)?;
    assert_eq!(
        get(&app, "/api/v1/matches/dow4/nope").await?,
        (StatusCode::NOT_FOUND, json!({ "error": "no dow4 match `nope`" }))
    );
    Ok(())
}

#[tokio::test]
async fn an_unknown_game_is_400_everywhere() -> Result {
    let (app, _dir) = app(None)?;
    let bad = (StatusCode::BAD_REQUEST, json!({ "error": "unknown game `chess`" }));

    assert_eq!(call(&app, Method::POST, "/api/v1/logs/chess", None, b"x".to_vec()).await?, bad);
    assert_eq!(get(&app, "/api/v1/matches?game=chess").await?, bad);
    assert_eq!(get(&app, "/api/v1/matches/chess/A").await?, bad);
    Ok(())
}

#[tokio::test]
async fn a_log_over_64_mib_is_413() -> Result {
    let (app, _dir) = app(None)?;
    let (status, _) = call(&app, Method::POST, "/api/v1/logs/dow4", None, vec![b'x'; 64 * 1024 * 1024 + 1]).await?;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    Ok(())
}

#[tokio::test]
async fn a_token_guards_api_and_mcp_but_not_healthz() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let unauthorized = (StatusCode::UNAUTHORIZED, json!({ "error": "log in, or send a valid bearer token" }));

    assert_eq!(get(&app, "/healthz").await?, (StatusCode::OK, json!("ok")));
    assert_eq!(get(&app, "/api/v1/matches").await?, unauthorized);
    assert_eq!(call(&app, Method::GET, "/api/v1/matches", Some("wrong"), Vec::new()).await?, unauthorized);
    assert_eq!(call(&app, Method::GET, "/api/v1/matches", Some("s3cre"), Vec::new()).await?, unauthorized);
    assert_eq!(call(&app, Method::POST, "/api/v1/logs/dow4", None, log_a_b()).await?, unauthorized);
    assert_eq!(call(&app, Method::POST, "/mcp", None, b"{}".to_vec()).await?, unauthorized);
    assert_eq!(call(&app, Method::GET, "/api/v1/matches", Some(TOKEN), Vec::new()).await?, (StatusCode::OK, json!([])));
    Ok(())
}

async fn preferences(app: &Router, method: Method, token: Option<&str>, body: &str) -> Result<(StatusCode, Value)> {
    let mut req =
        Request::builder().method(method).uri("/api/v1/preferences").header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let res = app.clone().oneshot(req.body(Body::from(body.to_owned()))?).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes).unwrap_or(Value::Null)))
}

#[tokio::test]
async fn the_language_is_english_until_set() -> Result {
    let (app, _dir) = app(None)?;
    assert_eq!(
        preferences(&app, Method::GET, None, "").await?,
        (
            StatusCode::OK,
            json!({ "language": "en", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "neon" })
        )
    );
    Ok(())
}

#[tokio::test]
async fn putting_the_language_stores_it() -> Result {
    let (app, _dir) = app(None)?;
    let french = (
        StatusCode::OK,
        json!({ "language": "fr", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "neon" }),
    );

    assert_eq!(preferences(&app, Method::PUT, None, r#"{"language":"fr"}"#).await?, french);
    assert_eq!(preferences(&app, Method::GET, None, "").await?, french);
    assert_eq!(preferences(&app, Method::PUT, None, r#"{"language":"fr"}"#).await?, french);
    Ok(())
}

#[tokio::test]
async fn an_unknown_language_is_refused_and_changes_nothing() -> Result {
    let (app, _dir) = app(None)?;
    let french = (
        StatusCode::OK,
        json!({ "language": "fr", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "neon" }),
    );
    preferences(&app, Method::PUT, None, r#"{"language":"fr"}"#).await?;

    let (status, _) = preferences(&app, Method::PUT, None, r#"{"language":"de"}"#).await?;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = preferences(&app, Method::PUT, None, "{}").await?;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(preferences(&app, Method::GET, None, "").await?, french);
    Ok(())
}

#[tokio::test]
async fn the_minimap_box_is_stored_and_a_full_replace_clears_it() -> Result {
    let (app, _dir) = app(None)?;
    let boxed = json!({ "language": "fr", "games": ["dow4"], "minimap": { "left": 0.0, "top": 62.5, "width": 21.5, "height": 37.5 }, "minimap_colours": null, "accents": {}, "theme": "glass" });

    let put = preferences(&app, Method::PUT, None, &boxed.to_string()).await?;
    assert_eq!(put, (StatusCode::OK, boxed.clone()));
    assert_eq!(preferences(&app, Method::GET, None, "").await?, (StatusCode::OK, boxed));

    let cleared = (
        StatusCode::OK,
        json!({ "language": "fr", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "neon" }),
    );
    assert_eq!(preferences(&app, Method::PUT, None, r#"{"language":"fr","minimap":null}"#).await?, cleared);
    assert_eq!(preferences(&app, Method::PUT, None, r#"{"language":"fr"}"#).await?, cleared);
    Ok(())
}

#[tokio::test]
async fn an_invalid_minimap_box_is_refused_with_its_reason_and_changes_nothing() -> Result {
    let (app, _dir) = app(None)?;
    let kept = json!({ "language": "en", "games": ["dow4"], "minimap": { "left": 1.0, "top": 2.0, "width": 3.0, "height": 4.0 }, "minimap_colours": null, "accents": {}, "theme": "glass" });
    preferences(&app, Method::PUT, None, &kept.to_string()).await?;

    let refused = [
        (r#"{"left":-1,"top":0,"width":10,"height":10}"#, "left and top are 0 or more"),
        (r#"{"left":0,"top":-0.5,"width":10,"height":10}"#, "left and top are 0 or more"),
        (r#"{"left":0,"top":0,"width":0,"height":10}"#, "a width and a height above 0"),
        (r#"{"left":0,"top":0,"width":10,"height":-3}"#, "a width and a height above 0"),
        (r#"{"left":60,"top":0,"width":50,"height":10}"#, "left + width and top + height are 100 or less"),
        (r#"{"left":0,"top":95,"width":10,"height":10}"#, "left + width and top + height are 100 or less"),
        (r#"{"left":0,"top":0,"width":10}"#, "missing field `height`"),
    ];
    for (minimap, reason) in refused {
        let req = Request::builder()
            .method(Method::PUT)
            .uri("/api/v1/preferences")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(format!(r#"{{"language":"en","minimap":{minimap}}}"#)))?;
        let res = app.clone().oneshot(req).await?;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{minimap}");
        let text = String::from_utf8(res.into_body().collect().await?.to_bytes().to_vec())?;
        assert!(text.contains(reason), "{minimap}: {text}");
    }
    assert_eq!(preferences(&app, Method::GET, None, "").await?, (StatusCode::OK, kept));
    Ok(())
}

#[tokio::test]
async fn the_enabled_games_are_stored_and_never_empty() -> Result {
    let (app, _dir) = app(None)?;
    let both = (
        StatusCode::OK,
        json!({ "language": "en", "games": ["dow4", "wow"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "neon" }),
    );
    assert_eq!(preferences(&app, Method::PUT, None, r#"{"language":"en","games":["wow","dow4"]}"#).await?, both);
    assert_eq!(preferences(&app, Method::GET, None, "").await?, both);

    let (status, _) = preferences(&app, Method::PUT, None, r#"{"language":"en","games":[]}"#).await?;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(preferences(&app, Method::GET, None, "").await?, both);
    Ok(())
}

#[tokio::test]
async fn the_accent_of_each_game_is_stored_and_pink_when_absent() -> Result {
    let (app, _dir) = app(None)?;
    let gold = json!({ "language": "en", "games": ["dow4", "wow"], "minimap": null, "minimap_colours": null, "accents": { "wow": "gold" }, "theme": "neon" });
    let put = r#"{"language":"en","games":["dow4","wow"],"accents":{"wow":"gold"}}"#;
    assert_eq!(preferences(&app, Method::PUT, None, put).await?, (StatusCode::OK, gold.clone()));
    assert_eq!(preferences(&app, Method::GET, None, "").await?, (StatusCode::OK, gold));

    let pink = r#"{"language":"en","games":["dow4","wow"],"accents":{"wow":"pink"}}"#;
    let (_, answer) = preferences(&app, Method::PUT, None, pink).await?;
    assert_eq!(answer["accents"], json!({}));
    let (status, _) = preferences(&app, Method::PUT, None, r#"{"language":"en","accents":{"wow":"beige"}}"#).await?;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    Ok(())
}

#[tokio::test]
async fn the_theme_is_neon_when_absent_and_an_unknown_one_is_refused() -> Result {
    let (app, _dir) = app(None)?;
    let (_, answer) = preferences(&app, Method::PUT, None, r#"{"language":"en"}"#).await?;
    assert_eq!(answer["theme"], json!("neon"));
    let (status, _) = preferences(&app, Method::PUT, None, r#"{"language":"en","theme":"beige"}"#).await?;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(preferences(&app, Method::GET, None, "").await?.1["theme"], json!("neon"));
    Ok(())
}

#[tokio::test]
async fn glass_and_sakura_themes_are_stored_and_returned() -> Result {
    let (app, _dir) = app(None)?;
    let glass = json!({ "language": "en", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "glass" });
    assert_eq!(
        preferences(&app, Method::PUT, None, r#"{"language":"en","theme":"glass"}"#).await?,
        (StatusCode::OK, glass.clone())
    );
    assert_eq!(preferences(&app, Method::GET, None, "").await?, (StatusCode::OK, glass));

    let sakura = json!({ "language": "en", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "sakura" });
    assert_eq!(
        preferences(&app, Method::PUT, None, r#"{"language":"en","theme":"sakura"}"#).await?,
        (StatusCode::OK, sakura.clone())
    );
    assert_eq!(preferences(&app, Method::GET, None, "").await?, (StatusCode::OK, sakura));
    Ok(())
}

#[tokio::test]
async fn the_minimap_colours_are_stored_and_a_full_replace_clears_them() -> Result {
    let (app, _dir) = app(None)?;
    let coloured = json!({
        "language": "fr",
        "games": ["dow4"],
        "minimap": null,
        "minimap_colours": {
            "you": "#00ff00", "allies": ["#0000ff", "#00ffff"], "enemies": ["#ff0000", "#ffff00", "#ff00ff"]
        },
        "accents": {},
        "theme": "glass"
    });

    let put = preferences(&app, Method::PUT, None, &coloured.to_string()).await?;
    assert_eq!(put, (StatusCode::OK, coloured.clone()));
    assert_eq!(preferences(&app, Method::GET, None, "").await?, (StatusCode::OK, coloured));

    let cleared = (
        StatusCode::OK,
        json!({ "language": "fr", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "neon" }),
    );
    assert_eq!(preferences(&app, Method::PUT, None, r#"{"language":"fr","minimap_colours":null}"#).await?, cleared);
    Ok(())
}

#[tokio::test]
async fn invalid_minimap_colours_are_refused_and_change_nothing() -> Result {
    let (app, _dir) = app(None)?;
    let kept = json!({
        "language": "en",
        "games": ["dow4"],
        "minimap": null,
        "minimap_colours": {
            "you": "#010203", "allies": ["#040506", "#0a0b0c"], "enemies": ["#070809", "#0d0e0f", "#101112"]
        },
        "accents": {},
        "theme": "glass"
    });
    preferences(&app, Method::PUT, None, &kept.to_string()).await?;

    for bad in ["red", "#12345", "#GGGGGG", "#FF2FD6", "ff2fd6", "12"] {
        let colours =
            format!(r##"{{"you":"{bad}","allies":["#040506","#0a0b0c"],"enemies":["#070809","#0d0e0f","#101112"]}}"##);
        let req = Request::builder()
            .method(Method::PUT)
            .uri("/api/v1/preferences")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(format!(r#"{{"language":"en","minimap_colours":{colours}}}"#)))?;
        let res = app.clone().oneshot(req).await?;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
        let text = String::from_utf8(res.into_body().collect().await?.to_bytes().to_vec())?;
        assert!(text.contains("six lowercase hexadecimal digits"), "{bad}: {text}");
    }
    let (a, b, c) = (r##""#010203""##, r##""#040506""##, r##""#070809""##);
    for (colours, message) in [
        (format!(r#"{{"allies":[{a},{b}],"enemies":[{a},{b},{c}]}}"#), "missing field `you`"),
        (format!(r#"{{"you":{a},"allies":[{a},{b}]}}"#), "missing field `enemies`"),
        (format!(r#"{{"you":{a},"allies":[{a}],"enemies":[{a},{b},{c}]}}"#), "invalid length 1"),
        (format!(r#"{{"you":{a},"allies":[{a},{b}],"enemies":[{a},{b}]}}"#), "invalid length 2"),
        (format!(r#"{{"you":{a},"allies":[{a},"blue"],"enemies":[{a},{b},{c}]}}"#), "six lowercase hexadecimal digits"),
        (
            format!(r##"{{"you":{a},"allies":[{a},{b}],"enemies":[{a},{b},"#0A0B0C"]}}"##),
            "six lowercase hexadecimal digits",
        ),
    ] {
        let req = Request::builder()
            .method(Method::PUT)
            .uri("/api/v1/preferences")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(format!(r#"{{"language":"en","minimap_colours":{colours}}}"#)))?;
        let res = app.clone().oneshot(req).await?;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{colours}");
        let text = String::from_utf8(res.into_body().collect().await?.to_bytes().to_vec())?;
        assert!(text.contains(message), "{colours}: {text}");
    }
    assert_eq!(preferences(&app, Method::GET, None, "").await?, (StatusCode::OK, kept));
    Ok(())
}

#[tokio::test]
async fn the_preferences_need_the_token_like_the_rest_of_the_api() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let unauthorized = (StatusCode::UNAUTHORIZED, json!({ "error": "log in, or send a valid bearer token" }));

    assert_eq!(preferences(&app, Method::GET, None, "").await?, unauthorized);
    assert_eq!(preferences(&app, Method::PUT, None, r#"{"language":"fr"}"#).await?, unauthorized);
    assert_eq!(
        preferences(&app, Method::PUT, Some(TOKEN), r#"{"language":"fr"}"#).await?,
        (
            StatusCode::OK,
            json!({ "language": "fr", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "neon" })
        )
    );
    Ok(())
}

async fn baselines(app: &Router, method: Method, scope: &str, body: &str) -> Result<(StatusCode, Value)> {
    let uri = if scope.is_empty() {
        "/api/v1/record-baselines".to_owned()
    } else {
        format!("/api/v1/record-baselines/{scope}")
    };
    let req = Request::builder().method(method).uri(uri).header(header::CONTENT_TYPE, "application/json");
    let res = app.clone().oneshot(req.body(Body::from(body.to_owned()))?).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes).unwrap_or(Value::Null)))
}

#[tokio::test]
async fn there_is_no_record_baseline_until_one_is_put() -> Result {
    let (app, _dir) = app(None)?;
    assert_eq!(baselines(&app, Method::GET, "", "").await?, (StatusCode::OK, json!({})));
    Ok(())
}

#[tokio::test]
async fn putting_a_record_baseline_stores_it_and_a_second_put_replaces_it() -> Result {
    let (app, _dir) = app(None)?;
    let first = json!({ "wins": 10, "losses": 4, "since": "2026-12-02 10:00:00" });
    let second = json!({ "wins": 12, "losses": 5, "since": null });

    assert_eq!(baselines(&app, Method::PUT, "dow4", &first.to_string()).await?, (StatusCode::OK, first.clone()));
    assert_eq!(baselines(&app, Method::PUT, "all", &first.to_string()).await?, (StatusCode::OK, first.clone()));
    assert_eq!(baselines(&app, Method::PUT, "dow4", &second.to_string()).await?, (StatusCode::OK, second.clone()));
    assert_eq!(baselines(&app, Method::GET, "", "").await?, (StatusCode::OK, json!({ "all": first, "dow4": second })));
    Ok(())
}

#[tokio::test]
async fn deleting_a_record_baseline_answers_204_even_when_there_is_none() -> Result {
    let (app, _dir) = app(None)?;
    let record = json!({ "wins": 10, "losses": 4, "since": null });
    baselines(&app, Method::PUT, "dow4", &record.to_string()).await?;
    baselines(&app, Method::PUT, "all", &record.to_string()).await?;

    assert_eq!(baselines(&app, Method::DELETE, "dow4", "").await?.0, StatusCode::NO_CONTENT);
    assert_eq!(baselines(&app, Method::DELETE, "dow4", "").await?.0, StatusCode::NO_CONTENT);
    assert_eq!(baselines(&app, Method::GET, "", "").await?, (StatusCode::OK, json!({ "all": record })));
    Ok(())
}

#[tokio::test]
async fn an_unknown_scope_or_a_bad_record_is_refused_and_changes_nothing() -> Result {
    let (app, _dir) = app(None)?;
    let record = json!({ "wins": 10, "losses": 4, "since": null }).to_string();

    assert_eq!(baselines(&app, Method::PUT, "chess", &record).await?.0, StatusCode::BAD_REQUEST);
    assert_eq!(baselines(&app, Method::DELETE, "chess", "").await?.0, StatusCode::BAD_REQUEST);
    assert_eq!(
        baselines(&app, Method::PUT, "dow4", r#"{"wins":-1,"losses":0,"since":null}"#).await?.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(baselines(&app, Method::PUT, "dow4", r#"{"wins":1}"#).await?.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(baselines(&app, Method::GET, "", "").await?, (StatusCode::OK, json!({})));
    Ok(())
}

#[tokio::test]
async fn a_record_baseline_survives_a_new_server_on_the_same_folder() -> Result {
    let dir = tempfile::tempdir()?;
    let record = json!({ "wins": 10, "losses": 4, "since": "2026-12-02 10:00:00" });
    let first = router(AppState::new(Store::open(dir.path())?, None)?);
    baselines(&first, Method::PUT, "all", &record.to_string()).await?;
    drop(first);

    let second = router(AppState::new(Store::open(dir.path())?, None)?);
    assert_eq!(baselines(&second, Method::GET, "", "").await?, (StatusCode::OK, json!({ "all": record })));
    Ok(())
}

#[tokio::test]
async fn the_record_baselines_need_the_token_like_the_rest_of_the_api() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let unauthorized = (StatusCode::UNAUTHORIZED, json!({ "error": "log in, or send a valid bearer token" }));

    assert_eq!(baselines(&app, Method::GET, "", "").await?, unauthorized);
    assert_eq!(baselines(&app, Method::PUT, "all", r#"{"wins":1,"losses":0,"since":null}"#).await?, unauthorized);
    assert_eq!(baselines(&app, Method::DELETE, "all", "").await?, unauthorized);
    Ok(())
}
