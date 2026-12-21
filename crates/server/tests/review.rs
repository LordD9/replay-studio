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
use http_body_util::BodyExt;
use model::{Fake, Seen, completion, fake_model};
use recording::{ffmpeg_on_path, test_video, upload};
use serde_json::{Value, json};
use server::{AppState, router};
use store::Store;
use synthetic::match_log;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const SVG: &str = r##"<svg viewBox="0 0 800 460" xmlns="http://www.w3.org/2000/svg"><circle cx="400" cy="230" r="40" fill="#e55"/></svg>"##;

const NO_COLOURS: &str =
    "minimap colours not set: tell groups apart by colour but do not say which side is the player's";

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

/// A server that guards nothing, holding match `R` (20 s, a fight at 4 s) with a 20 s recording if `recorded`.
async fn studio(recorded: bool) -> Result<(Router, tempfile::TempDir)> {
    studio_of(recorded, 20).await
}

/// Like [`studio`], for a match and a recording of `secs`. Its fight spans 0 to 16 s.
async fn studio_of(recorded: bool, secs: u32) -> Result<(Router, tempfile::TempDir)> {
    let dir = tempfile::tempdir()?;
    let app = router(AppState::new(Store::open(dir.path())?, None)?);
    let request =
        Request::builder().method("POST").uri("/api/v1/logs/dow4").body(Body::from(match_log("R", secs, &[(4, 3)])))?;
    assert_eq!(app.clone().oneshot(request).await?.status(), StatusCode::OK);
    if recorded {
        upload(&app, "R", &test_video(dir.path(), secs)?, None).await?;
    }
    Ok((app, dir))
}

async fn use_model(app: &Router, addr: SocketAddr) -> Result {
    let body = json!({ "url": format!("http://{addr}/v1"), "model": "reviewer", "token": "sk-test" });
    assert_eq!(call(app, Method::PUT, "/api/v1/agent", Some(body)).await?.0, StatusCode::OK);
    Ok(())
}

