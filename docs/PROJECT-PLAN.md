**English** · [Deutsch](PROJECT-PLAN.de.md)

# Qubic@home – Project management guide

## Goal

Attract more miners to Qubic by making participation as easy and meaningful as SETI@home used to be. Success means: people without technical knowledge install the app in under two minutes and keep at it.

## Guiding principle

Simplicity first. Every feature must pass the test: can a normal person understand it without instructions? If not, it does not make it into version 1.

## Phases

| Phase | Duration | Result | Continue only if |
| --- | --- | --- | --- |
| 1. Clarify | 2–4 weeks | qubic.li account reactivated, per-address-and-name interface requested, permission to include the client | Pool delivers confirmed data |
| 2. Home test | 4–6 weeks | Mining with own computer, server locally via `docker compose` | Everything runs stably on the own PC |
| 3. First version | 2–3 months | Windows and Linux app, companion app (planned), leaderboard, map, projects | 50 test users run stably |
| 4. Public server | 1–2 weeks | Docker instance at qubic-at-home.qubic.tools (image `andyqus/qubic-at-home`) | Core team provides instance |
| 5. CCF proposal | 1 epoch | Funding further development and later team pots | Computors vote yes |

## Roles

| Role | Who |
| --- | --- |
| Project management, community, pool and core team contact | andyqus |
| Development | andyqus with Claude; later volunteers or CCF-funded |
| Reviewer for projects in the list | andyqus first, later a community group |

## Costs (rough, no quotes yet)

| Item | Amount |
| --- | --- |
| Code signing Windows | approx. €300–600 per year |
| Server | Docker instance via qubic.tools (core team) |
| Tax advice for the texts | approx. €500–1,000 one-time |

## Risks

| Risk | Countermeasure |
| --- | --- |
| Fake app with malware | Signed downloads, official page, app never asks for the seed |
| Fake projects in the list | Address proof via small transfer, review before approval |
| Swapped project addresses | Signed project list, user confirms every address change |
| Fraud in the leaderboard | Only pool-confirmed work counts, no money per rank |
| Pool delivers no data per name | Clarify early; fall back to leaderboard per address if needed |
| Older PCs without AVX2 | Honest check during installation |

## Extensions after version 1

| Extension | Benefit | Status |
| --- | --- | --- |
| "My computers": set up and remote-control rented servers by IP, multiple computers in one app | Reaches miners with servers in data centres (usually Ubuntu without a screen) | Implemented (installation via SSH from the app). Tested against Ubuntu 24.04 in a container; test on a real rented server is pending. Details: [TECHNICAL.md](TECHNICAL.md) |
| Screensaver: shows the app's key figures in idle (running, cores, performance, epoch, price, payouts) in the same design | Makes computing visible exactly when the PC is computing; recognition like SETI@home | Idea, feasibility checked: feasible. Windows as a real screensaver (`.scr`), Linux as a full-screen view of the app when idle. Details below |

Classification: in the UI as its own area *My computers*. Anyone with only one PC never has to open it; the entry remains as simple as before.

Risk: Many server providers forbid mining in their terms of service. The app asks for confirmation before every installation.

### Screensaver

The screensaver fits well with the app: it kicks in when nobody is using the PC, and that is exactly when the miner is computing (idle detection, by default after 30 minutes). It shows the same key figures as the home page.

- **Windows:** A screensaver is a normal program file with the extension `.scr` that Windows calls with fixed launch parameters (preview, settings, full screen). It is included with the installer and can be selected in the Windows settings. It computes nothing itself, only reads the figures from the running app.
- **Linux:** There is no uniform screensaver interface (GNOME for example has none). Therefore a full-screen view of the app that opens by itself when idle and closes on mouse or keyboard input (can be turned off in settings).
- **Design:** Same web UI and colours as the app, a few large numbers, gentle movement to prevent burn-in.
- **Limits:** It must barely use CPU time or the graphics card, otherwise it slows the miner. Screen lock and password on wake stay with Windows.
- **Technology:** The app makes its key figures available locally and read-only (e.g. interface on `127.0.0.1` or a status file). Without the app running the screensaver shows a note instead of old figures.

## Open tasks

- [ ] Reactivate qubic.li account and request per-name interface
- [ ] Get written permission to include the qli client
- [ ] Core team: request Docker instance and subdomain
- [ ] Present the idea in the Qubic community
- [ ] Have the tax texts reviewed by a tax advisor
- [ ] Test "My computers" on a real rented Ubuntu server (provider firewall, port 7451)
- [ ] Screensaver: define key figures (proposal: running/paused, cores, performance, epoch, price, last payout, recipient)
- [ ] Screensaver: draft in the app's design (full screen, a few large numbers, burn-in protection)
- [ ] Screensaver: app makes key figures available locally and read-only
- [ ] Screensaver Windows: build `.scr` (preview, settings, full screen) and include in installer
- [ ] Screensaver Linux: full-screen view of the app when idle, can be turned off in settings
- [ ] Screensaver: measure that it does not noticeably slow the miner
- [ ] Screensaver: update user guide (`docs/USER-GUIDE.md`) and `docs/TECHNICAL.md` once implemented
