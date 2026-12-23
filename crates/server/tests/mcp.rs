mod common;
#[path = "common/model.rs"]
mod model;
#[path = "common/recording.rs"]
mod recording;
#[path = "common/synthetic.rs"]
mod synthetic;

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use common::{TOKEN, app, log_a_b};
use http_body_util::BodyExt;
use model::{Fake, completion, fake_model};
use recording::{ffmpeg_on_path, test_video, upload};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};
use synthetic::match_log;
use tokio::net::TcpListener;
use tower::ServiceExt as _;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// The router serves over TCP for the MCP client. The same router answers the HTTP routes in process.
async fn started() -> Result<(Router, SocketAddr, tempfile::TempDir)> {
    let (router, dir) = app(Some(TOKEN))?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let served = router.clone();
    tokio::spawn(async move { axum::serve(listener, served).await });

    let ingest = Request::builder()
        .method("POST")
        .uri("/api/v1/logs/dow4")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .body(Body::from(log_a_b()))?;
    router.clone().oneshot(ingest).await?;
    Ok((router, addr, dir))
}

async fn http_json(router: &Router, uri: &str) -> Result<Value> {
    let req =
        Request::builder().uri(uri).header(header::AUTHORIZATION, format!("Bearer {TOKEN}")).body(Body::empty())?;
    let bytes = router.clone().oneshot(req).await?.into_body().collect().await?.to_bytes();
    Ok(serde_json::from_slice(&bytes)?)
}

fn transport(addr: SocketAddr, token: &str) -> StreamableHttpClientTransport<reqwest::Client> {
    StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(format!("http://{addr}/mcp")).auth_header(token),
    )
}

fn arguments(value: Value) -> serde_json::Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn payload(result: &CallToolResult) -> Result<Value> {
    let blocks = serde_json::to_value(&result.content)?;
    let text = blocks[0]["text"].as_str().ok_or("tool result has no text block")?;
    Ok(serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_owned())))
}

#[tokio::test]
async fn tools_return_the_json_of_the_http_routes() -> Result {
    let (router, addr, _dir) = started().await?;
    let client = ().serve(transport(addr, TOKEN)).await?;

    let mut names: Vec<String> = client.list_all_tools().await?.into_iter().map(|t| t.name.to_string()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "compare_loadout",
            "get_frames",
            "get_knowledge",
            "get_match",
            "get_reference_build",
            "list_matches",
            "review_status",
            "save_coaching",
            "start_review"
        ]
    );

    let listed = client
        .call_tool(CallToolRequestParams::new("list_matches").with_arguments(arguments(json!({ "limit": 1 }))))
        .await?;
    assert_eq!(payload(&listed)?, http_json(&router, "/api/v1/matches?limit=1").await?);
    assert_eq!(payload(&listed)?[0]["id"], "B");

    let one = client
        .call_tool(
            CallToolRequestParams::new("get_match").with_arguments(arguments(json!({ "game": "dow4", "id": "A" }))),
        )
        .await?;
    assert_eq!(payload(&one)?, http_json(&router, "/api/v1/matches/dow4/A").await?);
    assert_eq!(payload(&one)?["summary"]["outcome"], "win");
    Ok(())
}

#[tokio::test]
async fn knowledge_follows_the_matchup() -> Result {
    let (_router, addr, _dir) = started().await?;
    let client = ().serve(transport(addr, TOKEN)).await?;
    let files = |v: &Value| -> Vec<String> {
        v["docs"].as_array().into_iter().flatten().filter_map(|d| d["file"].as_str().map(str::to_owned)).collect()
    };

    let by_roles = client
        .call_tool(
            CallToolRequestParams::new("get_knowledge")
                .with_arguments(arguments(json!({ "game": "dow4", "roles": ["necrons", "orks"] }))),
        )
        .await?;
    let by_roles = payload(&by_roles)?;
    assert_eq!(
        files(&by_roles),
        [
            "patches.md",
            "core-mechanics.md",
            "maps.md",
            "replay-rubric.md",
            "necrons.md",
            "necrons-units.md",
            "build-orders-necrons.md",
            "orks.md",
            "orks-units.md",
            "build-orders-orks.md",
            "matchup-orks-necrons.md"
        ]
    );
    assert_eq!(by_roles["game_version"], "1.0.8");

    let unknown_match = client
        .call_tool(
            CallToolRequestParams::new("get_knowledge")
                .with_arguments(arguments(json!({ "game": "dow4", "match_id": "nope" }))),
        )
        .await?;
    assert_eq!(unknown_match.is_error, Some(true));
    Ok(())
}