async fn review(app: &Router) -> Result<Value> {
    let (status, _) = call(app, Method::POST, "/api/v1/matches/dow4/R/analysis", None).await?;
    assert_eq!(status, StatusCode::ACCEPTED);
    for _ in 0..500 {
        let (_, now) = call(app, Method::GET, "/api/v1/matches/dow4/R/analysis", None).await?;
        if now["state"] != "running" {
            return Ok(now);
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Err("the review never settled".into())
}

async fn saved_summaries(app: &Router) -> Result<Vec<String>> {
    let (_, found) = call(app, Method::GET, "/api/v1/matches/dow4/R", None).await?;
    Ok(found["coaching"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["summary"].as_str().map(str::to_owned))
        .collect())
}

fn chapter(start_s: f64, end_s: f64) -> Value {
    json!({ "start_s": start_s, "end_s": end_s, "title": "The fight", "tone": "critical", "note": "Lost it." })
}

fn first_answer(summary: &str, video: Value) -> Value {
    json!({ "summary": summary, "chapters": [chapter(0.0, 16.0)], "diagrams": [], "video": video })
}

fn final_answer(summary: &str, diagrams: Value) -> Value {
    json!({ "summary": summary, "chapters": [chapter(0.0, 16.0)], "diagrams": diagrams })
}

fn want_video() -> Value {
    json!({ "fight_index": 1, "reason": "the telemetry does not say if the fight was winnable" })
}

fn diagram() -> Value {
    diagram_at(5.0)
}

fn diagram_at(at_s: f64) -> Value {
    json!([{
        "title": "The fight",
        "at_s": at_s,
        "zones": [{ "label": "Enemy matrix", "x": 60, "y": 10, "w": 30, "h": 30 }],
        "groups": [
            { "side": "you", "label": "Your army", "x": 30, "y": 60, "size": "large" },
            { "side": "enemy", "label": "Dreadnoughts", "x": 70, "y": 30, "size": "medium" }
        ],
        "arrows": [{ "side": "you", "from": { "x": 30, "y": 60 }, "to": { "x": 10, "y": 80 }, "kind": "retreat" }],
        "notes": ["Fall back before the matrix fires."]
    }])
}

fn svg_diagram() -> Value {
    json!([{ "title": "The fight", "at_s": 5.0, "svg": SVG }])
}

fn messages(seen: &Seen) -> Vec<Value> {
    seen.body["messages"].as_array().cloned().unwrap_or_default()
}

fn parts(message: &Value) -> Vec<Value> {
    message["content"].as_array().cloned().unwrap_or_default()
}

fn images(seen: &Seen) -> usize {
    messages(seen).iter().flat_map(parts).filter(|p| p["type"] == "image_url").count()
}

fn text_of(message: &Value) -> String {
    message["content"].as_str().unwrap_or_default().to_owned()
}

async fn run_with(app: &Router, script: Vec<(StatusCode, String)>) -> Result<(Fake, Value)> {
    let (fake, addr) = fake_model(script, false).await?;
    use_model(app, addr).await?;
    let outcome = review(app).await?;
    Ok((fake, outcome))
}

#[tokio::test]
async fn an_answer_that_asks_for_no_video_is_saved_after_one_text_call() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true).await?;

    let (fake, outcome) =
        run_with(&app, vec![completion(first_answer("Lost on economy.", Value::Null), 900, 200)]).await?;

    assert_eq!(outcome["state"], "done");
    assert_eq!(outcome["usage"], json!({ "prompt_tokens": 900, "completion_tokens": 200 }));
    assert_eq!(fake.requests(), 1);
    let seen = fake.seen();
    assert_eq!(seen[0].path, "/v1/chat/completions");
    assert_eq!(seen[0].authorization.as_deref(), Some("Bearer sk-test"));
    assert_eq!(seen[0].body["model"], "reviewer");
    assert_eq!(seen[0].body["max_tokens"], 64_000);
    assert_eq!(seen[0].body["response_format"], json!({ "type": "json_object" }));
    let sent = messages(&seen[0]);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0]["role"], "system");
    assert!(text_of(&sent[0]).starts_with("You review one match"));
    assert_eq!(sent[1]["role"], "user");
    let user = text_of(&sent[1]);
    assert!(user.contains(r#""match_id":"R""#), "{user}");
    assert!(user.contains(r#""recorded":true"#), "{user}");
    assert!(user.contains(r#""fight_index""#), "the schema of the answer is missing");
    assert_eq!(images(&seen[0]), 0);
    assert_eq!(saved_summaries(&app).await?, ["Lost on economy."]);
    Ok(())
}

/// The shape of a Mistral 5 Flash answer, its reasoning first.
#[tokio::test]
async fn an_answer_in_thinking_and_text_parts_is_read_from_its_text() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true).await?;
    let answer = first_answer("Lost on economy.", Value::Null).to_string();
    let body = json!({
        "choices": [{ "message": { "role": "assistant", "content": [
            { "type": "thinking", "thinking": [{ "type": "text", "text": "The bank stays low." }] },
            { "type": "text", "text": answer },
        ] } }],
        "usage": { "prompt_tokens": 900, "completion_tokens": 200 },
    });

    let (_fake, outcome) = run_with(&app, vec![(StatusCode::OK, body.to_string())]).await?;

    assert_eq!(outcome["state"], "done", "{outcome}");
    assert_eq!(saved_summaries(&app).await?, ["Lost on economy."]);
    Ok(())
}

#[tokio::test]
async fn a_video_request_sends_four_minimap_frames_and_saves_the_final_coaching() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true).await?;
    let colours =
        json!({ "you": "#00ff00", "allies": ["#0000ff", "#00ffff"], "enemies": ["#ff0000", "#ffff00", "#ff00ff"] });
    let preferences = json!({ "language": "en", "minimap_colours": colours });
    assert_eq!(call(&app, Method::PUT, "/api/v1/preferences", Some(preferences)).await?.0, StatusCode::OK);
    let script = vec![
        completion(first_answer("First look.", want_video()), 1000, 250),
        completion(final_answer("Not winnable, refuse it.", diagram()), 1500, 400),
    ];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    assert_eq!(outcome["usage"], json!({ "prompt_tokens": 2500, "completion_tokens": 650 }));
    assert_eq!(fake.requests(), 2);
    let seen = fake.seen();
    assert_eq!(images(&seen[0]), 0);
    assert_eq!(images(&seen[1]), 4);
    let second = messages(&seen[1]);
    let roles: Vec<&str> = second.iter().filter_map(|m| m["role"].as_str()).collect();
    assert_eq!(roles, ["system", "user", "assistant", "user"]);
    assert!(text_of(&second[2]).contains("First look."));
    let last = parts(&second[3]);
    let texts: Vec<&str> = last.iter().filter_map(|p| p["text"].as_str()).collect();
    assert!(texts.contains(&"minimap colours: you #00ff00, allies #0000ff, enemies #ff0000 #ffff00"), "{texts:?}");
    assert!(texts.contains(&"match 0:00"), "{texts:?}");
    assert!(texts.contains(&"match 0:16"), "{texts:?}");
    let urls: Vec<&str> = last.iter().filter_map(|p| p["image_url"]["url"].as_str()).collect();
    assert_eq!(urls.len(), 4);
    assert!(urls.iter().all(|u| u.starts_with("data:image/jpeg;base64,/9j/")), "not JPEG data URLs");
    assert_eq!(saved_summaries(&app).await?, ["Not winnable, refuse it."]);
    Ok(())
}

/// A sentence of `knowledge/dow4/replay-rubric.md`, which every DoW4 dossier carries in its notes.
const NOTES_MARKER: &str = "This doc is method, not game knowledge";

#[tokio::test]
async fn pass_two_does_not_resend_the_matchup_notes_but_pass_one_and_its_retry_do() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true).await?;
    let script = vec![
        completion("not json", 100, 10),
        completion(first_answer("First look.", want_video()), 100, 10),
        completion(final_answer("No sketch.", json!([])), 100, 10),
        completion(final_answer("With a sketch.", diagram()), 100, 10),
    ];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done", "{outcome}");
    let seen = fake.seen();
    assert_eq!(seen.len(), 4);
    let sent = |i: usize| seen[i].body["messages"].to_string();
    assert!(sent(0).contains(NOTES_MARKER), "pass 1 lost the notes");
    assert!(sent(1).contains(NOTES_MARKER), "the pass-1 retry lost the notes");
    for pass_two in [2, 3] {
        let body = sent(pass_two);
        assert!(!body.contains(NOTES_MARKER), "request {pass_two} resent the notes");
    }
    let second = messages(&seen[2]);
    assert!(text_of(&second[1]).contains(r#""match_id":"R""#), "pass 2 lost the dossier");
    let roles: Vec<&str> = second.iter().filter_map(|m| m["role"].as_str()).collect();
    assert_eq!(roles, ["system", "user", "assistant", "user"]);
    assert!(text_of(&second[2]).contains("First look."));
    assert!(!text_of(&second[2]).contains("not json"));
    assert_eq!(images(&seen[2]), 4);
    Ok(())
}

#[tokio::test]
async fn a_pass_two_without_a_diagram_is_refused_once_with_the_reason() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true).await?;
    let script = vec![
        completion(first_answer("First look.", want_video()), 100, 10),
        completion(final_answer("No sketch.", json!([])), 100, 10),
        completion(final_answer("With a sketch.", diagram()), 100, 10),
    ];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    assert_eq!(fake.requests(), 3);
    let retry = messages(&fake.seen()[2]);
    assert_eq!(retry.len(), 6);
    assert_eq!(retry[4]["role"], "assistant");
    assert!(text_of(&retry[4]).contains("No sketch."));
    let refusal = text_of(&retry[5]);
    assert!(refusal.contains("no diagram of the fight"), "{refusal}");
    assert_eq!(saved_summaries(&app).await?, ["With a sketch."]);
    Ok(())
}

