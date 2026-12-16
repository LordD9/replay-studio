#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "============================================================"
echo "  DoW4 Replay Studio — Installation Linux / Proton / macOS"
echo "============================================================"

if ! command -v node >/dev/null 2>&1; then
  echo "[!] Node.js 20+ requis (installe via apt/pacman/dnf/brew)."
  exit 1
fi
if ! command -v ffmpeg >/dev/null 2>&1; then
  echo "[!] FFmpeg recommande pour les planches HUD et clips MP4 (installe via apt/pacman/dnf/brew)."
fi

chmod +x "$ROOT/launch_linux_mac.sh"

echo "[1/2] Installation des dependances serveur..."
cd "$ROOT/server"
if [ ! -d "node_modules" ]; then
  npm install --omit=dev
fi

if [ "$(uname -s)" = "Linux" ]; then
  echo "[2/3] Creation du lanceur bureau (.desktop)..."
  mkdir -p "$HOME/.local/share/applications"
  cat > "$HOME/.local/share/applications/dow4-replay-studio.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=DoW4 Replay Studio
Comment=Dawn of War IV Replay & Telemetry Coaching Studio
Exec="$ROOT/launch_linux_mac.sh"
Terminal=false
Categories=Game;Utility;
EOF
  chmod +x "$HOME/.local/share/applications/dow4-replay-studio.desktop"
  if [ -d "$HOME/Desktop" ]; then
    cp "$HOME/.local/share/applications/dow4-replay-studio.desktop" "$HOME/Desktop/DoW4-Replay-Studio.desktop"
    chmod +x "$HOME/Desktop/DoW4-Replay-Studio.desktop"
  fi
fi

AGY_CFG="$HOME/.gemini/config"
AGY_PLUG="$AGY_CFG/plugins/dow4-replay-studio"
if [ -d "$AGY_CFG" ] && [ "$ROOT" != "$AGY_PLUG" ]; then
  echo "[3/3] Antigravity detecte ! Installation automatique de l'extension..."
  mkdir -p "$AGY_PLUG"
  cp -a "$ROOT/." "$AGY_PLUG/"
  echo "      Extension installee dans $AGY_PLUG (pont temps reel actif !)."
else
  echo "[3/3] Mode Fenetre Bureau pret !"
fi

echo ""
echo "Installation terminee ! Lance ./launch_linux_mac.sh (ou clique sur DoW4 Replay Studio)."
