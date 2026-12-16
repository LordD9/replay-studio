# Media lifecycle

Recordings are the bulk of the storage. A one-hour DoW4 session in OBS at 1080p60 and 20 Mbit/s weighs about 9 GB. Nothing is optimised while the game runs. All the work happens afterwards, when the machine is idle.

## While playing

The agent records the whole match with a fast hardware encoder (NVENC, AMF, QuickSync, VideoToolbox) and does nothing else. The game keeps the GPU and CPU.

## After the match

Each media file moves through a state machine. Each step is idempotent and can resume. It writes a new file, checks it (`ffprobe` duration and a full decode), and only then deletes its input. A crash never loses the last good copy.

```
Raw ──▶ Cut ──▶ Compressed ──▶ Thinned
```

| State | Kept | When |
|---|---|---|
| `Raw` | The full recording, as recorded | Right after the match |
| `Cut` | The spans worth keeping, plus padding, stream-copied (no re-encode, seconds of work) | Once the log is parsed and the spans are known |
| `Compressed` | The same spans re-encoded with the game's profile | Idle window, e.g. at night |
| `Thinned` | Only pinned spans. The rest becomes a few thumbnails | After the retention delay |

## What each game decides

Spans come from the match markers, so each game says what matters through its adapter:

- **DoW4**: fights, weighted by severity. Building losses count more.
- **WoW** (later): boss pulls, arena rounds, deaths.

Each game also has an encode profile, since content differs:

| | DoW4 | WoW |
|---|---|---|
| Frame rate | 30 fps (RTS, slow camera) | 60 fps |
| Resolution cap | 1080p | 1080p |
| Codec | AV1 (SVT-AV1), CRF chosen by measurement | AV1 |

The CRF and preset are chosen by measuring size and quality on real recordings, then fixed in the profile. They are not guessed.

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
