use std::borrow::Cow;

use serde::Serialize;

use crate::{MatchSummary, PlayerSummary};

/// Coaching notes bundled with the binary, so a release always ships the notes it was reviewed with.
#[derive(Debug)]
pub struct KnowledgeBase {
    pub game_version: &'static str,
    pub patch: &'static str,
    pub build: &'static str,
    /// `YYYY-MM-DD`.
    pub updated_at: &'static str,
    pub docs: &'static [Doc],
}

#[derive(Debug)]
pub struct Doc {
    pub file: &'static str,
    pub scope: Scope,
    pub text: &'static str,
}

#[derive(Debug)]
pub enum Scope {
    Always,
    /// A `PlayerSummary::role` of the same game.
    Role(&'static str),
    /// The local player plays one of these roles: a doc shared by several roles, like the advice every WoW healer
    /// spec shares. A group always has a healer, so the coached player's role decides, not the group's; without a
    /// known local player (roles asked for by name), any of them.
    AnyRole(&'static [&'static str]),
    /// Like `Role`. When the sides are known, the `## Against <faction>` sections are cut to the factions of the
    /// local player's opponents. What comes before the first one stays.
    RoleVsOpponents(&'static str),
    /// When the sides are known: the local player's role against an opponent's, a mirror when an opponent plays
    /// the local player's role. Otherwise both roles are in the match, a mirror needs the role twice.
    Matchup(&'static str, &'static str),
    /// More than two players. When the sides are known, a `###` section titled with factions (`Orks and Necrons`)
    /// is cut unless every one of them is in the match.
    Team,
    /// Like `Always`. When the sides are known, the `###` sections of factions not in the match are cut, and so are
    /// the `##` sections of other patches than `KnowledgeBase::patch`: `Patch N`, `Hotfix`, `Earlier`.
    Patches,
    /// The match's `MatchSummary::map` is this one, whoever plays. A match on another map, or on none, gets no such
    /// doc, unless nothing is known about the match at all.
    Map(&'static str),
}

impl Scope {
    /// The role of a faction doc, `None` for the others.
    pub fn role(&self) -> Option<&'static str> {
        match *self {
            Scope::Role(r) | Scope::RoleVsOpponents(r) => Some(r),
            Scope::Always | Scope::AnyRole(_) | Scope::Matchup(..) | Scope::Team | Scope::Patches | Scope::Map(_) => {
                None
            }
        }
    }

    /// The map of a map doc, `None` for the others.
    pub fn map(&self) -> Option<&'static str> {
        match *self {
            Scope::Map(m) => Some(m),
            Scope::Always
            | Scope::Role(_)
            | Scope::AnyRole(_)
            | Scope::RoleVsOpponents(_)
            | Scope::Matchup(..)
            | Scope::Team
            | Scope::Patches => None,
        }
    }

    fn applies(&self, scope: &MatchScope) -> bool {
        let roles = scope.roles();
        let count = |r: &str| roles.iter().filter(|x| **x == r).count();
        match (self, scope) {
            (Scope::Map(m), _) => match scope.map() {
                Some(known) => known == *m,
                None => roles.is_empty(),
            },
            _ if roles.is_empty() => true,
            (Scope::Always | Scope::Patches, _) => true,
            (Scope::Role(r) | Scope::RoleVsOpponents(r), _) => count(r) > 0,
            (Scope::AnyRole(rs), _) => match scope.local() {
                Some(me) => rs.contains(&me),
                None => rs.iter().any(|r| count(r) > 0),
            },
            (Scope::Matchup(a, b), MatchScope::Sides { local, enemies, .. }) => {
                let faces = |mine: &str, theirs: &str| local == mine && enemies.iter().any(|e| e == theirs);
                faces(a, b) || faces(b, a)
            }
            (Scope::Matchup(a, b), MatchScope::Unknown { .. }) if a == b => count(a) > 1,
            (Scope::Matchup(a, b), MatchScope::Unknown { .. }) => count(a) > 0 && count(b) > 0,
            (Scope::Team, _) => roles.len() > 2,
        }
    }
}

/// Who plays whom in a match, read once from its players.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchScope {
    /// The local player's role, the roles of the other players on their team, and those of the opposing teams.
    Sides { local: String, allies: Vec<String>, enemies: Vec<String>, map: Option<String> },
    /// The local player or an opposing player is not known: the role of every player, whatever the side, and the
    /// local player's when known (a WoW group has no opponents).
    Unknown { local: Option<String>, roles: Vec<String>, map: Option<String> },
}

impl MatchScope {
    /// The scope of a recorded match: its players and its map.
    pub fn for_match(summary: &MatchSummary) -> MatchScope {
        MatchScope::of(&summary.players).on_map(summary.map.as_deref())
    }

    /// The same scope on `map`, a value of `MatchSummary::map`.
    pub fn on_map(mut self, map: Option<&str>) -> MatchScope {
        let (MatchScope::Sides { map: slot, .. } | MatchScope::Unknown { map: slot, .. }) = &mut self;
        *slot = map.map(str::to_owned);
        self
    }

