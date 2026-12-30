**English** · [Deutsch](README.de.md)

<img src="app/ui/logo.svg" width="96" height="96" alt="Logo">

# Qubic@home

Give your computer's spare time to Aigarth, the open AI that Qubic miners train. As easy as SETI@home once was: install, click *Join*, done. Mine for yourself or for a project you want to support.

| Home | My computers | Recipients |
| --- | --- | --- |
| ![Home: the PC is computing; cores, performance, epoch, price and the miner log](docs/screenshots/en/home.png) | ![My computers: this PC, two rented Linux servers and a PC on the local network with state, cores and performance](docs/screenshots/en/my-computers.png) | ![Settings › Recipients: how the cores are shared out, including 1 core for the developer](docs/screenshots/en/recipients.png) |

The screenshots come from the browser preview with sample data; the Qubic address shown is made up.

> Status: version 0.0.5, early development. Interfaces may still change before 1.0.0. See [CHANGELOG.md](CHANGELOG.md) for changes.

## What is it?

Qubic@home consists of these parts:

- **Desktop app** (Windows, Linux): downloads the official miner of the qubic.li pool (qli-Client) by itself, checks its signature and checksum, and computes with as many cores as you release (by default half of the logical processors, always). Optionally it only computes while you are not using the PC, or on a schedule. It shows what the AI is currently training on, a leaderboard, a world map and your payouts. The interface is available in English and German.
- **"My computers"**: one app controls any number of further computers. Other PCs on your own network (Windows or Linux with the app) are paired with a one-time code; rented Ubuntu servers without a screen are set up via IP address and SSH access. After that the app controls all of them encrypted (TLS with a pinned certificate, signed commands) and shows them in one overview.
- **Server** (`docker compose`): distributes the signed miner release and the signed project list, and collects leaderboard, map, network and price data.
- **Companion app** for iPhone and Android (no mining): planned, not available yet.

Rewards are paid to a Qubic address, never to an account. The app **never** asks for a seed.

## Guiding principle: simplicity first

Every decision is measured by whether it makes installation and use simpler.

- Download one file, run it, done. No Docker, no configuration file, no account.
- Your Qubic address is your account. The app never asks for a seed.
- Sensible defaults; everything else under *Settings*.

## Who you compute for

Under *Settings › Recipients* you share out the released cores. Each recipient gets its own miner with a fixed number of cores:

- **For me:** to your own Qubic address.
- **For a project:** to the address of a project from the signed project list.
- **Support the developer:** from 6 released cores, 1 core computes for the developer of Qubic@home by default. Setup shows this as a pre-ticked checkbox, and you can change it at any time: more cores, or 0. The app shows what percentage this currently is. Below 6 cores it is off by default.

## Supported pools

