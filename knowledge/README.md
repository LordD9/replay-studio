# Coaching notes

One folder per game, compiled into the binary. Agents read them through the MCP tool `get_knowledge`, which returns only the shared notes plus the factions of the match.

The Dawn of War IV notes come from the original DoW4 Replay Studio v2.0 and its author. `SOURCES.md` is the audit trail and is not sent to agents.

To update a game's notes:

1. Edit or add the markdown files in its folder.
2. Register a new file and its scope in `crates/studio/src/<game>_knowledge.rs`. A test fails if the folder and the registry disagree.
3. Bump `game_version`, `build` and `updated_at` there when the notes follow a new patch.