#[tokio::test]
async fn a_pass_two_with_only_an_svg_diagram_is_refused_then_a_tactical_one_is_saved() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true).await?;
    let script = vec![
        completion(first_answer("First look.", want_video()), 100, 10),
        completion(final_answer("Free SVG.", svg_diagram()), 100, 10),
        completion(final_answer("Typed.", diagram()), 100, 10),
    ];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    assert_eq!(fake.requests(), 3);
    let refusal = text_of(&messages(&fake.seen()[2])[5]);
    assert!(refusal.contains("diagram 0"), "{refusal}");
    assert_eq!(saved_summaries(&app).await?, ["Typed."]);
    let (_, found) = call(&app, Method::GET, "/api/v1/matches/dow4/R", None).await?;
    assert_eq!(found["coaching"][0]["diagrams"][0]["kind"], "tactical");
    Ok(())
}

#[tokio::test]
async fn a_pass_two_diagram_depicting_a_moment_outside_the_fight_is_refused_once_then_saved_with_its_time() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio_of(true, 40).await?;
    let script = vec![
        completion(first_answer("First look.", want_video()), 100, 10),
        completion(final_answer("Too late.", diagram_at(30.0)), 100, 10),
        completion(final_answer("In the fight.", diagram_at(5.0)), 100, 10),
    ];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    assert_eq!(fake.requests(), 3);
    let refusal = text_of(&messages(&fake.seen()[2])[5]);
    assert!(refusal.contains("diagram 0: at_s 30 is outside fight 1"), "{refusal}");
    assert_eq!(saved_summaries(&app).await?, ["In the fight."]);
    let (_, found) = call(&app, Method::GET, "/api/v1/matches/dow4/R", None).await?;
    assert_eq!(found["coaching"][0]["diagrams"][0]["at_s"], 5.0);
    Ok(())
}

