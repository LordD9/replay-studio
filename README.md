# Replay Studio

Match history, fight detection and AI coaching for competitive games, from the logs the game already writes.

First game: *Warhammer 40,000: Dawn of War IV*. No mod and no injection: it reads the telemetry the game writes to `Player.log`, so it stays safe in ranked.

> Status: beta (0.3.0). The server, the web UI with its video player, the MCP tools, the agent with NVIDIA App recording and the Windows app work. See [CHANGELOG.md](CHANGELOG.md).

## What it does

- Finds every multiplayer match in `Player.log`: players, factions, result, resource curve, build order, fights.
- Flags the fights worth reviewing and the economy mistakes, such as banking too long or a late tech.
- Records each match through the NVIDIA overlay and keeps only the moments that matter, after the game.
- Lets an AI coach (Claude, Hermes, Antigravity, any MCP client) read a match, pull the notes for that matchup, and save a review that plays over the video.
- Asks the agent you configured, on the *AI assistant* page, to analyse a match from the match page, with one button.

The Studio runs no AI itself. The coach is whichever agent you connect, and the only secret the Studio keeps is the token of that agent.

## Install on a Windows gaming PC

1. Download `replay-studio-setup-<version>-x64.exe` from the [latest release](https://github.com/LordD9/replay-studio-releases/releases/latest) and run it. It installs for your user in `%LOCALAPPDATA%`, without admin rights, and installs WebView2 if Windows lacks it. Later versions install themselves, see [Updates](#updates).
2. The first launch opens a short setup:
   - **Where your matches live.** *On this PC* runs everything here. *On my home server* sends them to a Replay Studio server in Docker: enter its address, your username and password and a name for this PC, then press *Connect*. The app keeps a device token for this PC, never the password. A token can be pasted under *Advanced* instead. A server that sleeps can take up to 2 minutes to answer the first time.
   - **Recording.** Replay Studio checks that NVIDIA App answers. If it does not, open NVIDIA App's settings and turn on the In-Game Overlay and *MCP server access*. Pick the folder where NVIDIA App saves recordings if it is not your Videos folder.
   - **Game log.** Found on its own once the game has run once.
   - **Start with Windows.** On by default.
   ![The first step of the setup, connected to a home server](docs/desktop/wizard-1-connected.png)
3. Replay Studio then waits in the tray. Closing the window keeps it running. The tray icon shows a red dot while recording, blue while uploading, orange when something failed. Its menu opens the Studio, pauses recording, opens the settings or quits.

The token stays in Windows Credential Manager. Against a server with accounts, it is a device token. The settings are in `%APPDATA%\com.lordd9.replaystudio\settings.json`, the matches and the upload queue in `%LOCALAPPDATA%\ReplayStudio`, the same folder as the command line's. `REPLAY_STUDIO_TOKEN` set on the PC overrides the stored token, and *Connect* refuses to run while it is set. Remove it in PowerShell with `[Environment]::SetEnvironmentVariable("REPLAY_STUDIO_TOKEN", $null, "User")`, then quit the app from the tray and start it again. Connecting a PC again replaces its device token instead of adding one.

## Command line: home server, Linux, macOS

The same features without a window, in the `replay-studio` binary. It is what the Docker image runs. Each [release](https://github.com/LordD9/replay-studio-releases/releases/latest) has it as `replay-studio-<version>-<target>`: a zip for Windows, a tar.gz for Linux and macOS.

**All in one.** One program does everything: watches the log, records, stores, serves the UI and the MCP tools.

```sh
replay-studio run
```

The UI is then on `http://localhost:17420/`.

**Split.** The gaming PC runs only the agent: it watches the log, records, and uploads after the game closes. A home server (Docker) stores the matches and serves the UI and the MCP tools. Uploads wait until the game is closed and survive a reboot.

```sh
replay-studio agent --server http://homeserver:17420 --token <device token>
```

`--token` takes a device token created in the server's UI, one per PC. See [Accounts and device tokens](#accounts-and-device-tokens).

What both do, and the Windows app too:

- Each PvP match (two human players or more) is recorded from `multiplayer_game_started` to its result, or until the game closes.
- When a match ends, its log goes to the server at once. The recording waits until the game is closed.
- If recording fails, the log is still uploaded and the match has no video.

Recording needs NVIDIA App on Windows, see [ARCHITECTURE.md](ARCHITECTURE.md#recording). Elsewhere, or with `--no-record`, the agent uploads logs only.

Options of `run` and `agent`:

| Option | Default |
|---|---|
| `--token` | `REPLAY_STUDIO_TOKEN` |
| `--log` | [Where is Player.log](#where-is-playerlog) |
| `--data-dir` (upload queue, `logs/`, and the matches with `run`) | `%LOCALAPPDATA%\ReplayStudio`, `~/.local/share/replay-studio`, `~/Library/Application Support/ReplayStudio` |
| `--gallery` (NVIDIA App recordings) | `%USERPROFILE%\Videos` |
| `--no-record` | off |
| `--no-auto-update` | off, see [Updates](#updates) |
| `--listen` (`run` only) | `127.0.0.1:17420` |

The agent logs to the terminal and to `<data-dir>/logs`, one file a day, the last 7 kept.

Send one log by hand:

```sh
replay-studio send Player.log --server http://homeserver:17420 --token <device token>
```

## Updates

The Windows app, `run` and `agent` look for a new release at start-up and every 6 hours. They install it only when the game is closed and no match log waits for upload, then restart with the same arguments. Recordings still queued resume after the restart.

- `replay-studio update` checks and installs now. A running `run` or `agent` picks it up at its next restart.
- `replay-studio --version` prints the running version.
- Only the latest full release is installed, never a pre-release. An archive whose signature does not match the key built into the binary is refused, and so is an older version.
- The Windows app replaces its own `.exe` in the folder the installer chose. It needs no admin rights and does not run the installer again.
- Releases come from the public repository [`LordD9/replay-studio-releases`](https://github.com/LordD9/replay-studio-releases), so no token is needed. `REPLAY_STUDIO_UPDATE_REPO=owner/repo` points elsewhere.
- `--no-auto-update` or `REPLAY_STUDIO_AUTO_UPDATE=0` turns it off.

The Docker server does not update itself. Each release pushes `ghcr.io/lordd9/replay-studio:<version>` and `:latest`, and `compose.yaml` carries the label that lets [Watchtower](https://containrrr.dev/watchtower/) pull it. How releases are cut and signed: [docs/release.md](docs/release.md).

## Run the server with Docker

```sh
export REPLAY_STUDIO_TOKEN=$(openssl rand -hex 32)
docker compose up -d
```

This pulls `ghcr.io/lordd9/replay-studio:latest`, a public image: no `docker login`. To build the image from this checkout instead:

```sh
docker compose -f compose.yaml -f compose.build.yaml up -d --build
```

Then create the admin account with that token, see below. Data lives in the `/data` volume.

### Accounts and device tokens

The web UI logs in with a username and password. Machines (the agent, MCP clients, the Windows app in home server mode) each use their own device token, created and revoked from the UI.

1. On a fresh server, `REPLAY_STUDIO_TOKEN` guards `/api` and `/mcp`. Open `http://<host>:17420/`: the first page asks for it, a username and a password, and creates the admin account. Or with `curl`, once:

   ```sh
   curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" -H "Content-Type: application/json" \
     -d '{"username": "admin", "password": "a long password"}' http://localhost:17420/api/v1/auth/setup
   ```

2. From then on `REPLAY_STUDIO_TOKEN` opens nothing, and the server logs it once. Create a device token per PC or MCP client, in the account menu, *Devices*, *Add a device*. It starts with `rs_` and shows only once. Or ask the API:

   ```sh
   curl -H "Content-Type: application/json" -d '{"username": "admin", "password": "a long password", "name": "Hermes MCP"}' \
     http://localhost:17420/api/v1/auth/devices
   ```

   The Windows app gets its own from the username and password, with no copy and paste.
3. Use it like the old token:

   ```sh
   curl -H "Authorization: Bearer rs_..." --data-binary @Player.log http://localhost:17420/api/v1/logs/dow4
   ```

   Connect an MCP client to `http://<host>:17420/mcp` with a device token as bearer token. The *MCP* tab of the UI creates that token and shows the setup for Claude Code, Hermes, Antigravity and other clients. Routes and tools: [docs/api.md](docs/api.md).

With no account and no token, the server only starts on `127.0.0.1`.

**Forgot the password.** Run, on the server:

```sh
docker compose exec replay-studio replay-studio reset-password --data-dir /data admin
```

It prints a new password and logs out every browser session of that account. Outside Docker, pass the `--data-dir` of `serve`.

## Run without Docker

Recordings are compressed with FFmpeg after upload. The Docker image ships it. Without Docker, put an `ffmpeg` built with `libsvtav1` and `libopus`, and `ffprobe`, on `PATH` or point `REPLAY_STUDIO_FFMPEG` at `ffmpeg` (`ffprobe` must sit next to it). Without FFmpeg, recordings stay as uploaded.

```sh
cargo run -- serve --data-dir ./data          # server on 127.0.0.1:17420
cargo run -- parse path/to/Player.log         # print the matches of a log as JSON
cargo run -- run --log path/to/Player.log     # all in one, watching a given log
```

## Open the UI

The server serves the web UI at `http://localhost:17420/`. It asks to log in, or to create the admin account on a fresh server, and sends back to the page asked for. The account menu in the header changes the password, lists and revokes device tokens, logs out and switches the language. A server with no account and no token, on loopback, opens the UI with no login.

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

## Build the Windows app

The app is the `desktop` crate ([Tauri 2](https://tauri.app)). Build the UI first, then the installer:

```sh
cd ui && npm ci && npm run build && cd ..
cd crates/desktop && npx @tauri-apps/cli@2 build --bundles nsis
```

The installer lands in `target/release/bundle/nsis/`. `cargo run -p desktop` starts a dev build with a console. On Linux it needs the WebKitGTK, AppIndicator, librsvg and libxdo development packages.

## Where is Player.log

- Windows: `%USERPROFILE%\AppData\LocalLow\KingArt GmbH\DawnOfWar4\Player.log`
- Linux (Proton): `~/.steam/steam/steamapps/compatdata/2272360/pfx/drive_c/users/steamuser/AppData/LocalLow/KingArt GmbH/DawnOfWar4/Player.log`

- macOS: `~/Library/Application Support/KingArt GmbH/DawnOfWar4/Player.log`

The game overwrites it at each launch, which is why the agent uploads each match as it ends.

## Docs

- [ARCHITECTURE.md](ARCHITECTURE.md): crates, deployments, recording.
- [docs/api.md](docs/api.md): HTTP routes and MCP tools.
- [docs/media.md](docs/media.md): how recordings are cut, compressed and kept.
- [docs/release.md](docs/release.md): releases, the signing key, the Docker image.
- [knowledge/](knowledge/): the coaching notes served to agents.

## Contributing

Read [AGENTS.md](AGENTS.md). `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` must pass. A pull request that changes code adds a line to [CHANGELOG.md](CHANGELOG.md), and CI checks it. Label it `no changelog` when nothing user-visible changes.

## Credits

Built on DoW4 Replay Studio v2.0 by saussette, whose parser, fight detection and coaching notes this project ports. The original Node version is in the git history before the `legacy/` folder was removed.

## License

[PolyForm Noncommercial 1.0.0](LICENSE.md): free to use, change and share for any noncommercial purpose. Commercial use needs a written agreement with the authors: open an issue to ask.

Required Notice: Copyright 2026 Taurine (LordD9) and saussette
