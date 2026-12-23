//! Which sections of the WoW notes a review sends. A WoW doc is a list of `##` sections (and `###` inside them), each
//! saying what it is about with a kind, so the choice never reads a title, which differs from file to file:
//!
//! ```text
//! ## Priority: single target and AoE
//! <!-- kind: priority -->
//! ```
//!
//! A `###` without a marker has its `##`'s kind. The kinds are `SectionKind`, a closed list. `knowledge/README.md`
//! says what each one holds, and a test refuses a section without a kind or with an unknown one.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::str::FromStr;

use crate::knowledge::{Doc, Knowledge, KnowledgeBase, KnowledgeDoc, Scope, heading};

/// What a section is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionKind {
    /// Of a spec doc: what the doc says about its patch and season.
    Patch,
    /// What the spec does in Mythic+, its place in the group.
    Role,
    /// Resources and the basic loop of the rotation.
    CoreLoop,
    /// What to press: the priority list, the mitigation or the healing priorities.
    Priority,
    Cooldowns,
    Defensives,
    /// What the spec brings the group: interrupts, stops, crowd control, dispels, battle resurrection.
    InterruptsUtility,
    /// Utility by dungeon.
    DungeonUtility,
    Affixes,
    Talents,
    /// What a healer or a tank does in damage.
    Damage,
    /// What changed this season or since the dungeon went live.
    Tuning,
    Mistakes,
    /// Gear, stats, enchants and gems: sent when the player's loadout differs from the reference.
    Gear,
    /// Trinkets: like `Gear`.
    Trinkets,
    SpellIds,
    /// Hypotheses to check in a log. The Studio's findings are those checks.
    LogChecks,
    /// What the doc does not cover.
    Gaps,
    /// Of a dungeon doc.
    Timer,
    InterruptsAndStops,
    /// Avoidable damage and dangerous mechanics: the heading of the sections of the dungeon.
    Avoidable,
    /// How the dungeon starts: only a key logged from its start walks it.
    Route,
    /// A video guide's summary.
    Guide,
    /// The pulls on the way to these encounters, and the encounters. Ids are the log's `ENCOUNTER_START`.
    Boss(Vec<u32>),
    /// What the dungeon asks of one spec, `class_spec` as `PlayerSummary::role` writes it.
    ForSpec(String),
}

impl FromStr for SectionKind {
    type Err = String;

    fn from_str(text: &str) -> Result<SectionKind, String> {
        let text = text.trim();
        if let Some(ids) = text.strip_prefix("boss:") {
            let ids: Result<Vec<u32>, _> = ids.split(',').map(|id| id.trim().parse()).collect();
            return match ids {
                Ok(ids) => Ok(SectionKind::Boss(ids)),
                Err(_) => Err(format!("`{text}`: boss:<encounter id>[,<encounter id>] expected")),
            };
        }
        if let Some(spec) = text.strip_prefix("for_spec:") {
            let word = |c: char| c.is_ascii_lowercase() || c == '_';
            return if !spec.is_empty() && spec.chars().all(word) {
                Ok(SectionKind::ForSpec(spec.to_owned()))
            } else {
                Err(format!("`{text}`: for_spec:<class_spec> expected"))
            };
        }
        Ok(match text {
            "patch" => SectionKind::Patch,
            "role" => SectionKind::Role,
            "core_loop" => SectionKind::CoreLoop,
            "priority" => SectionKind::Priority,
            "cooldowns" => SectionKind::Cooldowns,
            "defensives" => SectionKind::Defensives,
            "interrupts_utility" => SectionKind::InterruptsUtility,
            "dungeon_utility" => SectionKind::DungeonUtility,
            "affixes" => SectionKind::Affixes,
            "talents" => SectionKind::Talents,
            "damage" => SectionKind::Damage,
            "tuning" => SectionKind::Tuning,
            "mistakes" => SectionKind::Mistakes,
            "gear" => SectionKind::Gear,
            "trinkets" => SectionKind::Trinkets,
            "spell_ids" => SectionKind::SpellIds,
            "log_checks" => SectionKind::LogChecks,
            "gaps" => SectionKind::Gaps,
            "timer" => SectionKind::Timer,
            "interrupts_and_stops" => SectionKind::InterruptsAndStops,
            "avoidable" => SectionKind::Avoidable,
            "route" => SectionKind::Route,
            "guide" => SectionKind::Guide,
            other => return Err(format!("unknown kind `{other}`")),
        })
    }
}

