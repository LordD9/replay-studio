//! Reference builds from parses.gg, against a local mock that serves the real answers saved in `tests/fixtures/parses`
//! (fetched from https://parses.gg/api on 2026-12-22 and 23, see each file's `_fixture` header). Nothing here
//! reaches the network. Issue #158.
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};
use server::parses::{Client, Error, KeystoneLevel, Reference, Spec, THIN_SAMPLE, compare_loadout, reference_build};
use server::{AppState, router};
use store::Store;
use studio::Game;
use tokio::net::TcpListener;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const TALENTS_B10: &str = include_str!("fixtures/parses/talents-252-b10.json");
const GEAR_B10: &str = include_str!("fixtures/parses/gear-252-b10.json");
const TALENTS_B20: &str = include_str!("fixtures/parses/talents-252-b20.json");
const GEAR_B20: &str = include_str!("fixtures/parses/gear-252-b20.json");
const TALENTS_262_B10: &str = include_str!("fixtures/parses/talents-262-b10.json");
const GEAR_262_B10: &str = include_str!("fixtures/parses/gear-262-b10.json");
const BUILDS: &str = include_str!("fixtures/parses/builds.json");
/// A real +10 The Blinding Vale of an Elemental Shaman, see `crates/wow/tests/fixtures/README.md`.
const BLINDING_VALE: &[u8] = include_bytes!("../../wow/tests/fixtures/the-blinding-vale-10.txt.gz");
const BLINDING_VALE_ID: &str = "2026-08-19T20:00:50-584";

const B10_QUERY: &str = "partition=12.1&cohort=all";

#[derive(Clone)]
struct Upstream {
    requests: Arc<Mutex<Vec<String>>>,
    /// The body of `GET /api/builds`.
    listing: Arc<str>,
    broken: bool,
}

impl Upstream {
    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

async fn answer(State(upstream): State<Upstream>, uri: Uri) -> Response {
    upstream.requests.lock().unwrap_or_else(PoisonError::into_inner).push(uri.to_string());
    if upstream.broken {
        return (StatusCode::INTERNAL_SERVER_ERROR, "upstream is down").into_response();
    }
    let body = match uri.path() {
        "/api/builds" => upstream.listing.to_string(),
        "/api/builds/252/b10/talents" => TALENTS_B10.to_owned(),
        "/api/builds/252/b10/gear" => GEAR_B10.to_owned(),
        "/api/builds/252/b20/talents" => TALENTS_B20.to_owned(),
        "/api/builds/252/b20/gear" => GEAR_B20.to_owned(),
        "/api/builds/262/b10/talents" => TALENTS_262_B10.to_owned(),
        "/api/builds/262/b10/gear" => GEAR_262_B10.to_owned(),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, "application/json")], body).into_response()
}

async fn mock(broken: bool) -> Result<(Upstream, Client)> {
    // The real answer is the bare array, which the fixture wraps in `rows` to carry its header.
    let listing = serde_json::from_str::<Value>(BUILDS)?["rows"].to_string().into();
    let upstream = Upstream { requests: Arc::default(), listing, broken };
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let app = Router::new().fallback(answer).with_state(upstream.clone());
    tokio::spawn(async move { axum::serve(listener, app).await });
    let client = Client::with_base_url(&format!("http://{addr}/api"))?.with_min_gap(Duration::ZERO);
    Ok((upstream, client))
}

fn unholy() -> Result<&'static Spec> {
    Ok(Spec::find("Unholy Death Knight")?)
}

async fn reference(client: &Client, spec: &Spec, level: u32) -> Result<Reference> {
    Ok(reference_build(client, spec, KeystoneLevel::new(level)?).await?)
}

fn json_of(reference: &Reference) -> Result<Value> {
    Ok(serde_json::to_value(reference)?)
}

