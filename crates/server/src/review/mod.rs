//! The server-driven review. The Studio builds a dossier of the match, asks the configured OpenAI-compatible
//! model once for a review, and only when that model asks for the video of the turning-point fight, a second
//! time with minimap frames of that fight. The structured answer is checked, then saved as coaching.

mod chat;
mod dossier;
mod lol;
mod prose;
mod wow;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use rmcp::schemars;
use serde::{Deserialize, Serialize};
use store::{Agent, StoredMatch};
use studio::{Coaching, Diagram, Game, TacticalCoaching, TacticalDiagram, TokenUsage};

use self::chat::{Chat, Message, Part};
pub use self::dossier::{
    Count, Dossier, DossierFight, DossierMilestone, DossierPlayer, DossierProgression, DossierTier, Kpis, MatchFacts,
    ResourcePoint, Severity, Side, TimelineStep, UnreadableDetail, Window,
};
pub use self::wow::{
    DossierFinding, DossierLoadout, GearGaps, KeyFacts, KeyResult, KnowledgeRef, LogFacts, Previous, PreviousPriority,
    PriorityAnswer, Progress, TalentGap, VerdictWord, WowAnswer, WowDossier, WowFacts,
};
use crate::api::AppState;
use crate::frames::{FrameView, clock, colour_legend, frame_at};

const INSTRUCTIONS: &str = include_str!("instructions.md");

/// A model gets one chance to fix an answer the Studio refused.
const ATTEMPTS: usize = 2;

/// How far from the fight a diagram's `at_s` may lie: the first frame shown is 5 s before it starts.
const AT_TOLERANCE_S: f64 = 5.0;

/// The model's request to see the fight that decided the match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct VideoRequest {
    /// The `index` of the turning-point fight in the dossier's `fights`.
    pub fight_index: usize,
    /// Why the telemetry cannot tell whether this fight was winnable and what to do instead.
    pub reason: String,
}

/// What the model answers to the dossier: the coaching, and the video it wants to see before it commits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ReviewAnswer {
    #[serde(flatten)]
    pub coaching: TacticalCoaching,
    /// Null, unless the telemetry cannot explain the turning-point fight and the match is recorded.
    #[serde(default)]
    pub video: Option<VideoRequest>,
}

/// What a review cost, and whether it ended in a saved coaching.
#[derive(Debug)]
pub(crate) struct Reviewed {
    pub usage: TokenUsage,
    pub outcome: Result<(), String>,
}

pub(crate) async fn review(state: &AppState, agent: &Agent, game: Game, id: &str) -> Reviewed {
    let mut usage = TokenUsage::default();
    let outcome = run(state, agent, game, id, &mut usage).await;
    Reviewed { usage, outcome }
}

async fn run(state: &AppState, agent: &Agent, game: Game, id: &str, usage: &mut TokenUsage) -> Result<(), String> {
    let found = state.get(game, id.to_owned()).await.map_err(|e| e.message())?;
    let language = state.preferences().await.map_err(|e| e.message())?.language;
    let chat = Chat::new(agent)?;
    match game {
        Game::Dow4 => {}
        Game::Wow => return wow::run(state, &chat, &found, language, usage).await,
        Game::Lol => return lol::run(state, &chat, &found, language, usage).await,
    }
    let dossier = Dossier::of(&found, language).map_err(|e| e.to_string())?;

    let facts = &dossier.facts;
    let mut messages = vec![Message::system(INSTRUCTIONS), Message::user(first_request(&dossier)?)];
    let (first, first_text) = converse(&chat, &mut messages, usage, |text| first_answer(text, facts)).await?;

    let coaching = match first.video.as_ref().filter(|_| facts.recorded) {
        Some(video) => match second_pass(state, &chat, usage, (&found, facts, first_text.as_str()), video).await? {
            Some(coaching) => coaching,
            None => first.coaching.into(),
        },
        None => first.coaching.into(),
    };
    state.save_coaching(game, id.to_owned(), coaching).await.map_err(|e| e.message())?;
    Ok(())
}

/// Sends `messages`, and while the answer fails `check`, once more with the refusal appended. Returns the
/// accepted answer with the text it was read from.
async fn converse<T>(
    chat: &Chat,
    messages: &mut Vec<Message>,
    usage: &mut TokenUsage,
    check: impl Fn(&str) -> Result<T, String>,
) -> Result<(T, String), String> {
    for attempt in 1..=ATTEMPTS {
        let reply = chat.complete(messages).await?;
        *usage = usage.plus(reply.usage);
        match check(&reply.content) {
            Ok(accepted) => return Ok((accepted, reply.content)),
            Err(refusal) if attempt < ATTEMPTS => {
                messages.push(Message::assistant(reply.content));
                messages.push(Message::user(format!(
                    "Your answer was refused: {refusal}. Answer again with the corrected JSON object only."
                )));
            }
            Err(refusal) => return Err(format!("the model's answer was not a valid review: {refusal}")),
        }
    }
    Err("the model was not asked".to_owned())
}

fn first_request(dossier: &Dossier) -> Result<String, String> {
    Ok(format!(
        "Review this match. The dossier, as JSON:\n\n{}\n\nAnswer with one JSON object that follows this JSON Schema, nothing else:\n\n{}",
        serde_json::to_string(dossier).map_err(|e| e.to_string())?,
        serde_json::to_string(&schemars::schema_for!(ReviewAnswer)).map_err(|e| e.to_string())?,
    ))
}

/// The JSON object inside a model's text, which may wrap it in a code fence or a sentence.
fn json_object(text: &str) -> Result<&str, String> {
    match (text.find('{'), text.rfind('}')) {
        (Some(open), Some(close)) if open < close => Ok(&text[open..=close]),
        _ => Err("the answer holds no JSON object".to_owned()),
    }
}

