use crate::knowledge::{Doc, KnowledgeBase, Scope};

pub static BASE: KnowledgeBase = KnowledgeBase {
    game_version: "1.0.7",
    patch: "Patch 1",
    build: "27288060",
    updated_at: "2026-12-15",
    docs: &[
        Doc { file: "patches.md", scope: Scope::Always, text: include_str!("../../../knowledge/dow4/patches.md") },
        Doc {
            file: "core-mechanics.md",
            scope: Scope::Always,
            text: include_str!("../../../knowledge/dow4/core-mechanics.md"),
        },
        Doc {
            file: "replay-rubric.md",
            scope: Scope::Always,
            text: include_str!("../../../knowledge/dow4/replay-rubric.md"),
        },
        Doc {
            file: "necrons.md",
            scope: Scope::Role("necrons"),
            text: include_str!("../../../knowledge/dow4/necrons.md"),
        },
        Doc {
            file: "space-marines.md",
            scope: Scope::Role("space_marines"),
            text: include_str!("../../../knowledge/dow4/space-marines.md"),
        },
        Doc { file: "orks.md", scope: Scope::Role("orks"), text: include_str!("../../../knowledge/dow4/orks.md") },
        Doc {
            file: "adeptus-mechanicus.md",
            scope: Scope::Role("adeptus_mechanicus"),
            text: include_str!("../../../knowledge/dow4/adeptus-mechanicus.md"),
        },
    ],
};