impl SectionKind {
    /// A section of this kind that names a spell of the findings is sent for it. Not the lists of spell ids, which
    /// name every spell of the spec and would come for any one of them, nor the sections about gear, which wait for a
    /// loadout gap, nor those that list what is missing.
    fn follows_spells(&self) -> bool {
        !matches!(
            self,
            SectionKind::Patch
                | SectionKind::SpellIds
                | SectionKind::Gear
                | SectionKind::Trinkets
                | SectionKind::LogChecks
                | SectionKind::Gaps
        )
    }
}

/// A `##` or `###` section of a doc: its heading, and its own text up to the next heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section<'a> {
    /// 2 or 3.
    pub level: usize,
    pub title: &'a str,
    pub kind: SectionKind,
    /// The index of the `##` a `###` is in.
    pub parent: Option<usize>,
    /// The text after the heading and its kind marker, up to the next `##` or `###`.
    pub body: &'a str,
}

/// A doc cut into its sections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notes<'a> {
    /// The `#` heading line, with its newline.
    pub title: &'a str,
    pub sections: Vec<Section<'a>>,
}

const MARKER_OPEN: &str = "<!-- kind:";

/// The sections of `text`, front matter and everything before the first `##` left out. A `##` with no kind, and any
/// section whose kind is unknown, is an error naming it.
pub fn parse_sections(text: &str) -> Result<Notes<'_>, String> {
    let text = match text.strip_prefix("---\n") {
        Some(rest) => rest.split_once("\n---\n").map_or(rest, |(_, after)| after),
        None => text,
    };
    let mut notes = Notes { title: "", sections: Vec::new() };
    let mut open: Option<(Section<'_>, usize)> = None;
    let mut offset = 0;
    let mut fence = false;
    let mut lines = text.split_inclusive('\n');
    let mut next = lines.next();
    while let Some(line) = next {
        next = lines.next();
        let start = offset;
        offset += line.len();
        if line.starts_with("```") {
            fence = !fence;
        }
        let Some((level, title)) = heading(line.trim_end()).filter(|_| !fence) else { continue };
        if level == 1 && notes.title.is_empty() {
            notes.title = line;
        }
        if level != 2 && level != 3 {
            continue;
        }
        if let Some((mut done, body_start)) = open.take() {
            done.body = &text[body_start..start];
            notes.sections.push(done);
        }
        let marker = next.filter(|n| n.trim_start().starts_with(MARKER_OPEN)).map(|n| {
            offset += n.len();
            next = lines.next();
            n.trim().strip_prefix(MARKER_OPEN).and_then(|rest| rest.strip_suffix("-->")).unwrap_or("")
        });
        let parent = notes.sections.iter().rposition(|s| s.level == 2).filter(|_| level == 3);
        let kind = match (marker, parent) {
            (Some(marker), _) => marker.parse().map_err(|e| format!("{} {title}: {e}", "#".repeat(level)))?,
            (None, Some(parent)) => notes.sections[parent].kind.clone(),
            (None, None) => {
                return Err(format!(
                    "{} {title}: no `{MARKER_OPEN} <kind> -->` line under the heading",
                    "#".repeat(level)
                ));
            }
        };
        open = Some((Section { level, title, kind, parent, body: "" }, offset));
    }
    if let Some((mut done, body_start)) = open {
        done.body = &text[body_start..];
        notes.sections.push(done);
    }
    Ok(notes)
}

/// What a review knows of the key, and so which sections it needs.
#[derive(Debug, Clone, Copy)]
pub struct Ask<'a> {
    /// The coached player's `class_spec`, when the log says.
    pub local: Option<&'a str>,
    /// The others' `class_spec`.
    pub group: &'a [&'a str],
    /// The dungeon's id as `Scope::Map` writes it.
    pub dungeon: Option<&'a str>,
    /// The encounters the logged part pulled, from `ENCOUNTER_START`.
    pub bosses: &'a [u32],
    /// The log holds the key from its start, so the way in is walked.
    pub from_start: bool,
    /// Every spell id the findings name.
    pub spells: &'a BTreeSet<u32>,
    /// A cast the player's interrupt could have stopped went through: what the others bring is worth a word.
    pub interrupt_missed: bool,
    /// Where the player's loadout differs from the reference.
    pub loadout: LoadoutGap,
}

/// What differs between the player's loadout and the reference it was held against. Nothing, when the loadout was
/// not compared or the reference is too thin to hold it against.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LoadoutGap {
    /// A missing enchant or gem: the gear sections are worth a word.
    pub gear: bool,
    /// A trinket the reference's most worn trinkets do not include: the trinket sections are.
    pub trinkets: bool,
}

/// Whose notes a doc holds, for this key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of {
    Coached,
    Other,
    Dungeon,
}

