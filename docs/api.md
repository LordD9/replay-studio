# HTTP and MCP API

Every `/api` route and `/mcp` need `Authorization: Bearer <REPLAY_STUDIO_TOKEN>` when a token is set. `/healthz` never does. Without a token the server only starts on a loopback address.

## Logs and matches

| Route | Body | Answer |
|---|---|---|
| `POST /api/v1/logs/{game}` | Raw log, 64 MiB max | `{"sha256", "match_ids"}`. Sending the same bytes again changes nothing. |
| `GET /api/v1/matches?game=&limit=` | | Match summaries, newest first. `limit` 1 to 500, default 50. |
| `GET /api/v1/matches/{game}/{id}` | | `{"summary", "detail", "coaching"}` |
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

## MCP

Streamable HTTP at `/mcp`, same token. Tools:

- `list_matches`: recent matches, optionally for one game.
- `get_match`: one match with its full detail and past reviews.
- `get_knowledge`: coaching notes for a match's matchup, with the patch they follow.
- `save_coaching`: store a review with timed chapters, drawings over the video and diagrams.
