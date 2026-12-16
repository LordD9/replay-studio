# Replay Studio

Match history, fight detection and AI coaching for competitive games, from the logs the game already writes.

First game: *Warhammer 40,000: Dawn of War IV*. No mod and no injection: it reads the telemetry the game writes to `Player.log`, so it stays safe in ranked.

> Status: beta (0.3.0). The server, the web UI with its video player, the MCP tools and the upload queue work. The log watcher and automatic recording are in progress. See [CHANGELOG.md](CHANGELOG.md).

## What it does

- Finds every multiplayer match in `Player.log`: players, factions, result, resource curve, build order, fights.
- Flags the fights worth reviewing and the economy mistakes, such as banking too long or a late tech.
- Records each match through the NVIDIA overlay and keeps only the moments that matter, after the game.
- Lets an AI coach (Claude, Hermes, any MCP client) read a match, pull the notes for that matchup, and save a review that plays over the video.

The Studio runs no AI itself and holds no API key. The coach is whichever agent you connect.

## Two ways to run it

**All in one.** One program on the gaming PC does everything: watches the log, records, stores, serves the UI and the MCP tools. The simplest setup.

**Split.** The gaming PC runs only the agent: it watches the log, records, and uploads after the game closes. A home server (Docker) stores the matches and serves the UI and the MCP tools. Uploads wait until the game is closed and survive a reboot.

Both use the same `replay-studio` binary.

## Run the server with Docker

```sh
export REPLAY_STUDIO_TOKEN=$(openssl rand -hex 32)
docker compose up -d
```

Send a log and list the matches:

```sh
curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" --data-binary @Player.log \
  http://localhost:17420/api/v1/logs/dow4
curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" "http://localhost:17420/api/v1/matches?limit=10"
```

Connect an MCP client to `http://<host>:17420/mcp` with the same bearer token. Routes and tools: [docs/api.md](docs/api.md).

Without a token the server only starts on `127.0.0.1`. Data lives in the `/data` volume.

## Run without Docker

Recordings are compressed with FFmpeg after upload. The Docker image ships it. Without Docker, put `ffmpeg` and `ffprobe` on `PATH` or point `REPLAY_STUDIO_FFMPEG` at `ffmpeg` (`ffprobe` must sit next to it). Without FFmpeg, recordings stay as uploaded.

```sh
cargo run -- serve --data-dir ./data          # server on 127.0.0.1:17420
cargo run -- parse path/to/Player.log         # print the matches of a log as JSON
```

## Open the UI

The server serves the web UI at `http://localhost:17420/`. The page loads without a token. If the server has one, the UI asks for it and keeps it in the browser.

A match with a recording plays it with the coach's chapters on the timeline and the drawings over the video. Keys: space plays or pauses, the arrows step 5 s, N and P jump to the next or previous chapter.

## Develop the UI

The UI is in `ui/`. Node 22 or later.

```sh
cd ui
npm ci
npm run dev
```

Vite serves the UI on `http://localhost:5173` and proxies `/api`, `/mcp` and `/healthz` to a server on `127.0.0.1:17420`. Start one with `cargo run -- serve --data-dir ./data`.

Checks: `npm run lint`, `npm run format:check`, `npm run typecheck`, `npm test`, `npm run build`.

The server embeds `ui/dist` when it is built. Run `npm run build` in `ui/`, then rebuild the server.

## Where is Player.log

- Windows: `%USERPROFILE%\AppData\LocalLow\KingArt GmbH\DawnOfWar4\Player.log`
- Linux (Proton): `~/.steam/steam/steamapps/compatdata/2272360/pfx/drive_c/users/steamuser/AppData/LocalLow/KingArt GmbH/DawnOfWar4/Player.log`

The game overwrites it at each launch, which is why the agent archives each match as it ends.

## Docs

- [ARCHITECTURE.md](ARCHITECTURE.md): crates, deployments, recording.
- [docs/api.md](docs/api.md): HTTP routes and MCP tools.
- [docs/media.md](docs/media.md): how recordings are cut, compressed and kept.
- [knowledge/](knowledge/): the coaching notes served to agents.

## Contributing

Read [AGENTS.md](AGENTS.md). `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` must pass. A pull request that changes code adds a line to [CHANGELOG.md](CHANGELOG.md), and CI checks it. Label it `no changelog` when nothing user-visible changes.

## Credits

Built on DoW4 Replay Studio v2.0 by its original author, whose parser, fight detection and coaching notes this project ports. The original Node version is kept in `legacy/`.

License to be decided.
