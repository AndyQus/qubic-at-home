**English** · [Deutsch](TECHNICAL.de.md)

# Qubic@home – Technical Documentation

## Overview

Two new parts; everything else already exists:

1. **Desktop app** (Windows, Linux) controls the official miner of the qubic.li pool (qli-Client), shows status, map and teams, and logs payouts locally.
2. **Server** reads confirmed work from the pool, network state from the Qubic RPC and prices from report.qubic.tools, then distributes everything to the apps.

```
Your PC: App ──controls──> Miner (qli client) ──> Pool (qubic.li) ──> Computors / Aigarth
              │
              └──queries──> Qubic@home server ──> Pool API, Qubic RPC, report.qubic.tools
Mobile: Companion app (web app, planned) ──> Qubic@home server
```

## Components

| Part | Technology (proposal) | Task |
| --- | --- | --- |
| Desktop app | Tauri (Rust + web UI), one installer per system | Start/stop miner, settings, idle detection, local log (SQLite) |
| Miner | qubic.li `qli client` as a child process | Computes for Aigarth; configured via `qubicAddress`, `amountOfThreads`, `alias` |
| Companion app | Web app (installable on phone) – **planned**, `companion/` is empty | Display and remote control, no mining |
| Server service | `qubic-at-home-agent` (Rust, statically linked for Linux x86_64) | Computes on rented servers without a screen, remotely controlled from the app (see "My computers") |
| Server | **One** container, Node.js 22 without external dependencies, SQLite (see `server/README.md`) | API, polling service, database and status page in one |

## Miner Integration

- Start without account (default): launch parameter `--ClientSettings:QubicAddress=<address>`. qli then authenticates with the common token that qubic.li ships in `appsettings.json` of the download (reportedly valid until 2027-06-19; a new client is needed after that), and pays out to the address. This is the "register-less" path described in the qubic-li/client README; computation still happens in the qubic.li pool (fee at most 7 % according to qubic.li), not solo.
- With account (optional, `qli_token.rs`): A personal token (JWT from qubic.li, `accessToken`) only applies to the client with recipient `self`. It is passed as the environment variable `ClientSettings__AccessToken`, not as a launch parameter (which would be visible in the process list), and `QubicAddress` is omitted: what qli does when both are given at the same time is not documented. qubic.li then pays to the address in the account, and the computers appear on platform.qubic.li. Clients for projects and the developer keep running without a token using their address, otherwise they would end up in the own account. A change of token restarts the miner ("Restart: qubic.li account changed"), detected via a fingerprint (`qli_token::fingerprint`); the token itself never appears in the log. Start line: "Miner started with N cores (qubic.li account) | CPU·YOU".
  - Storage: `<data folder>/qli-token.txt` (Linux: mode 0600), deliberately not in `settings.json`: settings go to the UI (`get_state`), to "My computers" (`/v1/status`, `PUT /v1/settings`, `servers_sync`) and back. The token stays on the machine; servers in "My computers" compute without an account.
  - Validation on save (`qli_token::parse`): three parts, issuer `https://qubic.li/`, `exp` in the future. Errors: `token_format`, `token_issuer`, `token_expired`. The signature is only verified by qubic.li. An expired token stays stored but is not used (falls back to no account); the UI shows "expired".
  - Tauri: `qli_token_status` → `{ set, expires, error }` (never the token), `qli_token_set { token }` (empty/`null` removes it). UI: *Settings › Info › qubic.li account* and in onboarding under "For me" as an expandable section. Tests: `cargo test qli_token`, `cargo test address_or_account`.
- Device name via `alias` so the pool can assign work per participant (to be confirmed with the pool).
- Requirement: CPU with AVX2 or AVX512; 16 GB RAM recommended. Checked during installation.
- Miner updates are automatic because the algorithm can change each epoch. The client's self-update is disabled (`--ClientSettings:AutoUpdate=false`); which version runs is determined by the miner directory (`GET /v1/miner`): the signed version (`npm run miner:release`) or, if newer, the unsigned `latest` straight from the qli releases on GitHub (`api.rs`, `MinerManifest::from_github` and `choose`: only addresses `https://github.com/qubic-li/client/releases/download/v<version>/<file>`, SHA-256 from GitHub, never older than the signed one; server switch `MINER_AUTO`, see `server/README.md`).
  - Polling interval (`engine.rs`, `manifest_interval`): every hour, every 10 minutes from Wednesday 08:00 UTC, every 2 minutes 11:50–13:00 UTC, immediately after "Check now" (`Core::request_miner_check`, Tauri `miner_check_now`, service `POST /v1/miner/check`). Also during pauses, once the device is set up. If the poll fails, the last verified list remains in force (retry after 60 s).
  - New version: `ensure_installed` downloads it while the old one keeps running and checks the SHA-256. Afterwards `Miner::outdated()` (running ≠ installed version) triggers a restart; it happens immediately with log line `Restart: qli client A → B (new version)`. Reason: qli publishes mandatory versions sometimes shortly before, sometimes hours after the epoch change and also mid-epoch; fast switching is more important than timing.
  - If installation fails (download, checksum), the current version keeps running; `status.error` names the reason, retry after 10 minutes or on "Check now".
  - On start of a different version than before: `status.miner_updated {from, to, at}` and all version folders except the new and the previous one (rollback) are deleted.
  - Status: `miner_version` (running, otherwise installed), `miner_target` (from directory), `miner_mandatory`.
