use serde::Serialize;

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
    /// Both roles are in the match. A mirror needs the role twice.
    /// Teams are not read, so a 2v2 also gets the docs of each allied pair.
    Matchup(&'static str, &'static str),
    /// More than two players.
    Team,
}

impl Scope {
    fn applies(&self, roles: &[&str]) -> bool {
        let count = |r: &str| roles.iter().filter(|x| **x == r).count();
        roles.is_empty()
            || match *self {
                Scope::Always => true,
                Scope::Role(r) => count(r) > 0,
                Scope::Matchup(a, b) if a == b => count(a) > 1,
                Scope::Matchup(a, b) => count(a) > 0 && count(b) > 0,
                Scope::Team => roles.len() > 2,
            }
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
    pub text: &'static str,
}

impl KnowledgeBase {
    /// Docs for everyone plus those of the given roles. No role means every doc.
    pub fn select(&self, roles: &[&str]) -> Knowledge {
        let docs = self
            .docs
            .iter()
            .filter(|d| d.scope.applies(roles))
            .map(|d| KnowledgeDoc { file: d.file, text: d.text })
            .collect();
        Knowledge {
            game_version: self.game_version,
            patch: self.patch,
            build: self.build,
            updated_at: self.updated_at,
            docs,
        }
    }
}
