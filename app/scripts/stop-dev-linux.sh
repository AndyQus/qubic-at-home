#!/usr/bin/env bash
# Beendet eine mit dev-linux.sh gestartete App (tauri dev) samt Miner.
# VS Code ruft das nach dem Stoppen des Debuggens auf: Unter Windows beendet VS Code nur wsl.exe,
# die Prozesse in WSL laufen sonst weiter.
app_dir="$(cd "$(dirname "$0")/.." && pwd)"

# Reihenfolge: zuerst tauri dev (startet sonst neu), dann der Build, dann die App, zuletzt der Miner.
pkill -TERM -f "node_modules/.bin/tauri dev" 2>/dev/null
pkill -TERM -f "${app_dir}/node_modules/@tauri-apps" 2>/dev/null
# Nur Cargo-Prozesse dieses Projekts (Arbeitsordner unter app/)
for pid in $(pgrep -x cargo); do
  case "$(readlink "/proc/$pid/cwd" 2>/dev/null)" in "$app_dir"*) kill -TERM "$pid" 2>/dev/null ;; esac
done
pkill -TERM -f "src-tauri/target/debug/qubic-at-home" 2>/dev/null
pkill -TERM -f "tools.qubic.qubic-at-home/miner/" 2>/dev/null

sleep 1
# Was dann noch läuft, hart beenden
pkill -KILL -f "src-tauri/target/debug/qubic-at-home" 2>/dev/null
pkill -KILL -f "tools.qubic.qubic-at-home/miner/" 2>/dev/null
echo "App beendet."
exit 0
