# Media lifecycle

Recordings are the bulk of the storage. A one-hour DoW4 session in OBS at 1080p60 and 20 Mbit/s weighs about 9 GB. Nothing is optimised while the game runs. All the work happens afterwards, when the machine is idle.

## While playing

The agent records the whole match with a fast hardware encoder (NVENC, AMF, QuickSync, VideoToolbox) and does nothing else. The game keeps the GPU and CPU.

## After the match

Each media file moves through a state machine. Each step is idempotent and can resume. It writes a new file, checks it, and only then deletes its input. A crash never loses the last good copy.

```
Raw ──▶ Cut ──▶ Compressed ──▶ Thinned ──▶ Dropped
```

| State | Kept | When |
|---|---|---|
| `Raw` | The full recording, as recorded | Right after the match |
| `Cut` | The spans worth keeping, plus padding, stream-copied (no re-encode, seconds of work) | Once the log is parsed and the spans are known |
| `Compressed` | The same spans re-encoded with the game's profile | Idle window, e.g. at night |
| `Thinned` | The important fights and the pinned spans, back to back in a new smaller file. A frame of each removed fight stays | After the retention delay, or over the quota |
| `Dropped` | No video. The match log and the frames stay | When nothing is left to keep |

### What the server does today

Raw, Cut, Compressed, Thinned and Dropped are built, with retention by age, pins, a quota per game and a global quota across games.

