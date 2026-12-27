**English** · [Deutsch](README.de.md)

# Qubic@home – Desktop App (Windows, Linux)

A clean, simple interface on top of the official qli client from qubic.li. The app does not build its own miner: the qli client downloads the computation binary for each epoch from the pool itself.

## For users

Download the installer, run it, follow the three steps. After that the app starts with your computer and runs as a tray icon next to the clock. Closing the window does not quit the app; to quit, use the tray icon.

## Structure

Three Rust packages: a shared core library, the windowed app, and the agent for headless servers.

| Folder / File | Contents |
| --- | --- |
| `ui/` | User interface (HTML, CSS, JavaScript, no build step), strings in `i18n.js` (German, English) |
| `core/` | **Core library** (`qubic-at-home-core`), used by both app and agent |
| `core/src/engine.rs` | State, setup, control loop for the miner, payout loop |
| `core/src/controller.rs` | Rules: when to mine and with how many cores? |
| `core/src/miner.rs` | Download qli client (only with valid signature and SHA-256), start, stop |
| `core/src/monitor.rs` | Idle detection, battery, load from other programs |
| `core/src/power.rs` | Power draw of processor and Nvidia graphics card in watts |
| `core/src/api.rs` | Qubic@home server and Qubic RPC, signed requests |
| `core/src/remote.rs` | Remote control: signature, replay protection, client with pinned certificate |
| `core/src/pairing.rs` | Pairing by code (PC on the same network): code, proof, failed-attempt counter |
| `core/src/host/` | Remotely-controllable machine: HTTPS interface (`server.rs`), owner (`config.rs`), certificate (`tls.rs`). Used by agent and by the app ("Let another PC control this one") |
| `core/src/payouts.rs` | Incoming transactions with USD/EUR exchange rate, CSV export |
| `core/src/settings.rs` | Settings, defaults, "continuous" profile for servers |
| `core/src/split.rs` | Core distribution across multiple recipients (one miner per recipient), developer core, log prefix |
| `core/src/keys.rs` | Device key (unrelated to wallet) |
| `src-tauri/src/lib.rs` | App: commands for the UI, tray icon, pairing by code, controlling this PC remotely |
| `src-tauri/src/ssh.rs` | Installing the agent on rented servers via SSH |
| `src-tauri/src/servers.rs` | "My computers" list (`servers.json`, type `ssh` or `lan`) |
| `src-tauri/resources/agent/` | The server binary `qubic-at-home-agent-linux-x64` is placed here during the build |
| `agent/` | **Agent** `qubic-at-home-agent` for Linux servers: systemd, console `qubic-at-home`; HTTPS interface comes from `core/src/host/` |
| `agent/install.sh` | Install script, bundled into the app and run via SSH |

For detailed documentation on "My computers" (flow, security, interface): [docs/TECHNICAL.md](../docs/TECHNICAL.md).

## Building

Prerequisites: Rust (stable), Node.js 22. On Linux (including WSL), once only: `sudo apt install -y build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev`. These packages are only needed by people building the app themselves: the GitHub pipeline (`.github/workflows/build.yml`) installs them on its own, the `.deb` pulls in the runtime libraries on installation, and the AppImage bundles them. The server container needs none of these. For the agent binary: target `x86_64-unknown-linux-musl` and `musl-tools` (Linux only).

```
# 1. Build the agent (on Linux or in Docker) and place it in the app
cd app/agent
cargo build --release --target x86_64-unknown-linux-musl
cp target/x86_64-unknown-linux-musl/release/qubic-at-home-agent ../src-tauri/resources/agent/qubic-at-home-agent-linux-x64

# 2. Build the app (signing key and agent binary are embedded)
cd ..
npm install
npx tauri build
```

If the agent binary is missing, the app still builds; "Add server" then reports that it is missing.

The signing key is picked up automatically from `app/signing-pubkey.txt` (written by `npm run setup` in the server folder). Without a server override the server URL defaults to `https://qubic-at-home.qubic.tools`; set `AH_SERVER_URL` at build time to point to a different server (`scripts/dev-linux.sh` uses `http://localhost:8080`).

Without the signing key the app starts but will not load any miner (security rule). The easier path is GitHub Actions: `.github/workflows/build.yml` builds the Windows and Linux installers automatically.

For development with live reload: `npx tauri dev`.

In VS Code **F5 → "App (Tauri) + Server in Docker"** is preconfigured: the server starts in Docker, then `scripts/dev-linux.sh` runs `tauri dev`. On Windows this happens inside WSL (distribution `Ubuntu-26.04`) and the window appears on the desktop via WSLg. The first build takes a few minutes with no window visible; afterwards Rust only rebuilds what changed. Changes in `app/ui` are reflected with Ctrl+R in the app window; changes in Rust code are rebuilt and the app restarted automatically by `tauri dev`.

