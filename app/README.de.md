[English](README.md) · **Deutsch**

# Qubic@home – Computer-App (Windows, Linux)

Eine schöne, einfache Oberfläche über dem offiziellen qli-Client von qubic.li. Die App baut keinen eigenen Miner: Den Rechenteil für jede Epoche lädt der qli-Client selbst vom Pool.

## Für Anwender

Installationsdatei herunterladen, ausführen, den drei Schritten folgen. Danach startet die App mit dem Computer und läuft als Symbol neben der Uhr. Schließen des Fensters beendet sie nicht; Beenden geht über das Symbol.

## Aufbau

Drei Rust-Pakete: ein gemeinsamer Programmkern, die App mit Fenster und der Dienst für Server ohne Bildschirm.

| Ordner / Datei | Inhalt |
| --- | --- |
| `ui/` | Oberfläche (HTML, CSS, JavaScript ohne Build-Schritt), Texte in `i18n.js` (Deutsch, Englisch) |
| `core/` | **Programmkern** (`qubic-at-home-core`), benutzt von App und Dienst |
| `core/src/engine.rs` | Zustand, Einrichtung, Steuer-Takt für den Miner, Auszahlungs-Takt |
| `core/src/controller.rs` | Regeln: Wann wird mit wie vielen Kernen gerechnet? |
| `core/src/miner.rs` | qli-Client laden (nur mit gültiger Signatur und SHA-256), starten, stoppen |
| `core/src/monitor.rs` | Leerlauf, Akku, Last anderer Programme |
| `core/src/power.rs` | Stromverbrauch von Prozessor und Nvidia-Grafikkarte in Watt |
| `core/src/api.rs` | Qubic@home-Server und Qubic-RPC, signierte Anfragen |
| `core/src/remote.rs` | Fernsteuerung: Signatur, Wiederholungsschutz, Client mit festem Zertifikat |
| `core/src/pairing.rs` | Kopplung per Code (PC im eigenen Netzwerk): Code, Beweis, Fehlversuche |
| `core/src/host/` | Fernsteuerbarer Rechner: HTTPS-Schnittstelle (`server.rs`), Besitzer (`config.rs`), Zertifikat (`tls.rs`). Benutzt vom Dienst und von der App („Von einem anderen PC steuern lassen“) |
| `core/src/payouts.rs` | Eingänge mit Kurs in USD und EUR, CSV-Export |
| `core/src/settings.rs` | Einstellungen, Voreinstellungen, Profil „Dauerbetrieb“ für Server |
| `core/src/split.rs` | Aufteilung der Kerne auf mehrere Empfänger (je Empfänger ein Miner), Entwickler-Kern, Kürzel im Protokoll |
| `core/src/keys.rs` | Geräteschlüssel (hat nichts mit der Wallet zu tun) |
| `src-tauri/src/lib.rs` | App: Befehle für die Oberfläche, Symbol neben der Uhr, Kopplung per Code, Fernsteuerung dieses PCs |
| `src-tauri/src/ssh.rs` | Installation des Dienstes auf gemieteten Servern per SSH |
| `src-tauri/src/servers.rs` | Liste „Meine Rechner“ (`servers.json`, Art `ssh` oder `lan`) |
| `src-tauri/resources/agent/` | Hier liegt beim Bauen das Server-Programm `qubic-at-home-agent-linux-x64` |
| `agent/` | **Dienst** `qubic-at-home-agent` für Linux-Server: systemd, Konsole `qubic-at-home`; die HTTPS-Schnittstelle kommt aus `core/src/host/` |
| `agent/install.sh` | Installationsskript, wird in die App eingebaut und per SSH ausgeführt |

Ausführlich zu „Meine Rechner“ (Ablauf, Sicherheit, Schnittstelle): [docs/TECHNICAL.de.md](../docs/TECHNICAL.de.md).

## Bauen

Voraussetzungen: Rust (stable), Node.js 22. Unter Linux (auch WSL) zusätzlich, einmalig: `sudo apt install -y build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev`. Diese Pakete braucht nur, wer die App selbst baut: Die GitHub-Pipeline (`.github/workflows/build.yml`) installiert sie selbst, das `.deb` zieht die Laufzeit-Bibliotheken beim Installieren automatisch nach, das AppImage bringt sie mit. Der Server-Container braucht keines davon. Für das Server-Programm: Ziel `x86_64-unknown-linux-musl` und `musl-tools` (nur unter Linux).

