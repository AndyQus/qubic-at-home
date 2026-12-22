#!/usr/bin/env bash
# Startet die Desktop-App (tauri dev) unter Linux/WSL. Prüft vorher, ob alles Nötige installiert ist.
set -e
cd "$(dirname "$0")/.."

[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
[ -d "$HOME/.local/node/bin" ] && export PATH="$HOME/.local/node/bin:$PATH"

missing=""
command -v node >/dev/null || missing="$missing Node.js(22)"
command -v cargo >/dev/null || missing="$missing Rust(rustup)"
command -v cc >/dev/null || missing="$missing build-essential"
command -v pkg-config >/dev/null && pkg-config --exists webkit2gtk-4.1 || missing="$missing libwebkit2gtk-4.1-dev"
if [ -n "$missing" ]; then
  echo "Es fehlt:$missing"
  echo
  echo "Systempakete einmalig im Ubuntu-Terminal installieren:"
  echo "  sudo apt update && sudo apt install -y build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev"
  exit 1
fi

[ -x node_modules/.bin/tauri ] || npm install
echo "Starte die App. Der erste Build dauert einige Minuten."
# Zum Entwickeln mit dem lokalen Docker-Server statt mit https://qubic-at-home.qubic.tools
export AH_SERVER_URL="${AH_SERVER_URL:-http://localhost:8080}"
exec npx tauri dev