fn second_request(facts: &MatchFacts) -> Result<String, String> {
    Ok(format!(
        "Review this match. The matchup notes you applied in your first answer are left out. The dossier, as JSON:\n\n{}",
        serde_json::to_string(facts).map_err(|e| e.to_string())?,
    ))
}

fn first_answer(text: &str, dossier: &MatchFacts) -> Result<ReviewAnswer, String> {
    let answer: ReviewAnswer = serde_json::from_str(json_object(text)?).map_err(|e| format!("invalid JSON: {e}"))?;
    let coaching = Coaching::from(answer.coaching.clone());
    coaching.validate(dossier.duration_s).map_err(|e| e.to_string())?;
    prose::check(&coaching, dossier.language)?;
    if let Some(video) = &answer.video {
        fight_named(dossier, video.fight_index)?;
    }
    Ok(answer)
}

fn fight_named(dossier: &MatchFacts, index: usize) -> Result<&DossierFight, String> {
    dossier.fights.iter().find(|f| f.index == index).ok_or_else(|| {
        let known: Vec<String> = dossier.fights.iter().map(|f| f.index.to_string()).collect();
        format!("video.fight_index {index} is not a fight of the dossier (fights: [{}])", known.join(", "))
    })
}

/// Minimap frames of the fight: just before it, twice during it, and at its end, inside the match.
fn frame_times(fight: &DossierFight, duration_s: f64) -> Vec<f64> {
    let span = fight.end_s - fight.start_s;
    let mut times: Vec<f64> =
        [fight.start_s - 5.0, fight.start_s + span / 3.0, fight.start_s + 2.0 * span / 3.0, fight.end_s]
            .into_iter()
            .map(|t| t.clamp(0.0, duration_s.max(0.0)))
            .collect();
    times.dedup();
    times
}

/// The final coaching, once the model has seen the fight. `None` when no frame could be cut, so the first
/// answer stands. The conversation restarts from the instructions, the dossier without the notes and the
/// first answer's text, so the notes are not paid for twice.
async fn second_pass(
    state: &AppState,
    chat: &Chat,
    usage: &mut TokenUsage,
    (found, dossier, first_text): (&StoredMatch, &MatchFacts, &str),
    video: &VideoRequest,
) -> Result<Option<Coaching>, String> {
    let fight = fight_named(dossier, video.fight_index)?;
    let preferences = state.preferences().await.map_err(|e| e.message())?;
    let filter = FrameView::Minimap.filter(preferences.minimap);
    let mut frames = Vec::new();
    for t in frame_times(fight, dossier.duration_s) {
        if let Some(jpeg) =
            frame_at(state, dossier.game, &dossier.match_id, t, &filter).await.map_err(|e| e.message())?
        {
            frames.push((t, jpeg));
        }
    }
    if frames.is_empty() {
        return Ok(None);
    }

    let legend = colour_legend(preferences.minimap_colours.as_ref(), &found.summary.players);
    let mut parts = vec![
        Part::text(format!(
            "Here are minimap frames of fight {} ({} to {}), the one you asked to see. Judge it from them: was it winnable, \
             and how, or what should the player have done instead. Then answer again, with the whole review as one JSON \
             object that follows this JSON Schema, nothing else. Put the verdict in the chapter of that fight and draw a \
             tactical diagram of it, with `at_s` the time of the frame it depicts. Leave `video` out.\n\n{}",
            fight.index,
            fight.start,
            fight.end,
            serde_json::to_string(&schemars::schema_for!(TacticalCoaching)).map_err(|e| e.to_string())?,
        )),
        Part::text(legend),
    ];
    for (t, jpeg) in frames {
        parts.push(Part::text(format!("match {}", clock(t))));
        parts.push(Part::jpeg(&BASE64.encode(jpeg)));
    }
    let mut messages = vec![
        Message::system(INSTRUCTIONS),
        Message::user(second_request(dossier)?),
        Message::assistant(first_text),
        Message::user_parts(parts),
    ];
    let (coaching, _) = converse(chat, &mut messages, usage, |text| final_answer(text, fight, dossier)).await?;
    Ok(Some(coaching))
}

fn final_answer(text: &str, fight: &DossierFight, dossier: &MatchFacts) -> Result<Coaching, String> {
    let coaching: TacticalCoaching =
        serde_json::from_str(json_object(text)?).map_err(|e| format!("invalid JSON: {e}"))?;
    let coaching = Coaching::from(coaching);
    coaching.validate(dossier.duration_s).map_err(|e| e.to_string())?;
    prose::check(&coaching, dossier.language)?;
    if !coaching.chapters.iter().any(|c| c.start_s <= fight.end_s && c.end_s >= fight.start_s) {
        return Err(format!(
            "no chapter covers fight {} ({} to {}), where the verdict belongs",
            fight.index, fight.start, fight.end
        ));
    }
    if !coaching.diagrams.iter().any(|d| matches!(d, Diagram::Tactical(_))) {
        return Err("no diagram of the fight: add one tactical diagram of it to `diagrams`".to_owned());
    }
    for (i, diagram) in coaching.diagrams.iter().enumerate() {
        let Diagram::Tactical(TacticalDiagram { at_s: Some(at_s), .. }) = diagram else { continue };
        if !(fight.start_s - AT_TOLERANCE_S..=fight.end_s + AT_TOLERANCE_S).contains(at_s) {
            return Err(format!(
                "diagram {i}: at_s {at_s} is outside fight {} ({} to {}): set at_s to the time of a frame of that fight",
                fight.index, fight.start, fight.end
            ));
        }
    }
    Ok(coaching)
}