- Output: The client runs without its own window; stdout/stderr is read line by line by `miner.rs` (colour codes removed). From this, performance (instantaneous value `… it/s`, not `avg it/s`: the pool distributes work in bursts, the average since start would stay above 0 during pauses) and solution counter (`SOLS: a/b (R:c)`, newer clients `SHARES: a/b (R:c)` → `status.sols = [a, b, c]`, reset on client restart) are extracted. The meaning of a and b is not documented by qubic.li; `a` is counted as a solution (at `3/4 (R:1)`: a = b − R, i.e. the non-rejected ones).
- Solutions per epoch (`tally.rs`, file `<data folder>/epoch_tally.json`): from each SOLS line on stdout (not stderr, otherwise a delayed line could act like a counter reset) only the increment over the previous line of the same miner run is credited (`RunCounter`, reset on each start; a smaller value means a counter reset). The epoch comes from `E:<no>` in the same line, otherwise from `GET /v1/network` on the server (every 10 min). A newer epoch resets everything; lines from an older epoch are discarded. Additionally, the computing time of the epoch in seconds (control cycle, only while really computing: cores by CPU use, graphics card while performance is above 0, `WorkWatch::computing`; waiting for work does not count). Saved on each new solution and every minute. Delivers `status.epoch_tally {epoch, solutions, rejected, seconds}`. Per day (local time) `DayTally` (file `day_tally.json`, saved every minute) counts running time and really computed time: `status.today {date, running_seconds, working_seconds}`, on the home page "Computed today: … of …". Tests: `cargo test tally`.
- Log: the last 200 lines in memory with a running number (`miner_feed { since }` delivers only new lines) and everything in `<data folder>/miner.log` (at 2 MB and on each new epoch → `miner.log.1`, the older one is dropped; if the console under Windows is currently reading the file, it is emptied instead). The new epoch comes from the epoch counter (`tally.rs`, miner lines or `/v1/network`); even if the app was off during the change, a new file starts on the next launch. There are never more than two files (at most about 4 MB combined); nothing else grows in the data folder. Own lines contain `[Qubic@home]`: start with core count and recipient, restart with reason (different core count, different recipient, new version), stop with reason, errors. Each miner line ends with its abbreviation (see "Core allocation and developer core"). Also applies to the service on servers.
- Compute processes (`WorkWatch` in `engine.rs`, `LoadMeter::workers` in `monitor.rs`): The qli client starts one process `qli-worker-…` per compute type (e.g. `qli-worker-AVX2 <Threads> proxy`). This process fetches its tasks from the qubic.li gateway (`rgw.qubic.li:7733`, "put this machine in cluster …") and only computes when work is available; its own output (including "no work from the cluster for … s – it/s stays 0 until the cluster sends tasks") is not forwarded by the client. The app cannot start the worker by itself: the client would not accept it and would start its own every 2 s, which immediately exits (tested with 3.14.1.0). Therefore the app only observes: every 5 s it lists processes from the miner folder and writes changes to the log ("Compute process started/stopped: Name (PID)"). From this the state *computing* / *waiting for work from pool* / *no compute process* is derived (`monitor::work_state`). **Cores:** what counts is the CPU use of all compute processes of the miner (`LoadMeter::busy`, from `BUSY_PERCENT` = 10 % of one core), not the it/s. Reason (measured with 3.14.1.0, epoch 246): a job has a time budget of 25 minutes (`STEER3942_BUDGET=1500` in the environment of the compute process), and until the first one is finished the client reports 0 it/s at full load; afterwards it keeps reporting the last value even while the next job is still missing. As long as there is no reading, `rate` and `cpu_rate` are `null` (`monitor::shown_cpu_rate`), and the interface shows "–" and `status.first_job`. **Graphics card:** readings appear immediately there, so the instantaneous performance decides. The state only applies after 3 equal measurements (at start the client reports 0 it/s before its processes run), *waiting* for the cores only after 12 (1 minute, `CPU_REST_TICKS`), because the CPU rests briefly between two jobs. It only appears in the log on changes. In the status `status.running` becomes `status.waiting_pool` or `status.no_worker`. If a miner waits for work for 30 minutes in total (`IDLE_WARN_TICKS` = 360 measurements) without any work in between, the app writes a notice to the log once, and state/status become `waiting_long` / `status.waiting_pool_long`. The counter survives client restarts and only resets when work arrives; measurements without a running client do not count; it also provides the displayed waiting time (`waiting_seconds` in `status` and `status.parts`). If the compute process is waiting and has had no established connection to another computer for 8 measurements (40 s) (`monitor::has_remote_connection`: Windows `GetExtendedTcpTable`, Linux `/proc/<pid>/net/tcp`), the state becomes `no_gateway` / `status.no_gateway` ("no slot at the gateway"): the gateway is full ("gateway at capacity", retry every 30 s) or unreachable. It returns after 2 measurements with a connection. The port is not checked, so a change at qubic.li does not trigger a false message. No intervention is made.
- Tasks cannot be loaded in advance (checked with 3.14.1.0): the gateway hands out slices with a deadline over a permanent connection ("job … past its deadline …, also given to …"), the client has no setting for preloading or pausing, and the gateway limits frequent joins ("rate-limited … joins"). The app can only avoid restarts: pauses with a grace period (table below) and combined changes to the number of cores (`engine.rs`, `Settle`: while the miner is running, a new number of cores only applies once it has been unchanged for 20 s; stopping, starting and different recipients apply immediately). Measured on 22/23 Dec 2026: 2 to 6.5 minutes from start to first work, about 20 s of it program start.
- Power draw (`power.rs`, `status.cpu_watts` / `status.gpu_watts`, line in the *Cores* tile): Processor on Windows via the performance counter `\Energy Meter(*)\Power` (PDH with the English name, no admin rights; milliwatts; only instances `…_PKG`, the others are contained in it), on Linux from `/sys/class/powercap/intel-rapl:N/energy_uj` (usually readable by root only, so the service without root rights delivers nothing). Average between two control cycles. Graphics card: `nvidia-smi --query-gpu=power.draw` every 10 s in the background (timeout 5 s, after an error again after 5 min), only while the GPU miner runs, because the query would wake a sleeping notebook card. No value for AMD cards. Always the whole chip with all programs, never the wall socket. Values that are missing or 0 → `null`, the line stays empty. Checked on 27 Dec 2026 on an Intel notebook (Windows 11); not yet on AMD processors or with a real Nvidia card.
- "Open console" (`open_console`): Attaching a window to the running client is not possible because the app reads its output. Instead the app opens a console window that live-tails `miner.log`: Windows `powershell.exe -NoExit … Get-Content -Wait -Tail 50` (new console window), Linux the first found of `x-terminal-emulator`, `gnome-terminal`, `konsole`, `xfce4-terminal`, `mate-terminal`, `xterm` with `tail -F` (path as a separate argument, never in the command text). Without a terminal: error `no_terminal|<path>`, the UI shows the path.
- Design: colours, font sizes and building blocks (tile panel `.card.tile`, grid `.tiles`, ⓘ tooltip `.info` …) are centrally defined in `app/ui/style.css` and described in [DESIGN.md](DESIGN.md). New pages use these blocks, no inline styles.
- Home page (order): key figures (cores, performance with chart, solutions this epoch, epoch with time remaining, price), network task as tiles (colony call, task rules, comparison Your PC / Network; column count = tile count, at most 5; below 1180 px 3, below 760 px 2 columns like the first row; both rows use the same tile `.tile`: heading 13 px, value 20 px, text below 13 px; same tile also on payouts, My computers and world map) (see "Displaying the network task"), log, "All your computers", recipients (only for project or split; hidden in "For me" mode, amounts are under "Payouts"; for split, cores per recipient and below a line per running miner from `status.parts`). The log fetches new lines every 5 s and shows them one per second (fixed height, 10 lines; more than 15 waiting lines → jump to the last 10). No animation with `prefers-reduced-motion`.

## Settings and implementation

