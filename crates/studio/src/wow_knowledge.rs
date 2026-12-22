use crate::knowledge::{Doc, KnowledgeBase, Scope};

/// Every spec with a registered doc, as `PlayerSummary::role` spells it: class and spec, lowercase, `_` between.
pub const SPECS: [&str; 1] = ["death_knight_unholy"];

macro_rules! doc {
    ($file:literal, $scope:expr) => {
        Doc { file: $file, scope: $scope, text: include_str!(concat!("../../../knowledge/wow/", $file)) }
    };
}

pub static BASE: KnowledgeBase = KnowledgeBase {
    game_version: "12.1.7",
    patch: "12.1.7",
    build: "",
    updated_at: "2026-12-22",
    docs: &[doc!("death-knight-unholy.md", Scope::Role("death_knight_unholy"))],
};
