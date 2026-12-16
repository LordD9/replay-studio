# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Added

- Dawn of War IV `Player.log` parser: players, factions, result, resources, events, fights, KPIs (#1 tracks validation on real logs).
- `replay-studio parse <Player.log>` prints the matches as JSON.
- Server (`replay-studio serve`, Docker image): log ingest, match API, bearer token, refuses to listen on the network without a token (#10).
- MCP tools `list_matches` and `get_match` (#10).
- Resumable recording upload with a SHA-256 check (#11).
- Coaching notes per matchup, MCP tool `get_knowledge` (#12).
- Saved reviews with timed chapters, drawings and diagrams, MCP tool `save_coaching` (#13).
- Agent upload queue on the gaming PC: waits for the game to close, survives restarts, deletes the local copy once the server has it (#14).

### Fixed

- Docker image build after adding a crate (#15).

### Docs

- Media lifecycle: cut, compress and thin after the match, retention and per-game quotas as settings (#4, #6, #7, #8).
- Recording through the NVIDIA App overlay by default (#16).
