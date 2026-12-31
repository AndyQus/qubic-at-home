**English** · [Deutsch](CHANGELOG.de.md)

# Changelog

All parts (desktop app, agent, server, companion app) share a single version number following [Semantic Versioning](https://semver.org/). Until 1.0.0 interfaces may still change.

## [Unreleased]

## [0.0.7] – 2026-12-31

- **The world map of the app shows everyone registered:** like the server web page, right away and regardless of confirmed solutions (countries only with consent, "Anonymous" symbolically at the Maldives). Until now it stayed empty while qubic.li does not provide confirmed solutions per device. Above it are the same key figures as at the top of the server web page, in the same order: *Epoch*, *Connected now*, *Computing now*, *Total performance*, *Registered devices*.
- **Explanations behind ⓘ are no longer cut off:** in many places of the app their text disappeared behind the navigation on the left. It now stays fully visible on all pages.
- **More room for the content:** the navigation of the app is narrower, and the world map uses the full width in narrow windows.
- **0 solutions explained:** when *Your solutions* shows 0, the tile now says that qubic.li pays by work done (work points). More is behind the ⓘ and in the user guide. The counting itself is unchanged.
- **Flatter tiles on the home page:** *Computed today* is now at the top next to the status instead of below the cores. In the *Colony call* tile the time is next to the call, and the call for the next hour is on one line below. *Performance*, *Your solutions* and *Solutions in the network* also need only one line below the value.
- **Clearer server web page:** three sentences at the top now say what it is about; server status and versions are at the very bottom. On phones the tiles are in pairs and the team table fits the screen. The *Confirmed solutions* column only appears once qubic.li provides them per device. In the *Projects* tab the explanations of the figures and of the short codes in the app log are behind an ⓘ, with the figures in the same order as at the top. Under *Suggest a project* a link leads to the repository.
- **Server web page explains its figures:** an ⓘ in every tile says what *Epoch*, *Computing now*, *Total performance*, *Registered devices* and *Connected now* mean.
- **Projects count all supporters:** for each project the server web page now also shows devices that give it only some of their cores or the graphics card, for example with "for me and a project", with the share of performance for this project. Until now only devices set up exclusively for a project counted. For this, the app and the service additionally report to the Qubic@home server every minute which projects they support with which performance. Devices with app 0.0.6 or older count as before.

## [0.0.6] – 2026-12-30

- **Teams below the world map, no more leaderboard:** the *Leaderboard* view of the app is gone. Below the *World map* there are now all teams with members, current performance and confirmed solutions, without ranks. Map and teams refresh every 30 seconds while the view is open.
- **The server web page refreshes by itself:** every 15 instead of 30 seconds, but only while it is visible. When there is a new version of the page, an open page reloads itself. If the server briefly does not answer, the last values stay on screen.
- **App without names of people:** the field *Name (public)* is gone. The settings tab is now called *Team and map*.
- **The app detects whether the cores are really computing:** after a start the qli client reports 0 it/s until the first job is finished, usually after 20 to 25 minutes. Until now the app said "in the queue" during that time although the PC was computing. For the cores the app now goes by the CPU use of the worker processes and shows "Computing – first reading usually after 20 to 25 minutes" and "–" instead of 0 it/s. "In the queue" only appears once the CPU has been at rest for one minute. *Computed today*, *Your solutions per hour* and the notice after 30 minutes without work follow the same rule. Nothing changes for the graphics card.
- **Server web page counts computing PCs right away:** the app now also tells the server whether it is computing. *Computing now* therefore counts a PC even before its first reading. For app 0.0.5 a performance above 0 still applies.
- **Notice after 30 minutes without work:** it no longer points to the token but says that it is usually due to qubic.li and that the miner should simply be left running.

## [0.0.5] – 2026-12-30

- **Team and country can be set freely on every PC:** until now only the first device of a Qubic address could change them; on all others the fields were locked, even after changing the recipient or reinstalling. Now an additional device first takes over the existing profile and gets its own as soon as you change something there. The profile of the other devices stays unchanged. With the transfer code, PCs with the same address share one profile again.
- **No names of people on the server any more:** it stores no names, shows none and has deleted those entered earlier. App 0.0.5 still has the field *Name (public)*, but it has no effect. The leaderboard by person is gone from the server web page; instead, the *Teams* tab shows ranks as soon as qubic.li provides confirmed solutions.
- Saving other settings no longer overwrites the team if the server was unreachable when the settings were opened.
- **Total performance on the server web page:** a new tile adds up the current performance (it/s, cores and graphics card) of all devices, and the *Teams* tab shows it per team in its own column, even if only one member is computing. For this, the app and the service for rented servers report their current performance to the Qubic@home server once a minute, nothing else. Older app versions do not report it and are not included.
- **Connected now** also counts rented servers running this version.
- The server web page and `/health` show the server version.
- The two price tiles are gone from the server web page; the app still shows the price.
- **Easier start on the server web page:** a **Download the app** button at the top leads straight to the downloads, and the page opens with the *Teams* tab.
- **Server web page shows live what is going on:** the tile **Computing now** (instead of *Active now*) and every project in the *Projects* tab show how many devices are computing, and for each project also the connected devices and the performance in it/s. The figures come from the reports of the apps; no confirmed solutions from the pool are needed.
- The server records the hourly average of the total performance for a later chart: totals only, no devices or people.

## [0.0.4] – 2026-12-30

Server only; the app stays at 0.0.3.

- **Server web page: registrations are visible immediately.** New tiles **Registered devices** with the total number and **Connected now** with the devices whose app is running and has contacted the server in the last 15 minutes, both independent of the pool. The web page's world map also shows everyone registered right away (countries only with consent) instead of waiting for confirmed solutions. The leaderboard still counts confirmed solutions only.
- **Group "Anonymous" on the server web page:** anyone who has not entered a team counts towards it. Those who have not entered a country either appear on the web page's world map at the Maldives, marked as symbolic. The app is unchanged.
- The *Teams* and *World map* tabs of the server web page explain where to enter a team or country in the app.

## [0.0.3] – 2026-12-30

First public version **0.0.3**.

- **Desktop app for Windows and Linux.** Downloads the official miner of the qubic.li pool (qli-Client) by itself, checks its signature (Ed25519) and SHA-256 checksum, and computes with the released cores: by default half of the logical processors, always; optionally only while the PC is not in use, or on a schedule. The graphics card can compute as well.
- **Recipients.** For me (your own Qubic address), for a project from the signed project list, up to 2 further recipients with a fixed number of cores, and 1 core for the developer from 6 released cores (shown during setup, adjustable, can be set to 0). Each recipient has its own miner.
- **My computers.** Pair further PCs on your network with a one-time code, set up rented Ubuntu servers via SSH (service `qubic-at-home-agent`), control all of them via TLS with a pinned certificate and signed commands.
- **Overview.** Live miner log, solutions and performance, epoch and price, leaderboard and teams, world map (countries only, opt-in), payouts with prices and CSV export, *Neurons* and *Brain* animations.
- **Server** as Docker image `andyqus/qubic-at-home` at <https://qubic-at-home.qubic.tools> (built into the app as the default): signed project list and signed miner release, leaderboard, map, network and price data.
- **Fixed project short codes in the log:** each project has a code in the signed project list (`short`, e.g. `CORE`, `CHURC`) shown at the end of every log line (`| CPU·CORE`). The server web page shows it next to the project name in the *Projects* tab, explaining `YOU` and `DEV`. Sign only the project list: `npm run projects:sign`.
- **Guide** on the server web page (*Guide* tab, `#guide`): download, installation on Windows and Linux, first start, usage, FAQ and uninstalling, with pictures and short animations. The download buttons show the latest version from GitHub.
- **qubic.li earnings calculator.** Under *Settings › Info*, **Calculator at qubic.li** opens platform.qubic.li/earnings, which shows roughly what a performance in it/s earns. The guide on the server web page explains in the *Recipients* section how to use it to judge whether to compute for yourself or for a project.
- **Notice when waiting long for the pool.** If no work arrives from qubic.li for more than 30 minutes (also across miner restarts), the home page and log show a notice to check the qubic.li account settings (e.g. the token's mode).
- **Fewer restarts, more honest display.** After every restart the miner has to queue at qubic.li again. It therefore pauses at high load only after 3 minutes (resuming after 1 calm minute), on battery only after 2 minutes, and several changes to the number of cores cause only one restart. The home page shows how long the miner has been in the queue, whether it gets no slot at the qubic.li gateway, and how long it has really computed today. Waiting no longer counts as computing time (*Your solutions per hour*).
- **Power draw in watts.** The *Cores* panel on the home page shows how much power the processor and, while it is computing, an Nvidia graphics card are drawing. Without a reading from the PC the line is missing.
- **New qli client versions automatically.** The server passes a new version from the official qli releases on GitHub straight to the apps (with GitHub's checksums, no manual release, switch `MINER_AUTO`); on Wednesdays around the epoch change (11:50–13:00 UTC) apps and server check every 2 minutes. The home page shows **New qli client …** next to the notice for a new app version.
- Interface and documentation in English and German.
- Beta version: a **Beta** badge next to the version number; *Settings › Info* and the server web page show a disclaimer with all data sources.
- **Leaderboard and world map** only show solutions confirmed by the pool. Until qubic.li provides them per device, a note is shown there instead of numbers.
- **Projects at launch:** *Qubic Core Team* (`CORE`) and *Qubic Church* (`CHURC`).
- **License:** the source code is under the GNU General Public License v3.0 (`LICENSE`).
