[English](README.md) · **Deutsch**

<img src="app/ui/logo.svg" width="96" height="96" alt="Logo">

# Qubic@home

Schenke die freie Rechenzeit deines Computers Aigarth, der offenen KI, die von den Qubic-Minern trainiert wird. So einfach wie damals SETI@home: installieren, auf *Mitmachen* klicken, fertig. Wahlweise für dich selbst oder für ein Projekt, das du unterstützen möchtest.

| Start | Meine Rechner | Für wen |
| --- | --- | --- |
| ![Startseite: Der PC rechnet, Kerne, Leistung, Epoche, Kurs und das Protokoll des Miners](docs/screenshots/de/start.png) | ![Meine Rechner: dieser PC, zwei gemietete Linux-Server und ein PC im Netzwerk mit Zustand, Kernen und Leistung](docs/screenshots/de/meine-rechner.png) | ![Einstellungen › Für wen: Aufteilung der Kerne, davon 1 Kern für den Entwickler](docs/screenshots/de/empfaenger.png) |

Die Bilder stammen aus der Browser-Vorschau mit Beispieldaten; die Qubic-Adresse darauf ist erfunden.

> Status: Version 0.0.5, frühe Entwicklung. Bis 1.0.0 können sich Schnittstellen noch ändern. Änderungen siehe [CHANGELOG.de.md](CHANGELOG.de.md).

## Was ist das?

Qubic@home besteht aus diesen Teilen:

- **Computer-App** (Windows, Linux): holt den offiziellen Miner des Pools qubic.li (qli-Client) selbst, prüft Signatur und Prüfsumme und rechnet mit so vielen Kernen, wie du freigibst (ab Werk die Hälfte der logischen Prozessoren, immer). Wahlweise rechnet sie nur, wenn du den PC nicht benutzt, oder nach Zeitplan. Sie zeigt, woran die KI gerade trainiert, Rangliste, Weltkarte und Auszahlungen. Oberfläche auf Deutsch und Englisch.
- **„Meine Rechner“**: Eine App steuert beliebig viele weitere Rechner. Andere PCs im eigenen Netzwerk (Windows oder Linux mit der App) werden per Einmal-Code gekoppelt, gemietete Ubuntu-Server ohne Bildschirm per IP-Adresse und SSH-Zugang eingerichtet. Danach steuert die App alle verschlüsselt (TLS mit festem Zertifikat, signierte Befehle) und zeigt sie in einer Übersicht.
- **Server** (`docker compose`): verteilt die signierte Miner-Freigabe und die signierte Projektliste, sammelt Rangliste, Karte, Netzwerk- und Kursdaten.
- **Begleit-App** für iPhone und Android (ohne Mining): geplant, noch nicht vorhanden.

Bezahlt wird an eine Qubic-Adresse, nie an ein Konto. Die App fragt **nie** nach einem Seed.

## Leitprinzip: Einfachheit zuerst

Jede Entscheidung wird daran gemessen, ob sie die Installation und Bedienung einfacher macht.

- Eine Datei herunterladen, ausführen, fertig. Kein Docker, keine Konfigurationsdatei, kein Konto.
- Die Qubic-Adresse ist das Konto. Die App fragt nie nach einem Seed.
- Sinnvolle Voreinstellungen; alles Weitere unter *Einstellungen*.

## Für wen gerechnet wird

Unter *Einstellungen › Für wen* verteilst du die freigegebenen Kerne. Jeder Empfänger bekommt einen eigenen Miner mit fester Kernzahl:

- **Für mich:** an deine eigene Qubic-Adresse.
- **Für ein Projekt:** an die Adresse eines Projekts aus der signierten Projektliste.
- **Entwickler unterstützen:** Ab 6 freigegebenen Kernen rechnet ab Werk 1 Kern für den Entwickler von Qubic@home. Das steht bei der Einrichtung als vorausgewählter Haken da und lässt sich jederzeit ändern: mehr Kerne, oder 0. Die App zeigt, wie viel Prozent das gerade ausmacht. Unter 6 Kernen ist er ab Werk aus.

## Unterstützte Pools