- A worker in the server runs one step at a time, oldest recording first. It starts on the next step as soon as an upload completes, and resumes pending work when the server starts.
- Each file is stored under the SHA-256 of its bytes. The recording keeps the hash of the uploaded file as its name, and points at the file of its current stage.
- **Cut** remuxes the recording to MP4 (`ffmpeg -c copy`, `+faststart`). It keeps the whole file, unless the same upload is the video of several matches, or the agent sent the offset of a recording of one match: then each match gets its own cut, from 30 s before its start to 30 s after its end, and its `match_start_offset_s` moves with it. The MP4 edit list starts the cut on the exact frame, between keyframes. A window that starts before the file or ends after it is clipped to the file. A window that lies outside the file by more than 1 s fails the step, so a wrong offset never leaves an empty video.
- `match_start_offset_s` comes from the agent. A recorder writes the file until it stops, so the file's last write is its end, and the `mvhd` box of the MP4 gives its length. The match start is the log's local time on the gaming PC. The offset is the match start minus the video start, negative when the match started first. A file without a length, or a match without a start time, gets no offset: the server stores 0 and remembers that it is unknown. A recording of one match with an unknown offset is never trimmed, since 0 could cut real footage. Recordings stored before this was tracked count as unknown.
- **Compressed** re-encodes with the game's profile (`Game::encode_profile` in `crates/studio`).
- A recording that already meets the game's recording target (`Game::recording_target`) is not re-encoded. Its Cut is final, and its state is `copied`.
- The check: `ffprobe` reads the output, and its duration is within 1 s of the input's. A re-encoded output, from Compressed or Thinned, is then decoded in full (`ffmpeg -xerror`, video and audio), and the first decode error fails the step with FFmpeg's last error line. Only then does the output replace the input.
- **Cut** has no full decode. It copies the streams, so every error in its output is already in the source, which a retry cannot fix. A full decode would cost about as long as the recording: a 2560x1600 AV1 recording decodes at about twice real time on the reference host, so a one hour cut would take 30 minutes.
- The same probe stores the codec, frame rate, bit rate, width and height of the file served now. The match answer shows them as `video`.
- A failed step keeps the previous file, which stays playable, and records the reason. It runs again when the server restarts.
- FFmpeg comes from `REPLAY_STUDIO_FFMPEG`, else `ffmpeg` on `PATH`. `ffprobe` is taken next to it. Without them every step fails with a clear reason and recordings stay raw. The Docker image ships a static FFmpeg.
- The server has no game running next to it, so it does not wait for an idle window. In all-in-one mode (`run` and the Windows app) the worker waits while the game runs. A step it started stops, drops its output and runs again later. The decode check stops the same way.
- Each step logs bytes in, bytes out and the time spent.
- The *Media* page shows the step running, with FFmpeg's progress (`-progress pipe:1`, its written time over the expected length). A re-encoding step spends the first 80 % of the bar on the encode and the last 20 % on the decode check. The page also shows the steps waiting and the failed ones. See [api.md](api.md#media-monitoring).
- Once no processing step is left, the worker runs a retention pass, then one every hour and after each settings change. See [Retention](#retention).

### On disk

The server's data folder (`serve --data-dir`, `<data-dir>/server` with `run`) has one folder per game:

```
<data>/studio.db
<data>/games/<game id>/logs/ab/<sha256>          raw logs
<data>/games/<game id>/media/ab/<sha256>         recordings, one file per stage
<data>/games/<game id>/media/partial/<sha256>    uploads in progress
<data>/games/<game id>/media/work/               step outputs before their check
<data>/frame-cache/<recording sha256>/<n>.jpg    screen stills of `GET .../frame`, n in tenths of a video second
```

`<game id>` is the game's API id (`dow4`). `ab` is the first two hex digits of the hash. Every file of a game lives under its folder, so the disk use a game's quota counts is the size of `games/<game id>/`. `frame-cache/` is outside the game folders, so quotas do not count it. It holds at most 500 stills, the oldest written going first, and the server fills it again on demand.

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

A span is **pinned** when the user pins it on the match page or a coaching chapter covers it. A whole match can be pinned too. Pinned spans never go below `Compressed`, whatever their age and whatever the quota.

Disk quotas come on top of the ages: one optional quota per game, plus an optional global one across games. Over a game's quota, the worker first thins its oldest recordings to their important fights, oldest first, then down to their pins, again oldest first, until the folder fits. It never thins a pinned span and never deletes a match log. If what is left is pinned, a log or kept by age, the worker stops there and the settings page shows the overrun instead of deleting anything.

The global quota counts the size of every game's folder added together. `studio.db` is not counted. Each game's pass runs first: its age steps, then its own quota. If the folders together still exceed the global quota, the worker keeps thinning across all games. It goes down the same two levels, the important fights first, then the pins only. Within a level it takes the recordings of all games merged, oldest upload first, and each recording goes down the levels of its own game. It stops as soon as the total fits. The guarantees are the same: no pinned span is thinned and no match log is deleted. If what is left is pinned, a log or kept by age, the settings page shows the overrun. Steps taken for the global quota carry the reason `over the {n} bytes global quota`.

### How it is built

- The policy is per game and lives in the store (`GET /api/v1/storage`, `PUT /api/v1/storage/{game}`, see [docs/api.md](api.md#storage)). Its fields are `full_days` (7), `spans_days` (90), `spans_importance` (`medium`: medium and high fights are kept), `late_importance` (`null`: only the pins are kept after `spans_days`) and `quota_bytes` (`null`: no quota). The defaults come from the game (`Game::retention_defaults` in `crates/studio`), and so do the fight importances, from the match markers. The global quota is one more setting, `quota_bytes` (`null`: no quota), stored under `retention.global` (`GET` and `PUT /api/v1/storage/global`).
- Age counts from the upload. A recording is thinned once the next pass finds it past a delay, so a pass that runs late thins it late, never early.
- A thinning that would free less than 1 s of video is skipped.
- **Thinned** cuts the kept spans out of the current file and joins them with FFmpeg (`trim`, `concat`), re-encoded with the game's profile. The check: the output's duration is within 1 s of the kept spans, then the same full decode as Compressed. The match answer then lists the kept spans in `kept`, and the player maps match seconds onto them.
- Each removed fight leaves one JPEG frame from its middle, listed in `thumbnails`.
- **Dropped** deletes the file once its frames are written. The match log is never touched.
- A failed step keeps the previous file and records the reason. The media waits for the next start, like the other steps.
- Each step logs the media, the match, the action, the reason (`8 days old`, `over the 10000000000 bytes quota`), the bytes freed and the time spent. Each pass logs its total.
- One plan covers all games, so the settings page and the worker never disagree: `Store::storage_report` and the next job both read it.
- The settings page shows each game's usage, its quota, and what the next pass will thin or remove, with an estimate of the bytes it frees. The estimate is the share of video seconds removed. An *All games* block shows the total usage, the global quota and whether the games stay over it.

## Where it runs

- **Split mode**: the agent uploads the raw recording over the LAN and the homelab does the rest. Off the LAN, the agent can upload only the cut spans (`upload = "spans"`).

### Upload in split mode

- Recordings upload only once the game process has exited. The upload pauses as soon as the game starts again, so it never competes with a match for bandwidth.
- The match log is a few hundred KB and uploads right after the match, so the match shows up on the server at once.
- Until the server confirms it, a recording stays in a local queue on the gaming PC. The queue lives on disk, so closing the agent, a reboot or a crash loses nothing. The next start resumes where it stopped.
- The server notes each upload: the device token that announced it, the bytes received, the time of each chunk. The *Media* page shows them for 7 days, and flags one with no chunk for 2 minutes as stalled.
- Uploads go in chunks of 8 MiB and resume from the last chunk the server acknowledged. Stopping the agent drops the chunk in flight, so a stop never waits for the whole file. The server checks the SHA-256 of the whole file. Only then does the agent delete its local copy.
- An optional bandwidth cap applies on top.
- **All-in-one**: the same worker runs on the gaming PC. It starts only after the game process exits and stops as soon as it starts again.

### A video attached by hand

When the recorder missed a match, the Windows app attaches a video to it afterwards: the user picks an MP4, or accepts the one the agent found. It joins the same queue, uploads once the game is closed and goes through the same steps. Its offset follows the same rule. The user's file stays where it is, while a recording made by the agent is deleted once uploaded. The server refuses a second video for a match unless the user replaces the first, see [api.md](api.md#recordings).

## Proof

Every step logs bytes in, bytes out and the time spent. The UI shows the space saved per game, so each setting rests on a measured number. It shows three figures for each game:

- **Uploaded.** The size of every complete upload of the game's recordings. A file that is the video of several matches counts once.
- **Kept now.** The size of the files the recordings point at now, plus their frames. A file shared by several matches counts once, and a dropped recording counts only its frames.
- **Saved.** Uploaded minus kept now, and its share of the upload in percent.

Nothing is stored for this: the server derives the figures from the media it already records (`uploaded_bytes` and `recordings_bytes` in `GET /api/v1/storage`). The match logs are not in these figures, since they are not recordings.