#[tokio::test]
async fn knowledge_with_a_map_adds_the_notes_of_that_dungeon() -> Result {
    let (_router, addr, _dir) = started().await?;
    let client = ().serve(transport(addr, TOKEN)).await?;
    let ask =
        client
            .call_tool(CallToolRequestParams::new("get_knowledge").with_arguments(arguments(
                json!({ "game": "wow", "roles": ["death_knight_unholy"], "map": "murder_row" }),
            )))
            .await?;
    let files: Vec<String> = payload(&ask)?["docs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d["file"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(files, ["death-knight-unholy.md", "death-knight-unholy-gear.md", "dungeon-murder-row.md"]);
    Ok(())
}

#[tokio::test]
async fn knowledge_for_a_match_is_cut_to_the_local_players_opponents() -> Result {
    let (router, addr, _dir) = started().await?;
    let ingest = Request::builder()
        .method("POST")
        .uri("/api/v1/logs/dow4")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .body(Body::from(match_log("M", 120, &[])))?;
    router.clone().oneshot(ingest).await?;
    let client = ().serve(transport(addr, TOKEN)).await?;
    let files = |v: &Value| -> Vec<String> {
        v["docs"].as_array().into_iter().flatten().filter_map(|d| d["file"].as_str().map(str::to_owned)).collect()
    };
    let matchups = |v: &Value| -> Vec<String> { files(v).into_iter().filter(|f| f.starts_with("matchup-")).collect() };

    let by_match = client
        .call_tool(
            CallToolRequestParams::new("get_knowledge")
                .with_arguments(arguments(json!({ "game": "dow4", "match_id": "M" }))),
        )
        .await?;
    assert_eq!(matchups(&payload(&by_match)?), ["matchup-orks-necrons.md", "matchup-necrons-adeptus-mechanicus.md"]);

    let by_roles = client
        .call_tool(CallToolRequestParams::new("get_knowledge").with_arguments(arguments(
            json!({ "game": "dow4", "roles": ["necrons", "space_marines", "orks", "adeptus_mechanicus"] }),
        )))
        .await?;
    assert_eq!(files(&payload(&by_roles)?).iter().filter(|f| f.starts_with("matchup-")).count(), 6);
    Ok(())
}

#[tokio::test]
async fn knowledge_carries_the_players_language() -> Result {
    let (router, addr, _dir) = started().await?;
    let client = ().serve(transport(addr, TOKEN)).await?;
    let knowledge = || {
        CallToolRequestParams::new("get_knowledge").with_arguments(arguments(json!({ "game": "dow4", "roles": [] })))
    };

    assert_eq!(payload(&client.call_tool(knowledge()).await?)?["language"], "en");

    let put = Request::builder()
        .method("PUT")
        .uri("/api/v1/preferences")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"language":"fr"}"#))?;
    router.clone().oneshot(put).await?;

    let answer = payload(&client.call_tool(knowledge()).await?)?;
    assert_eq!(answer["language"], "fr");
    assert_eq!(answer["game_version"], "1.0.8");
    Ok(())
}

#[tokio::test]
async fn saved_coaching_shows_up_on_the_match() -> Result {
    let (router, addr, _dir) = started().await?;
    let client = ().serve(transport(addr, TOKEN)).await?;
    let save = |coaching: Value| {
        CallToolRequestParams::new("save_coaching")
            .with_arguments(arguments(json!({ "game": "dow4", "match_id": "A", "coaching": coaching })))
    };

    let saved = client
        .call_tool(save(json!({ "summary": "Clean win.", "chapters": [{
            "start_s": 0, "end_s": 0, "title": "Opening", "tone": "good", "note": "Fast first capture.",
            "annotations": [{ "shape": "circle", "center": { "x": 50, "y": 50 }, "radius": 10 }] }] })))
        .await?;
    assert_eq!(saved.is_error, Some(false));
    let m = http_json(&router, "/api/v1/matches/dow4/A").await?;
    assert_eq!(m["coaching"][0]["id"], payload(&saved)?["id"]);
    assert_eq!(m["coaching"][0]["chapters"][0]["annotations"][0]["shape"], "circle");

    let invalid = client.call_tool(save(json!({ "summary": "" }))).await?;
    assert_eq!(invalid.is_error, Some(true));
    assert_eq!(payload(&invalid)?, json!("invalid coaching: summary is empty"));
    Ok(())
}

