# HTTP and MCP API

Every `/api` route and `/mcp` need `Authorization: Bearer <REPLAY_STUDIO_TOKEN>` when a token is set. The playback route also takes it as `?token=`, see [Playback](#playback). `/healthz` never needs it. Without a token the server only starts on a loopback address.

## Logs and matches

| Route | Body | Answer |
|---|---|---|
| `POST /api/v1/logs/{game}` | Raw log, 64 MiB max | `{"sha256", "match_ids"}`. Sending the same bytes again changes nothing. |
| `GET /api/v1/matches?game=&limit=` | | Match summaries, newest first. `limit` 1 to 500, default 50. |
| `GET /api/v1/matches/{game}/{id}` | | `{"summary", "detail", "coaching", "media"}`. `media` lists the fully uploaded recordings, see below. |
| `POST /api/v1/matches/{game}/{id}/coaching` | A review, see `crates/studio/src/coaching.rs` | `{"id"}` |

```sh
curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" --data-binary @Player.log \
  http://localhost:17420/api/v1/logs/dow4
curl -H "Authorization: Bearer $REPLAY_STUDIO_TOKEN" "http://localhost:17420/api/v1/matches?limit=10"
```

## Recordings

Uploads resume after any interruption.

1. `POST /api/v1/media` with `{"game", "match_id", "kind": "recording", "sha256", "size"}`. The answer holds `offset`, the bytes the server already has.
2. `PATCH /api/v1/media/{sha256}` with header `Upload-Offset: <offset>` and up to 32 MiB, until `complete` is true.
   - A wrong offset gets `409` with `expected_offset`.
   - The server checks the SHA-256 on the last chunk. On a mismatch it answers `422` and the upload restarts at 0.
3. `GET /api/v1/media/{sha256}` returns where the upload stands.

The SHA-256 of the uploaded file names the recording for its whole life. Once it is complete, the server processes it in the background ([media.md](media.md)), so the file behind that name changes.

### Recordings of a match

Each entry of `media` on a match (TypeScript: `ui/src/api/generated/MediaInfo.ts`):

| Field | Meaning |
|---|---|
| `sha256` | Name of the recording, the hash of the uploaded file |
| `kind` | `recording` |
| `state` | `{"stage": "raw"}`, `{"stage": "cut"}`, `{"stage": "compressed"}`, `{"stage": "copied"}`, or `{"stage": "failed", "kept": <stage>, "reason": "..."}`. `compressed` and `copied` are final. `copied` serves the cut file, because the recording already met the game's target |
| `size` | Bytes of the file served now |
| `duration_s` | Of the file served now. `null` until FFmpeg has probed it |
| `match_start_offset_s` | Video second at which match second 0 happens. Match second `t` is video second `t + match_start_offset_s` |
| `video` | `{"codec", "fps", "bitrate_bps", "width", "height"}` of the file served now, as ffprobe reads it. `null` until a processing step has probed it |

Every state is playable. `failed` serves the `kept` file and says why the next step failed, for example when FFmpeg is missing. Failed steps run again when the server restarts.

### Playback

`GET /api/v1/media/{sha256}/content` streams the file a recording serves now.

- `Range: bytes=...` gets `206 Partial Content` with `Content-Range`. Every answer has `Accept-Ranges: bytes`.
- `Content-Type` is `video/mp4` once cut or compressed. A raw file is `video/mp4`, `video/x-matroska` or `application/octet-stream`, read from its first bytes.
- `Cache-Control: no-cache`, since the file changes when a step completes.

A `<video src>` cannot send an `Authorization` header, so this route also takes the token as a query parameter: `/api/v1/media/{sha256}/content?token=<REPLAY_STUDIO_TOKEN>`. It is compared in constant time, like the header. No other route accepts it. The token then shows in the URL, so it can end up in browser history and in the logs of a reverse proxy.

```sh
curl -H "Range: bytes=0-1023" "http://localhost:17420/api/v1/media/$SHA/content?token=$REPLAY_STUDIO_TOKEN" -o head.bin
```

## MCP

Streamable HTTP at `/mcp`, same token. Tools:

- `list_matches`: recent matches, optionally for one game.
- `get_match`: one match with its full detail and past reviews.
- `get_knowledge`: coaching notes for a match's matchup, with the patch they follow.
- `save_coaching`: store a review with timed chapters, drawings over the video and diagrams.
