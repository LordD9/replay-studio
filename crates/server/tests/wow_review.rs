//! The review of two real keys in a row, with a stubbed model: the first gives three priorities, the second is asked to
//! say which of them stuck. A +10 The Blinding Vale (the log opens mid-key), then a +9 Den of Nalorakk of the same
//! evening and the same local player, see `crates/wow/tests/fixtures/README.md`. Issue: #161.
#[path = "common/model.rs"]
mod model;

use std::io::Read;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use model::{Fake, Seen, completion, fake_model};
use serde_json::{Value, json};
use server::review::WowAnswer;
use server::{AppState, router};
use store::Store;
use studio::Game;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const VALE: &[u8] = include_bytes!("../../wow/tests/fixtures/the-blinding-vale-10.txt.gz");
const NALORAKK: &[u8] = include_bytes!("../../wow/tests/fixtures/den-of-nalorakk-9.txt.gz");

const SOLAR_BREATH: &str = "Avoid the random-target frontal of Solar Breath (spell 1242138).";
const KEEP_INTERRUPTS: &str = "Keep interrupts on it to cut tank damage.";
const MOVEMENT: &str =
    "Letting a movement event cancel casts instead of spending Spiritwalker's Grace or Nature's Swiftness on it.";
const ARC_LIGHTNING: &str =
    "Arc Lightning (spell 1297778), Stormbound Mystic: it arcs to up to three players. Interrupt every cast.";

fn gunzip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes).read_to_end(&mut out)?;
    Ok(out)
}

async fn call(app: &Router, method: Method, uri: &str, body: Option<Value>) -> Result<(StatusCode, Value)> {
    let mut request = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(body) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };
    let response = app.clone().oneshot(request.body(body)?).await?;
    let status = response.status();
    let bytes = response.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes).unwrap_or(Value::Null)))
}

struct Evening {
    app: Router,
    vale: String,
    nalorakk: String,
    _dir: tempfile::TempDir,
}

/// A server that holds both keys and no review yet.
async fn evening() -> Result<Evening> {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    let vale = store.ingest_log(Game::Wow, &gunzip(VALE)?)?.match_ids.remove(0);
    let nalorakk = store.ingest_log(Game::Wow, &gunzip(NALORAKK)?)?.match_ids.remove(0);
    Ok(Evening { app: router(AppState::new(store, None)?), vale, nalorakk, _dir: dir })
}

async fn use_model(app: &Router, script: Vec<(StatusCode, String)>) -> Result<Fake> {
    let (fake, addr) = fake_model(script, false).await?;
    let body = json!({ "url": format!("http://{addr}/v1"), "model": "reviewer", "token": "sk-test" });
    assert_eq!(call(app, Method::PUT, "/api/v1/agent", Some(body)).await?.0, StatusCode::OK);
    Ok(fake)
}

