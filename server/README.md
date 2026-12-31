**English** · [Deutsch](README.de.md)

# Qubic@home – Server

A single container with no external dependencies (Node.js 22 only). Only Docker is required on the host; the Linux packages needed to build the app (WebKit, etc.) are not needed by the server. It provides leaderboard, world map, project list, network data, and exchange rates to the apps.

## Starting (locally with Docker Desktop)

```
cd server
docker compose up -d --build
```

Then open in your browser: <http://localhost:8080>

Stop: `docker compose down` · View logs: `docker compose logs -f`

By default the server uses the pool adapter `qubicli`: the leaderboard and map only show solutions confirmed by the pool. qubic.li does not provide them per device yet, so a note is shown instead of numbers. For testing, `POOL_ADAPTER=demo` generates invented numbers, labelled "Demo". Network and price data are always real.

## Publishing on Docker Hub (qubic-at-home.qubic.tools)

Only the server goes to Docker Hub, as `andyqus/qubic-at-home`. The public instance runs at <https://qubic-at-home.qubic.tools> on a Qubic core team server, the same way as report.qubic.tools.

**Build and publish** (in the `server` folder, on the developer PC):
```powershell
npm run setup -- --ohne-docker     # only when projects or the miner version have changed
.\publish-dockerhub.ps1            # build and check locally, nothing is uploaded
docker login                       # once
.\publish-dockerhub.ps1 -Push      # upload as :<version> and :latest
```
The script builds for `linux/amd64`, starts a test container without any settings, and only reports success if `/health` answers and the signed project list is loaded.

**What the image contains:** server, web page, the signed project list, the miner directory, and the public key that checks them (`config/signing-pubkey.txt`). It therefore needs **no `.env` and no secrets**; the private signing key never leaves the signing machine. Every change to the project list or the miner version needs a new image.

**Operation on the host** (for the core team):
- Compose file: [docker-compose.hub.yml](docker-compose.hub.yml). Image `andyqus/qubic-at-home:latest`, port `8080` (only on `127.0.0.1`, for the reverse proxy), data in `/root/qubic-at-home/data:/data`.
- The container starts as root only long enough to take ownership of `/data`, then runs as user `node` (UID 1000). The data folder may therefore belong to root on the host.
- HTTPS via reverse proxy, e.g. Caddy:
  ```caddyfile
  qubic-at-home.qubic.tools {
      encode gzip
      reverse_proxy localhost:8080
  }
  ```
- Behind the proxy the rate limit counts the address the proxy appends to `X-Forwarded-For` (only for connections from a private network, i.e. from the proxy itself). `TRUST_PROXY=off` turns this off.
- Health check: `https://qubic-at-home.qubic.tools/health`. Update: `docker compose -f docker-compose.hub.yml pull && docker compose -f docker-compose.hub.yml up -d`.
- Back up `/root/qubic-at-home/data` (SQLite database with devices, profiles, and leaderboard).
- Outgoing access needed: `rpc.qubic.org`, `report.qubic.tools`, `www.ecb.europa.eu`, `api.github.com` and `raw.githubusercontent.com` (qli releases).

The apps use `https://qubic-at-home.qubic.tools` by default (built in; `AH_SERVER_URL` at build time only for a different server).

## Settings

Copy `.env.example` to `.env` and adjust. Important:

| Variable | Meaning |
| --- | --- |
| `POOL_ADAPTER` | `qubicli` (default): confirmed solutions only; until qubic.li provides an interface the API reports `waiting: true`, and work left over from demo mode is deleted at startup. `demo`: invented numbers, for testing only |
| `PROJECTS_PUBLIC_KEY` | Public key for the project list. If empty, it is read from `config/signing-pubkey.txt` (in the image: `/config/signing-pubkey.txt`) |
| `TRUST_PROXY` | `auto` (default): behind a reverse proxy, the rate limit uses the address from `X-Forwarded-For`, but only for connections from a private network. `off`: always the connection address |
| `MAP_HOURS` | World-map time window in hours (default 24): anyone who delivered confirmed work in that window counts for their country |
| `POLL_SECONDS` | Polling interval, minimum 60 (request from report.qubic.tools) |
| `MINER_AUTO` | `on` (default): pass new qli versions straight from GitHub to the apps, see below. `off`: apps only load the signed release |

## Project list

The list of projects people can mine for, and the miner directory (which qli client versions the apps may load, with SHA-256), are signed on the signing machine, not on the server. This way, someone who takes over the server cannot swap in a different address.

```
npm run setup
```

The script generates the key (outside the project, in `~/.qubic-at-home/`), fetches the latest qli client version with checksums from GitHub, signs the miner directory and the project list (`projekte.json`), writes the public key into `.env` and `app/signing-pubkey.txt`, and starts the server with Docker. The app only loads the miner when both the signature and the SHA-256 match. On the first run `npm run setup` creates two entries: `entwickler` (developer and operator of Qubic@home, `"developer": true`) and `core-dev` (Qubic Core developers, address initially empty). Entries with an empty address are skipped with a note, not signed, and do not appear in the app.