#[tokio::test]
async fn caller_mistakes_come_back_as_readable_tool_errors() -> Result {
    let (_router, addr, _dir) = started().await?;
    let client = ().serve(transport(addr, TOKEN)).await?;

    let unknown = client
        .call_tool(CallToolRequestParams::new("list_matches").with_arguments(arguments(json!({ "game": "chess" }))))
        .await?;
    assert_eq!(unknown.is_error, Some(true));
    assert_eq!(payload(&unknown)?, json!("unknown game `chess`"));

    let missing = client
        .call_tool(
            CallToolRequestParams::new("get_match").with_arguments(arguments(json!({ "game": "dow4", "id": "nope" }))),
        )
        .await?;
    assert_eq!(missing.is_error, Some(true));
    assert_eq!(payload(&missing)?, json!("no dow4 match `nope`"));
    Ok(())
}

#[tokio::test]
async fn the_endpoint_refuses_a_client_without_the_token() -> Result {
    let (_router, addr, _dir) = started().await?;
    assert!(().serve(transport(addr, "wrong")).await.is_err());
    Ok(())
}

const UNKNOWN_FORMAT_LEGEND: &str = "minimap colours: you #00ff00, allies #0000ff #00ffff, enemies #ff0000 #ffff00 #ff00ff (match format unknown: the colours that show are the ones in use)";

const NO_COLOURS: &str =
    "minimap colours not set: tell groups apart by colour but do not say which side is the player's";

fn frames(match_id: &str, times_s: Value) -> CallToolRequestParams {
    CallToolRequestParams::new("get_frames")
        .with_arguments(arguments(json!({ "game": "dow4", "match_id": match_id, "times_s": times_s })))
}

#[tokio::test]
async fn frames_reject_a_bad_request_and_a_match_without_recording() -> Result {
    let (_router, addr, _dir) = started().await?;
    let client = ().serve(transport(addr, TOKEN)).await?;

    let none = client.call_tool(frames("A", json!([]))).await?;
    assert_eq!(none.is_error, Some(true));
    assert_eq!(payload(&none)?, json!("times_s needs 1 to 6 match seconds, got 0"));

    let many = client.call_tool(frames("A", json!([1, 2, 3, 4, 5, 6, 7]))).await?;
    assert_eq!(many.is_error, Some(true));
    assert_eq!(payload(&many)?, json!("times_s needs 1 to 6 match seconds, got 7"));

    let negative = client.call_tool(frames("A", json!([-1]))).await?;
    assert_eq!(negative.is_error, Some(true));
    assert_eq!(payload(&negative)?, json!("times_s must be match seconds of 0 or more, got -1"));

    let unrecorded = client.call_tool(frames("A", json!([10]))).await?;
    assert_eq!(unrecorded.is_error, Some(true));
    assert_eq!(payload(&unrecorded)?, json!("no recording for this match"));

    let unknown = client.call_tool(frames("nope", json!([10]))).await?;
    assert_eq!(unknown.is_error, Some(true));
    assert_eq!(payload(&unknown)?, json!("no dow4 match `nope`"));
    Ok(())
}

/// `(width, height)` from the start-of-frame marker of a baseline or progressive JPEG.
fn jpeg_size(jpeg: &[u8]) -> Option<(u16, u16)> {
    let at = jpeg.windows(2).position(|w| w[0] == 0xFF && (w[1] == 0xC0 || w[1] == 0xC2))?;
    let sof = jpeg.get(at + 5..at + 9)?;
    Some((u16::from_be_bytes([sof[2], sof[3]]), u16::from_be_bytes([sof[0], sof[1]])))
}

