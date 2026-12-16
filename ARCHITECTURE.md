# Architecture

Replay Studio turns game logs and recordings into matches, fights and coaching. Dawn of War IV is the first game. Others plug in as adapters.

## Rules

- **No game modification.** Read only what the game writes (`Player.log`) and what a recorder captures. Nothing is injected, so it stays safe in ranked.
- **No LLM inside.** The analysis comes from an external agent (Hermes, Claude, any MCP client). It reads matches through MCP, writes coaching back through MCP, and the Studio stores and shows it. No API keys live in the Studio.
- **One binary, Rust**, built for Windows, Linux and macOS.

## Deployments

The same binary runs in two modes.

**All-in-one** (`replay-studio serve --local`). Everything on the gaming PC: log watcher, recorder control, storage, UI, MCP. Made for a single player.

**Split** (`replay-studio agent` + `replay-studio serve`). The preferred mode.
- `agent` on the gaming PC. Watches the log, drives the recorder, cuts fight clips locally, uploads the log block and the clips.
- `serve` in a Docker container on the homelab. Ingest API, storage, UI, MCP over HTTP.

Only the agent touches the game, and only the server stores. The local mode runs both in one process, joined in-process instead of over HTTP.

## Crates

| Crate | Role | State |
|---|---|---|
| `dow4` | `Player.log` → `Vec<Match>`. Pure, no I/O. | Done, synthetic tests (#1) |
| `replay-studio` | CLI. `parse` and `serve` today, `agent` next. | `parse` and `serve` |
| `conventions` | Tests that enforce repository rules | Done |
| `studio` | `Game` registry, game-agnostic `MatchSummary`, typed `Coaching`, bundled knowledge and encode profile per game | Done |
| `store` | SQLite index, content-addressed raw logs and media, resumable upload, media state, coaching history | Raw, Cut, Compressed done; Thinned and quotas to come (#5) |
| `server` | axum: ingest, read, media upload, playback and coaching API, MCP (`rmcp`, streamable HTTP), bearer token, embedded UI, media worker (FFmpeg), Docker image with a static FFmpeg | Done |
| `ui` (not a crate, `ui/`) | Web UI: React and TypeScript, built with Vite. Match list, match page, coaching. Types come from the Rust types (`ts-rs`). | Match list and match page; video player to come |
| `agent` | Gaming PC side: durable upload queue that waits for the game to close, HTTP client | Queue done; log watcher, OBS and `agent` command to come |

The UI is embedded in the binary (`rust-embed`, from `ui/dist`). Both the all-in-one client (`replay-studio` on the gaming PC) and the Docker server (`serve`) serve it at `/`. The split-mode agent on the PC has no UI. The static files need no token, the API calls do.

The TypeScript types in `ui/src/api/generated/` are written by `cargo test` from the Rust types, and CI fails if they drift.

The server stores the raw log and parses it itself, so the agent never needs updating for a parser fix and old games benefit from it.

A game crate owns its rich model. `studio` only holds what every screen needs (game, date, players, result, duration, timeline markers). A WoW adapter adds a crate next to `dow4`, without touching the others.

## Media

Recordings are optimised after the match, never during it. See [docs/media.md](docs/media.md).

## Recording

The agent drives a recorder backend, one per tool:

- **NVIDIA App** (default). NVIDIA App 11.0.9.5xx and later runs a local MCP server (`http://127.0.0.1:13508/mcp`, port listed in `%LOCALAPPDATA%\NVIDIA Corporation\NvAppMcpServer\server.json`). The agent calls `nvapp_overlay_capture` with `toggle_recording` to start and stop, then picks the file from the gallery folder. Windows and NVIDIA GPUs only, nothing to install beyond what players already have.
- **OBS WebSocket** (later). For AMD, Intel, Linux and macOS.

The agent knows a game runs by its process name: `DawnOfWar4.exe` for DoW4 (Steam launch config, app 2272360).

## Knowledge base

`knowledge/<game>/` holds markdown files with a front-matter of `patch`, `factions` and `topics`. The MCP tool `get_knowledge(game, patch, matchup)` returns only the matching sections, so an agent never loads the whole base. Tags first, embeddings only if tags stop being enough.

## Legacy

`legacy/` is the original Node v2.0 by its author, kept for reference while the Rust version catches up. Deleted once the Rust version covers it.