#[tokio::test]
async fn unholy_at_key_12_reads_the_band_with_its_sample() -> Result {
    let (upstream, client) = mock(false).await?;
    let answer = json_of(&reference(&client, unholy()?, 12).await?)?;

    assert_eq!(answer["status"], "found");
    assert_eq!(answer["source"], "parses.gg");
    assert_eq!(answer["spec"], json!({ "id": 252, "name": "Unholy", "class": "Death Knight" }));
    assert_eq!(answer["keystone_level"], 12);
    assert_eq!(
        answer["bracket"],
        json!({
            "tier": "b10",
            "partition": "12.1",
            "levels": { "from": 10, "to": 19 },
            "contains_level": true,
            "parses": 234,
        })
    );
    assert_eq!(answer["sample"], 234);
    assert_eq!(answer["thin"], false);
    assert_eq!(answer["distinct_builds"], 111);

    let talents = answer["talents"].as_array().unwrap();
    assert_eq!(talents.len(), 3);
    assert_eq!(
        talents[0],
        json!({
            "export_code": "CwPAAAAAAAAAAAAAAAAAAAAAAAYmhZMGDz2MzMTz2MzYMjBAAAAAAAgZGDDAWmxMzmZGzMjBGYGbassBYbwGGwMAMmZGzgZGMmxA",
            "count": 25,
            "share": 0.107,
            "median_throughput": 204524.0,
        })
    );
    assert_eq!((talents[1]["count"].clone(), talents[1]["share"].clone()), (json!(14), json!(0.06)));
    assert_eq!((talents[2]["count"].clone(), talents[2]["median_throughput"].clone()), (json!(13), json!(249043.0)));

    let gear = &answer["gear"];
    assert_eq!((gear["sample"].clone(), gear["avg_item_level"].clone()), (json!(234), json!(312.8)));
    assert_eq!(gear["slots"].as_array().unwrap().len(), 15);
    assert_eq!(
        gear["slots"][0],
        json!({
            "slot": "Head",
            "items": [
                { "item_id": 271474, "name": "Baleful Grave-Knight's Casque", "count": 181, "share": 0.774, "avg_item_level": 317.8 },
                { "item_id": 249970, "name": "Relentless Rider's Crown", "count": 41, "share": 0.175, "avg_item_level": 288.7 },
                { "item_id": 251229, "name": "Visor of the Predator", "count": 5, "share": 0.021, "avg_item_level": 313.0 },
            ],
            "enchants": [
                { "id": 8017, "name": "Enchant Helm - Empowered Rune of Avoidance R2", "count": 103, "share": 0.44 },
                { "id": 7991, "name": "Enchant Helm - Empowered Blessing of Speed R2", "count": 76, "share": 0.325 },
            ],
            "enchanted": 0.85,
        })
    );
    assert_eq!(gear["slots"][1]["enchants"], json!([]));
    assert_eq!(
        gear["gems"][0],
        json!({ "id": 240908, "name": "Flawless Masterful Garnet", "count": 296, "share": 0.331 })
    );

    assert_eq!(
        upstream.requests(),
        [
            "/api/builds".to_owned(),
            format!("/api/builds/252/b10/talents?{B10_QUERY}"),
            format!("/api/builds/252/b10/gear?{B10_QUERY}"),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn the_typed_answer_keeps_the_picks_for_a_later_comparison() -> Result {
    let (_upstream, client) = mock(false).await?;
    let Reference::Found(found) = reference(&client, unholy()?, 12).await? else {
        return Err("no reference".into());
    };
    let first = &found.talents[0];
    assert_eq!(first.picks.len(), 77);
    assert_eq!((first.picks[0].node_id, first.picks[0].entry_id, first.picks[0].rank), (76044, 96172, 1));
    assert!(json_of(&Reference::Found(found))?.to_string().find("76044").is_none(), "picks stay out of the JSON");
    Ok(())
}

#[tokio::test]
async fn a_sample_under_the_threshold_is_thin() -> Result {
    assert_eq!(THIN_SAMPLE, 20);
    let (_upstream, client) = mock(false).await?;
    // Band b20 runs from level 20 up with no ceiling. parses.gg holds one parse in it.
    let answer = json_of(&reference(&client, unholy()?, 27).await?)?;
    assert_eq!(answer["status"], "found");
    assert_eq!(
        answer["bracket"],
        json!({ "tier": "b20", "partition": "12.1", "levels": { "from": 20, "to": null }, "contains_level": true, "parses": 1 })
    );
    assert_eq!((answer["sample"].clone(), answer["thin"].clone()), (json!(1), json!(true)));
    assert_eq!(answer["talents"].as_array().unwrap().len(), 1);
    assert_eq!(answer["talents"][0]["share"], 1.0);
    Ok(())
}

#[tokio::test]
async fn the_newest_season_wins_over_an_older_exact_level() -> Result {
    let (_upstream, client) = mock(false).await?;
    // 12.0 holds an exact `k12` tier with 26 parses, 12.1 the band `b10` that also covers 12.
    let answer = json_of(&reference(&client, unholy()?, 12).await?)?;
    assert_eq!(
        (answer["bracket"]["tier"].clone(), answer["bracket"]["partition"].clone()),
        (json!("b10"), json!("12.1"))
    );
    Ok(())
}

#[tokio::test]
async fn a_tier_with_no_published_build_is_no_data_not_an_error() -> Result {
    let (upstream, client) = mock(false).await?;
    // The listing has Unholy parses in b2 (key levels 2 to 9), and the build endpoints answer 404 for it.
    let answer = json_of(&reference(&client, unholy()?, 5).await?)?;
    assert_eq!(
        answer,
        json!({
            "status": "no_data",
            "source": "parses.gg",
            "spec": { "id": 252, "name": "Unholy", "class": "Death Knight" },
            "keystone_level": 5,
            "reason": "no_build_published",
        })
    );
    assert_eq!(upstream.requests(), ["/api/builds".to_owned(), format!("/api/builds/252/b2/talents?{B10_QUERY}")]);
    Ok(())
}

#[tokio::test]
async fn a_spec_without_mythic_plus_parses_is_no_data() -> Result {
    let (upstream, client) = mock(false).await?;
    let blood = Spec::find("250")?;
    let answer = json_of(&reference(&client, blood, 12).await?)?;
    assert_eq!(answer["status"], "no_data");
    assert_eq!(answer["reason"], "no_mythic_plus_parses");
    assert_eq!(answer["spec"]["name"], "Blood");
    assert_eq!(upstream.requests(), ["/api/builds".to_owned()]);
    Ok(())
}

#[tokio::test]
async fn answers_are_kept_until_the_ttl_ends() -> Result {
    let (upstream, client) = mock(false).await?;
    reference(&client, unholy()?, 12).await?;
    reference(&client, unholy()?, 15).await?;
    assert_eq!(upstream.requests().len(), 3, "listing, talents and gear, once");

    // A 404 is kept too, so a spec parses.gg knows nothing about costs one request.
    reference(&client, unholy()?, 5).await?;
    reference(&client, unholy()?, 6).await?;
    assert_eq!(upstream.requests().len(), 4);

    let (upstream, client) = mock(false).await?;
    let client = client.with_ttl(Duration::ZERO);
    reference(&client, unholy()?, 12).await?;
    reference(&client, unholy()?, 12).await?;
    assert_eq!(upstream.requests().len(), 6, "an expired answer is fetched again");
    Ok(())
}

#[tokio::test]
async fn requests_leave_at_least_the_gap_apart() -> Result {
    let (_upstream, client) = mock(false).await?;
    let client = client.with_min_gap(Duration::from_millis(60));
    let started = std::time::Instant::now();
    reference(&client, unholy()?, 12).await?;
    assert!(started.elapsed() >= Duration::from_millis(120), "three requests, two gaps: {:?}", started.elapsed());
    Ok(())
}

#[tokio::test]
async fn an_upstream_failure_is_a_typed_error() -> Result {
    let (_upstream, client) = mock(true).await?;
    let failed = reference_build(&client, unholy()?, KeystoneLevel::new(12)?).await;
    assert!(matches!(&failed, Err(Error::Status { path, status: 500 }) if path == "builds"), "{failed:?}");

    let closed = TcpListener::bind("127.0.0.1:0").await?.local_addr()?;
    let client = Client::with_base_url(&format!("http://{closed}/api"))?;
    let failed = reference_build(&client, unholy()?, KeystoneLevel::new(12)?).await;
    assert!(matches!(failed, Err(Error::Network(_))), "{failed:?}");
    Ok(())
}

#[test]
fn specs_are_found_by_id_or_name() {
    let name = |query: &str| Spec::find(query).map(|s| s.full_name());
    assert_eq!(name("252").unwrap(), "Unholy Death Knight");
    assert_eq!(name("  unholy   DEATH knight ").unwrap(), "Unholy Death Knight");
    assert_eq!(name("Death Knight Unholy").unwrap(), "Unholy Death Knight");
    assert_eq!(name("unholy").unwrap(), "Unholy Death Knight");
    assert_eq!(name("1480").unwrap(), "Devourer Demon Hunter");
    assert_eq!(name("Beast Mastery").unwrap(), "Beast Mastery Hunter");
    assert_eq!(
        name("Frost").unwrap_err().to_string(),
        "`Frost` fits several specialisations, say which: Frost Death Knight, Frost Mage"
    );
    assert_eq!(name("Protection Paladin").unwrap(), "Protection Paladin");
    assert!(name("Protection").is_err());
    assert!(name("999").is_err());
    assert!(name("Cat").is_err());
    assert_eq!(server::parses::SPECS.len(), 40);
}

#[test]
fn keystone_levels_run_from_2_to_99() {
    assert!(KeystoneLevel::new(1).is_err());
    assert_eq!(KeystoneLevel::new(2).unwrap().get(), 2);
    assert_eq!(KeystoneLevel::new(99).unwrap().get(), 99);
    assert_eq!(KeystoneLevel::new(100).unwrap_err().to_string(), "keystone_level must be between 2 and 99, got 100");
}

fn app_with(client: Client) -> Result<(Router, tempfile::TempDir)> {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    store.ingest_log(Game::Wow, &gunzip(BLINDING_VALE)?)?;
    let state = AppState::new(store, Some("s3cret".to_owned()))?.with_parses(client);
    Ok((router(state), dir))
}

fn gunzip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(bytes), &mut out)?;
    Ok(out)
}

async fn serve_mcp(client: Client) -> Result<(SocketAddr, tempfile::TempDir)> {
    let (router, dir) = app_with(client)?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move { axum::serve(listener, router).await });
    Ok((addr, dir))
}