impl Ask<'_> {
    fn part_of(&self, doc: &Doc) -> Option<Of> {
        match doc.scope {
            Scope::Role(role) if Some(role) == self.local => Some(Of::Coached),
            Scope::Role(role) if self.group.contains(&role) => Some(Of::Other),
            Scope::Map(map) if Some(map) == self.dungeon => Some(Of::Dungeon),
            Scope::Always => {
                let mine = self.local.and_then(wow::group_role)?;
                front_list(doc.text, "roles").contains(&mine).then_some(Of::Coached)
            }
            _ => None,
        }
    }

    fn keeps(&self, of: Of, section: &Section<'_>) -> bool {
        use SectionKind::*;
        let by_kind = match (of, &section.kind) {
            (Of::Coached, Role | Priority | Cooldowns | Defensives | InterruptsUtility | Mistakes) => true,
            (Of::Coached, Gear) => self.loadout.gear,
            (Of::Coached, Trinkets) => self.loadout.trinkets,
            (Of::Other, InterruptsUtility) => self.interrupt_missed,
            (Of::Dungeon, Timer | InterruptsAndStops | Avoidable) => true,
            (Of::Dungeon, Route) => self.from_start,
            (Of::Dungeon, Boss(ids)) => ids.iter().any(|id| self.bosses.contains(id)),
            (Of::Dungeon, ForSpec(spec)) => Some(spec.as_str()) == self.local,
            _ => false,
        };
        by_kind || (of != Of::Other && section.kind.follows_spells() && self.names_a_spell(section.body))
    }

    fn names_a_spell(&self, text: &str) -> bool {
        !self.spells.is_empty()
            && text
                .split(|c: char| !c.is_ascii_digit())
                .filter(|run| run.len() >= 4)
                .filter_map(|run| run.parse::<u32>().ok())
                .any(|id| self.spells.contains(&id))
    }
}

/// The items of the front matter's `name: [a, b]` line.
fn front_list<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let Some((front, _)) = text.strip_prefix("---\n").and_then(|rest| rest.split_once("\n---\n")) else {
        return Vec::new();
    };
    front
        .lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix(": "))
        .unwrap_or_default()
        .trim_matches(['[', ']'])
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

impl KnowledgeBase {
    /// The notes a review of one key sends, for a game whose docs are cut into kinds (World of Warcraft).
    ///
    /// - The coached player's spec: what it is for, its priority, cooldowns, defensives, interrupts and utility, its
    ///   mistakes. Its gear and its trinkets only with a gap in the matching part of the loadout. A role doc (`roles: [healer]` in its front matter,
    ///   registered `Scope::Always`) the same, when the player has that role.
    /// - The other players' specs: what they bring the group, interrupts and utility, when a cast went through the
    ///   player's interrupt, and nothing otherwise.
    /// - The dungeon: timer, interrupts, avoidable damage, the sections of the bosses pulled in the log (and the way
    ///   in, for a key logged from its start), and what it asks of the player's spec.
    /// - Anywhere but in the others' specs: a section that names a spell the findings name, whatever its kind but
    ///   gear, trinkets, log checks and gaps.
    ///
    /// The docs stay in the base's order. A doc with no section to send is left out, and a section keeps its text
    /// as written, without its kind marker.
    ///
    /// # Errors
    /// A doc that has a section with no valid kind. A test of the base refuses that, so a released build has none.
    pub fn select_sections(&self, ask: &Ask<'_>) -> Result<Knowledge, String> {
        let mut docs = Vec::new();
        for doc in self.docs {
            let Some(of) = ask.part_of(doc) else { continue };
            let notes = parse_sections(doc.text).map_err(|e| format!("{}: {e}", doc.file))?;
            let kept: Vec<usize> = (0..notes.sections.len()).filter(|&i| ask.keeps(of, &notes.sections[i])).collect();
            if !kept.is_empty() {
                docs.push(KnowledgeDoc { file: doc.file, text: Cow::Owned(render(&notes, &kept)) });
            }
        }
        Ok(Knowledge {
            game_version: self.game_version,
            patch: self.patch,
            build: self.build,
            updated_at: self.updated_at,
            docs,
        })
    }
}

/// The title, then each kept section as written. A `###` whose `##` is not kept brings the `##`'s heading alone.
fn render(notes: &Notes<'_>, kept: &[usize]) -> String {
    let mut out = String::from(notes.title);
    out.push('\n');
    let mut headed = BTreeSet::new();
    for &i in kept {
        let section = &notes.sections[i];
        if let Some(parent) = section.parent.filter(|p| !kept.contains(p) && headed.insert(*p)) {
            out.push_str("## ");
            out.push_str(notes.sections[parent].title);
            out.push_str("\n\n");
        }
        out.push_str(&"#".repeat(section.level));
        out.push(' ');
        out.push_str(section.title);
        out.push('\n');
        out.push_str(section.body);
    }
    out
}
