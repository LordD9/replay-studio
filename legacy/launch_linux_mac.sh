#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PORT="${DOW4_STUDIO_PORT:-17420}"
URL="http://127.0.0.1:${PORT}"

if ! curl -sf "${URL}/api/replays" >/dev/null 2>&1; then
  nohup node "${ROOT}/server/index.mjs" --web --port="${PORT}" >/tmp/dow4-replay-studio.log 2>&1 &
  for _ in $(seq 1 25); do
    sleep 0.25
    if curl -sf "${URL}/api/replays" >/dev/null 2>&1; then
      break
    fi
  done
fi

for bin in chromium chromium-browser google-chrome brave-browser microsoft-edge; do
  if command -v "$bin" >/dev/null 2>&1; then
    nohup "$bin" --app="$URL" --window-size=1280,840 >/dev/null 2>&1 &
    exit 0
  fi
done

if [ "$(uname -s)" = "Darwin" ]; then
  open "$URL"
else
  xdg-open "$URL" >/dev/null 2>&1 &
fi