### New qli versions (automatic)

The server checks GitHub (`qubic-li/client`) every hour for a new qli version, every 10 minutes from 08:00 UTC on Wednesdays and every 2 minutes between 11:50 and 13:00 UTC (epoch change at 12:00 UTC; mandatory versions usually arrive just before or a few hours after). The apps ask the server at the same rhythm.

With `MINER_AUTO=on` (default) the server passes a newer version on to the apps **without manual release**: `GET /v1/miner` then carries, next to the signed directory, a `latest` field with the version, the download addresses and the SHA-256 checksums that GitHub itself publishes for each file (`digest`). The server does not sign it and holds no key. The app only accepts `latest` if

- it is newer than the signed version (never a downgrade), and
- every address is exactly `https://github.com/qubic-li/client/releases/download/v<version>/<file name>` and the checksum is 64 hex characters.

So even a compromised Qubic@home server can only point to genuine qli releases, never to a foreign file. What remains is trust in qubic.li's GitHub account, the same trust as with the qli client's own self-update. If GitHub provides no checksum for a file, nothing happens automatically and the version must be released by hand as below. The server log shows `[miner] Neue qli-Version 3.15.0.0 (PFLICHT-UPDATE) bei GitHub. Die Apps übernehmen sie automatisch …`.

"Mandatory update" means: qli writes "MANDATORY" in the release text or in `Releasenotes.md`.

### Releasing a qli version by hand (signed)

Needed with `MINER_AUTO=off`, when GitHub provides no checksums, or to pin a version as the signed baseline. The server then reports a new version only: in its log, on its web page ("not approved yet"), in the app under *Settings › Info* and via `GET /v1/miner/status`.

Release (on the machine with the signing key, in the `server` folder):

```powershell
npm run miner:release              # verify, sign, write config/miner.json
.\publish-dockerhub.ps1 -Push       # then publish the server image with the new release (public server)
```

The script shows the version, mandatory flag, and release notes; it takes the SHA-256 of the Windows and Linux files from GitHub (if not found there it downloads and computes them itself) and signs. If the version is already released it does nothing (`--erneut` forces re-signing). It rejects a version older than the currently released one. With `docker-compose.yml` (folder `./config` mounted) the server reloads the file within a minute without a restart.

Afterwards all apps and agent services pick up the new version automatically: they fetch the miner directory every hour (Wednesdays from 08:00 UTC every 10 minutes, 11:50–13:00 UTC every 2 minutes) or immediately via *Check now*, download the new version while the old one is still running, verify the SHA-256, and restart the miner once. Switching mid-epoch is harmless.

## API (for the apps)

