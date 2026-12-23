//! The review of a World of Warcraft key. Its dossier is the key's facts, every finding with what it cost, the notes of
//! the dungeon and the spec, and the priorities of the player's last review with the verdict of each on this key. The
//! model picks the three findings that cost the most and says what to do instead. The Studio checks that each is a
//! finding of the dossier, at its moment, that the three are the mistakes that cost the most, and that the note it
//! rests on is one of the notes sent, and saves the three as chapters and as `wow::Priority` values the next review
//! follows. The notes are the sections of the dungeon and the specs this key needs (`KnowledgeBase::select_sections`).

use std::collections::BTreeSet;

use rmcp::schemars;
use serde::{Deserialize, Serialize};
use store::{StoredCoaching, StoredMatch};
use studio::{
    Ask, Chapter, Coaching, Game, Knowledge, Language, LoadoutGap, MAX_WOW_PRIORITIES, MatchSummary, TokenUsage, Tone,
};
use wow::{
    Build, Evidence, Finding, FindingKey, FindingKind, Followed, LogStart, Priority, Run, RunEnd, Slot, Total, Verdict,
};

use super::chat::{Chat, Message};
use super::{converse, json_object, prose};
use crate::api::AppState;
use crate::frames::clock;
use crate::parses::{LoadoutComparison, LoadoutDiff, ReferenceSummary, SlotDiff, compare_loadout};

const INSTRUCTIONS: &str = include_str!("instructions-wow.md");

/// A chapter of a priority lasts this long: the video seeks to its start.
const CHAPTER_S: f64 = 10.0;

/// How far the `at_s` of an answer may lie from its finding's: float noise only.
const AT_TOLERANCE_S: f64 = 0.05;

/// The shortest text that is a claim of a note, not a word of it.
const MIN_CLAIM_CHARS: usize = 12;

/// What the first request sends: the notes first, so that reviews of one dungeon share the start of their prompt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WowDossier {
    pub knowledge: Knowledge,
    #[serde(flatten)]
    pub facts: WowFacts,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WowFacts {
    pub language: Language,
    pub game: Game,
    pub match_id: String,
    pub build: Build,
    /// The dungeon's id as the notes name it, `den_of_nalorakk`. None for a dungeon outside the season.
    pub dungeon: Option<&'static str>,
    pub level: u8,
    pub affixes: Vec<u32>,
    pub result: KeyResult,
    /// The key's own time, which holds the 5 s of each death.
    pub duration_s: f64,
    /// `duration_s` as `m:ss`.
    pub duration: String,
    pub log: LogFacts,
    /// The local player's role (`class_spec`, or `unknown`).
    pub you: Option<String>,
    /// The roles of the other players of the group.
    pub group: Vec<String>,
    /// The local player's talents and gear against what players of their spec ran at this key level. None when
    /// nothing was compared: the log holds no loadout, or parses.gg has no reference or cannot be reached.
    pub loadout: Option<DossierLoadout>,
    /// The costliest first. `index` is what an answer names.
    pub findings: Vec<DossierFinding>,
    /// The priorities of the player's last review, when there is one.
    pub previous: Option<Previous>,
    /// The priority each finding would be, by `index`.
    #[serde(skip)]
    choices: Vec<Priority>,
}