```
# 1. Server-Programm (unter Linux oder in Docker) bauen und in die App legen
cd app/agent
cargo build --release --target x86_64-unknown-linux-musl
cp target/x86_64-unknown-linux-musl/release/qubic-at-home-agent ../src-tauri/resources/agent/qubic-at-home-agent-linux-x64

# 2. App bauen (Prüfschlüssel und Server werden eingebaut)
cd ..
npm install
npx tauri build
```

Fehlt das Server-Programm, baut die App trotzdem; „Server hinzufügen“ meldet dann, dass es fehlt.

Der Prüfschlüssel kommt automatisch aus `app/signing-pubkey.txt` (schreibt `npm run setup` im Server-Ordner). Die Serveradresse ist ohne Angabe `https://qubic-at-home.qubic.tools` (`scripts/dev-linux.sh` nimmt `http://localhost:8080`); für einen anderen Server `AH_SERVER_URL` setzen.

Ohne Prüfschlüssel startet die App, lädt aber keinen Miner (Sicherheitsregel). Einfacher ist der Weg über GitHub Actions: `.github/workflows/build.yml` baut die Windows- und Linux-Installer automatisch.

Zum Entwickeln mit Live-Neuladen: `npx tauri dev`.

In VS Code ist **F5 → „App (Tauri) + Server in Docker“** voreingestellt: Der Server startet in Docker, danach läuft `scripts/dev-linux.sh` mit `tauri dev`. Unter Windows geschieht das in WSL (Distribution `Ubuntu-26.04`), das Fenster erscheint über WSLg auf dem Desktop. Der erste Build dauert einige Minuten, ohne dass ein Fenster zu sehen ist; danach baut Rust nur noch Geändertes. Änderungen in `app/ui` zeigt Strg+R im App-Fenster, Änderungen am Rust-Code baut `tauri dev` selbst neu und startet die App neu.

Stoppen (Shift+F5 oder das rote Quadrat) räumt über `postDebugTask` alles ab, was die Konfiguration gestartet hat: `scripts/stop-dev-linux.sh` beendet `tauri dev`, die App und den Miner in WSL, „Server: Docker stoppen“ fährt den Server herunter, die Browser-Vorschau wird ebenfalls beendet. Nötig ist das, weil VS Code unter Windows nur `wsl.exe` beendet und die Prozesse in WSL sonst weiterliefen.

## Browser-Vorschau der Oberfläche

Zum schnellen Anschauen der Oberfläche ohne Rust und Tauri:

```
node app/preview/serve.mjs      # http://localhost:1420
```

`app/preview/tauri-shim.js` ersetzt `window.__TAURI__`: Netzwerk, Kurs, Rangliste, Karte, Aufgabe und Projektliste kommen echt vom Server (`AH_SERVER_URL`, Standard `http://localhost:8080`); Miner-Status, Einstellungen, Profil und Auszahlungen sind Beispieldaten im `localStorage` des Browsers. Die Signatur der Projektliste prüft nur die echte App. `?schnellstart` überspringt die Einrichtung, „Vorschau zurücksetzen“ in der Leiste unten startet sie neu. Gemietete Server lassen sich in der Vorschau nicht hinzufügen.

In VS Code startet die Konfiguration **„Server + App in Chrome“** den Server in Docker, dann die Vorschau und öffnet beide in Chrome.

## Tests

```
cd app/core && cargo test        # Programmkern
cd app/agent && cargo test       # Dienst, inkl. TLS mit festem Zertifikat über eine echte Verbindung
cd app/src-tauri && cargo test   # App
# Zusammenspiel mit einem laufenden Qubic@home-Server:
cd app/core && AH_IT_SERVER=http://localhost:8080 cargo test -- --ignored
# Installation per SSH gegen einen echten Linux-Server (z. B. Container mit Ubuntu, systemd und SSH):
cd app/src-tauri && AH_IT_SSH_HOST=… AH_IT_SSH_USER=… AH_IT_SSH_PASSWORD=… AH_AGENT_BINARY=… cargo test install_on_real_server -- --ignored
```