#[tokio::test]
async fn a_diagram_without_at_s_is_refused_and_one_outside_the_match_too() -> Result {
    let (app, _dir) = studio(false).await?;
    let mut missing = diagram();
    missing[0].as_object_mut().map(|d| d.remove("at_s"));
    let script = vec![
        completion(final_answer("No time.", missing), 100, 10),
        completion(final_answer("After the end.", diagram_at(21.0)), 100, 10),
    ];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "failed");
    assert_eq!(fake.requests(), 2);
    let first_refusal = text_of(&messages(&fake.seen()[1])[3]);
    assert!(first_refusal.contains("at_s"), "{first_refusal}");
    let reason = outcome["reason"].as_str().unwrap_or_default();
    assert!(reason.contains("diagram 0: at_s is 21, outside the match 0..=20 s"), "{reason}");
    assert!(saved_summaries(&app).await?.is_empty());
    Ok(())
}

#[tokio::test]
async fn a_pass_two_that_never_gets_a_diagram_fails_and_saves_nothing() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true).await?;
    let no_sketch = || completion(final_answer("No sketch.", json!([])), 100, 10);
    let script = vec![completion(first_answer("First look.", want_video()), 100, 10), no_sketch(), no_sketch()];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "failed");
    assert!(
        outcome["reason"]
            .as_str()
            .unwrap_or_default()
            .starts_with("the model's answer was not a valid review: no diagram")
    );
    assert_eq!(outcome["usage"], json!({ "prompt_tokens": 300, "completion_tokens": 30 }));
    assert_eq!(fake.requests(), 3);
    assert!(saved_summaries(&app).await?.is_empty());
    Ok(())
}

