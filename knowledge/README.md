# Coaching notes

One folder per game, compiled into the binary. Agents read them through the MCP tool `get_knowledge`, which returns the docs whose scope matches the match: shared docs, the factions present, their matchups, team docs for more than two players, and the docs of the match's map. A map doc is selected when `MatchSummary::map` equals its `Scope::Map` (WoW: the dungeon's id, `murder_row`).

## Evidence

Every claim an agent reads ends with a tag. A claim is a bullet, a numbered item or a table body row. A bullet ending in `:` only introduces its children and needs no tag. `crates/studio/tests/knowledge_sources.rs` enforces all of this.

```
- Deathmarks deal 30 damage per shot, down from 40. [L1 high | patch-2-notes, dow4guides-patch-2]
- Open Skorpekh Lord into Warriors on most maps. [L3 med P1 | marinelord-necron-bo@0:47]
- Scarabs on Gretchin may stall Beast Snaggas. [L5 low]
```

`[L<level> <confidence> [P<patch>] | <source>[@m:ss], ...]`

Levels:

- `L1`: official, or a game-file value that two datamine sites agree on.
- `L2`: seen in two or more recorded competitive matches.
- `L3`: a named strong player recommends it, or one recorded match shows it.
- `L4`: guides or community consensus.
- `L5`: hypothesis to test. Sources optional.

Confidence is `high` (seen again and again at a high level), `med` (works, depends on context) or `low` (not tested enough).

`P<patch>` is required when the newest cited source predates the current patch, and forbidden otherwise. An agent reading `P1` knows the claim was not rechecked on the current patch. Dawn of War IV numbers its patches (`P1`, `P2`). World of Warcraft writes dotted versions (`P12.1`, `P12.1.5`), compared number by number: 12.1 is older than 12.1.5, which is older than 12.1.7.

Video sources need a timestamp. Two datamine sites that disagree on a value make it `L4`, with both values written.

## Front matter

A WoW doc may open with a `---` block: `patch`, `season`, `specs`, `dungeons`, `topics`. Agents read it with the doc. A test checks `patch` against `KnowledgeBase::patch`, `specs` against the doc's `Scope::Role` and `dungeons` against its `Scope::Map`, so the registry stays the one source. DoW4 docs have none.

## Sources

`<game>/sources/*.toml` lists every source once. It is never sent to agents. Each source is cited at least once.

```toml
[[source]]
id = "marinelord-necron-bo"   # lowercase-kebab, unique across files
kind = "pro"                  # official | datamine | pro | match | guide | community
title = "Top-Tier Necron Build Order!"
url = "https://www.youtube.com/watch?v=NNpPOGGXSU0"
author = "MarineLorD"
published = "2026-12-10"
patch = 1                     # the patch the content was made on, 0 for launch. WoW: a string, "12.1.7"
accessed = "2026-12-18"
note = "optional, e.g. players, map, result"
```

## Update

1. Edit or add the markdown files and their sources.
2. Register a new file and its scope in `crates/studio/src/<game>_knowledge.rs`. A test fails if the folder and the registry disagree.
3. On a new patch, bump `game_version`, `patch`, `build` and `updated_at` there (WoW: `patch = "12.1.7"`, no `Patch ` prefix). The evidence test then flags every claim whose sources all predate it.