fn text(result: &CallToolResult) -> Result<String> {
    let blocks = serde_json::to_value(&result.content)?;
    Ok(blocks[0]["text"].as_str().ok_or("no text block")?.to_owned())
}

async fn call(addr: SocketAddr, arguments: Value) -> Result<CallToolResult> {
    call_tool(addr, "get_reference_build", arguments).await
}

async fn call_tool(addr: SocketAddr, name: &'static str, arguments: Value) -> Result<CallToolResult> {
    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(format!("http://{addr}/mcp")).auth_header("s3cret"),
    );
    let client = ().serve(transport).await?;
    let listed = client.list_all_tools().await?;
    let tool = listed.iter().find(|t| t.name == name).ok_or("the tool is not listed")?;
    let description = tool.description.as_deref().unwrap_or_default();
    assert!(description.contains("`sample`") && description.contains("`thin`") && description.contains("no_data"));
    let args = arguments.as_object().cloned().unwrap_or_default();
    Ok(client.call_tool(CallToolRequestParams::new(name).with_arguments(args)).await?)
}

#[tokio::test]
async fn the_coach_gets_the_reference_build_over_mcp() -> Result {
    let (_upstream, client) = mock(false).await?;
    let (addr, _dir) = serve_mcp(client).await?;

    let found = call(addr, json!({ "spec": "Unholy Death Knight", "keystone_level": 12 })).await?;
    assert_eq!(found.is_error, Some(false));
    let answer: Value = serde_json::from_str(&text(&found)?)?;
    assert_eq!(answer["status"], "found");
    assert_eq!(
        (answer["bracket"]["tier"].clone(), answer["sample"].clone(), answer["thin"].clone()),
        (json!("b10"), json!(234), json!(false))
    );
    assert_eq!(answer["talents"][0]["count"], 25);

    let thin = call(addr, json!({ "spec": "252", "keystone_level": 30 })).await?;
    let answer: Value = serde_json::from_str(&text(&thin)?)?;
    assert_eq!((answer["sample"].clone(), answer["thin"].clone()), (json!(1), json!(true)));

    let none = call(addr, json!({ "spec": "Blood Death Knight", "keystone_level": 12 })).await?;
    assert_eq!(none.is_error, Some(false));
    let answer: Value = serde_json::from_str(&text(&none)?)?;
    assert_eq!(
        (answer["status"].clone(), answer["reason"].clone()),
        (json!("no_data"), json!("no_mythic_plus_parses"))
    );
    Ok(())
}

