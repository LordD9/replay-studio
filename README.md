# Replay Studio

Match history, fight detection and AI coaching from game logs. First game: *Warhammer 40,000: Dawn of War IV*.

No mod, no injection. It reads the JSON telemetry the game writes to `Player.log`.

Status: early rewrite in Rust. See [ARCHITECTURE.md](ARCHITECTURE.md). The original Node version is in `legacy/`.

## Try it

```sh
cargo run -- parse path/to/Player.log
```

Prints every multiplayer match of the log as JSON: players, factions, result, resource curve, events, auto-detected fights, KPIs.

## Run the server

The server stores logs, parses them and serves the matches over HTTP and MCP.

```sh
export REPLAY_STUDIO_TOKEN=change-me
docker compose up -d
```

Send a log:

```sh
curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" --data-binary @Player.log \
  http://localhost:17420/api/v1/logs/dow4
```

Read the matches, newest first:

```sh
curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" "http://localhost:17420/api/v1/matches?limit=10"
curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" http://localhost:17420/api/v1/matches/dow4/<id>
```

Recordings upload in resumable chunks:

1. `POST /api/v1/media` with `{"game","match_id","kind":"recording","sha256","size"}`. The answer holds `offset`, the bytes the server already has.
2. `PATCH /api/v1/media/{sha256}` with header `Upload-Offset: <offset>` and up to 32 MiB of bytes, until `complete` is true. A wrong offset gets `409` with `expected_offset`. The server checks the SHA-256 on the last chunk and restarts at 0 on a mismatch (`422`).

An MCP client connects to `http://localhost:17420/mcp` with the same bearer token. It gets four tools: `list_matches`, `get_match`, `get_knowledge` (coaching notes for a matchup, see `knowledge/`) and `save_coaching` (a review with timed chapters, drawings over the video and diagrams). HTTP clients post the same review to `POST /api/v1/matches/{game}/{id}/coaching`.

Without `REPLAY_STUDIO_TOKEN` the server only starts on a loopback address such as `127.0.0.1`. `/healthz` never needs a token.

Data lives in the `/data` volume. Without Docker: `cargo run -- serve --data-dir ./data`.

## Where is Player.log

- Windows: `%USERPROFILE%\AppData\LocalLow\KingArt GmbH\DawnOfWar4\Player.log`
- Linux (Proton): `~/.steam/steam/steamapps/compatdata/<appid>/pfx/drive_c/users/steamuser/AppData/LocalLow/KingArt GmbH/DawnOfWar4/Player.log`

The game overwrites it at each launch.