Version 1 arbeitet nur mit dem Pool **qubic.li**. Dort reicht eine Qubic-Adresse, ein Konto ist nicht nötig, und Projekte lassen sich direkt unterstützen. Der Start mit einem Pool hält die erste Version einfach; er soll keinen Pool bevorzugen. Weitere Pools sind geplant, jeder über einen eigenen Adapter. Kandidaten und Voraussetzungen: [docs/TECHNICAL.de.md](docs/TECHNICAL.de.md#mehrere-pools).

Qubic@home ist ein unabhängiges Community-Projekt, kostenlos und quelloffen, und kein offizielles Produkt von Qubic oder einem Pool.

## Warum der Miner manchmal 0 it/s zeigt

**Nach dem Start** rechnet der Miner meist schon, obwohl der qli-Client noch 0 it/s meldet: Den ersten Messwert gibt es erst, wenn der erste Auftrag fertig ist, bei den Kernen meist nach 20 bis 25 Minuten. Einfach laufen lassen, ein Neustart unterbricht den Auftrag.

**Zwischendurch** kann der Miner auch wirklich warten: Er rechnet nur, wenn der Pool qubic.li ihm Aufgaben schickt. Beides ist normal und kein Fehler der App oder deines PCs.

**Stand Ende Dezember 2026** sind die Pausen länger als sonst. Laut qubic.li lässt sich mit dem aktuellen Qubic-Algorithmus kaum sinnvoll minen, weil das Endergebnis weitgehend vom Zufall abhängt. Mitmachen funktioniert trotzdem: Es kommt immer wieder Arbeit, und die App rechnet dann von selbst weiter. Mehr dazu in den [häufigen Fragen](docs/USER-GUIDE.de.md#häufige-fragen).

## Sicherheit und Vertrauen

| Was | Wie es geschützt ist |
| --- | --- |
| Miner | Die App lädt nur eine Miner-Version, die im signierten Miner-Verzeichnis steht (Ed25519), oder eine neuere direkt aus den offiziellen qli-Releases (`github.com/qubic-li/client`, Adresse prüft die App exakt), und prüft die SHA-256-Prüfsumme jeder Datei. Der öffentliche Schlüssel ist in die App eingebaut (`app/signing-pubkey.txt`). |
| Projektliste | Ebenfalls signiert. Ein manipulierter Server kann keine Empfängeradresse unterschieben. |
| Seed | Wird nie abgefragt, gespeichert oder übertragen. Die App kennt nur öffentliche Adressen. |
| Weitere Rechner | Kopplung per Einmal-Code bzw. SSH (Host-Schlüssel wird angezeigt und bestätigt); danach TLS mit festem Zertifikat und signierte Befehle. Der Server-Dienst läuft als eigener Benutzer ohne Root-Rechte. |
| Server | Speichert keine Seeds und keine Konten; Geräte melden sich mit einem eigenen Geräteschlüssel, jede schreibende Anfrage ist damit signiert. |
| Verbindung zum Server | HTTPS zu `https://qubic-at-home.qubic.tools` (ab Werk in die App eingebaut). Miner, Projektliste und Empfängeradressen sind zusätzlich durch Signaturen geschützt; selbst ein kompromittierter Server kann weder den Miner austauschen noch Belohnungen umleiten. |

Der Code ist offen, damit du das nachprüfen kannst. Gern auch mit einer KI wie Claude: Repository klonen und nach Schwachstellen fragen. Gefundene Probleme bitte als Issue melden (Sicherheitslücken bitte zuerst privat über *Security › Report a vulnerability*).

Einzelheiten: [docs/TECHNICAL.de.md](docs/TECHNICAL.de.md).

## Dokumentation

| Für wen | Englisch | Deutsch |
| --- | --- | --- |
| Erste Schritte (Anwender und Betreiber) | [GETTING-STARTED.md](GETTING-STARTED.md) | [GETTING-STARTED.de.md](GETTING-STARTED.de.md) |
| Benutzerhandbuch | [docs/USER-GUIDE.md](docs/USER-GUIDE.md) | [docs/USER-GUIDE.de.md](docs/USER-GUIDE.de.md) |
| Technik und Architektur | [docs/TECHNICAL.md](docs/TECHNICAL.md) | [docs/TECHNICAL.de.md](docs/TECHNICAL.de.md) |
| Projektplan | [docs/PROJECT-PLAN.md](docs/PROJECT-PLAN.md) | [docs/PROJECT-PLAN.de.md](docs/PROJECT-PLAN.de.md) |
| Gestaltung der Oberfläche (Design-Tokens, Bausteine) | [docs/DESIGN.md](docs/DESIGN.md) | [docs/DESIGN.de.md](docs/DESIGN.de.md) |
| Computer-App entwickeln | [app/README.md](app/README.md) | [app/README.de.md](app/README.de.md) |
| Server betreiben | [server/README.md](server/README.md) | [server/README.de.md](server/README.de.md) |
| Änderungen | [CHANGELOG.md](CHANGELOG.md) | [CHANGELOG.de.md](CHANGELOG.de.md) |

Jedes Dokument gibt es auf Englisch (Standard) und auf Deutsch (`.de.md`).

## Aufbau des Repositorys

| Ordner | Inhalt |
| --- | --- |
| `app/` | Computer-App für Windows und Linux (Tauri: Rust und HTML/JS) und Dienst `qubic-at-home-agent` für Linux-Server ohne Bildschirm |
| `app/core/` | Gemeinsamer Kern von App und Dienst: Miner, Aufteilung der Kerne, Einstellungen, Fernsteuerung |
| `app/preview/` | Browser-Vorschau der Oberfläche mit Beispieldaten (nur Entwicklung) |
| `server/` | Server als `docker compose`: API, Abrufdienst, Datenbank, Webseite, Skripte zum Signieren |
| `companion/` | Platzhalter für die geplante Begleit-App |
| `docs/` | Dokumentation und Bilder |
| `tools/worldmap/` | Erzeugt die Weltkarte (`worldmap.js`) aus Natural-Earth-Daten; nur zum Aktualisieren der Karte nötig |
| `tools/icons/` | Erzeugt das Logo und alle Symbole von App, Installer und Server-Webseite (`python tools/icons/build.py`, braucht Pillow); nur bei Änderungen am Logo nötig |
| `tools/guide-media/` | Erzeugt Bilder und GIFs für den Tab *Anleitung* der Server-Webseite aus der App-Vorschau (`python tools/guide-media/capture.py`, braucht Playwright und ffmpeg); nach Änderungen an der Oberfläche neu ausführen |

## Plattformen

| Gerät | Minen | App |
| --- | --- | --- |
| Windows | Ja | Ja |
| Linux | Ja | Ja |
| iPhone, Android | Nein (von Apple und Google verboten) | Begleit-App geplant |
| Mac | Nicht geplant | – |
| Gemieteter Linux-Server (x86_64, systemd) | Ja | Ohne Bildschirm; Einrichtung und Steuerung aus der App unter *Meine Rechner* |
| Weiterer PC im eigenen Netzwerk (Windows, Linux) | Ja | Mit der App; Kopplung per Code und Steuerung von einem anderen PC unter *Meine Rechner* |

## Entwickeln und testen

Voraussetzungen und Start der App: [app/README.de.md](app/README.de.md). Server: [server/README.de.md](server/README.de.md).

```bash
cd server && npm test          # Node.js ab 22.13
cd app/core && cargo test
```

Die Oberfläche lässt sich ohne Rust im Browser ansehen: `node app/preview/serve.mjs`, dann <http://localhost:1420>. Mit `?schnellstart=ich&beispielrechner` überspringt die Vorschau die Einrichtung und zeigt Beispielrechner (so entstehen die Bilder oben).

## Release erstellen

Die Installationsdateien baut GitHub Actions ([.github/workflows/build.yml](.github/workflows/build.yml)): Windows-Installer (`.exe`, NSIS), Linux (`.deb`, `.AppImage`) und der Dienst `qubic-at-home-agent`, der in die App eingebaut wird. Ausgelöst wird der Build durch einen Tag `v…`. Lokal lässt sich der Windows-Installer nicht bauen (dafür fehlen Rust und Visual Studio unter Windows); unter Linux/WSL geht es, aber ohne eingebauten Dienst, siehe unten.

### Einmalig

- Die Server-Adresse `https://qubic-at-home.qubic.tools` ist in die App eingebaut (in der App unter *Einstellungen* änderbar). Nur für einen anderen Server in GitHub unter *Settings > Secrets and variables > Actions > Variables* die Variable `AH_SERVER_URL` setzen. Der Server selbst wird als Docker-Image veröffentlicht, siehe [server/README.de.md](server/README.de.md#veröffentlichung-auf-docker-hub-qubic-at-homequbictools).
- `app/signing-pubkey.txt` muss im Repository liegen (schreibt `npm run setup` im Ordner `server`). Ohne diesen Schlüssel lehnt die App Projektliste und Miner ab.

### Für jedes Release

1. **Version anheben**, überall gleich (Semantic Versioning, z. B. `0.0.2`):
   - `app/src-tauri/tauri.conf.json` (`version`) – diese Nummer trägt der Installer
   - `app/src-tauri/Cargo.toml`, `app/core/Cargo.toml`, `app/agent/Cargo.toml` (`version`)
   - `app/package.json`, `server/package.json` (`version`)
2. **CHANGELOG.md und CHANGELOG.de.md:** Abschnitt `[Unreleased]` in `[0.0.2] – JJJJ-MM-TT` umbenennen. Die englische Fassung (`CHANGELOG.md`) wird zur Beschreibung des Releases.
3. **Lokal prüfen** (in WSL bzw. Linux):
   ```bash
   cd server && npm test
   cd ../app/core && cargo test
   cd ../src-tauri && cargo check    # aktualisiert auch Cargo.lock auf die neue Version
   ```
4. **Committen, Tag setzen, pushen:**
   ```powershell
   git add -A
   git commit -m "Version 0.0.2"
   git tag v0.0.2
   git push origin main v0.0.2
   ```
5. **Warten**, bis der Build unter *Actions* grün ist (etwa 20 Minuten): `gh run watch`
6. **Fertig:** Der Build legt das **GitHub-Release** `v0.0.2` selbst an, mit Windows-Installer (`Qubic@home_0.0.2_x64-setup.exe`), `.deb` und `.AppImage`. Läuft der Build für denselben Tag noch einmal (*Re-run*), ersetzt er die Dateien im bestehenden Release. Die Dateien liegen zusätzlich 90 Tage als *Artifacts* im Lauf.
   Lokal herunterladen: `gh release download v0.0.2 --dir release/0.0.2`. Der Ordner `release/` steht in `.gitignore` und kommt nie ins Repository.

Einen Build ohne Tag (zum Testen) startet *Actions > Build > Run workflow* oder `gh workflow run build.yml`. Er erzeugt nur Artifacts, kein Release.

### Updates beim Anwender

Neue Versionen werden einfach über die alte installiert. Einstellungen, Geräteschlüssel, Auszahlungsliste und Miner liegen getrennt vom Programm (Windows: `%LOCALAPPDATA%\Qubic@home`) und bleiben erhalten. Dafür dürfen sich nie ändern: die App-Kennung `tools.qubic.qubic-at-home` in `tauri.conf.json` und der Signatur-Schlüssel (`~/.qubic-at-home/signatur-schluessel.json` auf dem Rechner, auf dem `npm run setup` läuft). Die App aktualisiert sich nicht selbst, zeigt aber einen Hinweis, sobald es bei GitHub ein neueres Release gibt (siehe [docs/TECHNICAL.de.md](docs/TECHNICAL.de.md#einstellungen-und-umsetzung)); dafür muss das Repository öffentlich sein. Den Miner (qli-Client) aktualisiert sie dagegen selbst, sobald eine neue Version signiert ist (`npm run miner:release` im Ordner `server`, Ablauf in [server/README.de.md](server/README.de.md#neue-qli-version-freigeben)). Das gilt auch für die Dienste auf angebundenen Rechnern.

Der Installer ist nicht signiert: Windows SmartScreen warnt beim ersten Start („Weitere Informationen > Trotzdem ausführen“). Virenscanner stufen Miner teils als „potenziell unerwünscht“ ein.

### Lokal unter Linux/WSL bauen (ohne GitHub)

```bash
cd app && npx tauri build --bundles deb,appimage
```

Die Dateien liegen danach in `app/src-tauri/target/release/bundle/`. Voraussetzungen siehe [app/README.de.md](app/README.de.md). Der Dienst `qubic-at-home-agent` für *Meine Rechner* ist in diesem Build nicht enthalten (den baut nur GitHub mit). Für echte Releases deshalb immer den GitHub-Build verwenden.

## Projekt

Initiiert von andyqus (Community-Entwickler, qubic.tools). Server als Docker-Instanz unter qubic-at-home.qubic.tools (Image `andyqus/qubic-at-home`). Kursdaten von [report.qubic.tools](https://report.qubic.tools/dashboard/price.html). Die Animation *Neuronen* folgt Aussehen und Idee des [ann-visualizer](https://github.com/computor-tools/ann-visualizer) von Christos Dukakis.

## Lizenz

Qubic@home steht unter der [GNU General Public License v3.0](LICENSE) (`GPL-3.0-only`): Du darfst den Code nutzen, ändern und weitergeben; wer veränderte Versionen weitergibt, muss deren Quellcode unter derselben Lizenz offenlegen. Der qli-Client gehört nicht zu diesem Projekt. Die App lädt ihn von qubic.li herunter, für ihn gelten eigene Bedingungen.