    pub fn of(players: &[PlayerSummary]) -> MatchScope {
        let me = players.iter().find(|p| p.is_local);
        let all = || MatchScope::Unknown {
            local: me.map(|p| p.role.clone()),
            roles: players.iter().map(|p| p.role.clone()).collect(),
            map: None,
        };
        let Some(me) = me else {
            return all();
        };
        let enemies: Vec<String> = players.iter().filter(|p| p.team != me.team).map(|p| p.role.clone()).collect();
        if enemies.is_empty() {
            return all();
        }
        let allies = players.iter().filter(|p| p.team == me.team && p.id != me.id).map(|p| p.role.clone()).collect();
        MatchScope::Sides { local: me.role.clone(), allies, enemies, map: None }
    }

    pub fn from_roles(roles: &[&str]) -> MatchScope {
        MatchScope::Unknown { local: None, roles: roles.iter().map(|r| (*r).to_owned()).collect(), map: None }
    }

    /// The local player's role, when known.
    fn local(&self) -> Option<&str> {
        match self {
            MatchScope::Sides { local, .. } => Some(local),
            MatchScope::Unknown { local, .. } => local.as_deref(),
        }
    }

    /// The role of every player.
    fn roles(&self) -> Vec<&str> {
        match self {
            MatchScope::Sides { local, allies, enemies, .. } => {
                std::iter::once(local).chain(allies).chain(enemies).map(String::as_str).collect()
            }
            MatchScope::Unknown { roles, .. } => roles.iter().map(String::as_str).collect(),
        }
    }

    fn map(&self) -> Option<&str> {
        let (MatchScope::Sides { map, .. } | MatchScope::Unknown { map, .. }) = self;
        map.as_deref()
    }
}

/// What an agent gets: the base's version, to compare with the match's, and the docs that apply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Knowledge {
    pub game_version: &'static str,
    pub patch: &'static str,
    pub build: &'static str,
    pub updated_at: &'static str,
    pub docs: Vec<KnowledgeDoc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KnowledgeDoc {
    pub file: &'static str,
    pub text: Cow<'static, str>,
}

/// `text` without the sections `keep` refuses, given each heading's level (number of `#`) and title. A refused
/// section takes its subsections with it. What comes before the first heading stays.
pub fn retain_sections<'a>(text: &'a str, keep: impl Fn(usize, &str) -> bool) -> Cow<'a, str> {
    let mut out = String::with_capacity(text.len());
    let mut dropping: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        if let Some((level, title)) = heading(line) {
            if dropping.is_some_and(|d| level <= d) {
                dropping = None;
            }
            if dropping.is_none() && !keep(level, title) {
                dropping = Some(level);
            }
        }
        if dropping.is_none() {
            out.push_str(line);
        }
    }
    if out.len() == text.len() { Cow::Borrowed(text) } else { Cow::Owned(out) }
}

pub(crate) fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|b| *b == b'#').count();
    let title = line[level..].strip_prefix(' ')?;
    (1..=6).contains(&level).then(|| (level, title.trim()))
}

/// `Space Marines` as the role `space_marines`.
fn role_of(faction: &str) -> String {
    faction.trim().to_lowercase().replace(' ', "_")
}

impl KnowledgeBase {
    /// Docs for everyone plus those of the given roles. No role means every doc.
    pub fn select(&self, roles: &[&str]) -> Knowledge {
        self.select_for(&MatchScope::from_roles(roles))
    }

    /// Docs for everyone plus those of the match's roles. Where the sides are known, the docs of the opposing side
    /// and the faction sections of the others are trimmed to what the local player needs.
    pub fn select_for(&self, scope: &MatchScope) -> Knowledge {
        let docs = self
            .docs
            .iter()
            .filter(|d| d.scope.applies(scope))
            .map(|d| KnowledgeDoc { file: d.file, text: self.text_of(d, scope) })
            .collect();
        Knowledge {
            game_version: self.game_version,
            patch: self.patch,
            build: self.build,
            updated_at: self.updated_at,
            docs,
        }
    }

    fn text_of(&self, doc: &Doc, scope: &MatchScope) -> Cow<'static, str> {
        if !matches!(scope, MatchScope::Sides { .. }) {
            return Cow::Borrowed(doc.text);
        }
        let roles = scope.roles();
        let factions: Vec<&str> = self.docs.iter().filter_map(|d| d.scope.role()).collect();
        let factions_in_match = |title: &str| {
            let named: Vec<String> = title.split(" and ").map(role_of).collect();
            !named.iter().all(|r| factions.contains(&r.as_str())) || named.iter().all(|r| roles.contains(&r.as_str()))
        };
        match doc.scope {
            Scope::RoleVsOpponents(_) => {
                let MatchScope::Sides { enemies, .. } = scope else {
                    return Cow::Borrowed(doc.text);
                };
                retain_sections(doc.text, |level, title| match title.strip_prefix("Against ") {
                    Some(faction) if level == 2 => enemies.contains(&role_of(faction)),
                    _ => true,
                })
            }
            Scope::Patches => {
                let current = format!("{} ", self.patch);
                retain_sections(doc.text, |level, title| match level {
                    2 => {
                        let older = title.starts_with("Patch ") && title != self.patch && !title.starts_with(&current);
                        !(older || title.starts_with("Hotfix") || title.starts_with("Earlier"))
                    }
                    3 => factions_in_match(title),
                    _ => true,
                })
            }
            Scope::Team => retain_sections(doc.text, |level, title| level != 3 || factions_in_match(title)),
            _ => Cow::Borrowed(doc.text),
        }
    }
}