Version 1 only works with the **qubic.li** pool. A Qubic address is enough there, no account is needed, and projects can be supported directly. Starting with one pool keeps the first version simple; it is not meant to favour a pool. More pools are planned, each through its own adapter. Candidates and requirements: [docs/TECHNICAL.md](docs/TECHNICAL.md#multiple-pools).

Qubic@home is an independent community project, free and open source, and not an official product of Qubic or a pool.

## Why the miner sometimes shows 0 it/s

**After a start** the miner is usually already computing although the qli client still reports 0 it/s: the first reading only appears once the first job is finished, for the cores usually after 20 to 25 minutes. Just leave it running; a restart interrupts the job.

**In between** the miner may also really be waiting: it only computes when the qubic.li pool sends it tasks. Both are normal and not a fault of the app or your PC.

**As of late December 2026** the breaks are longer than usual. According to qubic.li, meaningful mining is hardly possible with the current Qubic algorithm, because the final result is largely random. Taking part still works: work keeps coming in from time to time, and the app then resumes computing by itself. More in the [FAQ](docs/USER-GUIDE.md#faq).

## Security and trust

| What | How it is protected |
| --- | --- |
| Miner | The app only downloads a miner version listed in the signed miner manifest (Ed25519), or a newer one straight from the official qli releases (`github.com/qubic-li/client`, address checked exactly by the app), and checks the SHA-256 checksum of every file. The public key is built into the app (`app/signing-pubkey.txt`). |
| Project list | Signed as well. A tampered server cannot slip in a different recipient address. |
| Seed | Never requested, stored or transmitted. The app only knows public addresses. |
| Further computers | Pairing via one-time code or SSH (the host key is shown and confirmed); afterwards TLS with a pinned certificate and signed commands. The server service runs as its own user without root privileges. |
| Server | Stores no seeds and no accounts; devices identify themselves with their own device key, and every write request is signed by it. |
| Connection to the server | HTTPS to `https://qubic-at-home.qubic.tools` (built into the app as the default). Miner, project list and recipient addresses are additionally protected by signatures, so even a compromised server cannot swap the miner or redirect rewards. |

The code is open so you can verify this yourself, also with an AI such as Claude: clone the repository and ask it to look for vulnerabilities. Please report problems as an issue (security vulnerabilities privately first via *Security › Report a vulnerability*).

Details: [docs/TECHNICAL.md](docs/TECHNICAL.md).

## Documentation

| For | English | German |
| --- | --- | --- |
| Getting started (users and operators) | [GETTING-STARTED.md](GETTING-STARTED.md) | [GETTING-STARTED.de.md](GETTING-STARTED.de.md) |
| User guide | [docs/USER-GUIDE.md](docs/USER-GUIDE.md) | [docs/USER-GUIDE.de.md](docs/USER-GUIDE.de.md) |
| Technical details and architecture | [docs/TECHNICAL.md](docs/TECHNICAL.md) | [docs/TECHNICAL.de.md](docs/TECHNICAL.de.md) |
| Project plan | [docs/PROJECT-PLAN.md](docs/PROJECT-PLAN.md) | [docs/PROJECT-PLAN.de.md](docs/PROJECT-PLAN.de.md) |
| UI design (design tokens, building blocks) | [docs/DESIGN.md](docs/DESIGN.md) | [docs/DESIGN.de.md](docs/DESIGN.de.md) |
| Developing the desktop app | [app/README.md](app/README.md) | [app/README.de.md](app/README.de.md) |
| Running the server | [server/README.md](server/README.md) | [server/README.de.md](server/README.de.md) |
| Changes | [CHANGELOG.md](CHANGELOG.md) | [CHANGELOG.de.md](CHANGELOG.de.md) |

Every document exists in English (default) and German (`.de.md`).

## Repository layout

| Folder | Contents |
| --- | --- |
| `app/` | Desktop app for Windows and Linux (Tauri: Rust and HTML/JS) and the `qubic-at-home-agent` service for Linux servers without a screen |
| `app/core/` | Shared core of app and service: miner, core allocation, settings, remote control |
| `app/preview/` | Browser preview of the interface with sample data (development only) |
| `server/` | Server as `docker compose`: API, poller, database, website, signing scripts |
| `companion/` | Placeholder for the planned companion app |
| `docs/` | Documentation and screenshots |
| `tools/worldmap/` | Generates the world map (`worldmap.js`) from Natural Earth data; only needed to update the map |
| `tools/icons/` | Generates the logo and all icons of app, installer and server web page (`python tools/icons/build.py`, needs Pillow); only needed when the logo changes |
| `tools/guide-media/` | Generates images and GIFs for the *Guide* tab of the server web page from the app preview (`python tools/guide-media/capture.py`, needs Playwright and ffmpeg); rerun after UI changes |

## Platforms

| Device | Mining | App |
| --- | --- | --- |
| Windows | Yes | Yes |
| Linux | Yes | Yes |
| iPhone, Android | No (forbidden by Apple and Google) | Companion app planned |
| Mac | Not planned | – |
| Rented Linux server (x86_64, systemd) | Yes | Headless; set up and controlled from the app under *My computers* |
| Another PC on your network (Windows, Linux) | Yes | With the app; paired via code and controlled from another PC under *My computers* |

## Development and tests

Prerequisites and how to start the app: [app/README.md](app/README.md). Server: [server/README.md](server/README.md).

```bash
cd server && npm test          # Node.js 22.13 or later
cd app/core && cargo test
```

You can look at the interface in a browser without Rust: `node app/preview/serve.mjs`, then open <http://localhost:1420>. With `?schnellstart=ich&beispielrechner` the preview skips setup and shows sample computers (this is how the screenshots above were made).

## Creating a release

GitHub Actions builds the installation files ([.github/workflows/build.yml](.github/workflows/build.yml)): Windows installer (`.exe`, NSIS), Linux (`.deb`, `.AppImage`) and the `qubic-at-home-agent` service, which is bundled into the app. A tag `v…` triggers the build. The Windows installer cannot be built locally on Windows without Rust and Visual Studio; on Linux/WSL it works, but without the bundled service (see below).

### Once

- The server address `https://qubic-at-home.qubic.tools` is built into the app (changeable in the app under *Settings*). Only for a different server, set the variable `AH_SERVER_URL` in GitHub under *Settings > Secrets and variables > Actions > Variables*. The server itself is published as a Docker image, see [server/README.md](server/README.md#publishing-on-docker-hub-qubic-at-homequbictools).
- `app/signing-pubkey.txt` must be in the repository (written by `npm run setup` in the `server` folder). Without this key the app rejects the project list and the miner.

### For every release

1. **Bump the version** everywhere to the same value (Semantic Versioning, e.g. `0.0.2`):
   - `app/src-tauri/tauri.conf.json` (`version`) – the installer carries this number
   - `app/src-tauri/Cargo.toml`, `app/core/Cargo.toml`, `app/agent/Cargo.toml` (`version`)
   - `app/package.json`, `server/package.json` (`version`)
2. **CHANGELOG.md and CHANGELOG.de.md:** rename the `[Unreleased]` section to `[0.0.2] – YYYY-MM-DD`. The English version (`CHANGELOG.md`) becomes the release description.
3. **Check locally** (in WSL or Linux):
   ```bash
   cd server && npm test
   cd ../app/core && cargo test
   cd ../src-tauri && cargo check    # also updates Cargo.lock to the new version
   ```
4. **Commit, tag, push:**
   ```powershell
   git add -A
   git commit -m "Version 0.0.2"
   git tag v0.0.2
   git push origin main v0.0.2
   ```
5. **Wait** until the build under *Actions* is green (about 20 minutes): `gh run watch`
6. **Done:** the build creates the **GitHub release** `v0.0.2` itself, with the Windows installer (`Qubic@home_0.0.2_x64-setup.exe`), `.deb` and `.AppImage`. If the build runs again for the same tag (*Re-run*), it replaces the files in the existing release. The files are also kept for 90 days as *Artifacts* of the run.
   To download the files locally: `gh release download v0.0.2 --dir release/0.0.2`. The `release/` folder is in `.gitignore` and never goes into the repository.

A build without a tag (for testing) is started via *Actions > Build > Run workflow* or `gh workflow run build.yml`. It only produces artifacts, no release.

### Updates for users

New versions are simply installed over the old one. Settings, device key, payout list and miner are stored separately from the program (Windows: `%LOCALAPPDATA%\Qubic@home`) and are kept. For this, two things must never change: the app identifier `tools.qubic.qubic-at-home` in `tauri.conf.json` and the signing key (`~/.qubic-at-home/signatur-schluessel.json` on the machine where `npm run setup` runs). The app does not update itself, but shows a notice as soon as there is a newer release on GitHub (see [docs/TECHNICAL.md](docs/TECHNICAL.md#settings-and-implementation)); this requires the repository to be public. The miner (qli-Client), on the other hand, is updated by the app itself as soon as a new version has been signed (`npm run miner:release` in the `server` folder, procedure in [server/README.md](server/README.md#releasing-a-new-qli-version)). This also applies to the services on connected computers.

The installer is not code-signed: Windows SmartScreen warns on first start ("More info > Run anyway"). Some antivirus programs classify miners as "potentially unwanted".

### Building locally on Linux/WSL (without GitHub)

```bash
cd app && npx tauri build --bundles deb,appimage
```

The files are then in `app/src-tauri/target/release/bundle/`. Prerequisites: see [app/README.md](app/README.md). The `qubic-at-home-agent` service for *My computers* is not included in this build (only the GitHub build includes it), so always use the GitHub build for real releases.

## Project

Initiated by andyqus (community developer, qubic.tools). The server will run as a Docker instance at qubic-at-home.qubic.tools (image `andyqus/qubic-at-home`). Price data from [report.qubic.tools](https://report.qubic.tools/dashboard/price.html). The *Neurons* animation follows the look and idea of [ann-visualizer](https://github.com/computor-tools/ann-visualizer) by Christos Dukakis.

## License

Qubic@home is licensed under the [GNU General Public License v3.0](LICENSE) (`GPL-3.0-only`): you may use, change and pass on the code; anyone who passes on modified versions must publish their source code under the same license. The qli client is not part of this project. The app downloads it from qubic.li, and its own terms apply.