#[tokio::test]
async fn frames_come_back_as_text_then_jpeg_in_the_order_asked() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (router, addr, dir) = started().await?;
    upload(&router, "A", &test_video(dir.path(), 10)?, Some(TOKEN)).await?;
    let client = ().serve(transport(addr, TOKEN)).await?;

    let reply = client.call_tool(frames("A", json!([65.5, 2, 100000]))).await?;
    assert_eq!(reply.is_error, Some(false));
    let blocks = serde_json::to_value(&reply.content)?;
    let kinds: Vec<&str> = blocks.as_array().into_iter().flatten().filter_map(|b| b["type"].as_str()).collect();
    assert_eq!(kinds, ["text", "text", "text", "image", "text"]);
    assert_eq!(blocks[0]["text"], NO_COLOURS);
    assert_eq!(blocks[1]["text"], "no video at 1:05");
    assert_eq!(blocks[2]["text"], "match 0:02 (2 s)");
    assert_eq!(blocks[3]["mimeType"], "image/jpeg");
    assert_eq!(blocks[4]["text"], "no video at 1666:40");

    let jpeg = BASE64.decode(blocks[3]["data"].as_str().ok_or("no image data")?)?;
    assert_eq!(jpeg[..2], [0xFF, 0xD8]);
    assert_eq!(jpeg_size(&jpeg), Some((480, 480)));

    let mut screen = frames("A", json!([2]));
    screen.arguments.get_or_insert_default().insert("view".into(), json!("screen"));
    let reply = client.call_tool(screen).await?;
    let blocks = serde_json::to_value(&reply.content)?;
    assert_eq!(blocks.as_array().map(Vec::len), Some(2));
    assert_eq!(blocks[0]["text"], "match 0:02 (2 s)");
    let jpeg = BASE64.decode(blocks[1]["data"].as_str().ok_or("no image data")?)?;
    assert_eq!(jpeg_size(&jpeg), Some((1280, 720)));
    Ok(())
}

async fn put_preferences(router: &Router, body: Value) -> Result {
    let req = Request::builder()
        .method(Method::PUT)
        .uri("/api/v1/preferences")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))?;
    assert_eq!(router.clone().oneshot(req).await?.status(), StatusCode::OK);
    Ok(())
}

async fn minimap_size(client: &rmcp::service::RunningService<rmcp::RoleClient, ()>) -> Result<Option<(u16, u16)>> {
    let reply = client.call_tool(frames("A", json!([2]))).await?;
    let blocks = serde_json::to_value(&reply.content)?;
    let jpeg = BASE64.decode(blocks[2]["data"].as_str().ok_or("no image data")?)?;
    Ok(jpeg_size(&jpeg))
}

#[tokio::test]
async fn the_minimap_follows_the_box_the_player_saved() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (router, addr, dir) = started().await?;
    upload(&router, "A", &test_video(dir.path(), 10)?, Some(TOKEN)).await?;
    let client = ().serve(transport(addr, TOKEN)).await?;
    assert_eq!(minimap_size(&client).await?, Some((480, 480)));

    let half = json!({ "left": 0, "top": 50, "width": 50, "height": 50 });
    put_preferences(&router, json!({ "language": "en", "minimap": half })).await?;
    assert_eq!(minimap_size(&client).await?, Some((480, 270)));

    let tall = json!({ "left": 10, "top": 10, "width": 10, "height": 40 });
    put_preferences(&router, json!({ "language": "en", "minimap": tall })).await?;
    assert_eq!(minimap_size(&client).await?, Some((213, 480)));

    put_preferences(&router, json!({ "language": "en", "minimap": null })).await?;
    assert_eq!(minimap_size(&client).await?, Some((480, 480)));
    Ok(())
}