#[tokio::test]
async fn a_match_without_a_recording_is_saved_from_the_first_answer_even_if_it_asks_for_video() -> Result {
    let (app, _dir) = studio(false).await?;
    let script = vec![completion(first_answer("Judged on telemetry.", want_video()), 100, 10)];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    assert_eq!(fake.requests(), 1);
    assert_eq!(images(&fake.seen()[0]), 0);
    assert!(text_of(&messages(&fake.seen()[0])[1]).contains(r#""recorded":false"#));
    assert_eq!(saved_summaries(&app).await?, ["Judged on telemetry."]);
    Ok(())
}

#[tokio::test]
async fn invalid_json_is_refused_once_with_the_error_and_the_second_answer_is_saved() -> Result {
    let (app, _dir) = studio(false).await?;
    let script = vec![
        completion("Here is my review, I hope you like it.", 100, 10),
        completion(first_answer("Second try.", Value::Null), 120, 20),
    ];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    assert_eq!(outcome["usage"], json!({ "prompt_tokens": 220, "completion_tokens": 30 }));
    assert_eq!(fake.requests(), 2);
    let retry = messages(&fake.seen()[1]);
    assert_eq!(retry.len(), 4);
    assert_eq!(text_of(&retry[2]), "Here is my review, I hope you like it.");
    assert_eq!(
        text_of(&retry[3]),
        "Your answer was refused: the answer holds no JSON object. Answer again with the corrected JSON object only."
    );
    assert_eq!(saved_summaries(&app).await?, ["Second try."]);
    Ok(())
}

#[tokio::test]
async fn two_invalid_answers_fail_the_analysis_with_a_short_reason() -> Result {
    let (app, _dir) = studio(false).await?;
    let wrong_shape = completion(json!({ "chapters": [] }), 100, 10);
    let script = vec![completion("{ not json }", 100, 10), wrong_shape];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "failed");
    assert_eq!(
        outcome["reason"],
        "the model's answer was not a valid review: invalid JSON: missing field `summary` at line 1 column 15"
    );
    assert_eq!(outcome["usage"], json!({ "prompt_tokens": 200, "completion_tokens": 20 }));
    assert_eq!(fake.requests(), 2);
    assert!(saved_summaries(&app).await?.is_empty());
    Ok(())
}

#[tokio::test]
async fn a_video_request_for_a_fight_that_does_not_exist_is_refused() -> Result {
    let (app, _dir) = studio(false).await?;
    let elsewhere = json!({ "fight_index": 9, "reason": "?" });
    let script = vec![
        completion(first_answer("Wrong fight.", elsewhere), 100, 10),
        completion(first_answer("Right.", Value::Null), 100, 10),
    ];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    let refusal = text_of(&messages(&fake.seen()[1])[3]);
    assert!(refusal.contains("video.fight_index 9 is not a fight of the dossier (fights: [1])"), "{refusal}");
    Ok(())
}

#[tokio::test]
async fn a_chapter_outside_the_match_is_refused_like_any_invalid_coaching() -> Result {
    let (app, _dir) = studio(false).await?;
    let late = json!({ "summary": "Late.", "chapters": [chapter(0.0, 500.0)], "video": null });
    let script = vec![completion(late, 100, 10), completion(first_answer("On time.", Value::Null), 100, 10)];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    let refusal = text_of(&messages(&fake.seen()[1])[3]);
    assert!(refusal.contains("chapter 0: needs 0 <= start_s <= end_s <= match duration (20 s)"), "{refusal}");
    Ok(())
}

#[tokio::test]
async fn the_legend_tells_when_the_colours_are_not_set() -> Result {
    if !ffmpeg_on_path() {
        return Ok(());
    }
    let (app, _dir) = studio(true).await?;
    let script = vec![
        completion(first_answer("First look.", want_video()), 100, 10),
        completion(final_answer("Done.", diagram()), 100, 10),
    ];

    let (fake, _) = run_with(&app, script).await?;

    let second = messages(&fake.seen()[1]);
    let texts: Vec<String> = parts(&second[3]).iter().filter_map(|p| p["text"].as_str().map(str::to_owned)).collect();
    assert!(texts.iter().any(|t| t == NO_COLOURS), "{texts:?}");
    Ok(())
}

async fn speak(app: &Router, language: &str) -> Result {
    let body = json!({ "language": language });
    assert_eq!(call(app, Method::PUT, "/api/v1/preferences", Some(body)).await?.0, StatusCode::OK);
    Ok(())
}

fn with_note(note: &str) -> Value {
    json!({
        "summary": "Verdict.",
        "chapters": [{ "start_s": 0.0, "end_s": 16.0, "title": "Le combat", "tone": "warn", "note": note }],
        "diagrams": [],
        "video": null
    })
}

/// Runs a review whose first answer carries `note`, and gives the refusal the model was sent, if any.
async fn refusal_of(app: &Router, note: &str) -> Result<Option<String>> {
    let script = vec![completion(with_note(note), 100, 10), completion(first_answer("Corrigé.", Value::Null), 100, 10)];
    let (fake, outcome) = run_with(app, script).await?;
    assert_eq!(outcome["state"], "done");
    Ok(fake.seen().get(1).map(|retry| text_of(&messages(retry)[3])))
}

#[tokio::test]
async fn decimal_seconds_in_a_note_are_refused_once_with_the_place_and_the_text() -> Result {
    let (app, _dir) = studio(false).await?;

    let refusal = refusal_of(&app, "Une unité est perdue entre 767,125 et 789,125 s.").await?;

    assert_eq!(
        refusal.as_deref(),
        Some(
            "Your answer was refused: chapter 0 note writes \"789,125 s\": write match times as m:ss, for example 13:36, never as seconds. Answer again with the corrected JSON object only."
        )
    );
    assert_eq!(saved_summaries(&app).await?, ["Corrigé."]);
    Ok(())
}

#[tokio::test]
async fn seconds_above_59_are_refused_but_a_short_duration_and_m_ss_are_not() -> Result {
    let (app, _dir) = studio(false).await?;

    let long = refusal_of(&app, "Tu perds tout à 816 s.").await?;
    assert!(long.is_some_and(|r| r.contains("chapter 0 note writes \"816 s\"")));
    let (app, _dir) = studio(false).await?;
    let clean = completion(with_note("À 13:36, tu bloques 30 s et 5\u{a0}s, puis 2 secondes."), 100, 10);
    let (fake, outcome) = run_with(&app, vec![clean]).await?;

    assert_eq!(outcome["state"], "done");
    assert_eq!(fake.requests(), 1);
    Ok(())
}

#[tokio::test]
async fn seconds_in_a_diagram_note_or_a_label_are_refused_too() -> Result {
    let (app, _dir) = studio(false).await?;
    let mut answer = first_answer("Verdict.", Value::Null);
    answer["diagrams"] = diagram();
    answer["diagrams"][0]["notes"] = json!(["Repli à 12,5 s"]);
    let script = vec![completion(answer, 100, 10), completion(first_answer("Corrigé.", Value::Null), 100, 10)];

    let (fake, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "done");
    let refusal = text_of(&messages(&fake.seen()[1])[3]);
    assert!(refusal.contains("diagram 0 note 0 writes \"12,5 s\""), "{refusal}");
    Ok(())
}

#[tokio::test]
async fn a_french_review_that_says_vous_is_refused_and_one_in_tu_is_saved() -> Result {
    let (app, _dir) = studio(false).await?;
    speak(&app, "fr").await?;

    let refusal =
        refusal_of(&app, "Ton Redemptor tombe, retirez le Maître de compagnie et vos deux Redemptors.").await?;

    let refusal = refusal.ok_or("the model was not asked again")?;
    assert!(
        refusal.contains(
            "chapter 0 note says \"vos\": a French review speaks to the player as tu, never vous, vos or votre"
        ),
        "{refusal}"
    );
    assert_eq!(saved_summaries(&app).await?, ["Corrigé."]);
    Ok(())
}

#[tokio::test]
async fn an_english_review_may_use_the_word_vous_and_a_french_one_may_use_tu() -> Result {
    let (app, _dir) = studio(false).await?;
    let script = vec![completion(with_note("Say vous to the French."), 100, 10)];
    let (_, outcome) = run_with(&app, script).await?;
    assert_eq!(outcome["state"], "done");

    let (app, _dir) = studio(false).await?;
    speak(&app, "fr").await?;
    let script = vec![completion(with_note("Tu retires le Maître de compagnie, puis tu te replies."), 100, 10)];
    let (_, outcome) = run_with(&app, script).await?;
    assert_eq!(outcome["state"], "done");
    Ok(())
}

#[tokio::test]
async fn a_second_answer_with_seconds_in_it_fails_the_review_with_the_reason() -> Result {
    let (app, _dir) = studio(false).await?;
    let script = vec![completion(with_note("À 100 s."), 100, 10), completion(with_note("Encore à 100 s."), 100, 10)];

    let (_, outcome) = run_with(&app, script).await?;

    assert_eq!(outcome["state"], "failed");
    assert_eq!(
        outcome["reason"],
        "the model's answer was not a valid review: chapter 0 note writes \"100 s\": write match times as m:ss, for example 13:36, never as seconds"
    );
    Ok(())
}
