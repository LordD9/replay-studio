use crate::knowledge::{Doc, KnowledgeBase, Scope};

macro_rules! doc {
    ($file:literal, $scope:expr) => {
        Doc { file: $file, scope: $scope, text: include_str!(concat!("../../../knowledge/dow4/", $file)) }
    };
}

pub static BASE: KnowledgeBase = KnowledgeBase {
    game_version: "1.0.8",
    patch: "Patch 2",
    build: "27447005",
    updated_at: "2026-12-18",
    docs: &[
        doc!("patches.md", Scope::Always),
        doc!("core-mechanics.md", Scope::Always),
        doc!("maps.md", Scope::Always),
        doc!("replay-rubric.md", Scope::Always),
        doc!("necrons.md", Scope::Role("necrons")),
        doc!("necrons-units.md", Scope::Role("necrons")),
        doc!("orks.md", Scope::Role("orks")),
        doc!("orks-units.md", Scope::Role("orks")),
        doc!("space-marines.md", Scope::Role("space_marines")),
        doc!("space-marines-units.md", Scope::Role("space_marines")),
        doc!("adeptus-mechanicus.md", Scope::Role("adeptus_mechanicus")),
        doc!("adeptus-mechanicus-units.md", Scope::Role("adeptus_mechanicus")),
    ],
};
