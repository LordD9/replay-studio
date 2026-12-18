mod common;

use std::net::SocketAddr;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use common::{TOKEN, app, log_a_b};
use http_body_util::BodyExt;
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};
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
    assert_eq!(names, ["get_knowledge", "get_match", "list_matches", "save_coaching"]);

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
            "orks.md",
            "orks-units.md"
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