Stopping (Shift+F5 or the red square) cleans up everything started by the configuration via `postDebugTask`: `scripts/stop-dev-linux.sh` stops `tauri dev`, the app, and the miner in WSL; "Server: Docker stoppen" shuts down the server; the browser preview is also stopped. This is necessary because VS Code on Windows only terminates `wsl.exe` and the processes inside WSL would otherwise keep running.

## Browser preview of the UI

To quickly inspect the UI without Rust and Tauri:

```
node app/preview/serve.mjs      # http://localhost:1420
```

`app/preview/tauri-shim.js` replaces `window.__TAURI__`: network data, prices, leaderboard, map, task, and project list come live from the server (`AH_SERVER_URL`, default `http://localhost:8080`); miner status, settings, profile, and payouts are sample data stored in the browser's `localStorage`. The project list signature is only verified in the real app. `?schnellstart` skips the setup wizard; "Vorschau zurücksetzen" in the bottom bar restarts it. Rented servers cannot be added in the preview.

In VS Code the **"Server + App in Chrome"** configuration starts the server in Docker, then the preview, and opens both in Chrome.

## Tests

```
cd app/core && cargo test        # core library
cd app/agent && cargo test       # agent, incl. TLS with pinned cert over a real connection
cd app/src-tauri && cargo test   # app
# Integration test against a running Qubic@home server:
cd app/core && AH_IT_SERVER=http://localhost:8080 cargo test -- --ignored
# SSH installation test against a real Linux server (e.g. container with Ubuntu, systemd, and SSH):
cd app/src-tauri && AH_IT_SSH_HOST=… AH_IT_SSH_USER=… AH_IT_SSH_PASSWORD=… AH_AGENT_BINARY=… cargo test install_on_real_server -- --ignored
```

## How the app decides whether to mine

1. Set up and PC capable? Otherwise no.
2. Pause button pressed? Outside the schedule? On battery? Other programs above the load threshold twice in a row? Then pause.
3. Only in "Only when I am not using the PC" mode: is the PC in use (input within the last `idle_minutes`)? Then wait. Unknown idle state counts as "in use". The former second tier (a few cores while working) no longer exists.
4. Otherwise: all configured cores. The miner always runs at low priority.
5. GPU (`controller::decide_gpu`): a separate qli client alongside the CPU one, starts and stops independently (no CPU restart). Only when enabled and not paused by button; schedule, battery, and load as above. With "fullscreen" (default): not while Windows reports a fullscreen program. With "idle only" (default): not while the PC is in use. Afterwards waits `gpu_wait_minutes` (default 10). The GPU client receives `Trainer:Cpu=false`, `Trainer:Gpu=true`, alias `<alias>-gpu`, and the detected GPU type `Trainer:GpuVersion=CUDA|AMD` (`hardware::gpu_version`), because qli's own detection does not always find the card; the CPU client always gets `Trainer:Gpu=false`.
6. Pause buttons on the home screen: `cpu_paused` and `gpu_paused` separately; the main switch `enabled` (tray icon, console, "My computers") stops both.

## Security

- The app never asks for a seed and warns immediately if someone pastes one.
- The qli client is only loaded when the miner directory from the server is signed with the embedded key, or when a newer version comes exactly from the qli releases on GitHub (`api.rs`, `MinerManifest::from_github`), and the SHA-256 of the file matches.
- Archives are unpacked so that no file can land outside the target folder.
- Other users' names are never inserted as raw HTML.
- No silent mode: the tray icon is always present.
- Rented servers: SSH host key is confirmed before sending a password; passwords are never stored; afterwards only HTTPS with a pinned certificate and signed requests from a registered PC.

## Known limitations of version 0.1

- Idle detection on Linux: GNOME and KDE are detected, otherwise `xprintidle`. On other desktop environments please choose "Always" or "By schedule".
- GPU: the load from other programs on the GPU is not measured; "idle only" (mouse/keyboard, no gamepad), fullscreen detection (Windows only; windowed games are not detected), and the pause button do that. A percentage limit does not exist because qli only knows on/off for the GPU. A GPU run on real Nvidia/AMD hardware is not yet covered by automated tests.
- Payouts: the sum of all incoming transactions to the address is detected, not only pool payouts; sender and transaction ID are not yet shown.
- "My computers": x86_64 servers with systemd only; servers behind a home router without port forwarding are not reachable; update the agent by adding the server again. PCs on the local network (pairing by code) only over IPv4 and only on the same network.
- Companion app for phone is planned.