async fn review(app: &Router, id: &str) -> Result<Value> {
    let uri = format!("/api/v1/matches/wow/{id}/analysis");
    assert_eq!(call(app, Method::POST, &uri, None).await?.0, StatusCode::ACCEPTED);
    for _ in 0..500 {
        let (_, now) = call(app, Method::GET, &uri, None).await?;
        if now["state"] != "running" {
            return Ok(now);
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Err("the review never settled".into())
}

async fn coaching(app: &Router, id: &str) -> Result<Vec<Value>> {
    let (_, found) = call(app, Method::GET, &format!("/api/v1/matches/wow/{id}"), None).await?;
    Ok(found["coaching"].as_array().cloned().unwrap_or_default())
}

fn user_text(seen: &Seen) -> String {
    seen.body["messages"][1]["content"].as_str().unwrap_or_default().to_owned()
}

/// The dossier the model was sent, from the first user message.
fn dossier(seen: &Seen) -> Result<Value> {
    let user = user_text(seen);
    let from = user.find('{').ok_or("no JSON in the request")?;
    let to = user.find("\n\nAnswer with one JSON object").ok_or("no schema in the request")?;
    Ok(serde_json::from_str(&user[from..to])?)
}

fn priority(finding: usize, at_s: f64, title: &str, doc: &str, claim: &str) -> Value {
    json!({
        "finding": finding, "at_s": at_s, "title": title, "instead": "Step out of it, then come back in.",
        "knowledge": { "doc": doc, "claim": claim },
    })
}

/// Findings 0 (the death by Solar Breath), 1 (idle gaps, the costliest of them) and 5 (a missed Warden's Wrath).
fn vale_answer() -> Value {
    json!({
        "summary": "You died to Solar Breath and stood idle for long stretches.",
        "progress": [],
        "priorities": [
            priority(0, 66.335, "Solar Breath", "dungeon-the-blinding-vale.md", SOLAR_BREATH),
            priority(1, 916.304, "Idle between casts", "shaman-elemental.md", MOVEMENT),
            priority(5, 267.601, "Warden's Wrath went through", "dungeon-the-blinding-vale.md", KEEP_INTERRUPTS),
        ],
    })
}

fn nalorakk_answer(verdicts: [&str; 3]) -> Value {
    json!({
        "summary": "Another death, and the idle time did not move.",
        "progress": [
            { "previous": 0, "verdict": verdicts[0], "note": "Solar Breath is not in this dungeon, so it cannot be judged." },
            { "previous": 1, "verdict": verdicts[1], "note": "Idle time is about the same." },
            { "previous": 2, "verdict": verdicts[2], "note": "Warden's Wrath is not in this dungeon, so it cannot be judged." },
        ],
        "priorities": [
            priority(0, 1417.608, "Death", "dungeon-den-of-nalorakk.md", ARC_LIGHTNING),
            priority(1, 911.188, "Idle between casts", "shaman-elemental.md", MOVEMENT),
        ],
    })
}

const UNKNOWN: [&str; 3] = ["unknown", "same", "unknown"];

#[tokio::test]
async fn the_first_review_keeps_three_priorities_as_chapters_and_as_typed_data() -> Result {
    let e = evening().await?;
    let fake = use_model(&e.app, vec![completion(vale_answer(), 9000, 600)]).await?;

    let outcome = review(&e.app, &e.vale).await?;

    assert_eq!(outcome["state"], "done", "{outcome}");
    assert_eq!(fake.requests(), 1);
    let sent = fake.seen();
    let facts = dossier(&sent[0])?;
    assert_eq!(sent[0].path, "/v1/chat/completions");
    assert_eq!(sent[0].authorization.as_deref(), Some("Bearer sk-test"));
    println!(
        "dossier of the Blinding Vale run: {} bytes of JSON, of which notes {}, findings {}",
        facts.to_string().len(),
        facts["knowledge"].to_string().len(),
        facts["findings"].to_string().len()
    );
    let docs: Vec<&str> =
        facts["knowledge"]["docs"].as_array().into_iter().flatten().filter_map(|d| d["file"].as_str()).collect();
    assert!(docs.contains(&"dungeon-the-blinding-vale.md") && docs.contains(&"shaman-elemental.md"), "{docs:?}");
    assert_eq!(
        (facts["dungeon"].as_str(), facts["level"].as_u64(), facts["result"].as_str(), facts["duration"].as_str()),
        (Some("the_blinding_vale"), Some(10), Some("over_time"), Some("42:31"))
    );
    assert_eq!(facts["log"], json!({ "starts": "mid_key", "unlogged": "21:53" }));
    assert_eq!(facts["previous"], Value::Null);
    let findings = facts["findings"].as_array().ok_or("no findings")?;
    println!("top findings of the Blinding Vale run:");
    for f in findings.iter().take(3) {
        println!("  #{} at {} cost {}: {}", f["index"], f["at"], f["cost"], f["evidence"]["kind"]);
    }
    assert_eq!(findings.len(), 7);
    assert_eq!(
        (findings[0]["evidence"]["kind"].as_str(), findings[0]["at"].as_str(), findings[0]["cost"].as_str()),
        (Some("death"), Some("1:06"), Some("0:24"))
    );
    assert_eq!(findings[1]["same_key"], json!({ "cost": "0:22", "occurrences": 18 }));

    let saved = coaching(&e.app, &e.vale).await?;
    assert_eq!(saved.len(), 1);
    let chapters: Vec<(f64, &str)> = saved[0]["chapters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| Some((c["start_s"].as_f64()?, c["title"].as_str()?)))
        .collect();
    assert_eq!(
        chapters,
        [(66.335, "1. Solar Breath"), (267.601, "3. Warden's Wrath went through"), (916.304, "2. Idle between casts")]
    );
    assert_eq!(saved[0]["chapters"][0]["tone"], "critical");
    assert_eq!(
        saved[0]["chapters"][0]["note"],
        format!("Step out of it, then come back in. — dungeon-the-blinding-vale.md: \"{SOLAR_BREATH}\"")
    );
    let kept = saved[0]["wow_priorities"].as_array().ok_or("no priorities kept")?;
    let keys: Vec<&Value> = kept.iter().map(|p| &p["key"]).collect();
    assert_eq!(
        keys,
        [
            &json!({ "kind": "death", "cause": { "kind": "spell", "spell_id": 1_242_138 } }),
            &json!({ "kind": "idle_in_combat" }),
            &json!({ "kind": "missed_interrupt", "enemy_spell_id": 1_239_821 }),
        ]
    );
    assert_eq!(kept[1]["total"], json!({ "cost": 22_378, "occurrences": 18 }));
    assert_eq!(kept[1]["log_start"], json!({ "kind": "mid_key", "unlogged_ms": 1_313_849 }));
    Ok(())
}

#[tokio::test]
async fn an_answer_citing_a_finding_the_dossier_lacks_is_refused_with_the_reason_then_corrected() -> Result {
    let e = evening().await?;
    let mut wrong = vale_answer();
    wrong["priorities"][2]["finding"] = json!(9);
    let fake = use_model(&e.app, vec![completion(wrong, 100, 10), completion(vale_answer(), 100, 10)]).await?;

    let outcome = review(&e.app, &e.vale).await?;

    assert_eq!(outcome["state"], "done", "{outcome}");
    assert_eq!(fake.requests(), 2);
    let retry = fake.seen()[1].body["messages"].clone();
    let refusal = retry[3]["content"].as_str().unwrap_or_default();
    assert!(refusal.contains("priority 2: finding 9 is not a finding of the dossier (findings 0 to 6)"), "{refusal}");
    assert_eq!(coaching(&e.app, &e.vale).await?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn an_answer_that_keeps_citing_an_unknown_finding_saves_nothing() -> Result {
    let e = evening().await?;
    let mut wrong = vale_answer();
    wrong["priorities"][0]["finding"] = json!(7);
    let fake = use_model(&e.app, vec![completion(wrong.clone(), 100, 10), completion(wrong, 100, 10)]).await?;

    let outcome = review(&e.app, &e.vale).await?;

    assert_eq!(outcome["state"], "failed", "{outcome}");
    assert_eq!(fake.requests(), 2);
    assert_eq!(coaching(&e.app, &e.vale).await?.len(), 0);
    Ok(())
}

#[tokio::test]
async fn the_other_answers_the_studio_cannot_save_are_refused_by_what_is_wrong_with_them() -> Result {
    let e = evening().await?;
    let edit = |f: &dyn Fn(&mut Value)| {
        let mut answer = vale_answer();
        f(&mut answer);
        answer
    };
    let cases = [
        (
            edit(&|a| a["priorities"][1]["at_s"] = json!(900.0)),
            "priority 1: at_s 900 is not the moment of finding 1, which is 916.304 (15:16)",
        ),
        (
            edit(&|a| a["priorities"][1]["finding"] = json!(2)),
            "priority 1: at_s 916.304 is not the moment of finding 2",
        ),
        (
            edit(&|a| a["priorities"][1]["finding"] = json!(0)),
            "priority 1: at_s 916.304 is not the moment of finding 0",
        ),
        (
            edit(&|a| a["priorities"].as_array_mut().map(|p| p.truncate(2)).unwrap_or_default()),
            "`priorities` has 2 entries, it needs 3",
        ),
        (
            edit(&|a| a["priorities"][0]["knowledge"]["doc"] = json!("made-up.md")),
            "priority 0: knowledge.doc \"made-up.md\" is not a doc of the dossier",
        ),
        (
            edit(&|a| a["priorities"][0]["knowledge"]["claim"] = json!("Always stand in the fire for the damage.")),
            "priority 0: knowledge.claim is not a passage of dungeon-the-blinding-vale.md",
        ),
        (edit(&|a| a["priorities"][0]["instead"] = json!("Be out of it by 1:06.5 s.")), "writes \"06.5 s\""),
        (
            edit(&|a| a["progress"] = json!([{ "previous": 0, "verdict": "fixed", "note": "Done." }])),
            "`progress` has 1 entries and the dossier's previous.priorities 0",
        ),
    ];
    for (answer, reason) in cases {
        let fake = use_model(&e.app, vec![completion(answer.clone(), 1, 1), completion(answer, 1, 1)]).await?;
        let outcome = review(&e.app, &e.vale).await?;
        assert_eq!(outcome["state"], "failed", "{reason}: {outcome}");
        let sent = fake.seen();
        let refusal = sent[1].body["messages"][3]["content"].as_str().unwrap_or_default().to_owned();
        assert!(refusal.contains(reason), "wanted {reason:?} in {refusal:?}");
    }
    assert_eq!(coaching(&e.app, &e.vale).await?.len(), 0);
    Ok(())
}

#[tokio::test]
async fn the_second_review_is_sent_the_first_ones_priorities_with_the_studios_verdicts() -> Result {
    let e = evening().await?;
    use_model(&e.app, vec![completion(vale_answer(), 100, 10)]).await?;
    assert_eq!(review(&e.app, &e.vale).await?["state"], "done");

    let fake = use_model(&e.app, vec![completion(nalorakk_answer(UNKNOWN), 100, 10)]).await?;
    let outcome = review(&e.app, &e.nalorakk).await?;

    assert_eq!(outcome["state"], "done", "{outcome}");
    assert_eq!(fake.requests(), 1);
    let facts = dossier(&fake.seen()[0])?;
    println!("dossier of the Den of Nalorakk run, previous: {}", serde_json::to_string_pretty(&facts["previous"])?);
    assert_eq!(facts["log"], json!({ "starts": "key" }));
    assert_eq!(
        facts["previous"],
        json!({
            "match_id": e.vale,
            "started_at": "2026-08-19T20:00:50",
            "map": "the_blinding_vale",
            "mode": "mythic_plus_10",
            "priorities": [
                {
                    "index": 0, "was": "1. Solar Breath",
                    "key": { "kind": "death", "cause": { "kind": "spell", "spell_id": 1_242_138 } },
                    "before": { "cost": "0:24", "occurrences": 1 },
                    "verdict": "unknown", "why": "other_dungeon", "now": null,
                },
                {
                    "index": 1, "was": "2. Idle between casts",
                    "key": { "kind": "idle_in_combat" },
                    "before": { "cost": "0:22", "occurrences": 18 },
                    "verdict": "same", "now": { "cost": "0:19", "occurrences": 19 },
                },
                {
                    "index": 2, "was": "3. Warden's Wrath went through",
                    "key": { "kind": "missed_interrupt", "enemy_spell_id": 1_239_821 },
                    "before": { "cost": "0:01", "occurrences": 1 },
                    "verdict": "unknown", "why": "other_dungeon", "now": null,
                },
            ],
        })
    );

    let saved = coaching(&e.app, &e.nalorakk).await?;
    assert_eq!(saved.len(), 1);
    assert_eq!(
        saved[0]["summary"],
        "Another death, and the idle time did not move. Solar Breath is not in this dungeon, so it cannot be judged. \
         Idle time is about the same. Warden's Wrath is not in this dungeon, so it cannot be judged."
    );
    let kept = saved[0]["wow_priorities"].as_array().ok_or("no priorities kept")?;
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0]["key"], json!({ "kind": "death", "cause": { "kind": "spell", "spell_id": 1_255_577 } }));
    Ok(())
}

#[tokio::test]
async fn a_verdict_the_model_changes_is_refused_and_a_third_review_follows_the_second() -> Result {
    let e = evening().await?;
    use_model(&e.app, vec![completion(vale_answer(), 100, 10)]).await?;
    assert_eq!(review(&e.app, &e.vale).await?["state"], "done");

    let fake = use_model(
        &e.app,
        vec![
            completion(nalorakk_answer(["fixed", "same", "unknown"]), 1, 1),
            completion(nalorakk_answer(UNKNOWN), 1, 1),
        ],
    )
    .await?;
    assert_eq!(review(&e.app, &e.nalorakk).await?["state"], "done");

    let refusal = fake.seen()[1].body["messages"][3]["content"].as_str().unwrap_or_default().to_owned();
    assert!(
        refusal.contains("progress 0: verdict Fixed is not the Studio's for previous priority 0, Unknown: copy it"),
        "{refusal}"
    );

    // Reviewing the Blinding Vale again follows nothing: no earlier key has priorities. Reviewing the Nalorakk key
    // again follows the Blinding Vale's, never its own.
    let again = use_model(&e.app, vec![completion(nalorakk_answer(UNKNOWN), 1, 1)]).await?;
    assert_eq!(review(&e.app, &e.nalorakk).await?["state"], "done");
    assert_eq!(dossier(&again.seen()[0])?["previous"]["match_id"], e.vale);
    let none = use_model(&e.app, vec![completion(vale_answer(), 1, 1)]).await?;
    assert_eq!(review(&e.app, &e.vale).await?["state"], "done");
    assert_eq!(dossier(&none.seen()[0])?["previous"], Value::Null);
    Ok(())
}

#[test]
fn the_schema_of_the_answer_is_generated_from_the_type() -> Result {
    let schema = serde_json::to_value(rmcp::schemars::schema_for!(WowAnswer))?;
    let required: Vec<&str> = schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    assert_eq!(required, ["summary", "priorities"]);
    Ok(())
}