| Setting | Implementation |
| --- | --- |
| Number of cores | `amountOfThreads`, default: half of the logical processors |
| Only when idle | No mouse/keyboard input for `idle_minutes` (default 30, 1–120) → start miner, otherwise stop |
| When (`when`, default `always`) | `always`: configured cores, as long as no pause applies. `idle`: see above. `schedule`: only within the time window. Older `settings.json` (without `settings_version`) with the former default of 3 for `idle_minutes` are raised to 30 on load |
| Two stages (removed) | `two_stage`/`threads_in_use` remain in the file format (older app versions on paired computers read them) but are no longer evaluated; `Settings::migrate` sets `two_stage` to `false` from `settings_version` 3 onwards, the UI always saves `false` |
| Pause on external load (`pause_on_load`, default off) | CPU load of other processes > `load_threshold` (default 85 %) for 3 minutes continuously → pause; resumes after 1 minute continuously below it (`controller::LoadGate`). Reason: every pause costs a new place in the queue; the miner runs at low priority anyway. The miner includes every program whose file is in the miner folder (`monitor::LoadMeter`), including the client's compute processes `qli-worker-…` |
| Stopping the miner | The qli client starts its own compute processes that keep running when the client exits. `Miner::stop` and `Miner::start` therefore stop all processes from the miner folder (`kill_strays`), including remnants after an app crash |
| Schedule, battery (`pause_on_battery`, default off) | System time and power state. Battery operation only counts after 2 minutes without power (`controller::BatteryGate`); if the app starts on battery, immediately |
| Prevent sleep (`keep_awake`, default on) | Windows: `PowerCreateRequest` + `PowerSetRequest(PowerRequestSystemRequired)` while the miner runs; otherwise `PowerClearRequest`. System only, not screen. Reason in `powercfg /requests`: "Qubic@home: Mining is running". Linux: no effect yet |
| Graphics card (`gpu`, default off; `gpu_idle_only`, default on, server profile off; `gpu_pause_fullscreen`, default on, server profile off; `gpu_wait_minutes`, default 10, 1–120; pause buttons `cpu_paused`/`gpu_paused`) | **Two qli clients:** cores and graphics card run as separate processes (`miner::Kind::Cpu/Gpu`, `Miner::gpu_twin`, same version folder, shared log with prefix `[CPU] `/`[GPU] ` and shared epoch counter). This way a GPU change does not restart the cores. Cores: `Trainer:Cpu=true`, `CpuThreads=n`, `Gpu=false`, alias as before. Graphics card: `Trainer:Cpu=false`, `Gpu=true`, alias `<alias>-gpu` (separately visible at the pool). Tested with qli 3.14.1.0: two clients side by side, also from the same folder, both connect to the pool and compute with their own processes. Processes are linked (also nested) under their client; `miner::tree_root` assigns them, `kill_strays` only stops processes that do not belong to any other running client (list `clients`). Launch parameter `--ClientSettings:Trainer:Gpu=true|false` always explicit (`miner::client_args`): without it qli takes the GPU by itself. With GPU enabled the app additionally passes `--ClientSettings:Trainer:GpuVersion=CUDA|AMD` (`hardware::gpu_version`: Nvidia before AMD; without a detected card no value is given, qli then detects by itself). Reason: qli 3.14.1.0's own detection does not find cards reliably (measured: RTX 4060 Ti, driver 610.88, without value "GPU: Disabled", with `GpuVersion=CUDA` "Enabled with CUDA"). Without a suitable card qli reports nothing for the GPU, the CPU keeps computing (tested with 3.14.1: GPU only without card → "No active trainers (CPU or GPU)"). Decision `controller::decide_gpu`, independent of the cores: main switch `enabled`, `gpu_paused`, schedule, battery and external load as for the cores; with `gpu_pause_fullscreen` not while Windows reports a full-screen program (`monitor::fullscreen_app`, `SHQueryUserNotificationState` = `QUNS_BUSY` or `QUNS_RUNNING_D3D_FULL_SCREEN`; also detects games with controller), and only after `gpu_wait_minutes` from its end; with `gpu_idle_only` only after `gpu_wait_minutes` without input (unknown idle = in use). The "Only when idle" mode of the cores does not apply to the GPU. Pause buttons: Tauri `set_paused { part: "cpu"|"gpu", paused }` (`Core::set_paused`); if `enabled` is off, "Resume" sets `enabled` and pauses the other part. `set_enabled(true)` (icon next to the clock, console `start`) lifts both pauses. Status: `running` (any part), `threads`, `gpu` (GPU client running), `reason` (cores, e.g. `status.paused_cpu`), `gpu_reason` (None when `gpu` off; e.g. `status.gpu_fullscreen`, `status.gpu_after_fullscreen`, `status.gpu_waiting_idle`, `status.paused_gpu`), `rate` (sum), `cpu_rate`, `gpu_rate`, `sols` (sum of both clients). Detection for display (`hardware.gpus [{name, vendor}]`, `vendor` = nvidia/amd/other): Windows `reg query` of device class `{4d36e968-…}` (`DriverDesc`), Linux `lspci`, otherwise vendor ID from `/sys/class/drm`. GPU load is not counted towards external load measurement (CPU only) |
| Priority | Miner process always with low priority |
| Start with the computer (`autostart`, default on) | `tauri-plugin-autostart` with argument `--minimized`. Show window on autostart (`show_on_autostart`, default on; if the field is missing in older files, treated as on): without tick the window stays hidden on start with `--minimized` (icon only next to the clock), otherwise `show` + `set_focus`. Only applies in the desktop app |
| Window size on start | `fit_to_screen`/`start_rect` in `src-tauri/src/lib.rs`: usable area (without taskbar) with 10 px margin, at most 1920 × 1200 logical pixels (about a 26-inch monitor), centred. This way the app does not fill the whole width on ultrawide monitors (49 inch, 32:9) |
| New app version notice | Command `app_update`: `GET https://api.github.com/repos/AndyQus/qubic-at-home/releases/latest` (unauthenticated, only published releases, no drafts/pre-releases), compares `tag_name` numerically with the own version (`is_newer`). The UI checks on start and then hourly and shows a link in the sidebar and *Download* in the Info tab on a newer version; both open the fixed address `…/releases/latest` (`open_release_page`). Nothing is downloaded or installed automatically. Requirement: the repository must be public, otherwise GitHub responds with 404 without authentication and no notice appears. GitHub allows 60 unauthenticated requests per hour and IP |

Deliberately **not**: "X % CPU time" via on/off cycling (temperature swings, hardware stress).

## Price data

