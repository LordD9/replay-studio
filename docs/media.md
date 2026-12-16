# Media lifecycle

Recordings are the bulk of the storage. A one-hour DoW4 session in OBS at 1080p60 and 20 Mbit/s weighs about 9 GB. Nothing is optimised while the game runs. All the work happens afterwards, when the machine is idle.

## While playing

The agent records the whole match with a fast hardware encoder (NVENC, AMF, QuickSync, VideoToolbox) and does nothing else. The game keeps the GPU and CPU.

## After the match

Each media file moves through a state machine. Each step is idempotent and can resume. It writes a new file, checks it, and only then deletes its input. A crash never loses the last good copy.

```
Raw ──▶ Cut ──▶ Compressed ──▶ Thinned
```

| State | Kept | When |
|---|---|---|
| `Raw` | The full recording, as recorded | Right after the match |
| `Cut` | The spans worth keeping, plus padding, stream-copied (no re-encode, seconds of work) | Once the log is parsed and the spans are known |
| `Compressed` | The same spans re-encoded with the game's profile | Idle window, e.g. at night |
| `Thinned` | Only pinned spans. The rest becomes a few thumbnails | After the retention delay |

### What the server does today

Raw, Cut and Compressed are built. Thinned, retention and quotas are not yet (#5).

- A worker in the server runs one step at a time, oldest recording first. It starts on the next step as soon as an upload completes, and resumes pending work when the server starts.
- Each file is stored under the SHA-256 of its bytes. The recording keeps the hash of the uploaded file as its name, and points at the file of its current stage.
- **Cut** remuxes the whole recording to MP4 (`ffmpeg -c copy`, `+faststart`). Nothing yet ties a video second to a match second reliably, so it keeps the whole file and records `match_start_offset_s = 0`. A trim to the match window needs that sync first.
- **Compressed** re-encodes with the game's profile (`Game::encode_profile` in `crates/studio`).
- A recording that already meets the game's recording target (`Game::recording_target`) is not re-encoded. Its Cut is final, and its state is `copied`.
- The check: `ffprobe` reads the output, and its duration is within 1 s of the input's. There is no full decode yet. Only then does the output replace the input.
- The same probe stores the codec, frame rate, bit rate, width and height of the file served now. The match answer shows them as `video`.
- A failed step keeps the previous file, which stays playable, and records the reason. It runs again when the server restarts.
- FFmpeg comes from `REPLAY_STUDIO_FFMPEG`, else `ffmpeg` on `PATH`. `ffprobe` is taken next to it. Without them every step fails with a clear reason and recordings stay raw. The Docker image ships a static FFmpeg.
- The server has no game running next to it, so it does not wait for an idle window. The all-in-one mode will need that gate.
- Each step logs bytes in, bytes out and the time spent.

### On disk

The server's data folder (`serve --data-dir`, `<data-dir>/server` with `run`) has one folder per game:

```
<data>/studio.db
<data>/games/<game id>/logs/ab/<sha256>          raw logs
<data>/games/<game id>/media/ab/<sha256>         recordings, one file per stage
<data>/games/<game id>/media/partial/<sha256>    uploads in progress
<data>/games/<game id>/media/work/               step outputs before their check
```

`<game id>` is the game's API id (`dow4`). `ab` is the first two hex digits of the hash. Every file of a game lives under its folder, so the disk use a game's quota counts is the size of `games/<game id>/`.

A data folder from an earlier build, with `sources/` and `media/` at the top, is moved into this tree the first time the server opens it. Each file is renamed on its own, so an interrupted move resumes at the next start. Step outputs in progress are dropped and run again. A file no database row knows stays where it was.

## What each game decides

Spans come from the match markers, so each game says what matters through its adapter:

- **DoW4**: fights, weighted by severity. Building losses count more.
- **WoW** (later): boss pulls, arena rounds, deaths.

Each game also has an encode profile, since content differs:

| | DoW4 | WoW |
|---|---|---|
| Frame rate | 30 fps (RTS, slow camera) | 60 fps |
| Resolution cap | 1080p | 1080p |
| Codec | AV1 (SVT-AV1) | AV1 |

DoW4 profile: `libsvtav1 -preset 8 -crf 35 -g 240 -r 30`, 1080p at most, `yuv420p`, Opus 96 kbit/s, MP4 with `+faststart`. One keyframe every 8 s.

DoW4 recording target: AV1, 30 fps at most (31 tolerated for variable frame rate), 12 Mbit/s at most. Record with these settings and the server keeps the recording as it is, with no re-encode.

AV1 plays in Chrome, Edge and Firefox. Safari plays AV1 only on recent Apple hardware with an AV1 decoder (iPhone 15 Pro, M3 Macs and later).

The Docker image's FFmpeg has `libsvtav1` and `libopus`. Without Docker, use an FFmpeg built with both.

## Retention

These are the defaults. The user changes them in the app settings: both delays, which importance is kept at each stage, and the disk quotas. A change applies to existing media at the next worker pass, so lengthening a delay never brings back a file that was already thinned.

| Age | Importance high | Medium | Low |
|---|---|---|---|
| < 7 days | Raw | Raw | Raw |
| 7 days to 3 months | Compressed | Compressed | Thumbnails |
| > 3 months | Compressed if pinned, else thumbnails | Thumbnails | Thumbnails |

A span is **pinned** when the user stars it or a coaching entry points into it. Pinned spans never go below `Compressed`.

Disk quotas come on top of the ages: one optional quota per game, plus an optional global one. Over a quota, the worker thins the lowest `importance × recency` of that game first (all games for the global quota). It never thins a pinned span. If pinned spans alone exceed a quota, the worker stops there and the UI shows the overrun instead of deleting anything.

## Where it runs

- **Split mode**: the agent uploads the raw recording over the LAN and the homelab does the rest. Off the LAN, the agent can upload only the cut spans (`upload = "spans"`).

### Upload in split mode

- Recordings upload only once the game process has exited. The upload pauses as soon as the game starts again, so it never competes with a match for bandwidth.
- The match log is a few hundred KB and uploads right after the match, so the match shows up on the server at once.
- Until the server confirms it, a recording stays in a local queue on the gaming PC. The queue lives on disk, so closing the agent, a reboot or a crash loses nothing. The next start resumes where it stopped.
- Uploads go in chunks and resume from the last chunk the server acknowledged. The server checks the SHA-256 of the whole file. Only then does the agent delete its local copy.
- An optional bandwidth cap applies on top.
- **All-in-one**: the same worker runs on the gaming PC. It starts only after the game process exits and stops as soon as it starts again.

## Proof

Every step logs bytes in, bytes out and the time spent. The UI shows the space saved per game, so each setting rests on a measured number.