#[tokio::test]
async fn a_wrong_spec_or_level_is_a_tool_error_the_coach_can_read() -> Result {
    let (_upstream, client) = mock(false).await?;
    let (addr, _dir) = serve_mcp(client).await?;

    let ambiguous = call(addr, json!({ "spec": "Frost", "keystone_level": 12 })).await?;
    assert_eq!(ambiguous.is_error, Some(true));
    assert_eq!(text(&ambiguous)?, "`Frost` fits several specialisations, say which: Frost Death Knight, Frost Mage");

    let level = call(addr, json!({ "spec": "252", "keystone_level": 1 })).await?;
    assert_eq!(level.is_error, Some(true));
    assert_eq!(text(&level)?, "keystone_level must be between 2 and 99, got 1");
    Ok(())
}

#[tokio::test]
async fn an_unreachable_parses_gg_is_a_tool_error_not_an_empty_answer() -> Result {
    let (_upstream, client) = mock(true).await?;
    let (addr, _dir) = serve_mcp(client).await?;
    let failed = call(addr, json!({ "spec": "252", "keystone_level": 12 })).await?;
    assert_eq!(failed.is_error, Some(true));
    assert_eq!(text(&failed)?, "parses.gg: parses.gg answered 500 to /builds");
    Ok(())
}