#[tokio::test]
async fn the_minimap_legend_comes_first_with_the_colours_the_player_saved() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (router, addr, dir) = started().await?;
    upload(&router, "A", &test_video(dir.path(), 10)?, Some(TOKEN)).await?;
    let client = ().serve(transport(addr, TOKEN)).await?;

    let first_blocks = |reply: CallToolResult| -> Result<(Vec<String>, Vec<String>)> {
        let blocks = serde_json::to_value(&reply.content)?;
        let blocks = blocks.as_array().cloned().unwrap_or_default();
        let kinds = blocks.iter().filter_map(|b| b["type"].as_str().map(str::to_owned)).collect();
        let texts = blocks.iter().filter_map(|b| b["text"].as_str().map(str::to_owned)).collect();
        Ok((kinds, texts))
    };

    let (kinds, texts) = first_blocks(client.call_tool(frames("A", json!([2, 100000]))).await?)?;
    assert_eq!(kinds, ["text", "text", "image", "text"]);
    assert_eq!(texts, [NO_COLOURS, "match 0:02 (2 s)", "no video at 1666:40"]);

    put_preferences(&router, json!({ "language": "en", "minimap_colours": six_colours() })).await?;
    let (kinds, texts) = first_blocks(client.call_tool(frames("A", json!([2, 100000]))).await?)?;
    assert_eq!(kinds, ["text", "text", "image", "text"]);
    assert_eq!(texts, [UNKNOWN_FORMAT_LEGEND, "match 0:02 (2 s)", "no video at 1666:40"]);

    put_preferences(&router, json!({ "language": "en", "minimap_colours": null })).await?;
    let (_, texts) = first_blocks(client.call_tool(frames("A", json!([2]))).await?)?;
    assert_eq!(texts[0], NO_COLOURS);
    Ok(())
}

fn six_colours() -> Value {
    json!({ "you": "#00ff00", "allies": ["#0000ff", "#00ffff"], "enemies": ["#ff0000", "#ffff00", "#ff00ff"] })
}