| Method and path | Content |
| --- | --- |
| `GET /health` | Is the server running? Which version (`version`), which build of the web page (`page`), which pool adapter? |
| `GET /v1/network` | Epoch, tick, active addresses, tick quality (Qubic RPC) |
| `GET /v1/price` | Current price in USD and EUR with sources |
| `GET /v1/price/at?t=<unix>` | Price at a point in time (for payouts) |
| `GET /v1/task` | Current network task (e.g. Bitcoin direction) with explanation in DE/EN, colony hint, `epoch` and `network {solutions, perMinute}` (whole network, for comparison with one's own PC). `highlights` carry a `key` |
| `GET /v1/leaderboard?by=person\|team&epoch=<n>` | Leaderboard from pool-confirmed work. `person` only remains for app versions up to 0.0.5, without names (`Anonym-ab12`) |
| `GET /v1/teams` | All existing teams: `teams: [{name, members, solutions, its}]` (members, confirmed solutions this epoch, reported performance in it/s; `null` without reports). The app offers them for selection; the web page shows them in the *Teams* tab. On `PUT /v1/me` the server adopts the capitalisation of an existing team (case-insensitive). `anonymous: {name, members, solutions, its}`: everyone without a team, evaluated only, kept separate from the real teams; the name `Anonymous` cannot be used as a team |
| `GET /v1/map` | `activeParticipants`: currently active participants (confirmed work in the current epoch within `ACTIVE_MINUTES`). `countries: [{country, count}]`: participants per country with confirmed work in the last `mapHours` hours (`MAP_HOURS`, default 24), only with consent; shown by apps up to 0.0.6. `registered: [{country, count}]`: all registered participants per country, only with consent, regardless of confirmed work; shown in the app and on the web page in the *World map* tab. `registeredDevices`: all registrations ever made (devices are never signed off, and changing the recipient registers the device again). `connectedDevices`: devices whose app sent a signed request within `ACTIVE_MINUTES` (it does so about once a minute); this means the app is running, not that it is computing, and the headless agent is included from the version that reports its performance. `computingDevices`: devices that reported themselves as computing in the last 5 minutes (`computing` in `PUT /v1/me/rate`; for apps up to 0.0.5 a performance above 0), independent of the pool (`null` if only apps are connected that do not report performance). `reportedRate: {its, devices}`: sum of the performance reported in the last 5 minutes and the number of devices behind it (`its` is `null` without reports). `anonymous: {country: "MV", count}`: participants without a team and without a country, including those without confirmed work; the web page places them on the Maldives symbolically |
| `GET /v1/projects` | Signed project list (`payload` + `signature`) |
| `GET /v1/projects/overview` | Projects for the web page: without the developer entry; per project name, description (de/en), public Qubic ID (`address`), website, and `supporters {devices, connected, computing, its}` (devices supporting this project / of those connected / of those computing for the project right now / sum of their performance shares for the project; apps up to 0.0.6: only devices in "For a project" mode, with their entire performance; same meaning as `connectedDevices`, `computingDevices` and `reportedRate.its` in `/v1/map`, so without confirmed solutions); projects without an address carry `pending: true` |
| `GET /v1/miner` | Signed miner directory: allowed qli client version with SHA-256, `mandatory` (mandatory update according to qli, optional). With `MINER_AUTO=on` and a newer version at GitHub additionally `latest {version, mandatory, files}` (unsigned, origin checked by the app) |
| `GET /v1/miner/status` | For display only, not signed: `approved {version, mandatory, auto}` (version the apps load; `auto` = taken over from GitHub), `latest {version, publishedAt, url, mandatory, notes, checkedAt}` (latest at GitHub), `updatePending` (newer version not yet released) |
| `POST /v1/devices/register` | Register a device (`publicKey`, `mode`, `address` or `projectId`) |
| `GET /v1/me`, `PUT /v1/me` | Read or update own profile (team, country), signed. A `name` that is sent is ignored. `isOwner: false`: the device still uses the profile of another device with the same address; if it changes something, it gets its own and the other one stays unchanged. World map: `showOnMap` and `country` (two uppercase letters); cities and coordinates are not accepted. |
| `PUT /v1/me/rate` | Report the current performance of the device (signed): `{its, computing, projects}`; `its` 0 to 1,000,000, `computing` (optional, `true`/`false`): a miner is computing even if there is no reading yet; if missing, `its` above 0 counts. `projects` (optional, at most 8): `[{id, its, computing}]`, all supported projects with their share, even while the device is paused; replaces the previous list; if missing, the project from the registration applies. Only the latest value is kept. Reported by the app itself and therefore not verifiable: for display only, never for the leaderboard |
| `POST /v1/me/transfer-code`, `POST /v1/me/claim` | Bring devices of the same address into one profile (signed): code from the device that manages the profile; afterwards the device where it was entered manages it |

Signed requests carry the headers `x-device-id`, `x-timestamp`, and `x-signature`. Signed over `METHOD\nPATH\nTIMESTAMP\nBODY` with the device's Ed25519 key. The timestamp must be current and always increasing.

## Security

- Seeds are detected and rejected, never stored.
- Only pool-confirmed work counts; the app cannot self-report.
- World map: country-level only, aggregated; no cities, no coordinates. Participants without a team and country appear only as a total, symbolically at the Maldives.
- The web page serves only a fixed list of files (`/`, `/index.html`, `/worldmap.js`, `/guide.js`) and the guide images (`/guide/<de|en>/<name>.png|gif`, read once at startup, only lowercase letters, digits and hyphens in the name), no arbitrary paths from `public/`.
- At most 30 write requests per minute per IP; requests at most 10 KB.

## Tests

```
npm test
```

## Open items

- Adapter for qubic.li: request the interface for confirmed work per alias from qubic.li.
- Second independent price source as a cross-check: report.qubic.tools and CoinGecko share the same upstream (Qubic's stats service sources from CoinGecko).

## Adding new projects (also via pull request)

1. Add an entry to `projekte.json`: `id`, `name`, `short` (short code in the app log: 1–5 uppercase letters or digits, unique, not `ICH`, `YOU`, `ENT` or `DEV`; required except for the developer entry; shown on the web page next to the project name), `description_de`, `description_en`, `website` (https only), `address` (public Qubic ID, 60 uppercase letters). If the address is not yet known, leave `address` empty: the project will then appear on the web page only with "Address to follow", not in the app.
2. Community suggestions come as a pull request with exactly this change. Before merging, verify that the address really belongs to the project (evidence e.g. from the official website or a channel of the project).
3. After merging, run `npm run projects:sign` (signs only the project list; `npm run setup` also signs the miner directory). Only this step signs the list with the private key; a pull request alone cannot put an address into the app.
4. Copy the `config/` folder to the server. The server reloads the list every minute.

Under *Suggest a project* the web page links to the public repository. Set `PROJECT_SUBMIT_URL` in `.env` for a different address, or `off` to hide the link.