## Wie die App entscheidet, ob gerechnet wird

1. Eingerichtet und PC geeignet? Sonst nicht.
2. Pause gedrückt? Außerhalb des Zeitplans? Akkubetrieb? Andere Programme zweimal hintereinander über der Lastgrenze? Dann Pause.
3. Nur bei „Nur, wenn ich den PC nicht benutze“: Wird der PC gerade benutzt (Eingabe in den letzten `idle_minutes`)? Dann warten. Unbekannter Leerlauf zählt als „benutzt“. Die frühere zweite Stufe (wenige Kerne während der Arbeit) gibt es nicht mehr.
4. Sonst: alle eingestellten Kerne. Der Miner läuft immer mit niedriger Priorität.
5. Grafikkarte (`controller::decide_gpu`): eigener qli-Client neben dem der Kerne, startet und hält unabhängig an (kein Neustart der Kerne). Nur wenn eingeschaltet und nicht per Knopf pausiert; Zeitplan, Akku und Last wie oben. Mit „Vollbild“ (Standard) nicht, solange Windows ein Vollbild-Programm meldet; mit „nur im Leerlauf“ (Standard) nicht, solange der PC benutzt wird. Danach wartet sie `gpu_wait_minutes` (Standard 10). Der GPU-Client bekommt `Trainer:Cpu=false`, `Trainer:Gpu=true`, Alias `<alias>-gpu` und die erkannte Kartenart `Trainer:GpuVersion=CUDA|AMD` (`hardware::gpu_version`), weil die Erkennung von qli die Karte nicht immer findet; der Client der Kerne immer `Trainer:Gpu=false`.
6. Pause-Knöpfe der Startseite: `cpu_paused` und `gpu_paused` getrennt; der Hauptschalter `enabled` (Symbol neben der Uhr, Konsole, „Meine Rechner“) hält beides an.

## Sicherheit

- Die App fragt nie nach einem Seed und warnt sofort, wenn jemand einen einfügt.
- Der qli-Client wird nur geladen, wenn das Miner-Verzeichnis vom Server mit dem eingebauten Schlüssel signiert ist oder eine neuere Version genau aus den qli-Releases bei GitHub stammt (`api.rs`, `MinerManifest::from_github`), und die SHA-256 der Datei stimmt.
- Archive werden so entpackt, dass keine Datei außerhalb des Zielordners landen kann.
- Namen anderer Nutzer werden nie als HTML eingesetzt.
- Kein unsichtbarer Modus: Symbol neben der Uhr ist immer da.
- Gemietete Server: SSH-Hostschlüssel wird vor dem Senden eines Passworts bestätigt; Passwörter werden nie gespeichert; danach nur HTTPS mit festem Zertifikat und signierten Anfragen eines eingetragenen PCs.

## Bekannte Grenzen von Version 0.1

- Leerlauf unter Linux: GNOME und KDE werden erkannt, sonst `xprintidle`. Unter anderen Oberflächen bitte „Immer“ oder „Nach Zeitplan“ wählen.
- Grafikkarte: Die GPU-Last anderer Programme wird nicht gemessen; ruhen lassen sie „nur im Leerlauf“ (Maus/Tastatur, kein Gamepad), die Vollbild-Erkennung (nur Windows; Spiele im Fenster werden nicht erkannt) und der Pause-Knopf. Eine Prozent-Begrenzung gibt es nicht, weil qli für die GPU nur an/aus kennt. Ein GPU-Lauf auf echter Nvidia/AMD-Hardware ist noch nicht im automatischen Test.
- Eingänge: Erkannt wird die Summe aller Eingänge der Adresse, nicht nur Pool-Auszahlungen; Absender und Transaktions-ID fehlen noch.
- „Meine Rechner“: nur x86_64-Server mit systemd; Server hinter einem Heimrouter ohne Portfreigabe sind nicht erreichbar; Update des Dienstes durch erneutes Hinzufügen. PCs im eigenen Netzwerk (Kopplung per Code) nur über IPv4 und nur im selben Netzwerk.
- Begleit-App für das Handy folgt.
