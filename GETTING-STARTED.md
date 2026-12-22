**English** · [Deutsch](GETTING-STARTED.de.md)

# Getting Started

## For users: 1 minute

1. Download the installer and double-click it.
2. Choose who your PC computes for:
   - **For a project**: choose from the list (for example the Qubic core developers or the Qubic@home developer), nothing else to enter.
   - **For me**: paste your Qubic address (never the seed).
3. Done. The app fetches the miner itself, applies all settings, and starts computing right away – by default always, using half of the logical processor cores. Under *Settings › How much and when* you can change this at any time, for example to "Only when I am not using the PC".

No account, no registration, no config file.

---

## For you as operator: once, 3 commands

Prerequisites: Docker Desktop and Node.js are installed.

```powershell
cd qubic-at-home\server
npm run setup
```

The script asks for your Qubic address once and then takes care of everything itself:

- Generate the signing key. It lives in `%USERPROFILE%\.qubic-at-home\`. Please back it up to a USB stick.
- Fetch the latest qli client version with checksums from GitHub and sign it.
- Create and sign the project list.
- Start the server with Docker. It then runs at <http://localhost:8080>.

Then trigger the app build:

```powershell
cd ..
git tag vX.Y.Z ; git push origin vX.Y.Z
```

GitHub builds the Windows and Linux installers automatically as soon as a tag like `vX.Y.Z` (e.g. `v0.0.1`) is pushed (or via *Actions > Build > Run workflow*). You find them after about 15 minutes under *Actions*. The build instructions are in `.github/workflows/build.yml`. Step-by-step guide to creating a release: [README, section "Creating a release"](README.md#creating-a-release).

### Later

| When | What |
| --- | --- |
| qubic.li publishes a new version | Run `npm run setup` again. The apps pick it up automatically. |
| Add a new project | Add an entry in `server/projekte.json`, then `npm run setup`. |
| Fill in a project's address | Enter it in `server/projekte.json` under `address`, then `npm run setup`. Projects with an empty address do not appear in the app. |
| Update the public server | After changes to projects or the miner release: in the `server` folder `.\publish-dockerhub.ps1 -Push`, then on the server `docker compose -f docker-compose.hub.yml pull && docker compose -f docker-compose.hub.yml up -d` (see [server/README.md](server/README.md#publishing-on-docker-hub-qubic-at-homequbictools)). |
| Use a different server | The apps use `https://qubic-at-home.qubic.tools` by default. For a different one, set `AH_SERVER_URL` in GitHub under *Settings > Variables* and rebuild. |

### If something goes wrong

| Message | Solution |
| --- | --- |
| "Docker could not start the server" | Open Docker Desktop and repeat `npm run setup`. |
| "Invalid signature" in the app | The app was built before setup. Trigger a new build (push). |
| "Server not reachable" | Is the server running? Open <https://qubic-at-home.qubic.tools/health> (public) or <http://localhost:8080> (local) in the browser. |
| "Waiting until you are away" | You have chosen "Only when I am not using the PC" under *Settings › How much and when*. The default is "Always". |
