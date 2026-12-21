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
        doc!("patches.md", Scope::Patches),
        doc!("core-mechanics.md", Scope::Always),
        doc!("maps.md", Scope::Always),
        doc!("replay-rubric.md", Scope::Always),
        doc!("necrons.md", Scope::Role("necrons")),
        doc!("necrons-units.md", Scope::Role("necrons")),
        doc!("build-orders-necrons.md", Scope::RoleVsOpponents("necrons")),
        doc!("orks.md", Scope::Role("orks")),
        doc!("orks-units.md", Scope::Role("orks")),
        doc!("build-orders-orks.md", Scope::RoleVsOpponents("orks")),
        doc!("space-marines.md", Scope::Role("space_marines")),
        doc!("space-marines-units.md", Scope::Role("space_marines")),
        doc!("build-orders-space-marines.md", Scope::RoleVsOpponents("space_marines")),
        doc!("adeptus-mechanicus.md", Scope::Role("adeptus_mechanicus")),
        doc!("adeptus-mechanicus-units.md", Scope::Role("adeptus_mechanicus")),
        doc!("build-orders-adeptus-mechanicus.md", Scope::RoleVsOpponents("adeptus_mechanicus")),
        doc!("matchup-space-marines-space-marines.md", Scope::Matchup("space_marines", "space_marines")),
        doc!("matchup-space-marines-orks.md", Scope::Matchup("space_marines", "orks")),
        doc!("matchup-space-marines-necrons.md", Scope::Matchup("space_marines", "necrons")),
        doc!("matchup-space-marines-adeptus-mechanicus.md", Scope::Matchup("space_marines", "adeptus_mechanicus")),
        doc!("matchup-orks-orks.md", Scope::Matchup("orks", "orks")),
        doc!("matchup-orks-necrons.md", Scope::Matchup("orks", "necrons")),
        doc!("matchup-orks-adeptus-mechanicus.md", Scope::Matchup("orks", "adeptus_mechanicus")),
        doc!("matchup-necrons-necrons.md", Scope::Matchup("necrons", "necrons")),
        doc!("matchup-necrons-adeptus-mechanicus.md", Scope::Matchup("necrons", "adeptus_mechanicus")),
        doc!(
            "matchup-adeptus-mechanicus-adeptus-mechanicus.md",
            Scope::Matchup("adeptus_mechanicus", "adeptus_mechanicus")
        ),
        doc!("team-games.md", Scope::Team),
    ],
};
