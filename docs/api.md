# HTTP and MCP API

`/healthz`, the UI pages and their assets need no credentials. Every other `/api` route and `/mcp` take one of:

- a session cookie `rs_session`, set by setup and login, for the web UI;
- `Authorization: Bearer rs_...`, a device token, for machines;
- before the first account exists, `Authorization: Bearer <REPLAY_STUDIO_TOKEN>`, the bootstrap token.

The playback route also takes a bearer token as `?token=`, see [Playback](#playback). A server with no account and no bootstrap token asks for nothing, and only starts on a loopback address. Missing or wrong credentials get `401` with `{"error": "log in, or send a valid bearer token"}`.

## Accounts and devices

TypeScript types: `AuthState`, `Account`, `Device` and `NewDevice` in `ui/src/api/generated/`.

| Route | Credentials | Body | Answer |
|---|---|---|---|
| `GET /api/v1/auth/state` | none | | `{"state": "setup_required"}`, `{"state": "logged_out"}` or `{"state": "logged_in", "account": {...}}` |
| `POST /api/v1/auth/setup` | bootstrap token | `{"username", "password"}` | `201`, the admin account, and the session cookie. `409` once an account exists. `403` when the server has no `REPLAY_STUDIO_TOKEN` |
| `POST /api/v1/auth/login` | none | `{"username", "password"}` | The account and the session cookie |
| `POST /api/v1/auth/logout` | session | | `204`, the session ends and the cookie is cleared |
| `POST /api/v1/auth/password` | session or device | `{"current_password", "new_password"}` | `204`. Every other session of the account ends |
| `GET /api/v1/auth/devices` | session or device | | The account's device tokens, oldest first, revoked ones with `revoked_at` |
| `POST /api/v1/auth/devices` | session, or none | `{"name"}` from a session. `{"name", "username", "password"}` without one. Optional `"replaces"`: a live device token of the same account, which this one replaces in place | `201`, `{"device", "token"}`. The token shows only here. With `replaces`, the device keeps its id and the old token is refused from the next request |
| `DELETE /api/v1/auth/devices/{id}` | session or device | | `204`. The token is refused from the next request. `404` if it is not yours or already revoked |

- Usernames are 1 to 64 characters and compare case-insensitively (ASCII). Passwords are 8 to 1024 characters, hashed with argon2id.
- A wrong password and an unknown username get the same `401`, `{"error": "wrong username or password"}`, after the same work.
- 5 failed attempts for a username, or from an IP, within 15 minutes give `429` with `Retry-After` in seconds, for login, pairing and password change. Behind a reverse proxy on the same host, the IP comes from `X-Forwarded-For`.
- The cookie is `HttpOnly`, `SameSite=Lax`, 30 days, renewed while used. It is `Secure` when a reverse proxy on the same host sends `X-Forwarded-Proto: https`. Only the SHA-256 of a session id or of a device token is stored.
- A request that changes state without a bearer token, and carries a cookie or an `Origin`, must send an `Origin` that matches `Host`, or it gets `403`. Bearer tokens skip this check.
- After setup the bootstrap token opens nothing, and the server logs one line saying so.
- `replay-studio reset-password --data-dir <dir> <username>` prints a new password and ends every session of the account.

```sh
curl -H "Content-Type: application/json" -d '{"username": "admin", "password": "...", "name": "PC de Taurine"}' \
  http://localhost:17420/api/v1/auth/devices
```

## Logs and matches

| Route | Body | Answer |
|---|---|---|
| `POST /api/v1/logs/{game}` | Raw log, 64 MiB max. With `Content-Encoding: gzip` the body is the gzip of the log, 64 MiB max too, and 256 MiB max unpacked | `{"sha256", "match_ids"}`, the hash of the unpacked log. Sending the same bytes again changes nothing. A log the game's parser refuses is `422` with the reason (World of Warcraft with advanced combat logging off). |
| `GET /api/v1/matches?game=&limit=` | | Match summaries, newest first. `limit` 1 to 500, default 50. |
| `GET /api/v1/matches/{game}/{id}` | | `{"summary", "detail", "coaching", "media", "pins"}`. `media` lists the fully uploaded recordings, see below. `pins` lists the pins, oldest first. |
| `POST /api/v1/matches/{game}/{id}/coaching` | A review, see `crates/studio/src/coaching.rs` | `{"id"}` |
| `GET /api/v1/matches/{game}/{id}/frame?t=<match s>` | | `image/jpeg`: the whole screen of the newest recording that covers match second `t`, at most 1280 px wide, with `Cache-Control: private, max-age=86400`. `t` is rounded to a tenth. `404` when the match has no recording or none covers `t`, `400` when `t` is missing or not a number, `422` when it is negative or not finite. Same credentials as the other match reads. Cut by FFmpeg, then kept in the frame cache, see [media.md](media.md#on-disk). |
| `POST /api/v1/matches/{game}/{id}/pins` | `{"span": {"start_s", "end_s"}}` in match seconds, or `{"span": null}` for the whole match | `201`, `{"id", "span", "created_at"}`. Pinning the whole match again returns the first pin. `422` for a span past the end of the match |
| `DELETE /api/v1/matches/{game}/{id}/pins/{pin}` | | `204`. `404` for a pin this match does not have |

Retention never thins nor deletes a pinned span, see [media.md](media.md#retention).

With `TOKEN` a device token:

```sh
curl -H "Authorization: Bearer $TOKEN" --data-binary @Player.log \
  http://localhost:17420/api/v1/logs/dow4
curl -H "Authorization: Bearer $TOKEN" "http://localhost:17420/api/v1/matches?limit=10"
```

## Coaching diagrams

TypeScript types: `Diagram`, `TacticalDiagram`, `SvgDiagram` and the types they use in `ui/src/api/generated/`. `diagrams` of a review holds objects with a `kind`:

- `{"kind": "tactical", "title", "at_s", "zones", "groups", "arrows", "notes"}`: a sketch of a fight as data. The Studio draws it with its own colours and label layout, and takes the side colours from the player's `minimap_colours` when set.
  - `zones`: `{"label", "x", "y", "w", "h"}`, a rectangle from its top left corner. It must lie inside the map.
  - `groups`: `{"side", "label", "x", "y", "size"}`. `side` is `you`, `ally` or `enemy`, `size` is `small`, `medium` or `large`.
  - `arrows`: `{"side", "from": {"x", "y"}, "to": {"x", "y"}, "kind"}`. `kind` is `move`, `retreat` or `attack`. `from` and `to` differ.
  - `at_s`: the match second the diagram depicts, 0 to the match's duration. Optional for a review saved over HTTP or MCP, and absent on reviews saved before it existed. The match page shows the video frame of that second above the diagram, see `GET .../frame`. The server's own review must set it.
  - Every coordinate is a percent of the map, 0 to 100, origin top left, as on the minimap.
  - Caps: title 80 characters, labels 40, notes 200. At most 8 zones, 16 groups (at least 1), 16 arrows and 6 notes. A review holds at most 10 diagrams.
- `{"kind": "svg", "title", "svg"}`: a self-contained `<svg>` document of at most 200 KiB, shown as an image. An object with an `svg` field and no `kind`, as reviews saved before tactical diagrams have, reads as this.

A diagram that breaks a cap or a range is refused with `422` over HTTP and as a tool error over MCP, naming the diagram and the field. The server's own review (see [Review model](#review-model)) can only write tactical diagrams.

## Preferences

TypeScript types: `Preferences`, `Language`, `MinimapBox`, `MinimapColours`, `Accent` and `Game` in `ui/src/api/generated/`.

| Route | Body | Answer |
|---|---|---|
| `GET /api/v1/preferences` | | `{"language": "en", "minimap": null, "minimap_colours": null, "games": ["dow4"], "accents": {}}`. `en`, no box, no colours, Dawn of War IV only and every game pink until set |
| `PUT /api/v1/preferences` | `{"language": "fr", "minimap": {"left": 0, "top": 60, "width": 22.5, "height": 40}, "minimap_colours": {"you": "#00ff00", "allies": ["#0000ff", "#00ffff"], "enemies": ["#ff0000", "#ffff00", "#ff00ff"]}, "games": ["dow4", "wow"], "accents": {"wow": "gold"}}` | The stored preferences. It replaces them all: a body without `minimap` or `minimap_colours`, or with `null`, goes back to the default crop and to no colours, a body without `games` goes back to `["dow4"]`, and a body without `accents` makes every game pink. `422` for a language other than `en` or `fr`, a box that is not valid, a colour that is not valid (see below), `games` empty or with an unknown game, or `accents` with an unknown game or accent |

`minimap` is where the game's minimap sits in the player's recordings, in percent of the video frame (0 to 100, origin top left, like the coaching annotations). It is valid when the four numbers are finite, `left` and `top` are 0 or more, `width` and `height` are above 0, and `left + width` and `top + height` are 100 or less. The match page draws it over the video (*Calibrate the minimap*), and `get_frames` crops it. `null` is the built-in crop, a square of 0.4 screen heights at the bottom left, measured at the Medium HUD Scale. A player who changes the HUD Scale or the resolution draws the box again.

`minimap_colours` is `{"you", "allies", "enemies"}`: the team colours the player fixed in the game's options, once for every match format. `you` is one colour, `allies` exactly two (ally 1, ally 2) and `enemies` exactly three (enemy 1 to 3), each a string of `#` and six lowercase hexadecimal digits, like `#ff2fd6`. Anything else, such as `red`, `#12345`, `#GGGGGG` or capitals, a missing key or a list of another length, is `422`. The server picks the colours a match needs, see [MCP](#mcp). The match page asks for the six under *Team colours* in the minimap calibration, where the player may type the hex code with or without `#` in any case; the UI sends it normalised. `null` is not set.

`games` are the games the UI shows, `dow4` and `wow`, written sorted and without duplicates, at least one. The Windows app adds the games enabled on its PC and never removes one, since another PC may use it. A game left out keeps its matches, the UI only stops listing it.

`accents` maps a game to the accent colour the UI wears for it, one of `pink`, `gold`, `blue`, `green`, `red` or `violet`. A game with no entry is `pink`, the colour the Studio started with, and an entry that says `pink` is dropped, so the answer lists only the games that wear another colour: `{"wow": "gold"}`. The web UI sets it on the *Games* page, and each game wears its own colour in its list and its matches.

The preferences belong to the server, not to an account. The web UI sets the language, the box, the colours, the games and their accents (any session or device token may), and MCP agents read the language, see [MCP](#mcp). A client that changes one setting reads the preferences first and sends them all back.

## Review model

The Studio runs no model. A player can set up a review model, an OpenAI-compatible API that accepts images, and ask it to review a match: the server builds the dossier, calls the model and saves the review (see [ARCHITECTURE.md](../ARCHITECTURE.md#review)). TypeScript types: `AgentConfig`, `AgentConfigUpdate`, `AnalysisStatus` and `TokenUsage` in `ui/src/api/generated/`.

| Route | Credentials | Body | Answer |
|---|---|---|---|
| `GET /api/v1/agent` | session or device | | `{"url", "model", "token_set"}`, or `null` when no agent is set. The token is never returned |
| `PUT /api/v1/agent` | session | `{"url", "model", "token"}`. `url` is the API base, like `http://friday:8642/v1`. `token` is optional: absent keeps the stored one, empty removes it | The stored `{"url", "model", "token_set"}`. `422` unless `url` is an `http` or `https` address with no query, or when `model` is empty |
| `DELETE /api/v1/agent` | session | | `204`, also when none was set |
| `POST /api/v1/matches/{game}/{id}/analysis` | session | | `202` and `{"state": "running", "started_at"}`. `404` for an unknown match, `409` when no review model is set. A run already going for the match is returned as is, not started twice |
| `GET /api/v1/matches/{game}/{id}/analysis` | session or device | | `{"state": "idle"}`, `{"state": "running", "started_at"}`, `{"state": "done", "finished_at", "usage"}` or `{"state": "failed", "finished_at", "reason", "usage"}`, where `usage` is `{"prompt_tokens", "completion_tokens"}` summed over the calls. Times are Unix seconds |

- Only a session, a browser with a signed-in person, can set or remove the agent, or start an analysis over HTTP. A device token, which MCP agents use, and the bootstrap token get `403` on these routes: a device must never repoint the stored token at another address. A server with no account and no `REPLAY_STUDIO_TOKEN` guards nothing, so it accepts these calls without credentials.
- An MCP client with a device token may start the same analysis through MCP. The review model has no tools, so starting it cannot loop back into an MCP client. It still cannot set or remove the model.
- The run `POST`s `{url}/chat/completions` with `{"model", "stream": false, "max_tokens": 64000, "response_format": {"type": "json_object"}, "messages"}` and `Authorization: Bearer <token>` when a token is set, at most 15 minutes per call. The first call holds the dossier as text. A second call, only when the model asks for the video of one fight and the match is recorded, adds 4 minimap frames as `image_url` parts (`data:image/jpeg;base64,...`) and the colour legend. Redirects are not followed.
- Each answer is parsed and validated like `save_coaching`. The model's schema allows tactical diagrams only. Every diagram of the model's schema requires `at_s`. The second answer must also cover the fight with a chapter, hold at least one tactical diagram, and every `at_s` must lie within the fight, 5 s of margin each side. A refused answer is retried once with the reason. A saved review is `done`. An HTTP or transport error, or a second refusal, is `failed` with a one-line `reason`.
- The status of each match lives in server memory: a restart forgets it, and the match page shows `idle`.
- The review model needs no MCP. An MCP client asks for a review with `start_review`, or still reviews itself through `get_match`, `get_knowledge`, `get_frames` and `save_coaching`, which costs far more tokens.

## Record baselines

The starting win/loss record a player enters from the in-game profile, for matches played before Replay Studio tracked them. The server stores it, so every browser and the Windows app, in all-in-one and remote mode, show the same one. TypeScript type: `RecordBaseline` in `ui/src/api/generated/`. A scope is `all` or a game id.

| Route | Body | Answer |
|---|---|---|
| `GET /api/v1/record-baselines` | | An object from scope to baseline, `{"dow4": {"wins": 120, "losses": 80, "since": "2026-12-02T21:30:00"}}`. `{}` until one is set |
| `PUT /api/v1/record-baselines/{scope}` | `{"wins", "losses", "since"}`, two non-negative integers and a string or `null` | The stored baseline, replacing the scope's previous one. `400` for an unknown scope, `422` for a body that does not fit |
| `DELETE /api/v1/record-baselines/{scope}` | | `204`, also when the scope has none. `400` for an unknown scope |

`since` is the `started_at` of the latest finished match when the baseline was set, or `null` when there was none. The UI adds the finished matches that started after it to `wins` and `losses`.

## Storage

What each game keeps of its recordings as they age, and how much disk they may take. TypeScript types: `StorageReport`, `GlobalStorageReport`, `GlobalStoragePolicy`, `RetentionPolicy` and `PlannedStep` in `ui/src/api/generated/`.

| Route | Body | Answer |
|---|---|---|
| `GET /api/v1/storage` | | One report per game: `{"game", "policy", "usage_bytes", "next_pass", "frees_bytes", "over_quota", "uploaded_bytes", "recordings_bytes"}` |
| `GET /api/v1/storage/global` | | The quota across games: `{"policy": {"quota_bytes"}, "usage_bytes", "frees_bytes", "over_quota"}` |
| `PUT /api/v1/storage/global` | `{"quota_bytes"}`, `null` for no quota | The new global report. The worker runs a pass at once. `422` for a negative or fractional number |
| `PUT /api/v1/storage/{game}` | A policy: `{"full_days", "spans_days", "spans_importance", "late_importance", "quota_bytes"}` | The game's new report. The worker runs a pass at once. `422` when `spans_days < full_days`, or when `late_importance` keeps more than `spans_importance` |

`next_pass` lists what the next pass does, oldest recording first: `{"sha256", "match_id", "action", "reason", "frees_bytes"}`. `action` is `thin` or `drop`. `reason` is `{"rule": "age", "days"}` or `{"rule": "quota", "quota_bytes"}`. `frees_bytes` is an estimate. `over_quota` is true when the folder stays over its quota after that pass, because what is left is pinned, recent or a match log. See [media.md](media.md#retention).

`reason` is also `{"rule": "global_quota", "quota_bytes"}` for a step taken because every game's folder together is over the global quota. Those steps appear in the `next_pass` of the game they belong to. In the global report, `usage_bytes` is the sum of the games' folders (`studio.db` is not counted), `frees_bytes` is the estimate of the global quota steps only, and `over_quota` is true when the folders stay over the quota after that pass. The route is additive: an older UI ignores it, and a newer UI shows no *All games* block against a server without it.

Each game's report also carries `uploaded_bytes`, the size of its complete uploads (a file that is the video of several matches counts once), and `recordings_bytes`, what its recordings and their frames take now (a shared file counts once). The UI shows their difference as the space saved.

## Media monitoring

What the server receives and what its media worker does, for the *Media* page. TypeScript types: `Reception`, `ReceptionState`, `Processing`, `RunningStep`, `PendingStep` and `WorkKind` in `ui/src/api/generated/`.

| Route | Answer |
|---|---|
| `GET /api/v1/media/receptions` | Uploads in progress, then the ones finished or failed over the last 7 days, newest first |
| `GET /api/v1/media/processing` | `{"waiting_for_game", "running", "queue"}` |

Each reception is `{"sha256", "game", "match_ids", "device", "size", "received", "rate_bps", "started_at", "last_chunk_at", "finished_at", "state"}`.

- `device` is the name of the device token that announced the upload, `null` for a browser or the bootstrap token.
- `rate_bps` is in bytes per second, over the chunks of the last 30 s. `null` until two chunks arrived since the server started, and once the upload ends.
- Times are Unix seconds.
- `state` is `{"state": "receiving", "idle_s", "stalled"}`, `{"state": "complete"}` or `{"state": "failed", "reason"}`. `idle_s` counts from the last chunk, or from the start before the first one. `stalled` is true from 120 s. `failed` means the finished file did not match its SHA-256 and the server dropped it. The next chunk sets it back to `receiving`.

`running` is the step the worker runs, `null` when idle: `{"sha256", "game", "match_id", "step", "started_at", "progress"}`. `step` is `cut`, `compress`, `thin` or `drop`. `progress` goes from 0 to 1 as FFmpeg reports it, `null` before its first report. `queue` lists the other recordings with a step left or a failed step, oldest first: `{"sha256", "game", "match_id", "step", "failure"}`. `waiting_for_game` is true in all-in-one mode while the game runs.

## Recordings

Uploads resume after any interruption.

1. `POST /api/v1/media` with `{"game", "match_id", "kind": "recording", "sha256", "size", "match_start_offset_s"}`. The answer holds `offset`, the bytes the server already has. `match_start_offset_s` is optional, 0 when absent. When present, the media worker cuts the recording down to the match with 30 s of padding on each side and moves the offset with it. When absent, the recording is kept whole, unless it is shared by several matches.
2. `PATCH /api/v1/media/{sha256}` with header `Upload-Offset: <offset>` and up to 32 MiB, until `complete` is true.
   - A wrong offset gets `409` with `expected_offset`.
   - The server checks the SHA-256 on the last chunk. On a mismatch it answers `422` and the upload restarts at 0.
3. `GET /api/v1/media/{sha256}` returns where the upload stands.

To add a video to a match the server already has, step 1 is `POST /api/v1/matches/{game}/{id}/media` with `{"kind": "recording", "sha256", "size", "match_start_offset_s", "replace"}` instead. It answers like step 1, `404` for an unknown match, and `409` when the match already has a video, even one still uploading, unless `replace` is true. A replacing upload deletes the match's other videos, their files and frames, once its last chunk is in. Steps 2 and 3 are the same.

One file may be the video of several matches, such as a recording that ran across them. Announcing the same `sha256` for another match, by either route, gives that match its own recording with its own `match_start_offset_s`. The bytes upload once, and step 2 completes every match of the file. Each extra recording is named by the SHA-256 of `<file sha256>\n<game>\n<match id>`. The media worker then cuts each match out of the file. `409` when the file was already thinned for its other matches.

The name of a recording stays for its whole life. Once it is complete, the server processes it in the background ([media.md](media.md)), so the file behind that name changes.

### Recordings of a match

Each entry of `media` on a match (TypeScript: `ui/src/api/generated/MediaInfo.ts`):

| Field | Meaning |
|---|---|
| `sha256` | Name of the recording: the hash of the uploaded file, or of the file and the match when the file is shared, see [Recordings](#recordings) |
| `kind` | `recording` |
| `state` | `{"stage": "raw"}`, `{"stage": "cut"}`, `{"stage": "compressed"}`, `{"stage": "copied"}`, `{"stage": "thinned"}`, `{"stage": "dropped"}`, or `{"stage": "failed", "kept": <stage>, "reason": "..."}`. `compressed` and `copied` are final until retention. `copied` serves the cut file, because the recording already met the game's target. `thinned` serves only the `kept` spans. `dropped` has no file left |
| `size` | Bytes of the file served now |
| `duration_s` | Of the file served now. `null` until FFmpeg has probed it |
| `match_start_offset_s` | Video second at which match second 0 happens. Match second `t` is video second `t + match_start_offset_s` |
| `video` | `{"codec", "fps", "bitrate_bps", "width", "height"}` of the file served now, as ffprobe reads it. `null` until a processing step has probed it |
| `kept` | The match spans the file still holds, back to back. `null` while it holds the whole recording. Match second `t` in `kept[i]` is video second `t - kept[i].start_s` plus the lengths of `kept[..i]` |
| `thumbnails` | `{"match_s", "sha256"}`, one JPEG frame per fight retention removed. Served at `GET /api/v1/media/{sha256}/thumbnails/{thumbnail sha256}` |

Every state but `dropped` is playable. `failed` serves the `kept` file and says why the next step failed, for example when FFmpeg is missing. Failed steps run again when the server restarts.

### Playback

`GET /api/v1/media/{sha256}/content` streams the file a recording serves now.

- `Range: bytes=...` gets `206 Partial Content` with `Content-Range`. Every answer has `Accept-Ranges: bytes`.
- `Content-Type` is `video/mp4` once cut or compressed. A raw file is `video/mp4`, `video/x-matroska` or `application/octet-stream`, read from its first bytes.
- `Cache-Control: no-cache`, since the file changes when a step completes.

A logged-in browser plays it with its session cookie. A `<video src>` cannot send an `Authorization` header, so this route also takes a bearer token as a query parameter: `/api/v1/media/{sha256}/content?token=<token>`. It is checked like the header. No other route accepts it. The token then shows in the URL, so it can end up in browser history and in the logs of a reverse proxy.

```sh
curl -H "Range: bytes=0-1023" "http://localhost:17420/api/v1/media/$SHA/content?token=$TOKEN" -o head.bin
```

## MCP

Streamable HTTP at `/mcp`, with a device token as bearer token. Tools:

- `list_matches`: recent matches, optionally for one game. Each DoW4 summary has the local player's `progression`: `tiers` only for a faction with tiers (Necrons), else `milestones`, the first production or research building of each kind in build order.
- `get_match`: one match with its full detail and past reviews.
- `get_frames(game, match_id, times_s, view?)`: stills of the match video at 1 to 6 match seconds, on the same clock as the fights and markers of `get_match`. `view` is `minimap` (default), a crop of the DoW4 minimap at most 480 px a side, or `screen`, the whole screen at most 1280 px wide, where off-screen units are not visible. The minimap crop is the player's `minimap` box from the preferences, read at each call, and the Medium HUD Scale default without one: a 480 px square, or the box's own shape fitted in 480 x 480. With `minimap`, the first block of the answer is a text legend of the team colours from the preferences' `minimap_colours`, cut to the match's format: the allies are the other players on the local player's team, the enemies the players of the other teams, from the match's `players`. A 2v2 gives `minimap colours: you #rrggbb, allies #rrggbb, enemies #rrggbb #rrggbb`, a 1v1 `minimap colours: you #rrggbb, allies none, enemies #rrggbb`. When no player is marked local, the legend lists all six colours and ends with `(match format unknown: the colours that show are the ones in use)`. Without colours it is `minimap colours not set: tell groups apart by colour but do not say which side is the player's`. `screen` has no legend block. Each time then gives a text block `match m:ss (<s> s)` then a JPEG image block, or the text `no video at m:ss` when no recording covers that second. A match with no recording is a tool error, `no recording for this match`. Needs FFmpeg, like the media worker.
- `get_knowledge`: coaching notes for a match's matchup, with the patch they follow. With a `match_id`, build orders and matchups are cut to the local player's opponents and the patch notes to the match's factions and the current patch, as in a review; with `roles` or nothing, nothing is cut. With a `match_id` of a World of Warcraft match, the notes of its dungeon come too (the match's `map`); without one, `map` (a dungeon id such as `murder_row`) adds them to the notes of `roles`. The answer has a `language` field, `en` or `fr`, the player's language from the preferences.
- `get_reference_build(spec, keystone_level)`: what players of a World of Warcraft spec run in Mythic+, from [parses.gg](https://parses.gg), the open WoW log platform and the Studio's only reference source. `spec` is a Blizzard spec id (`252`) or a name (`Unholy Death Knight`, `Unholy`, a name shared by two classes like `Frost` is an error that lists them). `keystone_level` is 2 to 99. The server reads `GET /builds`, `GET /builds/{spec}/{tier}/talents` and `GET /builds/{spec}/{tier}/gear` of `https://parses.gg/api` (cohort `all`), keeps each answer 6 hours, and sends at most one request every 50 ms. It picks the newest season that holds Mythic+ parses for the spec and, in it, the tier whose key levels contain `keystone_level`, else the nearest: a band `b10` runs from its level to the next band's floor (`b10` is 10 to 19 when `b20` exists), a `k12` is exactly 12. The answer is `{"status": "found", "source", "spec", "keystone_level", "bracket", "cohort", "sample", "thin", "distinct_builds", "talents", "gear"}`:
  - `bracket`: `tier`, `partition` (season), `levels` (`from`, `to`, null when open), `contains_level` (false when it is the nearest bracket, not the level asked) and `parses` the tier holds for the spec.
  - `cohort`: which parses of the bracket the shares are drawn from, `all` (everyone).
  - `sample`: player parses (one player in one run) behind every share, the smaller of the talent and gear samples. `thin` is true under 20 parses: say it is what a few players ran, never the meta. A most played build is not a recommendation, and its `share` is often low.
  - `talents`: up to 3 builds, most played first: `export_code` (the in-game import string, since talent nodes have no names), `count`, `share` of the sample, `median_throughput`.
  - `gear`, null when parses.gg has talents but no gear for the tier: `sample`, `avg_item_level`, `slots` (per slot up to 3 `items` with `count`, `share` and `avg_item_level`, up to 2 `enchants`, and the `enchanted` share) and the 3 most used `gems`.
  - `{"status": "no_data", "source", "spec", "keystone_level", "reason"}` when parses.gg has nothing: `no_mythic_plus_parses` (the spec has no Mythic+ parse in any season) or `no_build_published` (the tier exists but its build endpoints answer 404). It is not an error.
  An unreachable parses.gg, or an answer the server cannot read, is a tool error starting `parses.gg:`.
- `compare_loadout(match_id)`: the loadout of the local player of a World of Warcraft key against the reference of `get_reference_build` for their spec at the key's level. The loadout is read from the player's latest `COMBATANT_INFO` (the game writes one at each boss pull): the talent picks as node, entry and rank, and per slot the item, its level, its enchant (`enchant`, and `temp_enchant` for an oil or an imbue) and its gems. A key stored by an earlier version has none until the server re-parses it at its next start. An unknown match gets the error of `get_match`. The answer is `{"status": "compared", "reference", "talents", "gear"}`:
  - `reference`: `source`, `spec`, `keystone_level`, `bracket`, `cohort`, `sample`, `thin` and `distinct_builds`, as in `get_reference_build`. Quote `sample` and `bracket`, and say a `thin` one is what a few players ran.
  - `talents`, null when parses.gg publishes no picks: `reference` is the most played build (`export_code`, `count`, `share`, `median_throughput`), then the picks the player lacks (`missing`), has beyond it (`extra`) and has with another number of points (`rank_differs`, with `player_rank` and `reference_rank`), each by `node_id` and `entry_id`, and `shared`, the picks that match. A choice node taken with the other entry is in `missing` and in `extra`. The most played build is the most common one, not a recommendation, and its share is often low.
  - `gear`, null when parses.gg has no gear for the tier: `sample` and `slots`, one per slot parses.gg lists. A slot has `reference_item` (the most worn, with its `share` among the pieces worn there), `reference_worn_share` (under 1 for a slot some builds leave empty, like the off hand of a two-handed weapon), `player` (null for an empty slot), `player_item_share` (the share of the player's item when it is one of the most worn items the answer carries, else null), `missing_enchant` (the slot's most used enchant, permanent or temporary, set when at least half the pieces worn there are enchanted and the player's carries none) and `missing_gems` (`count` and the slot's most used gem, set when parses.gg's pieces carry more gems on average, rounded, than the player's).
  - `{"status": "no_data", ...}` as in `get_reference_build`, and `{"status": "no_loadout", "reason"}` when the key holds no loadout: `no_combatant_info`, `unknown_spec` (the player's spec is missing or not one parses.gg lists) or `unreadable_key`.
  An unreachable parses.gg is a tool error starting `parses.gg:`. The review dossier does not carry this comparison.
- `save_coaching`: store a review with timed chapters, drawings over the video and diagrams, see [Coaching diagrams](#coaching-diagrams). Agents write the summary, titles, notes and labels in the `language` that `get_knowledge` returns. Reviews already saved stay as they are.
- `start_review(game, match_id)`: asks the server to review the match with the player's review model, see [Review model](#review-model), instead of the agent reviewing it with its own tools. It runs in the background for a minute or a few and costs the player's model tokens, so call it once per match and only when the player asks. Returns the `AnalysisStatus`, `running` with `started_at`, also when a review of that match is already running (nothing starts twice). Without a review model it is a tool error, `no review model is configured: the player sets one in the Studio settings`, and an unknown match gets the error of `get_match`.
- `review_status(game, match_id)`: the `AnalysisStatus` of the match, `idle`, `running`, `done` with `usage` or `failed` with `reason` and `usage`, the same JSON as `GET /api/v1/matches/{game}/{id}/analysis`. An unknown match gets the error of `get_match`. Poll it after `start_review`, then read the saved review under `coaching` with `get_match`.