/// The run as the store keeps it: the `detail` of the match.
fn blinding_vale() -> Result<Value> {
    let runs = wow::parse(&gunzip(BLINDING_VALE)?)?;
    assert_eq!(runs.len(), 1);
    Ok(serde_json::to_value(&runs[0])?)
}

async fn compared(client: &Client, detail: &Value) -> Result<Value> {
    Ok(serde_json::to_value(compare_loadout(client, detail).await?)?)
}

#[tokio::test]
async fn the_shaman_of_the_blinding_vale_against_the_b10_reference_of_elemental() -> Result {
    let (upstream, client) = mock(false).await?;
    let answer = compared(&client, &blinding_vale()?).await?;

    assert_eq!(answer["status"], "compared");
    let reference = &answer["reference"];
    assert_eq!(reference["spec"], json!({ "id": 262, "name": "Elemental", "class": "Shaman" }));
    assert_eq!((reference["keystone_level"].clone(), reference["cohort"].clone()), (json!(10), json!("all")));
    assert_eq!(
        reference["bracket"],
        json!({ "tier": "b10", "partition": "12.1", "levels": { "from": 10, "to": 19 }, "contains_level": true, "parses": 518 })
    );
    assert_eq!(
        (reference["sample"].clone(), reference["thin"].clone(), reference["distinct_builds"].clone()),
        (json!(518), json!(false), json!(220))
    );

    // The most played build is 59 of 518 parses. The player shares 76 of its 79 picks and has 4 others.
    let talents = &answer["talents"];
    assert_eq!(
        (talents["reference"]["count"].clone(), talents["reference"]["share"].clone()),
        (json!(59), json!(0.114))
    );
    assert_eq!(talents["shared"], 76);
    assert_eq!(
        talents["missing"],
        json!([
            { "node_id": 103581, "entry_id": 127854, "rank": 1 },
            { "node_id": 103614, "entry_id": 127891, "rank": 2 },
            { "node_id": 103634, "entry_id": 127916, "rank": 1 },
        ])
    );
    assert_eq!(
        talents["extra"],
        json!([
            { "node_id": 103581, "entry_id": 127853, "rank": 1 },
            { "node_id": 103607, "entry_id": 127882, "rank": 1 },
            { "node_id": 103627, "entry_id": 127909, "rank": 1 },
            { "node_id": 103630, "entry_id": 127912, "rank": 1 },
        ])
    );
    assert_eq!(talents["rank_differs"], json!([]));

    let gear = &answer["gear"];
    assert_eq!(gear["sample"], 518);
    let slots = gear["slots"].as_array().ok_or("no slots")?;
    assert_eq!(slots.len(), 16);
    let slot = |name: &str| slots.iter().find(|s| s["slot"] == name).ok_or("no such slot");

    // A helm that is the third most worn (3.7 % of the pieces), with no enchant where 67.6 % have one.
    let head = slot("head")?;
    assert_eq!(head["reference_item"]["item_id"], 271483);
    assert_eq!((head["player"]["item_id"].clone(), head["player"]["item_level"].clone()), (json!(251220), json!(292)));
    assert_eq!(head["player_item_share"], 0.037);
    assert_eq!(head["missing_enchant"]["id"], 8017);
    assert_eq!(head["missing_gems"], Value::Null, "0.18 gems a piece is no socket to fill");

    // The neck is the most worn one (21.4 %) but parses.gg's necks hold 1.1 gems and this one none.
    let neck = slot("neck")?;
    assert_eq!(neck["player_item_share"], 0.214);
    assert_eq!(neck["missing_enchant"], Value::Null, "no neck is enchanted");
    assert_eq!(neck["missing_gems"]["count"], 1);
    assert_eq!(neck["missing_gems"]["reference_gem"]["id"], 240967);

    let ring = slot("finger1")?;
    assert_eq!(ring["player"]["item_id"], 256986);
    assert_eq!(ring["player_item_share"], Value::Null);
    assert_eq!((ring["missing_enchant"]["id"].clone(), ring["missing_gems"]["count"].clone()), (json!(7967), json!(1)));

    // Flametongue (5400) is a temporary enchant that 512 of 518 main hands carry, and this one has it.
    let main_hand = slot("main_hand")?;
    assert_eq!(main_hand["player"]["temp_enchant"], 5400);
    assert_eq!(main_hand["missing_enchant"], Value::Null);

    // Nothing in the off hand, where 77.6 % of the parses wear something.
    let off_hand = slot("off_hand")?;
    assert_eq!((off_hand["player"].clone(), off_hand["reference_worn_share"].clone()), (Value::Null, json!(0.776)));
    assert_eq!(off_hand["reference_item"]["item_id"], 237831);

    assert_eq!(
        upstream.requests(),
        [
            "/api/builds".to_owned(),
            "/api/builds/262/b10/talents?partition=12.1&cohort=all".to_owned(),
            "/api/builds/262/b10/gear?partition=12.1&cohort=all".to_owned(),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn a_node_picked_with_another_number_of_points_is_a_rank_difference() -> Result {
    let (_upstream, client) = mock(false).await?;
    let mut detail = blinding_vale()?;
    let picks = detail["local"]["loadout"]["talents"].as_array_mut().ok_or("no talents")?;
    let pick = picks.iter_mut().find(|p| p["node_id"] == 103582).ok_or("no such node")?;
    assert_eq!(pick["rank"], 2);
    pick["rank"] = json!(1);

    let talents = compared(&client, &detail).await?["talents"].clone();
    assert_eq!(talents["shared"], 75);
    assert_eq!(
        talents["rank_differs"],
        json!([{ "node_id": 103582, "entry_id": 127855, "player_rank": 1, "reference_rank": 2 }])
    );
    assert_eq!(talents["missing"].as_array().map(Vec::len), Some(3), "a rank is not a missing pick");
    Ok(())
}

#[tokio::test]
async fn a_key_stored_without_a_loadout_or_a_spec_has_nothing_to_compare() -> Result {
    let (upstream, client) = mock(false).await?;

    let mut old = blinding_vale()?;
    old["local"].as_object_mut().ok_or("no local")?.remove("loadout");
    assert_eq!(compared(&client, &old).await?, json!({ "status": "no_loadout", "reason": "no_combatant_info" }));

    let mut no_spec = blinding_vale()?;
    for player in no_spec["players"].as_array_mut().ok_or("no players")? {
        player["spec_id"] = Value::Null;
    }
    assert_eq!(compared(&client, &no_spec).await?, json!({ "status": "no_loadout", "reason": "unknown_spec" }));

    assert_eq!(
        compared(&client, &json!({ "not": "a run" })).await?,
        json!({ "status": "no_loadout", "reason": "unreadable_key" })
    );
    assert!(upstream.requests().is_empty(), "nothing is asked of parses.gg without a loadout");
    Ok(())
}

#[tokio::test]
async fn a_spec_without_parses_is_no_data_for_a_loadout_too() -> Result {
    let (_upstream, client) = mock(false).await?;
    let mut detail = blinding_vale()?;
    for player in detail["players"].as_array_mut().ok_or("no players")? {
        if player["local"] == true {
            player["spec_id"] = json!(250);
        }
    }
    assert_eq!(
        compared(&client, &detail).await?,
        json!({
            "status": "no_data",
            "source": "parses.gg",
            "spec": { "id": 250, "name": "Blood", "class": "Death Knight" },
            "keystone_level": 10,
            "reason": "no_mythic_plus_parses",
        })
    );
    Ok(())
}

#[tokio::test]
async fn the_coach_compares_the_loadout_of_a_stored_key_over_mcp() -> Result {
    let (_upstream, client) = mock(false).await?;
    let (addr, _dir) = serve_mcp(client).await?;

    let found = call_tool(addr, "compare_loadout", json!({ "match_id": BLINDING_VALE_ID })).await?;
    assert_eq!(found.is_error, Some(false));
    let answer: Value = serde_json::from_str(&text(&found)?)?;
    assert_eq!(answer["status"], "compared");
    assert_eq!(
        (answer["reference"]["sample"].clone(), answer["reference"]["cohort"].clone()),
        (json!(518), json!("all"))
    );
    assert_eq!(answer["talents"]["shared"], 76);
    assert_eq!(answer["gear"]["slots"].as_array().map(Vec::len), Some(16));

    let unknown = call_tool(addr, "compare_loadout", json!({ "match_id": "nope" })).await?;
    assert_eq!(unknown.is_error, Some(true));
    assert_eq!(text(&unknown)?, "no wow match `nope`");
    Ok(())
}

#[tokio::test]
async fn compare_loadout_reports_an_unreachable_parses_gg_as_a_tool_error() -> Result {
    let (_upstream, client) = mock(true).await?;
    let (addr, _dir) = serve_mcp(client).await?;
    let failed = call_tool(addr, "compare_loadout", json!({ "match_id": BLINDING_VALE_ID })).await?;
    assert_eq!(failed.is_error, Some(true));
    assert_eq!(text(&failed)?, "parses.gg: parses.gg answered 500 to /builds");
    Ok(())
}
