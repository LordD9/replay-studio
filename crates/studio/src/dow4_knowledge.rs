use crate::knowledge::{Doc, KnowledgeBase, Scope};

pub static BASE: KnowledgeBase = KnowledgeBase {
    game_version: "1.0.8",
    patch: "Patch 2",
    build: "27447005",
    updated_at: "2026-12-18",
    docs: &[Doc { file: "patches.md", scope: Scope::Always, text: include_str!("../../../knowledge/dow4/patches.md") }],
};
