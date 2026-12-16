# Replay Studio

Match history, fight detection and AI coaching from game logs. First game: *Warhammer 40,000: Dawn of War IV*.

No mod, no injection. It reads the JSON telemetry the game writes to `Player.log`.

Status: early rewrite in Rust. See [ARCHITECTURE.md](ARCHITECTURE.md). The original Node version is in `legacy/`.

## Try it

```sh
cargo run -- parse path/to/Player.log
```

Prints every multiplayer match of the log as JSON: players, factions, result, resource curve, events, auto-detected fights, KPIs.

## Where is Player.log

- Windows: `%USERPROFILE%\AppData\LocalLow\KingArt GmbH\DawnOfWar4\Player.log`
- Linux (Proton): `~/.steam/steam/steamapps/compatdata/<appid>/pfx/drive_c/users/steamuser/AppData/LocalLow/KingArt GmbH/DawnOfWar4/Player.log`

The game overwrites it at each launch.
