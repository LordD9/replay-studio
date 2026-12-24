# Architecture

Replay Studio turns game logs and recordings into matches, fights and coaching. Dawn of War IV is the first game. Others plug in as adapters.

## Rules

- **No game modification.** Read only what the game writes (`Player.log`) and what a recorder captures. Nothing is injected, so it stays safe in ranked.
- **No model inside, one review path.** The Studio runs no model. A review comes from the model the player configured, an OpenAI-compatible API the server calls itself (see [Review](#review)), or from any MCP client that reads matches and writes coaching through MCP. The Studio holds only that model's key, which no route returns.
- **One binary, Rust**, built for Windows, Linux and macOS.

## Deployments

The same binary runs in two modes.

**All-in-one** (`replay-studio run`). Everything on the gaming PC: log watcher, recorder control, storage, UI, MCP. Made for a single player.

**Split** (`replay-studio agent` + `replay-studio serve`). The preferred mode.
- `agent` on the gaming PC. Watches the log, drives the recorder, uploads the log when a match ends and the recording once the game is closed.
- `serve` in a Docker container on the homelab. Ingest API, storage, UI, MCP over HTTP.

Only the agent touches the game, and only the server stores. `run` starts both in one process, the agent talking to the server over loopback HTTP.

**Windows app** (`replay-studio-desktop`, crate `desktop`). The same two modes for players, with a window, a tray icon and a first-run wizard instead of flags. It links the `agent`, `server` and `updater` crates and runs them in process: server and agent in all-in-one mode, the agent alone against a URL in remote mode. The CLI stays for Docker and headless use, and the Docker image carries no WebView.

- The window shows the same React UI, bundled. It loads from a Tauri custom protocol, `studio://`, answered in Rust: `/desktop/...` by the app itself (settings, connection test, NVIDIA App check, file dialogs, attaching a video to a match), `/api`, `/mcp` and `/healthz` forwarded to the local or remote server with the bearer token added, anything else from the embedded UI. The token never reaches JavaScript, and there is no CORS.
- Forwarded calls wait up to 150 s, since a home server stopped by Sablier wakes in up to 2 minutes. An open video range is cut to 4 MiB per request, since a protocol answer is held in memory whole.
- Settings live in one typed file in the OS config folder: the mode (remote carries its URL), the gallery folder, the games played on this PC each with its log (`Player.log`, the WoW `Logs` folder), launch at login and recording on or off. The token lives in the OS credential store (Windows Credential Manager). In remote mode it is a device token, which `/desktop/pair` gets from the server with a username and password, sending the stored token as `replaces` so the PC keeps one device. `REPLAY_STUDIO_TOKEN` overrides it: `DesktopState.token` is then `environment`, and `/desktop/pair` answers `environment_override` without calling the server.
- Only enabled games run. The agent starts one watcher per game in the settings, on that game's `GameProfile`, and a game left out has none. The agents tick one after the other, sharing the upload queue. Saving the settings restarts the services when the games changed. The wizard and the settings page also add those games to the server's `games` preference, the list the web UI shows, and never remove one.
- Closing the window hides it. The tray icon follows `Agent::activity()`: idle, recording, uploading, error. On error, the settings page lists what failed (log upload, recorder, recording upload) with the error, from `DesktopState.failures`. A second launch focuses the running window.
- The *Uploads* page reads `/desktop/uploads`: the queue on disk, merged with the `UploadMonitor` the queue reports each acknowledged chunk to (offset, rate over 30 s, time left, last failure). It pauses all uploads (`PUT /desktop/uploads/paused`, a `paused` file in the queue folder, so a restart keeps it), retries a failed job at once (`POST /desktop/uploads/{id}/retry`) and removes a job (`DELETE /desktop/uploads/{id}`) without touching its video. The tray reads the same every 2 s for its tooltip and its menu line, in the language the window sends to `PUT /desktop/language`.
- Saving the settings, pausing recording or quitting stops the agent. A recording upload gives way after the request in flight and resumes from the server's offset at the next start. The window keeps talking to the current server until the new services run.
- Installed per user by an NSIS installer in `%LOCALAPPDATA%`, so the updater can replace the binary without admin rights. No Tauri updater: the same zipsign key and updater as the CLI.

## Crates

| Crate | Role | State |
|---|---|---|
| `dow4` | `Player.log` → `Vec<Match>`. Pure, no I/O. | Done, synthetic tests (#1) |
| `wow` | `WoWCombatLog` → `Vec<Run>` (Mythic+ keys), and `findings(&Run)`: the mistakes of a run ranked by cost, from game data tables that cite their sources, and `follow`, which checks an earlier review's priorities against a new run (`Priority`, `Verdict`). Pure, no I/O. Keyed on ids: the log is localized. | Parser and studio adapter (#155), `KeyCutter` that cuts a growing log into keys (#156), findings (#157), the local player's `Loadout` from `COMBATANT_INFO` (#158), priorities followed across runs (#161). The server reads it at ingest |
| `replay-studio` | CLI: `parse`, `serve`, `agent`, `run`, `send` | Done |
| `conventions` | Tests that enforce repository rules | Done |
| `studio` | `Game` registry, game-agnostic `MatchSummary`, typed `Coaching`, bundled knowledge, encode profile and retention defaults per game | Done |
| `store` | SQLite index, content-addressed raw logs and media in one folder per game, resumable upload, media state, coaching history, pins, retention plan, quota per game and global quota | Done |
| `server` | axum: ingest, read, media upload, playback and coaching API, MCP (`rmcp`, streamable HTTP), accounts with browser sessions and per-device tokens (`Caller` in `auth.rs`), embedded UI, media worker (FFmpeg), Docker image with a static FFmpeg | Done |
| `ui` (not a crate, `ui/`) | Web UI: React and TypeScript, built with Vite. Match list, match page with the video player, coaching drawn over the video. Types come from the Rust types (`ts-rs`). English and French, see [UI](#ui). | Done |
| `agent` | Gaming PC side: log watcher, recorder control, durable upload queue that waits for the game to close, HTTP client | Done with NVIDIA App; OBS to come |
| `updater` | Self-update from signed GitHub releases (`self_update`, zipsign): version comparison, signature check, install, restart. Each program takes only its own archive | Done |
| `desktop` | Windows app (Tauri 2): window over the bundled UI, API proxy that adds the token, tray, first-run wizard, settings, token in the OS credential store | Done, installer and update archive in each release |

The UI is embedded in the binary (`rust-embed`, from `ui/dist`). Both the all-in-one client (`replay-studio` on the gaming PC) and the Docker server (`serve`) serve it at `/`, and the Windows app shows it in its window. The split-mode CLI agent on the PC has no UI. The static files need no credentials, the API calls need a session cookie or a device token. See [docs/api.md](docs/api.md).

The TypeScript types in `ui/src/api/generated/` are written by `cargo test` from the Rust types, and CI fails if they drift.

The server stores the raw log and parses it itself, so the agent never needs updating for a parser fix and old games benefit from it.

A game crate owns its rich model. `studio` only holds what every screen needs (date, players, result, duration, timeline markers) in `MatchSummary`, and what only one game has to say in its `GameDetails` variant (DoW4: the local player's tiers or build milestones). A WoW adapter adds a crate next to `dow4`, without touching the others.

## UI

- Design tokens live in `ui/src/theme/tokens.css`: colours, spacing, radii, type scale, shadows, motion. A test fails if another stylesheet or component writes a literal colour or length. The accent is a closed set of palettes there (`[data-accent="gold"]`), named like the server's `Accent`, and a test holds each to 4.5:1 contrast. No game has a colour of its own: the player picks one per game, stored in the `accents` preference, and pink is the default.
- Pages are built from the primitives of `ui/src/primitives/` (Button, Card, Badge, Input, Select, Toggle, Tabs, Tooltip, Toast, Skeleton, EmptyState, ErrorState). Page stylesheets only lay them out.
- Faction names, colours and icons come from the game registry, `ui/src/games.ts`. A second game brings its own factions there. Which games the UI lists comes from the server's `games` preference, not from this file. A browser or the Windows app sets it on the *Games* page of the account menu, which can also turn a game off. It, the wizard and the desktop settings choose games with one `GamesPicker`. The same entry lists the panels of a game's match page in order (`panels`), and the page draws those instead of branching on the game. The current game is `?game=` in the address (a match page uses its own), read by `useCurrentGame`, and the header's switcher shows only when the server lists two or more games. The root element and each match carry `data-accent`, the accent the player chose for that game (`useAccent`), and `[data-accent]` in `tokens.css` sets the colours. The *Games* page sets it, with `AccentSwatches`.
- Text comes from a typed dictionary: `ui/src/i18n/en.tsx` is the source, `fr.tsx` must match its shape or `tsc` fails. A test fails if a component writes visible text outside it. The language follows the browser or OS on first launch and can be changed in the header (in the account menu once logged in) and in the desktop settings.
- A browser holds no token: it logs in and the session cookie authorises every call, videos included. `GET /api/v1/auth/state` decides between login and the app; a `401` on any call sends to the login page, or to the first-run setup while the server has no account. In the Windows app the proxy adds the device token, so there is no login and no "Log out".
- Fonts are bundled (Inter, Barlow Condensed, JetBrains Mono, all OFL), so the UI works offline.

## Media

Recordings are optimised after the match, never during it. See [docs/media.md](docs/media.md).

Screen stills cut for `GET /api/v1/matches/{game}/{id}/frame` are kept in `<data>/frame-cache/`, outside the game folders, named by recording file and video tenth of a second. The folder holds at most 500 stills and drops the oldest written first, so it needs no cleaning with the media.

The data folder holds `studio.db` and one folder per game, `games/<game id>/`, with its raw logs and media. A game's quota is the size of its folder. The tree is in [docs/media.md](docs/media.md#on-disk).

## Recording

The agent drives a recorder backend, one per tool:

- **NVIDIA App** (default). NVIDIA App 11.0.9.5xx and later runs a local MCP server (`http://127.0.0.1:13508/mcp`, port listed in `%LOCALAPPDATA%\NVIDIA Corporation\NvAppMcpServer\server.json`). The agent calls `nvapp_overlay_capture` with `toggle_recording` to start and stop, then picks the file from the gallery folder. Windows and NVIDIA GPUs only, nothing to install beyond what players already have.
- **OBS WebSocket** (later). For AMD, Intel, Linux and macOS.

Both sit behind the `Recorder` trait of the `agent` crate: `start`, then `stop`, which returns the finished video.

The NVIDIA backend takes two settings:

- **Endpoint.** By default the discovery file above, read before each call, since NVIDIA App moves to a fallback port (13509 to 13518, then 49152 to 49161) when 13508 is taken. Without the file, `http://127.0.0.1:13508/mcp`. A fixed URL can replace both.
- **Gallery folder.** Where NVIDIA App saves recordings, `%USERPROFILE%\Videos` by default, changeable in NVIDIA App. The agent searches it and its subfolders three levels down, since NVIDIA files each game under its own folder, `Videos\NVIDIA\<game>\` when the gallery is `Videos`. After `stop` it takes the newest `.mp4` written since `start`, once its size has not changed for 5 seconds (polled every second, given up after 2 minutes).

When no file shows up in time, the agent notes the folder it searched, then looks for an `.mp4` that covers the match, give or take 30 s, in `%USERPROFILE%\Videos`, the folder NVIDIA App is set to (`DefaultPathW` under `HKCU\Software\NVIDIA Corporation\Global\ShadowPlay\NVSPCAPS`) and the gallery, with their subfolders three levels down. The Windows app shows the folder in its settings and offers the video on the match page. Nothing uploads until the user attaches it.

The player enables the In-Game Overlay and "MCP server access" in NVIDIA App settings once. An overlay that is off gives `OverlayNotReady`, a closed port `Unreachable`, no video `NoFile`.

The agent knows a game runs by its process name: `DawnOfWar4.exe` for DoW4 (Steam launch config, app 2272360), `Wow.exe` for World of Warcraft retail.

## Agent loop

Every second the agent reads what the game added to its log. A file that shrank or starts with other bytes is a new log, since the game overwrites it at each launch. The agent then closes the matches of the old log and starts over.

Each read re-parses the whole log with the game crate. A PvP match starts the recorder. Its result, the next PvP match in the log, a new log, or the game closing ends it: the agent uploads the log at once, stops the recorder and queues the video. The queue uploads only while the game is closed. Failed uploads retry after 5 s, doubling up to 5 minutes.

Everything game specific (process names, log path, which matches count and when they end) sits in one `GameProfile` per game in `crates/agent/src/games.rs`.

World of Warcraft reads differently, since its log is a whole play session (1.7 GB for an evening) and the agent cannot parse that again every second. Its profile reads the log as `MythicPlusKeys`: the agent follows the newest `WoWCombatLog*.txt` of the `Logs` folder by byte offset, reading only what the game appended, and hands the bytes to `wow::KeyCutter`, which holds the key in progress and nothing else. A log that shrank, starts with other bytes or is replaced by a newer file in the folder is a new log, and the key open in the old one is abandoned. A key runs from the `COMBAT_LOG_VERSION` header before its `CHALLENGE_MODE_START` (with the zone and map lines and the all-zero `CHALLENGE_MODE_END` the game writes when a key begins) to its `CHALLENGE_MODE_END`, reconnects included. A start for another key before an end, or the game closing, abandons the key in progress. Raids and the open world reach no upload. The recorder starts when a key is in progress while the game runs, and stops when it ends, the way it follows a PvP match. Each key is uploaded as its own log, compressed with gzip (`Content-Encoding: gzip`, about 3 MB for a key of 50 MB), and the server parses it at ingest. A log the server refuses with 422 or 413 (advanced combat logging off, a key past 256 MiB unpacked) is dropped and its reason shown as the log upload failure, since a retry would give the same answer. On a restart the agent reads the log from its first byte again and uploads each key once more, which the server ignores since it is the same log.

## Review

`crates/server/src/review` reviews a Dawn of War IV match in at most two model calls, with no tools on the model side (a World of Warcraft key is one call, below):

1. The server builds a `Dossier`: the match's telemetry as the game crate reads it (players by side, fights, KPIs, the player's own timeline and bank per 30 s), whether a recording exists, the language, and the coaching notes of the matchup. It sends it with the reviewer instructions and the JSON Schema of `ReviewAnswer`, generated from the types. The model answers with the coaching and an optional `video` request for one fight.
2. Only when the model asks for that fight and the match is recorded, the server cuts 4 minimap frames of it (just before, twice during, at its end) with the player's colour legend, and asks again. The final answer must cover the fight with a chapter and draw it in a tactical diagram. This call does not replay the first conversation: it sends the reviewer instructions, the dossier without the notes (`MatchFacts`, the part of `Dossier` that is not `knowledge`), the first answer, the legend and the frames, since that answer already applied the notes. A first-pass retry keeps the notes.

Diagrams are data. `studio::Diagram` is `Tactical` (zones, groups, arrows on a 0 to 100 map grid, validated in `coaching.rs`) or `Svg`, which reads the diagrams of older reviews. The review model's schema (`TacticalCoaching`) allows `Tactical` only. The UI draws it in `TacticalDiagramView` with the Studio's tokens and the player's minimap colours when set. It frames the diagram on the square of the map its zones, groups and arrows use (`frameOf`, a margin, at least 30 % of the map) and shows a small map with that square outlined. A diagram may carry `at_s`, the match second it depicts. The review model's type for a diagram (`ReviewDiagram`) requires it, and the second pass refuses one outside its fight, 5 s of margin each side. `GET /api/v1/matches/{game}/{id}/frame?t=` cuts the full screen at that second with the code `get_frames` uses (`frames::screen_frame`, view `screen`), and the match page shows it above the diagram, as a button that seeks and plays the video. A deterministic placement lays the labels in the frame, zone labels first, in pixels of the width measured on screen, so the model never lays anything out and text keeps its size when the frame zooms.

A World of Warcraft key is reviewed in one model call with its own dossier and answer (`review/wow.rs`, `instructions-wow.md`), through the same `converse` (retry on refusal) and the same prose checks. The dossier holds the key's facts (dungeon, level, in time or not, whether the log opens mid-key, the group's roles), every finding of `wow::findings` with its evidence and cost, the notes of the dungeon and the spec, and the priorities of the player's last review with the Studio's verdict on each. The answer (`WowAnswer`) is `summary`, one `progress` entry per previous priority (its verdict copied) and three `priorities`, each naming a finding by its `index`, with the finding's `at_s`, a title, what to do instead and the doc and claim it rests on. The Studio refuses an unknown finding, another `at_s`, a doc or a claim (copied word for word) that is not in the dossier, a verdict that differs from its own, and two priorities for one mistake. It saves the priorities as chapters (so the UI's video seek works) and as `Coaching::wow_priorities`, the typed `wow::Priority` values (finding key, totals, where the log began) the next review reads. The previous review is the newest one with priorities of an earlier key of the same local player guid, whatever the dungeon (`Store::last_prioritised_review`). The verdicts are `wow::follow`'s, from the findings of the new key: thresholds and the cases that give `Unknown` are in `crates/wow/src/priorities.rs`. A `Run` is read back from the stored detail, not stored twice.

A person in the web UI starts a review over HTTP, an MCP client with a device token through MCP. The review model has no tools, so an MCP client starting it cannot loop back into itself. Setting or removing the model stays with a session, so a device never repoints the stored key.

Every time in the dossier comes twice, in seconds and as `m:ss`, since the chapters of a review keep numeric seconds for Coaching and the prose cites `m:ss`.

Each answer is checked like a coaching saved over MCP, and then for its prose (`review/prose.rs`): a text with decimal seconds or seconds above 59, and in a French review a `vous`, `vos` or `votre`, is refused. A refused answer gets one retry with the reason; a second refusal fails the run. The status keeps the tokens the calls used.

## Updates

`run`, `agent` and the Windows app check the latest release of the public `LordD9/replay-studio-releases` at start-up and every 6 hours, between two ticks of the agent loop. No upload runs between ticks. They install only when `Agent::activity()` is idle: game closed, no live match, no match log waiting in memory. Queued recordings do not block it, since the queue is on disk. The archive must carry a zipsign signature from the key in `crates/replay-studio/release-key.pub`, and its version must be newer. Only the latest full release is installed, never a pre-release. Each program takes only its own archive, `<binary>-<version>-<target>`, so the CLI never installs the Windows app and the reverse. Then the runtime stops and the process restarts into the new binary with the same arguments. The Docker server is replaced by Watchtower from GHCR instead. See [docs/release.md](docs/release.md).

## Knowledge base

`knowledge/<game>/` holds markdown files with a front-matter of `patch`, `factions` and `topics`. The MCP tool `get_knowledge(game, patch, matchup)` returns only the matching sections, so an agent never loads the whole base. Tags first, embeddings only if tags stop being enough.

A match's notes follow its sides, `MatchScope` in `crates/studio/src/knowledge.rs`, read once from the players: the local player's faction, their allies' and their opponents'. With a known local player and at least one opponent:

- Faction docs, unit docs and `team-games.md` stay as for any match of those factions.
- A matchup doc stays when the local player's faction faces it: the local faction against each opposing faction, a mirror only when an opponent plays the local faction. Allied pairs and ally-versus-opponent pairs are dropped.
- A build-order doc (`Scope::RoleVsOpponents`) keeps what precedes its first `## Against` section and the sections against the factions of the opponents.
- `patches.md` (`Scope::Patches`) drops the `###` sections of factions not in the match and the `##` sections of earlier patches, hotfixes and earlier updates.

Without a local player, or with nobody on another team, every player's role counts as before. `get_knowledge` with a `match_id` and the dossier use the same selection, `get_knowledge` with `roles` does not cut. That is Dawn of War IV. A World of Warcraft key is cut by section kind (`knowledge/README.md`, `crates/studio/src/wow_notes.rs`): the review sends the sections of the key's spec, dungeon and bosses, while `get_knowledge` still returns whole docs.