- USD: `https://report.qubic.tools/v1/price/at?t=<unix>` (source: Qubic `/v1/latest-stats`), at most 1 request per minute → only the server queries.
- EUR: Conversion using the ECB daily reference rate.
- Cross-check: **not** CoinGecko – report.qubic.tools and CoinGecko have the same origin (Qubic's stats service draws from CoinGecko). An independent second source is yet to be chosen. If CoinGecko is used: only with the fixed identifier `qubic-network` (there are several other tokens called "QUBIC").
- Stored per payout: time (UTC), amount, EUR/USD rate, EUR/USD value, rate source, sender, transaction ID.

## Account, team and projects

- No registration; the Qubic address is only used for payouts. Never process a seed.
- Team and country are kept in a profile (table `participants`), secured by the locally generated device key. An additional device of the same address first uses that address's profile (`isOwner: false`). If it changes something, the server creates its own profile (`updateProfile` in `accounts.js`); the previous one stays unchanged, because the address is public and is never enough to change someone else's details. The app therefore only sends real changes (`profileChanges` in `app.js`). The transfer code brings devices of the same address back into one profile; the device where it was entered manages it, and a profile left without devices is deleted.
- The server stores no names of people: it ignores a name that apps up to 0.0.5 still send, and `migrate` in `db.js` deletes those entered earlier at startup. `GET /v1/leaderboard` without `by=team` only remains for these apps and returns identifiers such as `Anonym-ab12`.
- Teams: The server provides all existing teams under `GET /v1/teams`; app and website offer them for selection and display. Names with different capitalisation are mapped to the existing team on save. Participants without a team form the group "Anonymous" on the web page (separate field `anonymous`, evaluated only, never stored); the app does not show it.
- Total performance: `engine::rate_loop` (app and agent) sends the current performance of the device (`{its, computing, projects}`, cores and graphics card together, all recipients; `computing`: at least one miner is in state `working`) to `PUT /v1/me/rate` once a minute, signed. The server keeps only the latest value per device and publishes sums (total and per team) of reports no older than 5 minutes. Until its first reading a device reports 0 it/s but already counts as computing with `computing: true` (apps up to 0.0.5 do not send the field; for them a performance above 0 counts). A team's sum also appears when only one member is computing (`teamRates` in `stats.js`); as there are no names, it is only linked to the team name chosen by the members. "Computing now" (total and per project, `LIVE` in `stats.js`) relies on `busy_at`, the latest report as computing within 5 minutes, so the display does not flicker between two bursts of work from the pool. `projects` lists `{id, its, computing}` with its share for each supported project (`Settings::supported_projects`: chosen recipient, `alloc`, graphics card if switched on; also while paused, without "self" and the developer). The server replaces the device's rows in `device_projects` with it; `projectSupport` in `stats.js` counts from there. For apps up to 0.0.6, which do not send the field (`devices.reports_projects` = 0), the project from the registration applies with the entire performance. The table `rate_history` holds hourly averages across all devices for a later chart. Not verifiable, so never used for the leaderboard.
- Project list: address proof + approval by a reviewer; list signed with a key that is not on the server; app verifies the signature; address changes must be confirmed by the user.

## Security rules

1. Never request, store or transmit seeds. The optional qubic.li token stays on the machine: not in `settings.json`, not to the UI, not to other computers, not in the log, not as a launch parameter.
2. Only pool-confirmed work counts for the leaderboard and rewards.
3. No hidden mode; mining only with explicit consent.
4. Random numbers only from the system's secure random generator.
5. World map only with consent and only per country (ISO code, e.g. `DE`): no city, no coordinates; the server only outputs the count per country. Never counts for rewards. The server deletes any previous city data on start. Participants without a team and country appear in the app and on the web page only as a total, placed on the Maldives (`MV`) symbolically and labelled as such.

## Local testing

1. Start qli client on Windows with own address.
2. In the `server/` folder: `docker compose up -d --build` (Docker Desktop), then open <http://localhost:8080>. For invented sample numbers in the leaderboard set `POOL_ADAPTER=demo` in `server/.env`.
3. Public: image `andyqus/qubic-at-home` from Docker Hub at qubic-at-home.qubic.tools, with `server/docker-compose.hub.yml` (see [server/README.md](../server/README.md), "Publishing on Docker Hub").

Starting instance size (estimate): 2 vCPU, 4 GB RAM, 40 GB SSD, HTTPS, daily backup.

## Platforms

| Device | Status |
| --- | --- |
| Windows x64 | Planned |
| Linux x64/arm64 | Planned |
| iPhone, Android | Companion app without mining (store rules) – planned |
| Mac | Not planned |

## When Qubic changes the mining algorithm

Adapting to a new algorithm is the pool's job, not Qubic@home's. The qli client downloads the matching compute part (runner) from the pool for each epoch and launches it. Qubic@home therefore builds **no miner of its own** and ships no runner.

What still falls to Qubic@home:

| Task | When |
| --- | --- |
| Test once after each Qubic change whether app and client still work together | On each announced change |
| Ship a new client version if the pool requires one (not just a new runner) | Rarely |
| Adopt new configuration keys or requirements (RAM, drivers) in the app | As needed |
| Show in the app: "Qubic is currently transitioning, mining may pause briefly" | During a transition |
| Adapt the hardware check at installation to new minimum requirements | When requirements rise |

Rule: No own pool and no own runner in version 1. Otherwise adapting every algorithm change would fall to us.

## Multiple pools

The app is a nice UI over the official pool miners. Each pool gets its own **adapter**: it starts the pool's program with the right configuration, reads its output and queries statistics from the pool.

| Pool | Program | Account | For-a-project mode |
| --- | --- | --- | --- |
| qubic.li | `qli client` | Qubic address only, no login needed | Yes, project address as payout address |
| apool | `apoolminer` (GitHub apool-io) | Email registration and sub-account required | No, payout first to the apool account |
| Qubic-Solutions | `rqiner` | Qubic ID and label | To be verified |
| Jetski | `qubjetski` (GitHub jtskxx) | Wallet address and a unique worker name; the instructions mention no registration | To be verified |
| Singularity | Not known yet, the pool opens in mid-January according to its website | Accountless mode announced | To be verified |

Rules:

- **Version 1: qubic.li only.** No login, and projects can be supported directly. This fits "simplicity first".
- **Version 2: apool as an expert option** for people who already have an account there: enter sub-account, done.
- **Candidates: Jetski and Singularity** (as of 30 December 2026), because both fit "simplicity first" without an account. Order and version are open. To be clarified for Jetski: the miner's licence is proprietary and forbids redistribution, so the app would have to load it from the pool itself; no checksums or signatures and no statistics API are documented.
- More pools only if they have a statistics API and consent to integration. Each pool means its own updates and tests.
- Leaderboard across pools only with a comparable metric (e.g. confirmed solutions per epoch), never with pool-specific points.
- Some pool programs mine other coins additionally when idle (e.g. XMR, Quai, Aleo). The app disables this or shows it clearly.

## Linux without a screen

One core, multiple interfaces:

| Interface | For whom |
| --- | --- |
| Window with tray icon | Linux desktop, as on Windows |
| `qubic-at-home` on the console (`status`, `start`, `stop`, `setup`, …) | Servers and tinkerers (implemented) |
| Background service (systemd), installation from the app via SSH | Computers without a screen (implemented, see "My computers") |
| Management via the companion app or browser | Everyone, including remotely |
| Docker image (later) | Home servers |

Security: Browser management is only reachable from the own computer by default. Access from the home network only after pairing with a code. A new payout address must additionally be confirmed so nobody on the network can redirect rewards.

## Managing multiple computers ("My computers"): PCs on the network and rented servers

One app controls any number of additional computers. Two types (`kind` in `servers.json`):

- **`lan` – PC on the own network:** another Windows or Linux PC with the Qubic@home app. It is paired with a one-time code; its app then offers the same HTTPS interface as the server service, only reachable from the own network.
- **`ssh` – rented Linux server** (usually Ubuntu without a screen): the app sets it up via SSH (service `qubic-at-home-agent`).

Afterwards both types are identical: encrypted connection with a pinned certificate, signed commands, the same list, the same "Like this PC" checkbox.

### Architecture

```
Your PC: App ──(HTTPS, pinned certificate, signed requests)──> Server 1: qubic-at-home-agent (systemd) ──> qli client ──> Pool
              ├──────────────────────────────────────────────> PC on network: Qubic@home app (remote control on) ──> qli client ──> Pool
              ├── only when adding a server: SSH ─────────────> Server n
              └── only when pairing a PC: POST /v1/pair ──────> PC n
```

| Part | Location | Task |
| --- | --- | --- |
| Core | `app/core` | Settings, rules, miner, allocation, control cycle (`engine.rs`), remote log (`remote.rs`), code pairing (`pairing.rs`), remotely controllable computer (`host/`: HTTPS interface `server.rs`, owner `config.rs`, certificate `tls.rs`). Shared by app and service. |
| Service | `app/agent` | `qubic-at-home-agent`: statically linked Linux binary (x86_64, musl). Runs as a systemd service, computes autonomously, offers the HTTPS interface (`qubic_at_home_core::host`) and the console `qubic-at-home`. |
| Install script | `app/agent/install.sh` | Creates user, files, systemd service and console, pairs the app, optionally opens the firewall. Built into the app. |
| App | `app/src-tauri/src/ssh.rs`, `servers.rs`, `lib.rs` | Installation via SSH, code pairing (`lan_add`), list of computers (`servers.json`), remote control of this PC by others (`host_*`), commands for the UI. |

A rented server keeps computing even when the PC is off. A PC on the network is only controllable while it is on and its app is running (autostart is set when remote control is enabled). The controlling app is only a remote control and display.

### Pairing a PC on the own network (code pairing)

On the PC to be controlled (B), the user enables *My computers › Let another PC control this one* or chooses **Show pairing code** (also from onboarding: "Set up from another PC"). On the controlling PC (A) they enter the hostname or IP and the code under *+ Add computer › PC on my network*.

1. **B** starts the interface (`host_server::serve_on`) on `0.0.0.0:7451` with its own TLS certificate in the app folder (`tls-cert.der`, `tls-key.der`) and generates a code: 12 characters Crockford Base32 (60 bits, without I, L, O, U), displayed as `XXXX-XXXX-XXXX`, valid 10 minutes, in memory only.
2. **A** reads B's certificate without trusting it (`remote::peek_fingerprint`) and sends a request signed with its own `remote.key`: `POST /v1/pair` with `{ name, proof }`, `proof = HMAC-SHA256(code, "AH-PAIR-1/request\n" + key + "\n" + fingerprint)`. The code itself never travels over the network.
3. **B** verifies the signature (the sender possesses the key) and the proof with its **own** fingerprint. If both match, B writes the key into `agent.json` as owner, discards the code and replies with the counter-proof (`AH-PAIR-1/reply`).
4. **A** verifies the counter-proof (otherwise `bad_reply`: a different device is responding at that address), saves the computer with `kind: "lan"` and pinned fingerprint and sets it up like this PC (`setup_like_this_pc`). If B was not set up yet, B is done; B's UI notices and exits onboarding.

An attacker on the network who intercepts traffic would have a different certificate: the proof then does not match B's fingerprint, and they do not know the code. Failed attempts: 5 wrong proofs consume the code (`bad_code`, then `no_pairing`); additionally the interface's IP ban applies. Pairing with oneself is detected by A via its own fingerprint (`self_pair`). Re-pairing the same PC (same certificate or same address) replaces the entry; tick and name are kept.

Additionally on B: the interface only accepts connections from the own network (`host::is_local`: private IPv4 ranges, link-local, `fc00::/7`, `fe80::/10`, loopback). B keeps its own settings profile (e.g. "Only when idle"); the detail view on A additionally offers "Only when the PC is not in use" and enforces server values (always, no battery pause) only for `kind: "ssh"`. The Windows firewall asks on the first start of the interface; the UI asks to allow access for private networks.

App commands: `lan_add` (A), `host_status`, `host_set_enabled`, `host_pair_start`, `host_pair_stop`, `host_remove_owner` (B).

### Adding a server (installation via SSH)

1. User confirms that their provider allows mining, and enters name, IP, SSH port, user and password or path to SSH key (for non-root with key additionally the sudo password).
2. The app reads the SSH host key **without logging in** and shows its fingerprint (`SHA256:…`). A password is only sent after confirmation. If the key differs on the actual connection, the app aborts (`host_key_changed`).
3. Log in, check hardware (`x86_64`, AVX2, systemd, RAM, root/sudo).
4. Upload `qubic-at-home-agent` and `install.sh` to `~/.qubic-at-home-install`, run script as root (directly, `sudo -n` or `sudo -S` with password via standard input, never on the command line). The folder is then deleted and the SSH connection closed.
5. The script outputs the SHA-256 fingerprint of the TLS certificate. The app stores it. It came via the verified SSH channel, so no trust-on-first-use is needed.
6. The app checks the connection and sets up the server like this PC (recipient, allocation, developer core, graphics card, Qubic@home server).

Adding the same address again updates the service; certificate, pairing and settings are preserved.

What is created on the server:

| Path | Content |
| --- | --- |
| `/opt/qubic-at-home/qubic-at-home-agent` | Program |
| `/var/lib/qubic-at-home/` (0700, user `qubic-at-home`) | Settings, device key, TLS key (0600), `agent.json` (port, owner), `status.json`, miner |
| `/etc/systemd/system/qubic-at-home.service` | Service as user `qubic-at-home`, `NoNewPrivileges`, `ProtectSystem=full`, `ProtectHome`, `PrivateTmp` |
| `/usr/local/bin/qubic-at-home` | Console |

### Authentication and security

- **App key:** own Ed25519 key `remote.key` in the app folder (separate from the device key at the Qubic@home server, which changes on mode switch). Its public part is written as owner into `agent.json` during installation.
- **Every request is signed:** `AH-REMOTE-1\nMETHOD\nPATH\nTIME\nNONCE\nBODY`, headers `x-ah-key`, `x-ah-ts`, `x-ah-nonce`, `x-ah-sig`. Time at most ± 5 minutes, each nonce only once (replay protection). Unknown keys: `not_paired`.
- **TLS:** self-generated certificate of the service, the app compares the SHA-256 fingerprint (certificate pinning). Mismatch: `fingerprint_mismatch`, no connection. Crypto library: rustls with ring.
- **Ban:** 20 failed attempts from one IP within 10 minutes → 10 minutes banned. At most 32 simultaneous connections, requests up to 64 KiB.
- **No stored passwords:** SSH password, passphrase and sudo password live in memory only during installation; the UI clears the fields afterwards.
- **Seeds:** service and app reject seeds (interface, console, UI).
- **Inputs:** hostname, user and name are validated; arguments to the shell are quoted.
- **Unpairing:** in the app ("Remove from list", unregisters the PC on the server) or on the server with `qubic-at-home unpair --all` (takes effect immediately).
- Deliberately not: permanent control via SSH, control via the central Qubic@home server as an intermediary.

### Network and firewall

- Default port **7451/TCP**, for servers and PCs on the network. The service only listens on `127.0.0.1` until installation enables remote control (`qubic-at-home remote enable`).
- Configurable during installation: open the port in `ufw` for everyone (default), only for the IP of this PC (from `$SSH_CLIENT`), or change nothing. If `ufw` is not active, the script changes nothing.
- A provider firewall in the customer panel cannot be changed by the app; the UI warns if the server is not reachable after installation.

### Service interface

| Method | Path | Purpose |
| --- | --- | --- |
| `GET` | `/v1/status` | State, hardware, settings, version, `apiVersion`, hostname, `os` |
| `POST` | `/v1/enabled` | Computing on/off: `{ "enabled": bool }` |
| `PUT` | `/v1/settings` | Settings (same validation as in the app: address can only be added, more recipients valid, no seed) |
| `POST` | `/v1/setup` | Who to compute for: `{ mode, address, projectId, supportDev, serverUrl }` |
| `GET` | `/v1/log` | Last 100 lines of the miner log |
| `POST` | `/v1/miner/check` | Fetch miner directory immediately, install new qli version right away (older services reply "unknown path", the app then shows `agent_too_old`) |
| `POST` | `/v1/unpair` | Remove the requesting PC |
| `POST` | `/v1/pair` | Code pairing: `{ name, proof }`, signed with the key to be registered, but without owner check. Only while a code is being shown (`no_pairing`, `bad_code`). Response `{ paired, proof, hostname, apiVersion }`. Since 0.1.4; the Linux service shows no code and always replies `no_pairing`. |

`apiVersion` (currently 1) only increases on incompatible changes; the app then shows "Add server again" (which updates it).

### Console on the server

`qubic-at-home status | start | stop | threads <N> | setup --address <ID> | setup --project <ID> [--no-dev] | owners | unpair --all | remote enable [--port N] | remote disable | fingerprint | version`

The console writes to the same files as the service; the service re-reads changes every 5 seconds.

### Multiple computers in the app

| Area | Implementation |
| --- | --- |
| "My computers" | This PC and all additional computers: address with type (*Network* or *Server*), state, cores, performance, recipient. Polled every 15 seconds while the view is open. Below that, the "Let another PC control this one" card for this PC. |
| Overview | Number of computers, of those computing, total performance and cores |
| Per computer | Pause/Resume, cores, Always/Schedule (for `lan` also idle), developer cores (with confirmation like on the PC), "Set up like this PC", name, name at the pool (`device.alias`), log, remove |
| For all | "Apply schedule to all computers" (schedule and developer core; cores stay per computer; servers get "always" instead of idle) |
| Sync "Recipients" | Per computer `followPc` in `servers.json` (tick "Like this PC", only stored in the app; command `server_follow_pc`). New computers: on; after reinstallation the previous value is kept. Older lists without the value pick up the former setting `sync_servers` once on start (`servers::migrate`), which is otherwise no longer evaluated. After saving the UI calls `servers_sync`, which only runs `setup_like_this_pc` for computers with `followPc`; a newly set tick aligns immediately. A reachable computer with `followPc` that still differs is caught up once per state on the next poll (home page or "My computers"). |
| Differences | `server_status` additionally delivers `differs` from `settings::recipient_diff(PC, server)`: `not_setup`, `recipient`, `split`, `developer`, `server`. The list then shows "≠ This PC" (yellow with `followPc`, otherwise grey, because intentional), the detail view shows the items. Cores and schedule do not count. |
| "Set up like this PC" | `setup_like_this_pc`: `POST /v1/setup` only on `settings::needs_registration` (server not set up, different mode or recipient, different Qubic@home server, different own address), because that generates a new device key on the server. Otherwise only `PUT /v1/settings` with `alloc`, `dev_cores`, `dev_manual`, `dev_ask`, `gpu_target` (plus `shares`/`support_dev` for older services) and missing own address, and only on difference. If the server has fewer free cores, it trims additional recipients from the end (no error). |
| "Continuous operation" profile | Default settings on servers: always compute, all cores minus one, no idle/battery/load detection |
| Counting at the server | Each computer is its own device with its own `alias` (name at the pool), grouped by profile: by default that of the Qubic address, see *Account, team and projects*. This way all compute for the same public ID and remain distinguishable at the pool. |
| Payouts | Per address, not per computer. Computers computing for this PC's address are covered. Own addresses only on other computers are not logged here. |

### Limits of version 1

- x86_64 only (the qli client needs AVX2), Linux with systemd only (Ubuntu, Debian and relatives).
- Servers behind a home router without port forwarding are not reachable (would need a relay with end-to-end signing later). PCs on the network only on the same network (no access from outside).
- PCs on the network: IPv4 only (the interface listens on `0.0.0.0`); if the IP address changes, use the hostname or re-pair.
- No automatic update of the service; "Add server" with the same address updates it.

### Tests

| Test | Command |
| --- | --- |
| Core (log, replay protection, re-fetch, pairing code) and interface incl. TLS pinning, owner check and code pairing over a real connection (`host::server::tests`) | `cd app/core && cargo test` |
| Service (builds against the core) | `cd app/agent && cargo test` |
| App (SSH inputs, hardware check, list) | `cd app/src-tauri && cargo test` |
| Full flow against a real server | `AH_IT_SSH_HOST=… AH_IT_SSH_USER=… AH_IT_SSH_PASSWORD=… AH_AGENT_BINARY=… [AH_IT_API=http://…:8080] cargo test install_on_real_server -- --ignored` |

A container with Ubuntu 24.04, systemd and SSH (`--privileged --cgroupns=host`) is suitable for the last test. Checked: wrong host key and wrong password are rejected, installation via sudo with password, connection with pinned certificate, remote setup (seed rejected), reinstallation keeps certificate and pairing.

## Displaying the network task (BPP-9000 and later tasks)

- The server reads `report.qubic.tools/v1/mining` and `/v1/btc` every 60 s and delivers under `GET /v1/task` a simple form:
  `type`, `title {de,en}`, `explain {de,en}`, `epoch`, `network {solutions, perMinute}`, `highlights [{key, label {de,en}, value, hint {de,en}}]` (`hint` = explanation behind the ⓘ of the tile; if absent, the app uses its own text `tip.<key>`, otherwise no ⓘ), `colonyCall {running, next}` (direction `up`/`down`, hour start as Unix time).
- Comparison in the app: `network.solutions` (= `colony.solution_count`, accepted networks of the epoch in the whole network) next to `status.epoch_tally.solutions`; `network.perMinute` (= `colony.delta_per_min`) × 60 next to the own average `solutions / (seconds / 3600)`, only from 3600 s of computing time. Rules against inconsistencies: Both columns always refer to the same epoch. If the network's epoch is unknown (shortly after start), the app shows "–". If the own counter is older than the network's epoch, the app shows 0 (nothing found in the new epoch yet). If it is newer, network figures are not shown until the next poll. Highlights with `key` `solutions` and `per_minute` are already in the comparison and are not shown twice. The comparison only applies to this PC, not to "My computers".
- The app only displays these fields. Texts and values come from the server, so a new network task **requires no app update**: only extend `server/src/tasks.js`.
- Unknown tasks are shown neutrally ("Current network task"), the app does not crash.
- The tile is information only. The miner itself is not controlled by it; algorithm changes are still handled by the pool (qubic.li).

## Neurons animation

`app/ui/neural.js` draws the animation on the home page (right of the log) and on the *Neurons* page. No library, Canvas 2D, the CSP stays unchanged. Appearance and concept after [ann-visualizer](https://github.com/computor-tools/ann-visualizer) by Christos Dukakis (2022), who drew the real network of Qiner.exe at the time; independently implemented, no code taken (the repository has no licence). The attribution appears in the header of `neural.js`, behind the ⓘ and as a link next to the page heading; the link opens via the command `open_credit_page` a fixed built-in address (`CREDIT_URL` in `src-tauri/src/lib.rs`), the UI can open no arbitrary addresses, like `open_project_page`.

- **Like the original:** 10,000 neurons, the first 55 are inputs, up to 3 inputs per neuron. Grid: one output on the right, column height growing by 3 to the left until 20 % of neurons are distributed, then equal, then shrinking by 1 from 50 %. Colours (tokens `--viz-*` in `style.css`): background `#111`, grid and connections `#444`, live neurons red, mouse yellow (predecessors), purple (successors), white (neuron). Newly live neurons pulse (alpha up and down).
- **Not the real network.** The qli client does not expose the structure. The network is built randomly: 10 % of inputs empty, 65 % of connections to nearby neurons (`i·(1−r³)`), the rest evenly to the left. In the finished network about 3,000 neurons depend on the output on average, over 80 % in the left third, as in the original image; with only even connections there would be a few hundred. `NO_LINK` and `LOCAL` need to be re-measured after changes.
- **Process:** The network grows from left to right; build time from the sum of performance of all running computers (`buildMs`: 1,000 it/s ≈ 3 min, 8,000 ≈ 1 min, 250 ≈ 6 min, between 1 and 10 min; deliberately slow like MyLedger, 100 s per network there). Live during build: the neurons the three newest depend on; in the finished network: those the output depends on (breadth-first search, refreshed every second). Finished: show fully for 2 s, then fade out over 8 s (layer opacity, `fade()`), then new network. "Dimmed" (no computer computing) is therefore a darkening (`filter: brightness`), not opacity. Christos had no build (he fetched the finished network from the miner every 2.5 s); the left-to-right movement comes from the MyLedger version.
- **Multiple computers:** `NeuralViz.update(list)` with all computers (this PC first; `neuralMachines()` in `app.js` from `state.status` and `srvStatus`). Each new neuron belongs to a computer, randomly weighted by performance, and is drawn in its colour (`--viz-c1` … `--viz-c8`, repeated from the 9th). When `sols[0]` rises for a computer (otherwise `epoch_tally.solutions`), all live neurons light up as a wave in its colour; when `sols[2]` rises, purple. The build is not changed by this, the network always travels all the way to the right (earlier it would finish immediately on a solution; since computers find solutions more often than a network takes to build, it never reached the right). When a counter drops (restart, new epoch), it is only noted as new. Other computers are polled every 15 s on the *Neurons* page and the home page (`loadFleet`).
- **Levels** (`NeuralViz.setMode`, buttons on the *Neurons* page, stored in `localStorage` under `ah.vizMode`): `live` 24 fps, red refreshed every second, pulsing; `calm` 8 fps, red every 3 s, no pulsing during build (solutions yes); `still` finished network without loop (also with `prefers-reduced-motion`). Switching from still image starts a new network.
- **Small canvas** (`compact`, home page): grid and live neurons as single pixels instead of circles, thinner lines, smaller and weaker glow dots, half as many – otherwise the dense grid blurs.
- **Efficient:** Grid with grey connections (only grows around newly built neurons) and live neurons are on separate layers (`.viz-layer`) under the canvas; each frame only the pulsing is drawn (pre-rendered glow dots, at most 120 new per second), at most 24 fps. The loop stops when no computer is computing and nothing is pulsing any more, when no canvas is visible (`ResizeObserver` reports size 0) or the window is minimised (`visibilitychange`). With `prefers-reduced-motion` only the finished network. Measured in the browser preview (Chromium with hardware acceleration, 1280 × 900, 1,000 it/s), *Neurons* page: Lively 1.8 % of a core, Economy 1.0 %, Still image 0.2 %; briefly more during a solution wave. The home page uses about 7 % even on still image: this comes from the scrolling log, not the animation. Without hardware acceleration roughly two to three times as much; other page or pause below 0.1 %.
- Planned for later: the same animation with core data as a screensaver.

## Brain animation

`app/ui/brain.js` (`window.BrainViz`), interface like `NeuralViz`. A visual metaphor driven by performance; Canvas 2D without a library.

- **Selection:** *Settings › Info › Animation*, buttons `button[data-vizstyle]` (`neural` or `brain`, default), stored in `localStorage` under `ah.vizStyle`, applies immediately. `setVizStyle()` in `app.js` sets `data-vizstyle` on `<html>`; CSS hides the other canvas and its layers (`.viz-neural` and `.viz-layer` resp. `.viz-brain`). The hidden animation has size 0 and stops its loop. Menu item, heading and ⓘ change the i18n key (`VIZ_KEYS`), the Christos Dukakis attribution only appears with *Neurons*. The view name stays `neural` internally. A stored unknown value (e.g. the removed `stream`) falls back to `neural`. Both receive the same computer list on each `renderNeural()`.
- **Image:** View inside a brain across the whole canvas (unit space 1.6 × 1, stretched to the canvas), built once on load with a fixed seed (about 0.1 s). 9 nerve pathways: Catmull-Rom curves across the image, start and end outside, sampled every 0.03, neurons connected in sequence. Between them neurons with minimum distance 0.036 (grid), each connected to the 3 nearest, 5 % long-distance (0.15–0.4). Each neuron has a depth (size 2.2–7.2 px and glass-sphere brightness). Base layer (`.viz-brain-base`): black (`--viz-bg` as with neurons), 7 barely visible red nebulas (2.5 %), mesh in `--viz-brain` (red like Christos, dampened) at 16 % opacity, nerve pathways 32 %, spheres as a pre-rendered sprite in muted red (light from top left, opacity 25–70 % by depth). The flashes above glow brightly in the computer's colour.
- **Flashes:** jagged with 5 to 12 kinks by length, flicker each frame (40 % re-randomised), 45 % with a branch. Three strokes per group: glow in the computer's colour (10 px, 25 %), outline (2.4 px, 70 %), core in the same colour brightened 35 % towards white (1 px, `core()`). Colours per computer as with neurons (`--viz-c1` … `--viz-c8`, this PC red `#FF0000`); `BrainViz.color(i)` and `vizColor()` in `app.js` deliver the same. Glow dots: pre-rendered star (brightened core, coloured glow, fine rays).
- **Nerve pathways:** A flash on a pathway continues with 93 % probability (up to 60 steps, faster than the mesh); branches into the mesh less often. Share of impulses starting on a pathway: `0.08 + 0.3·a` (more performance, more long flashes). Glow dots on pathways only at every third neuron.
- **Activity:** Performance of all running computers `R` (smoothed, 1.5 s) → `a = clamp((log10 R − 1) / 4, 0.05, 1)`; impulses per second `0.8 + 25·a^1.5` (250 it/s ≈ 6, 1,000 ≈ 9.6, 10,000 ≈ 17, 100,000 ≈ 26). A firing neuron sends a flash to each neighbour with probability `0.28 + 0.4·a` (travel time `80 ms + distance·2200`), the target fires on arrival; depth at most `2 + 3a`, rest time per neuron 350 ms. Colour per impulse: computer randomly weighted by performance.
- **Solutions** (detection as with neurons): wave from a random neuron, glow dots and flashes (all pathways, 22 % of mesh) delayed by distance (1.8 s across the whole image), gold (`--viz-sol`); rejected purple and weaker. Only when a canvas is visible.
- **Efficient:** space, mesh and spheres are pre-drawn on a separate layer (dimmed via `opacity`); each frame only flashes and glow dots. Flashes are collected in a `Path2D` per colour and one of 3 brightness levels (three strokes per group instead of per flash). At most 260 flashes simultaneously (`calm`: 120, half the impulses, 8 fps); `live` 20 fps; `still` and `prefers-reduced-motion` only the resting image. When nothing is active, the small canvas is not redrawn. Glow dots are most expensive (measured: about 3 percentage points less without them), therefore small and sparse on pathways. Measured in the browser preview (Chromium headless without hardware acceleration, 1280 × 900, main thread, 5 runs alternating, computer loaded alongside): Brain *Lively* at best 3.4 %, median 4.7 % of a core; Neurons in the same run 2.8 % / 3.4 %; *Economy* about 2–3 %, *Still image* 0.1 %. With hardware acceleration noticeably less.

## Refreshing the server web page

- `load` in `server/public/index.html` queries six endpoints every 15 seconds (about 3 KB in total), only while the page is visible, and immediately on return. It only redraws when values have changed; if a query fails, its last result stays on screen.
- `/health` returns `page`, a checksum of `index.html`, `worldmap.js` and `guide.js`. If it changes, an open page reloads itself, even with the same version number. The tab is part of the address, and the selected language is carried over once via `sessionStorage`.
- Polling instead of an open connection (SSE, WebSocket): the apps only report once a minute anyway, and the server does not have to keep connections open.
- The app refreshes the world map and teams every 30 seconds while the view is open.

## Guide on the server web page

The last tab of the server web page (`#anleitung`, also `#guide`) explains download, installation, first start and usage for non-technical users.

- Content and texts (English and German): `server/public/guide.js`. The page calls `window.renderGuide(panel, lang)` only when the tab is opened and when the language changes.
- Download buttons: `guide.js` queries `api.github.com/repos/AndyQus/qubic-at-home/releases/latest` in the browser (cached for 10 minutes in `sessionStorage`) and links `…setup.exe`, `.deb` and `.AppImage` directly. If there is no public release (e.g. while the repo is private), the buttons point to the release page with the note "download available soon".
- Images and GIFs: `server/public/guide/<de|en>/`, generated with `tools/guide-media/capture.py` from the app preview (`app/preview`). The script hides the preview's notice bar and draws a visible click marker in the GIFs. Requirements: local server on port 8080, `node app/preview/serve.mjs`, Python with Playwright, ffmpeg. Regenerate after UI changes and republish the server image.
- The SmartScreen warning is a schematic illustration in HTML/CSS, not a screenshot.
- The server serves only `/guide.js` and images named `[a-z0-9-]+.png|gif` from these two folders (list read at startup, cached for 1 day).

## World map

App and server website draw the same map from one file: `app/ui/worldmap.js` and `server/public/worldmap.js` are identical. Both are generated by `tools/worldmap/build.mjs` and not edited by hand. The file contains a finished SVG path per country (ISO-3166 code, "Natural Earth" projection, without Antarctica), points for microstates without their own area and the drawing function `drawWorldMap` (source: `tools/worldmap/render.js`).

- No library or map service at runtime: the map works offline, the app's strict CSP stays unchanged, and no third party sees who opens the map.
- Data source: Natural Earth, Admin 0 Countries 1:110 million, version 5.1.2, public domain ("Made with Natural Earth"). Borders follow the actual course (de facto). Areas without an ISO code (Northern Cyprus, Somaliland) are drawn as a shape without a code and are never coloured.
- Who counts: all registered participants with consent and a country (`registered`), regardless of the pool, plus `anonymous` as a total. Apps up to 0.0.6 show `countries` instead: only those who delivered confirmed solutions in the last 24 hours (`MAP_HOURS`), so it stays empty while the pool delivers nothing.
- Colouring: countries with participants green, opacity logarithmically by count (35–100 %). Tooltip with country name (`Intl.DisplayNames`) and count.
- Regenerating (e.g. for a new Natural Earth version or new microstates in `app/ui/countries.js`): in `tools/worldmap` once `npm install`, then `npm run build`. d3-geo is only needed there.

## Signed files

Project list and miner directory use the format `{ "payload": "<JSON as text>", "signature": "<base64 Ed25519>" }`.
Both files are created and signed by `npm run setup` (server folder); the public key reaches the app via `app/signing-pubkey.txt`, no GitHub secret is needed. Signing individually is still possible with `node scripts/sign.js <key.json> <input.json> <output.json>`. `scripts/projects-sign.js` is obsolete and can be deleted.

## Price source

report.qubic.tools reads the price from Qubic `/v1/latest-stats`, which comes from CoinGecko. CoinGecko is therefore **not** an independent cross-check; a second source is still open.

## Core allocation and developer core

- One qli client always computes for exactly one address. Therefore **one separate client per recipient runs with a fixed core count**, all simultaneously (`core/src/split.rs`, `engine.rs`). Reason: after every restart a client queues up with the qubic.li compute cluster and often gets work again only after minutes to over an hour (measured in logs from 2026-12-21/22). The earlier time-rotation (one client, switching address at most hourly, `rotation.json`) has been removed. Measured 2026-12-22: a second client with 1 core next to the running one got work after about 9 minutes, so small clients are served.
- Settings (`settings_version` 4): `alloc` = up to 2 more recipients `{target, cores}` (`"self"` or project ID, ≥ 1 core each, not the chosen recipient, none twice). The chosen recipient (`Settings::primary`) gets the rest. `dev_cores` = cores for the developer, `dev_manual` = set by the user themselves (including 0), `dev_ask` = automatic developer core was removed, ask again next time with ≥ 6 cores. `gpu_target` = recipient for the graphics card (`None` = chosen recipient).
- Distribution (`split::allocate`): developer first (at most all cores), then additional recipients in order (if not enough, trimmed from the end, `fit_alloc`), the rest to the chosen recipient. Recipients with 0 cores get no client. A recipient without a known address (project no longer in the signed list) gives its cores to the chosen recipient.
- Developer rule (`Settings::dev_rule`, `DEV_AUTO_MIN_THREADS` = 6): by default 1 core from 6 released cores on. Below 6 and not manually set: `dev_cores` = 0, `dev_ask` = true. `Settings::dev_question()` (≥ 6 cores, `dev_ask`, not manually set, 0 cores) → the UI asks on save (modal `dev-modal`); *Yes* sets 1 core, both answers clear `dev_ask`. Manually set values (`dev_manual`) always stay and do not trigger a question. Console: `qubic-at-home dev <N>`. The old tick (`support_dev`, onboarding, `/v1/setup`) is translated via `engine::set_support_dev`: on = default rule, off = 0 and `dev_manual`. Address from the entry `"developer": true` of the signed project list (`npm run setup` creates it, ID `entwickler`).
- Slots (`engine::assign_slots`, `split::MAX_CPU_SLOTS` = 4): each recipient keeps its slot as long as it gets cores. If only another recipient changes, its client does not restart. The chosen recipient prefers slot 0. Slot 0 reports at the pool with the computer name (`device.alias`), slot N with `alias-(N+1)`, the graphics card with `alias-gpu`.
- Folder: The qli client creates its compute process `qli-worker-…` and a lock file `workerConfig-….lock` at runtime **in its own folder** (observed with 3.14.1.0). Two CPU clients in the same folder would overwrite each other's files. Slot 0 and the graphics card therefore run from `miner/<version>/`, slot N from `miner/<version>/slotN/` with hard-linked (otherwise copied) version files (`miner::slot_exe`). The installation search skips `slot*`. When deleting old versions the sub-folders go with them.
- Log: at the end of each line `| <part>·<recipient>`, e.g. `| CPU·YOU`, `| CPU·CORE` (fixed code `short` from the signed project list, 1–5 uppercase letters/digits, `split::project_short`; if it is missing, invalid, reserved (`ICH`, `YOU`, `ENT`, `DEV`) or already taken, the first 5 chars of the project name, `split::short_name`, same prefix → `SOLA2`), `| CPU·DEV`, `| GPU·SOLAR`. Messages without a specific miner (e.g. new version released) have no abbreviation. Own messages follow the app's language (`Miner::set_english`), the qli client's lines stay as it writes them.
- Status: `status.parts` = per running client `{target, gpu, threads, rate, state, waiting_seconds}` with `state` `working` / `waiting` / `waiting_long` / `no_gateway` / `no_worker`. `threads`, `cpu_rate` and `sols` are the sums of all CPU clients; `rate` and `cpu_rate` are `null` as long as there is no reading. `status.reason` is `running` as soon as one client is computing, otherwise `waiting_pool` (or `waiting_pool_long` after 30 minutes without work) if one is waiting.
- Older settings (up to version 3, percentages): `Settings::migrate` translates `shares` into cores (`split::from_legacy`; the chosen recipient keeps at least 1 core) and `support_dev` into the developer rule. For older app versions on other computers, `sanitize` continues to write `shares` (percentages, `split::legacy_shares`) and `support_dev`. Read settings of a computer are translated the same way before comparison.
- Tests: `cargo test split`, `cargo test settings`, `cargo test engine`.
- Addresses only come from the signed list or from the user themselves ("For me"). Without a verified list the app computes as before for the recipient registered at the server.