/// `LoadoutDiff` as the review reads it: the reference with its sample, and only where the player differs from it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DossierLoadout {
    /// Where the reference comes from. A `thin` sample is what a few players ran, not the meta: say so, and do not
    /// call a gap a mistake.
    pub reference: ReferenceSummary,
    /// None when parses.gg publishes no picks for its most played build.
    pub talents: Option<TalentGap>,
    /// None when parses.gg holds no gear for this tier. Else only the slots with a missing enchant or gems, and the
    /// trinkets that are not among the most worn.
    pub gear: Option<GearGaps>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TalentGap {
    /// Parses that ran the build the player is held against, over the sample.
    pub build_share: f64,
    /// Picks of that build the player lacks.
    pub missing: usize,
    /// Picks the player has and that build lacks.
    pub extra: usize,
    /// Nodes both picked with a different number of points.
    pub rank_differs: usize,
    /// Picks they share.
    pub shared: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GearGaps {
    /// Parses the gear shares are drawn from.
    pub sample: u32,
    pub slots: Vec<SlotDiff>,
}

impl DossierLoadout {
    fn of(diff: &LoadoutDiff) -> DossierLoadout {
        DossierLoadout {
            reference: diff.reference.clone(),
            talents: diff.talents.as_ref().map(|t| TalentGap {
                build_share: t.reference.share,
                missing: t.missing.len(),
                extra: t.extra.len(),
                rank_differs: t.rank_differs.len(),
                shared: t.shared,
            }),
            gear: diff.gear.as_ref().map(|g| GearGaps {
                sample: g.sample,
                slots: g
                    .slots
                    .iter()
                    .filter(|s| s.missing_enchant.is_some() || s.missing_gems.is_some() || unusual_trinket(s))
                    .cloned()
                    .collect(),
            }),
        }
    }

    /// The parts of the notes the gaps make worth sending. A thin reference holds nothing against the player.
    fn gap(&self) -> LoadoutGap {
        if self.reference.thin {
            return LoadoutGap::default();
        }
        LoadoutGap {
            gear: self.gear.as_ref().is_some_and(|g| g.slots.iter().any(|s| !is_trinket(s))),
            trinkets: self.gear.as_ref().is_some_and(|g| g.slots.iter().any(is_trinket)),
        }
    }
}

fn is_trinket(slot: &SlotDiff) -> bool {
    matches!(slot.slot, Slot::Trinket1 | Slot::Trinket2)
}

/// A trinket worn, that is not one of the most worn ones parses.gg lists for the slot.
fn unusual_trinket(slot: &SlotDiff) -> bool {
    is_trinket(slot) && slot.player.is_some() && slot.player_item_share.is_none()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyResult {
    InTime,
    OverTime,
    /// The dungeon or the build's timer is not known.
    TimerUnknown,
    /// The key was left, or the log ends inside it.
    Abandoned,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "starts", rename_all = "snake_case")]
pub enum LogFacts {
    Key,
    /// The log opens inside a key already running: nothing before it is known, so every finding is from the logged part
    /// only, and a mistake that is absent may have been made before the log.
    MidKey {
        /// Key time spent before the log, a few seconds of death penalties included. None for a key not completed.
        unlogged: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DossierFinding {
    pub index: usize,
    /// Key seconds of the moment to show.
    pub at_s: f64,
    /// `at_s` as `m:ss`: the form a review cites it in.
    pub at: String,
    /// What it cost, as `m:ss`. A cooldown held costs cooldown time that did nothing, not group time.
    pub cost: String,
    /// All the findings of the same mistake in this key.
    pub same_key: KeyFacts,
    /// Times in the evidence are milliseconds since the key's first start: do not cite them.
    pub evidence: Evidence,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KeyFacts {
    pub cost: String,
    pub occurrences: u32,
}

impl KeyFacts {
    fn of(total: Total) -> KeyFacts {
        KeyFacts { cost: clock(total.cost.as_seconds()), occurrences: total.occurrences }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Previous {
    pub match_id: String,
    pub started_at: Option<String>,
    pub map: Option<String>,
    pub mode: Option<String>,
    /// In the order of the review, the first being what it put first.
    pub priorities: Vec<PreviousPriority>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PreviousPriority {
    pub index: usize,
    /// The title of the chapter the review gave it, as the player read it.
    pub was: Option<String>,
    pub key: FindingKey,
    /// What it cost then.
    pub before: KeyFacts,
    /// The Studio's verdict, with the new key's figures when the mistake is in it. Copy it, never judge.
    #[serde(flatten)]
    pub verdict: Verdict,
    pub now: Option<KeyFacts>,
}

/// What the model answers to the dossier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WowAnswer {
    /// One or two sentences: the verdict of the key.
    pub summary: String,
    /// One per entry of the dossier's `previous.priorities`, in its order. Empty when the dossier has no `previous`.
    #[serde(default)]
    pub progress: Vec<Progress>,
    /// The findings that cost the most, the costliest first: three, or one per different mistake when there are fewer.
    pub priorities: Vec<PriorityAnswer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Progress {
    /// The `index` of the entry of `previous.priorities`.
    pub previous: usize,
    /// The entry's `verdict`, copied.
    pub verdict: VerdictWord,
    /// What it means for the player now, one sentence.
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerdictWord {
    Fixed,
    Better,
    Same,
    Worse,
    Unknown,
}

impl From<Verdict> for VerdictWord {
    fn from(verdict: Verdict) -> Self {
        match verdict {
            Verdict::Fixed => VerdictWord::Fixed,
            Verdict::Better => VerdictWord::Better,
            Verdict::Same => VerdictWord::Same,
            Verdict::Worse => VerdictWord::Worse,
            Verdict::Unknown { .. } => VerdictWord::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PriorityAnswer {
    /// The `index` of the finding in the dossier's `findings`.
    pub finding: usize,
    /// The finding's `at_s`, copied: the moment of the video the point is about.
    pub at_s: f64,
    /// A short title that says the mistake.
    pub title: String,
    /// What to do instead the next time, concretely.
    pub instead: String,
    /// The note it rests on.
    pub knowledge: KnowledgeRef,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct KnowledgeRef {
    /// The `file` of a doc of the dossier's `knowledge`.
    pub doc: String,
    /// The claim of that doc, copied word for word without its evidence tag.
    pub claim: String,
}

impl WowDossier {
    /// `previous` is the player's last review that has priorities, with the match it was of.
    pub fn of(
        found: &StoredMatch,
        language: Language,
        previous: Option<&(MatchSummary, StoredCoaching)>,
        loadout: Option<DossierLoadout>,
    ) -> Result<WowDossier, String> {
        let summary = &found.summary;
        let run: Run =
            serde_json::from_value(found.detail.clone()).map_err(|e| format!("the stored key cannot be read: {e}"))?;
        let all = wow::findings(&run);
        let choices: Vec<Priority> = all.iter().filter_map(|f| Priority::of(&run, &all, f)).collect();
        let facts = WowFacts {
            language,
            game: Game::Wow,
            match_id: summary.id.clone(),
            build: run.build,
            dungeon: run.dungeon.slug,
            level: run.level,
            affixes: run.affixes.clone(),
            result: match run.ended {
                RunEnd::Completed { in_time: Some(true), .. } => KeyResult::InTime,
                RunEnd::Completed { in_time: Some(false), .. } => KeyResult::OverTime,
                RunEnd::Completed { in_time: None, .. } => KeyResult::TimerUnknown,
                RunEnd::Abandoned { .. } => KeyResult::Abandoned,
            },
            duration_s: summary.duration_s,
            duration: clock(summary.duration_s),
            log: match run.log_start {
                LogStart::KeyStart => LogFacts::Key,
                LogStart::MidKey { unlogged_ms } => {
                    LogFacts::MidKey { unlogged: unlogged_ms.map(|ms| clock(f64::from(ms) / 1000.0)) }
                }
            },
            you: summary.players.iter().find(|p| p.is_local).map(|p| p.role.clone()),
            group: summary.players.iter().filter(|p| !p.is_local).map(|p| p.role.clone()).collect(),
            loadout,
            findings: all
                .iter()
                .zip(&choices)
                .enumerate()
                .map(|(index, (f, priority))| DossierFinding {
                    index,
                    at_s: priority.at_s,
                    at: clock(priority.at_s),
                    cost: clock(f.cost.as_seconds()),
                    same_key: KeyFacts::of(priority.total),
                    evidence: f.evidence.clone(),
                })
                .collect(),
            previous: previous.map(|(earlier, review)| previous_of(earlier, review, &run, &all)),
            choices,
        };
        let gap = facts.loadout.as_ref().map(DossierLoadout::gap).unwrap_or_default();
        let knowledge = notes_for(&run, summary, &all, gap)?;
        Ok(WowDossier { knowledge, facts })
    }
}

/// The sections of the notes this key needs: the coached player's spec, what the others bring, the dungeon's parts the
/// log walks, and whatever names a spell of the findings. Gear and talents come with a gap in the loadout.
fn notes_for(run: &Run, summary: &MatchSummary, all: &[Finding], loadout: LoadoutGap) -> Result<Knowledge, String> {
    let spells: BTreeSet<u32> = all.iter().flat_map(|f| f.evidence.spell_ids()).collect();
    let bosses: Vec<u32> = run.bosses.iter().map(|b| b.encounter_id).collect();
    let group: Vec<&str> = summary.players.iter().filter(|p| !p.is_local).map(|p| p.role.as_str()).collect();
    let ask = Ask {
        local: summary.players.iter().find(|p| p.is_local).map(|p| p.role.as_str()),
        group: &group,
        dungeon: run.dungeon.slug,
        bosses: &bosses,
        from_start: matches!(run.log_start, LogStart::KeyStart),
        spells: &spells,
        interrupt_missed: all.iter().any(|f| f.kind() == FindingKind::MissedInterrupt),
        loadout,
    };
    Game::Wow.knowledge().select_sections(&ask)
}

fn previous_of(earlier: &MatchSummary, review: &StoredCoaching, run: &Run, all: &[Finding]) -> Previous {
    let priorities = review
        .coaching
        .wow_priorities
        .iter()
        .enumerate()
        .map(|(index, priority)| {
            let Followed { verdict, now } = wow::follow(priority, run, all);
            let was = review
                .coaching
                .chapters
                .iter()
                .find(|c| (c.start_s - priority.at_s).abs() <= AT_TOLERANCE_S)
                .map(|c| c.title.clone());
            PreviousPriority {
                index,
                was,
                key: priority.key.clone(),
                before: KeyFacts::of(priority.total),
                verdict,
                now: now.map(KeyFacts::of),
            }
        })
        .collect();
    Previous {
        match_id: earlier.id.clone(),
        started_at: earlier.started_at.clone(),
        map: earlier.map.clone(),
        mode: earlier.mode.clone(),
        priorities,
    }
}

impl WowFacts {
    /// How many priorities an answer holds: three, or one per different mistake of the key when there are fewer.
    fn wanted(&self) -> usize {
        let keys: BTreeSet<&FindingKey> = self.choices.iter().map(|p| &p.key).collect();
        keys.len().min(MAX_WOW_PRIORITIES)
    }
}

impl WowDossier {
    /// The answer in `text`, refused with the reason when the Studio cannot save it as a review of this key.
    pub fn answer(&self, text: &str) -> Result<Coaching, String> {
        let answer: WowAnswer = serde_json::from_str(json_object(text)?).map_err(|e| format!("invalid JSON: {e}"))?;
        let facts = &self.facts;
        facts.check_progress(&answer)?;
        facts.check_priorities(&answer, &self.knowledge)?;
        let spoken = facts.coaching(&answer, false);
        spoken.validate(facts.duration_s).map_err(|e| e.to_string())?;
        prose::check(&spoken, facts.language)?;
        let saved = facts.coaching(&answer, true);
        saved.validate(facts.duration_s).map_err(|e| e.to_string())?;
        Ok(saved)
    }
}

impl WowFacts {
    fn check_progress(&self, answer: &WowAnswer) -> Result<(), String> {
        let earlier = self.previous.as_ref().map_or(&[][..], |p| &p.priorities);
        if answer.progress.len() != earlier.len() {
            return Err(format!(
                "`progress` has {} entries and the dossier's previous.priorities {}: one entry per priority, in its order",
                answer.progress.len(),
                earlier.len()
            ));
        }
        for (i, (said, was)) in answer.progress.iter().zip(earlier).enumerate() {
            if said.previous != was.index {
                return Err(format!(
                    "progress {i}: previous is {}, the entry of this place is {}",
                    said.previous, was.index
                ));
            }
            if said.verdict != VerdictWord::from(was.verdict) {
                return Err(format!(
                    "progress {i}: verdict {:?} is not the Studio's for previous priority {}, {:?}: copy it",
                    said.verdict,
                    was.index,
                    VerdictWord::from(was.verdict)
                ));
            }
        }
        Ok(())
    }

    fn check_priorities(&self, answer: &WowAnswer, knowledge: &Knowledge) -> Result<(), String> {
        let wanted = self.wanted();
        if answer.priorities.len() != wanted {
            return Err(format!(
                "`priorities` has {} entries, it needs {wanted}: the findings that cost the most, one per different mistake",
                answer.priorities.len()
            ));
        }
        let mut keys = BTreeSet::new();
        for (i, p) in answer.priorities.iter().enumerate() {
            let Some(finding) = self.findings.get(p.finding) else {
                return Err(format!(
                    "priority {i}: finding {} is not a finding of the dossier (findings 0 to {})",
                    p.finding,
                    self.findings.len().saturating_sub(1)
                ));
            };
            if (p.at_s - finding.at_s).abs() > AT_TOLERANCE_S {
                return Err(format!(
                    "priority {i}: at_s {} is not the moment of finding {}, which is {} ({})",
                    p.at_s, p.finding, finding.at_s, finding.at
                ));
            }
            if !keys.insert(&self.choices[p.finding].key) {
                return Err(format!(
                    "priority {i}: finding {} is a mistake an earlier priority already names",
                    p.finding
                ));
            }
            if let Some(before) = i.checked_sub(1).map(|b| &self.choices[answer.priorities[b].finding]) {
                let mine = &self.choices[p.finding];
                if mine.total.cost > before.total.cost {
                    return Err(format!(
                        "priority {i}: finding {} costs {} in all, more than priority {} before it, {}: the costliest first",
                        p.finding,
                        clock(mine.total.cost.as_seconds()),
                        i - 1,
                        clock(before.total.cost.as_seconds())
                    ));
                }
            }
            if p.title.trim().is_empty() || p.instead.trim().is_empty() {
                return Err(format!("priority {i}: title and instead must say something"));
            }
            let Some(doc) = knowledge.docs.iter().find(|d| d.file == p.knowledge.doc) else {
                let known: Vec<&str> = knowledge.docs.iter().map(|d| d.file).collect();
                return Err(format!(
                    "priority {i}: knowledge.doc {:?} is not a doc of the dossier (docs: {})",
                    p.knowledge.doc,
                    known.join(", ")
                ));
            };
            let claim = p.knowledge.claim.trim();
            if claim.chars().count() < MIN_CLAIM_CHARS || !doc.text.contains(claim) {
                return Err(format!(
                    "priority {i}: knowledge.claim is not a passage of {} as the dossier holds it: copy a claim of the doc word for word, without its [L..] tag",
                    doc.file
                ));
            }
        }
        self.check_none_costlier(answer)
    }

    /// No mistake left out costs more than one of the priorities: the three are the costliest keys.
    fn check_none_costlier(&self, answer: &WowAnswer) -> Result<(), String> {
        let Some(least) = answer.priorities.last().and_then(|p| self.choices.get(p.finding)) else { return Ok(()) };
        let named: BTreeSet<&FindingKey> =
            answer.priorities.iter().filter_map(|p| self.choices.get(p.finding)).map(|c| &c.key).collect();
        match self.choices.iter().enumerate().find(|(_, c)| !named.contains(&c.key) && c.total.cost > least.total.cost)
        {
            Some((index, costlier)) => Err(format!(
                "finding {index} is a mistake that costs {} in all, more than the last priority's {}: the priorities are the mistakes that cost the most",
                clock(costlier.total.cost.as_seconds()),
                clock(least.total.cost.as_seconds())
            )),
            None => Ok(()),
        }
    }

    /// The review as the player reads it: each priority a chapter at its moment, in time order, numbered by rank. The
    /// claim a priority rests on is quoted in its note when `quote`, which is not the model's prose.
    fn coaching(&self, answer: &WowAnswer, quote: bool) -> Coaching {
        let mut chapters: Vec<Chapter> = answer
            .priorities
            .iter()
            .enumerate()
            .filter_map(|(rank, p)| {
                let finding = self.findings.get(p.finding)?;
                let note = if quote {
                    format!("{} — {}: \"{}\"", p.instead.trim(), p.knowledge.doc, p.knowledge.claim.trim())
                } else {
                    p.instead.trim().to_owned()
                };
                Some(Chapter {
                    start_s: finding.at_s,
                    end_s: (finding.at_s + CHAPTER_S).min(self.duration_s),
                    title: format!("{}. {}", rank + 1, p.title.trim()),
                    tone: tone(&finding.evidence),
                    note,
                    annotations: Vec::new(),
                })
            })
            .collect();
        chapters.sort_by(|a, b| a.start_s.total_cmp(&b.start_s));
        let notes: Vec<&str> = answer.progress.iter().map(|p| p.note.trim()).collect();
        let summary = std::iter::once(answer.summary.trim()).chain(notes).collect::<Vec<_>>().join(" ");
        Coaching {
            summary,
            chapters,
            diagrams: Vec::new(),
            wow_priorities: answer.priorities.iter().filter_map(|p| self.choices.get(p.finding).cloned()).collect(),
        }
    }
}

fn tone(evidence: &Evidence) -> Tone {
    match evidence {
        Evidence::Death { .. } => Tone::Critical,
        Evidence::AvoidableDamage { .. } | Evidence::MissedInterrupt { .. } | Evidence::HeldCooldown { .. } => {
            Tone::Warn
        }
        Evidence::IdleInCombat { .. } => Tone::Info,
    }
}

/// Reviews a stored key and saves the review. The one model call and its retry are the other games' (`converse`).
pub(super) async fn run(
    state: &AppState,
    chat: &Chat,
    found: &StoredMatch,
    language: Language,
    usage: &mut TokenUsage,
) -> Result<(), String> {
    let previous = last_review(state, &found.summary).await?;
    let loadout = loadout_of(state, found).await;
    let dossier = WowDossier::of(found, language, previous.as_ref(), loadout)?;
    let mut messages = vec![Message::system(INSTRUCTIONS), Message::user(request(&dossier)?)];
    let (coaching, _) = converse(chat, &mut messages, usage, |text| dossier.answer(text)).await?;
    state.save_coaching(Game::Wow, found.summary.id.clone(), coaching).await.map_err(|e| e.message())?;
    Ok(())
}

/// The player's loadout against parses.gg's reference. A review does not wait on parses.gg: when it cannot be reached
/// or has nothing for the spec, the dossier has no loadout.
async fn loadout_of(state: &AppState, found: &StoredMatch) -> Option<DossierLoadout> {
    let client = state.parses().ok()?;
    match compare_loadout(client, &found.detail).await {
        Ok(LoadoutComparison::Compared(diff)) => Some(DossierLoadout::of(&diff)),
        Ok(LoadoutComparison::NoData(_) | LoadoutComparison::NoLoadout { .. }) => None,
        Err(e) => {
            tracing::warn!("the review of {} has no loadout: {e}", found.summary.id);
            None
        }
    }
}

/// The last review of an earlier key of the same player that kept priorities, whatever its dungeon.
async fn last_review(
    state: &AppState,
    summary: &MatchSummary,
) -> Result<Option<(MatchSummary, StoredCoaching)>, String> {
    let (Some(me), Some(started_at)) = (summary.players.iter().find(|p| p.is_local), summary.started_at.clone()) else {
        return Ok(None);
    };
    let player = me.id.clone();
    state.with_store(move |s| s.last_prioritised_review(Game::Wow, &player, &started_at)).await.map_err(|e| e.message())
}

fn request(dossier: &WowDossier) -> Result<String, String> {
    Ok(format!(
        "Review this key. The dossier, as JSON:\n\n{}\n\nAnswer with one JSON object that follows this JSON Schema, nothing else:\n\n{}",
        serde_json::to_string(dossier).map_err(|e| e.to_string())?,
        serde_json::to_string(&schemars::schema_for!(WowAnswer)).map_err(|e| e.to_string())?,
    ))
}