/// A match of `players`, `(user id, team)`, whose recording is the local player's `local`, if any.
async fn ingest_match(router: &Router, session: &str, players: &[(&str, &str)], local: Option<&str>) -> Result {
    let list = players
        .iter()
        .enumerate()
        .map(|(slot, (id, team))| {
            format!(
                r#"{{"UserId":"{id}","SlotOrderId":{slot},"IsAi":false,"Properties":{{"Team":"{team}","Faction":"1"}}}}"#
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let who = local.map(|id| format!(r#""PlayerId":"{id}","#)).unwrap_or_default();
    let log = format!(
        "x Telemetry Event sent: multiplayer_game_started\n{{\"GameSessionId\":\"{session}\",\"Timestamp\":\"12/05/2026 10:00:00\",{who}\"Players\":[{list}]}}\n"
    );
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/logs/dow4")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .body(Body::from(log))?;
    assert_eq!(router.clone().oneshot(req).await?.status(), StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn the_minimap_legend_uses_the_colours_the_match_format_needs() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (router, addr, dir) = started().await?;
    let client = ().serve(transport(addr, TOKEN)).await?;
    put_preferences(&router, json!({ "language": "en", "minimap_colours": six_colours() })).await?;

    let one_v_one = [("p1", "1"), ("p2", "2")];
    let two_v_two = [("p1", "1"), ("p2", "1"), ("p3", "2"), ("p4", "2")];
    let three_v_three = [("p1", "1"), ("p2", "1"), ("p3", "1"), ("p4", "2"), ("p5", "2"), ("p6", "2")];
    let second_team_local = [("p1", "1"), ("p2", "2"), ("p3", "2"), ("p4", "1")];
    let cases = [
        ("V1", &one_v_one[..], Some("p1"), "minimap colours: you #00ff00, allies none, enemies #ff0000"),
        ("V2", &two_v_two[..], Some("p1"), "minimap colours: you #00ff00, allies #0000ff, enemies #ff0000 #ffff00"),
        (
            "V3",
            &three_v_three[..],
            Some("p1"),
            "minimap colours: you #00ff00, allies #0000ff #00ffff, enemies #ff0000 #ffff00 #ff00ff",
        ),
        (
            "V4",
            &second_team_local[..],
            Some("p3"),
            "minimap colours: you #00ff00, allies #0000ff, enemies #ff0000 #ffff00",
        ),
        (
            "V5",
            &two_v_two[..],
            None,
            "minimap colours: you #00ff00, allies #0000ff #00ffff, enemies #ff0000 #ffff00 #ff00ff (match format unknown: the colours that show are the ones in use)",
        ),
    ];
    for (at, (session, players, local, legend)) in cases.into_iter().enumerate() {
        ingest_match(&router, session, players, local).await?;
        upload(&router, session, &test_video(dir.path(), 10 + u32::try_from(at)?)?, Some(TOKEN)).await?;
        let reply = client.call_tool(frames(session, json!([2]))).await?;
        let blocks = serde_json::to_value(&reply.content)?;
        assert_eq!(blocks[0]["text"], legend, "{session}");
        assert_eq!(blocks[1]["text"], "match 0:02 (2 s)", "{session}");
    }
    Ok(())
}

const HOST: &str = "studio.test";
const PASSWORD: &str = "correct horse battery";
const NO_MODEL: &str = "no review model is configured: the player sets one in the Studio settings";

/// One HTTP call as a browser or a machine, with the credential header it carries. Returns the status, the
/// JSON body and the cookie a login set.
async fn call_json(
    router: &Router,
    method: &str,
    uri: &str,
    credential: (header::HeaderName, String),
    body: Value,
) -> Result<(StatusCode, Value, String)> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, HOST)
        .header(header::ORIGIN, format!("http://{HOST}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header(credential.0, credential.1)
        .body(Body::from(body.to_string()))?;
    let response = router.clone().oneshot(request).await?;
    let status = response.status();
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .unwrap_or_default()
        .to_owned();
    let bytes = response.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes).unwrap_or(Value::Null), cookie))
}

/// Creates the admin, optionally sets the review model, and returns a device token: what an MCP client holds.
async fn device_token(router: &Router, model: Option<SocketAddr>) -> Result<String> {
    let bootstrap = (header::AUTHORIZATION, format!("Bearer {TOKEN}"));
    let admin = json!({ "username": "Admin", "password": PASSWORD });
    let (status, _, cookie) = call_json(router, "POST", "/api/v1/auth/setup", bootstrap, admin).await?;
    assert_eq!(status, StatusCode::CREATED);
    let session = || (header::COOKIE, cookie.clone());
    if let Some(addr) = model {
        let agent = json!({ "url": format!("http://{addr}/v1"), "model": "hermes-agent", "token": "sk-test" });
        let (status, ..) = call_json(router, "PUT", "/api/v1/agent", session(), agent).await?;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, created, _) =
        call_json(router, "POST", "/api/v1/auth/devices", session(), json!({ "name": "Hermes MCP" })).await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(created["token"].as_str().ok_or("no device token")?.to_owned())
}

fn review_of(game: &str, match_id: &str, tool: &str) -> CallToolRequestParams {
    CallToolRequestParams::new(tool.to_owned()).with_arguments(arguments(json!({ "game": game, "match_id": match_id })))
}

/// Polls `review_status` until the review leaves `running`.
async fn settled(client: &rmcp::service::RunningService<rmcp::RoleClient, ()>, match_id: &str) -> Result<Value> {
    for _ in 0..200 {
        let now = payload(&client.call_tool(review_of("dow4", match_id, "review_status")).await?)?;
        if now["state"] != "running" {
            return Ok(now);
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Err("the review never settled".into())
}

/// Waits until the fake model has received `n` requests.
async fn received(fake: &Fake, n: usize) -> Result {
    for _ in 0..200 {
        if fake.requests() >= n {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Err("the model never received the request".into())
}

#[tokio::test]
async fn a_device_token_starts_one_review_and_polls_it_to_done_with_its_cost() -> Result {
    let (router, addr, _dir) = started().await?;
    let (fake, model_addr) = fake_model(
        vec![completion(
            json!({ "summary": "Lost the economy race.", "chapters": [], "diagrams": [], "video": null }),
            1200,
            300,
        )],
        true,
    )
    .await?;
    let release = fake.release.clone().ok_or("the fake model is not held")?;
    let device = device_token(&router, Some(model_addr)).await?;
    let client = ().serve(transport(addr, &device)).await?;

    let idle = client.call_tool(review_of("dow4", "A", "review_status")).await?;
    assert_eq!((idle.is_error, payload(&idle)?), (Some(false), json!({ "state": "idle" })));

    let started = client.call_tool(review_of("dow4", "A", "start_review")).await?;
    assert_eq!(started.is_error, Some(false));
    let started = payload(&started)?;
    assert_eq!(started["state"], "running");
    received(&fake, 1).await?;

    let again = payload(&client.call_tool(review_of("dow4", "A", "start_review")).await?)?;
    assert_eq!(again, started);
    let running = payload(&client.call_tool(review_of("dow4", "A", "review_status")).await?)?;
    assert_eq!(running, started);
    let other = payload(&client.call_tool(review_of("dow4", "B", "review_status")).await?)?;
    assert_eq!(other, json!({ "state": "idle" }));

    release.notify_one();
    let done = settled(&client, "A").await?;
    assert_eq!(done["state"], "done");
    assert_eq!(done["usage"], json!({ "prompt_tokens": 1200, "completion_tokens": 300 }));
    assert!(done["finished_at"].as_i64() >= started["started_at"].as_i64());

    assert_eq!(fake.requests(), 1);
    let seen = fake.seen();
    assert_eq!(seen[0].path, "/v1/chat/completions");
    assert_eq!(seen[0].authorization.as_deref(), Some("Bearer sk-test"));
    assert_eq!(seen[0].body["model"], "hermes-agent");

    let reviewed = client
        .call_tool(
            CallToolRequestParams::new("get_match").with_arguments(arguments(json!({ "game": "dow4", "id": "A" }))),
        )
        .await?;
    assert_eq!(payload(&reviewed)?["coaching"][0]["summary"], "Lost the economy race.");
    Ok(())
}

#[tokio::test]
async fn a_failed_review_reports_its_reason_and_cost_over_mcp() -> Result {
    let (router, addr, _dir) = started().await?;
    let (_fake, model_addr) =
        fake_model(vec![(StatusCode::INTERNAL_SERVER_ERROR, "model exploded".to_owned())], false).await?;
    let device = device_token(&router, Some(model_addr)).await?;
    let client = ().serve(transport(addr, &device)).await?;

    client.call_tool(review_of("dow4", "B", "start_review")).await?;

    let failed = settled(&client, "B").await?;
    assert_eq!(failed["state"], "failed");
    assert_eq!(failed["reason"], "HTTP 500 Internal Server Error: model exploded");
    assert_eq!(failed["usage"], json!({ "prompt_tokens": 0, "completion_tokens": 0 }));
    Ok(())
}

#[tokio::test]
async fn starting_a_review_without_a_model_is_a_tool_error_the_agent_can_read() -> Result {
    let (router, addr, _dir) = started().await?;
    let device = device_token(&router, None).await?;
    let client = ().serve(transport(addr, &device)).await?;

    let refused = client.call_tool(review_of("dow4", "A", "start_review")).await?;

    assert_eq!(refused.is_error, Some(true));
    assert_eq!(payload(&refused)?, json!(NO_MODEL));
    let status = client.call_tool(review_of("dow4", "A", "review_status")).await?;
    assert_eq!(payload(&status)?, json!({ "state": "idle" }));
    Ok(())
}

#[tokio::test]
async fn the_review_tools_refuse_an_unknown_match_like_get_match() -> Result {
    let (router, addr, _dir) = started().await?;
    let (fake, model_addr) = fake_model(vec![], false).await?;
    let device = device_token(&router, Some(model_addr)).await?;
    let client = ().serve(transport(addr, &device)).await?;

    for tool in ["start_review", "review_status"] {
        let missing = client.call_tool(review_of("dow4", "nope", tool)).await?;
        assert_eq!(missing.is_error, Some(true), "{tool}");
        assert_eq!(payload(&missing)?, json!("no dow4 match `nope`"), "{tool}");
        let unknown = client.call_tool(review_of("chess", "A", tool)).await?;
        assert_eq!(unknown.is_error, Some(true), "{tool}");
        assert_eq!(payload(&unknown)?, json!("unknown game `chess`"), "{tool}");
    }
    assert_eq!(fake.requests(), 0);
    Ok(())
}
