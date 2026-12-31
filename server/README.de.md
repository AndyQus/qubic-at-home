[English](README.md) · **Deutsch**

# Qubic@home – Server

Ein einziger Container ohne fremde Abhängigkeiten (nur Node.js 22). Auf dem Host ist nur Docker nötig; die Linux-Pakete zum Bauen der App (WebKit usw.) braucht der Server nicht. Er liefert Rangliste, Weltkarte, Projektliste, Netzwerk- und Kursdaten an die Apps.

## Starten (zu Hause mit Docker Desktop)

```
cd server
docker compose up -d --build
```

Dann im Browser öffnen: <http://localhost:8080>

Stoppen: `docker compose down` · Logs ansehen: `docker compose logs -f`

Ab Werk nutzt der Server den Pool-Adapter `qubicli`: Rangliste und Karte zeigen nur Lösungen, die der Pool bestätigt hat. qubic.li stellt sie noch nicht je Gerät bereit, deshalb steht dort ein Hinweis statt Zahlen. Zum Testen erzeugt `POOL_ADAPTER=demo` erfundene Zahlen, gekennzeichnet als „Demo“. Netzwerk- und Kursdaten sind immer echt.

## Veröffentlichung auf Docker Hub (qubic-at-home.qubic.tools)

Nur der Server kommt auf Docker Hub, als `andyqus/qubic-at-home`. Die öffentliche Instanz läuft unter <https://qubic-at-home.qubic.tools> auf einem Server des Qubic-Core-Teams, so wie report.qubic.tools.

**Bauen und veröffentlichen** (im Ordner `server`, auf dem Entwickler-PC):
```powershell
npm run setup -- --ohne-docker     # nur wenn sich Projekte oder die Miner-Version geändert haben
.\publish-dockerhub.ps1            # bauen und lokal prüfen, es wird nichts hochgeladen
docker login                       # einmalig
.\publish-dockerhub.ps1 -Push      # hochladen als :<version> und :latest
```
Das Skript baut für `linux/amd64`, startet einen Testcontainer ohne jede Einstellung und meldet nur Erfolg, wenn `/health` antwortet und die signierte Projektliste geladen ist.

**Was im Image steckt:** Server, Webseite, die signierte Projektliste, das Miner-Verzeichnis und der öffentliche Schlüssel, der beide prüft (`config/signing-pubkey.txt`). Es braucht deshalb **keine `.env` und keine Geheimnisse**; der private Signaturschlüssel verlässt den Signier-Rechner nie. Jede Änderung an Projektliste oder Miner-Version braucht ein neues Image.

**Betrieb auf dem Host** (für das Core-Team):
- Compose-Datei: [docker-compose.hub.yml](docker-compose.hub.yml). Image `andyqus/qubic-at-home:latest`, Port `8080` (nur auf `127.0.0.1`, für den Reverse Proxy), Daten in `/root/qubic-at-home/data:/data`.
- Der Container startet nur so lange als root, bis `/data` ihm gehört, und läuft dann als Nutzer `node` (UID 1000). Der Datenordner darf auf dem Host also root gehören.
- HTTPS über einen Reverse Proxy, z. B. Caddy:
  ```caddyfile
  qubic-at-home.qubic.tools {
      encode gzip
      reverse_proxy localhost:8080
  }
  ```
- Hinter dem Proxy zählt die Begrenzung die Adresse, die der Proxy an `X-Forwarded-For` anhängt (nur bei Verbindungen aus einem privaten Netz, also vom Proxy selbst). `TRUST_PROXY=off` schaltet das ab.
- Prüfung: `https://qubic-at-home.qubic.tools/health`. Aktualisieren: `docker compose -f docker-compose.hub.yml pull && docker compose -f docker-compose.hub.yml up -d`.
- `/root/qubic-at-home/data` sichern (SQLite-Datenbank mit Geräten, Profilen und Rangliste).
- Nötiger Zugriff nach außen: `rpc.qubic.org`, `report.qubic.tools`, `www.ecb.europa.eu`, `api.github.com` und `raw.githubusercontent.com` (qli-Versionen).

Die Apps nutzen ab Werk `https://qubic-at-home.qubic.tools` (eingebaut; `AH_SERVER_URL` beim Bauen nur für einen anderen Server).

## Einstellungen

`.env.example` nach `.env` kopieren und anpassen. Wichtig:

| Variable | Bedeutung |
| --- | --- |
| `POOL_ADAPTER` | `qubicli` (Standard): nur bestätigte Lösungen; bis qubic.li eine Schnittstelle bietet, meldet die API `waiting: true`, und beim Start wird Arbeit aus dem Demo-Betrieb gelöscht. `demo`: erfundene Zahlen, nur zum Testen |
| `PROJECTS_PUBLIC_KEY` | Öffentlicher Schlüssel der Projektliste. Leer: wird aus `config/signing-pubkey.txt` gelesen (im Image: `/config/signing-pubkey.txt`) |
| `TRUST_PROXY` | `auto` (Standard): Hinter einem Reverse Proxy nutzt die Begrenzung die Adresse aus `X-Forwarded-For`, aber nur bei Verbindungen aus einem privaten Netz. `off`: immer die Adresse der Verbindung |
| `MAP_HOURS` | Zeitraum der Weltkarte in Stunden (Standard 24): Wer darin bestätigte Arbeit geliefert hat, zählt für sein Land |
| `POLL_SECONDS` | Abfrage-Intervall, mindestens 60 (Bitte von report.qubic.tools) |
| `MINER_AUTO` | `on` (Standard): neue qli-Versionen direkt von GitHub an die Apps weitergeben, siehe unten. `off`: Apps laden nur die signierte Freigabe |

## Projektliste und Miner-Verzeichnis

Die Liste der Projekte, für die man rechnen kann, und das Miner-Verzeichnis (welche qli-Client-Version die Apps laden dürfen, mit SHA-256) werden beim Prüfer signiert, nicht auf dem Server. Wer den Server übernimmt, kann so keine Adresse austauschen.

```
npm run setup
```

Das Skript erzeugt den Schlüssel (außerhalb des Projekts, in `~/.qubic-at-home/`), holt die neueste qli-Client-Version mit Prüfsummen von GitHub, signiert Miner-Verzeichnis und Projektliste (`projekte.json`), trägt den öffentlichen Schlüssel in `.env` und `app/signing-pubkey.txt` ein und startet den Server mit Docker. Die App lädt den Miner nur, wenn Signatur und SHA-256 stimmen. Beim ersten Lauf legt `npm run setup` zwei Einträge an: `entwickler` (Entwickler und Betrieb von Qubic@home, `"developer": true`) und `core-dev` (Qubic Core-Entwickler, Adresse zunächst leer). Einträge mit leerer Adresse überspringt das Skript mit einem Hinweis, sie werden nicht signiert und erscheinen nicht in der App.

### Neue qli-Versionen (automatisch)

Der Server prüft stündlich bei GitHub (`qubic-li/client`), ob es eine neue qli-Version gibt, mittwochs ab 08:00 UTC alle 10 Minuten und von 11:50 bis 13:00 UTC alle 2 Minuten (Epochenwechsel 12:00 UTC; Pflicht-Versionen kommen meist kurz davor oder einige Stunden danach). Die Apps fragen den Server im selben Takt.

Mit `MINER_AUTO=on` (Standard) gibt der Server eine neuere Version **ohne Freigabe von Hand** an die Apps weiter: `GET /v1/miner` enthält dann neben dem signierten Verzeichnis das Feld `latest` mit Version, Download-Adressen und den SHA-256-Prüfsummen, die GitHub selbst zu jeder Datei angibt (`digest`). Der Server signiert das nicht und hat keinen Schlüssel. Die App übernimmt `latest` nur, wenn

- die Version neuer ist als die signierte (nie zurück auf eine ältere), und
- jede Adresse genau `https://github.com/qubic-li/client/releases/download/v<Version>/<Dateiname>` lautet und die Prüfsumme 64 Hex-Zeichen hat.

Selbst ein manipulierter Qubic@home-Server kann so nur auf echte qli-Releases verweisen, nie auf eine fremde Datei. Es bleibt das Vertrauen in das GitHub-Konto von qubic.li, dasselbe wie beim Selbst-Update des qli-Clients. Gibt GitHub für eine Datei keine Prüfsumme an, passiert nichts automatisch, dann wie unten von Hand freigeben. Im Log des Servers steht `[miner] Neue qli-Version 3.15.0.0 (PFLICHT-UPDATE) bei GitHub. Die Apps übernehmen sie automatisch …`.

„Pflicht-Update“ heißt: qli schreibt „MANDATORY“ in den Release-Text oder in `Releasenotes.md`.

### qli-Version von Hand freigeben (signiert)

Nötig mit `MINER_AUTO=off`, wenn GitHub keine Prüfsummen liefert, oder um eine Version als signierte Grundlage festzuschreiben. Der Server meldet eine neue Version dann nur: im Log, auf seiner Webseite („noch nicht freigegeben“), in der App unter *Einstellungen › Info* und über `GET /v1/miner/status`.

Freigeben (auf dem Rechner mit dem Schlüssel, im Ordner `server`):

```powershell
npm run miner:release              # prüfen, signieren, config/miner.json schreiben
.\publish-dockerhub.ps1 -Push       # danach das Server-Image mit der neuen Freigabe veröffentlichen (öffentlicher Server)
```

Das Skript zeigt Version, Pflicht-Kennzeichen und Release-Notes, übernimmt die SHA-256 der Windows- und Linux-Datei von GitHub (fehlt sie dort, lädt es die Datei und rechnet selbst) und signiert. Ist die Version schon freigegeben, tut es nichts (`--erneut` signiert trotzdem neu). Eine ältere Version als die freigegebene lehnt es ab. Mit `docker-compose.yml` (Ordner `./config` eingebunden) liest der Server die Datei innerhalb einer Minute neu, ohne Neustart.

Danach übernehmen alle Apps und Server-Dienste die Version selbst: Sie holen das Miner-Verzeichnis stündlich (mittwochs ab 08:00 UTC alle 10 Minuten, 11:50–13:00 UTC alle 2 Minuten) oder sofort über *Jetzt prüfen*, laden die neue Version, während die alte weiterrechnet, prüfen die SHA-256 und starten den Miner einmal neu. Ein Wechsel mitten in der Epoche ist unbedenklich.

## Schnittstelle (für die Apps)

| Methode und Pfad | Inhalt |
| --- | --- |
| `GET /health` | Läuft der Server? Welche Version (`version`), welche Fassung der Webseite (`page`), welcher Pool-Adapter? |
| `GET /v1/network` | Epoche, Tick, aktive Adressen, Tick-Qualität (Qubic RPC) |
| `GET /v1/price` | Aktueller Kurs in USD und EUR mit Quellen |
| `GET /v1/price/at?t=<unix>` | Kurs zu einem Zeitpunkt (für Auszahlungen) |
| `GET /v1/task` | Aktuelle Aufgabe des Netzwerks (z. B. Bitcoin-Richtung) mit Erklärung in DE/EN, Tipp der Kolonie, `epoch` und `network {solutions, perMinute}` (Netzwerk insgesamt, für den Vergleich mit dem eigenen PC). `highlights` tragen einen `key` |
| `GET /v1/leaderboard?by=person\|team&epoch=<n>` | Rangliste aus vom Pool bestätigter Arbeit. `person` nur noch für App-Versionen bis 0.0.5, ohne Namen (`Anonym-ab12`) |
| `GET /v1/teams` | Alle vorhandenen Teams: `teams: [{name, members, solutions, its}]` (Mitglieder, bestätigte Lösungen der aktuellen Epoche, gemeldete Leistung in it/s; `null` ohne Meldung). Die App bietet sie zur Auswahl an, die Webseite zeigt sie im Tab *Teams*. Bei `PUT /v1/me` übernimmt der Server die Schreibweise eines vorhandenen Teams (Groß-/Kleinschreibung egal). `anonymous: {name, members, solutions, its}`: alle ohne Team, nur ausgewertet und getrennt von den echten Teams; der Name `Anonymous` lässt sich nicht als Team anlegen |
| `GET /v1/map` | `activeParticipants`: gerade aktive Teilnehmer (bestätigte Arbeit in der aktuellen Epoche innerhalb `ACTIVE_MINUTES`). `countries: [{country, count}]`: Teilnehmer je Land mit bestätigter Arbeit in den letzten `mapHours` Stunden (`MAP_HOURS`, Standard 24), nur mit Zustimmung; zeigen Apps bis 0.0.6. `registered: [{country, count}]`: alle angemeldeten Teilnehmer je Land, nur mit Zustimmung, unabhängig von bestätigter Arbeit; zeigen die App und die Webseite im Tab *Weltkarte*. `registeredDevices`: alle bisherigen Anmeldungen (Geräte werden nie abgemeldet, ein Wechsel des Empfängers meldet das Gerät neu an). `connectedDevices`: Geräte, deren App innerhalb `ACTIVE_MINUTES` eine signierte Anfrage gesendet hat (etwa einmal pro Minute); das heißt, die App läuft, nicht dass sie rechnet, und der Dienst ohne Oberfläche zählt ab der Version mit, die ihre Leistung meldet. `computingDevices`: Geräte, die sich in den letzten 5 Minuten als rechnend gemeldet haben (`computing` in `PUT /v1/me/rate`, bei Apps bis 0.0.5 eine Leistung über 0), unabhängig vom Pool (`null`, wenn nur Apps verbunden sind, die keine Leistung melden). `reportedRate: {its, devices}`: Summe der in den letzten 5 Minuten gemeldeten Leistung und Zahl der Geräte dahinter (`its` ist `null` ohne Meldung). `anonymous: {country: "MV", count}`: Teilnehmer ohne Team und ohne Land, auch ohne bestätigte Arbeit; die Webseite setzt sie symbolisch auf die Malediven |
| `GET /v1/projects` | Signierte Projektliste (`payload` + `signature`) |
| `GET /v1/projects/overview` | Projekte für die Webseite: ohne Entwickler-Eintrag, je Projekt Name, Beschreibung (de/en), öffentliche Qubic-ID (`address`), Webseite und `supporters {devices, connected, computing, its}` (Geräte, die dieses Projekt unterstützen / davon verbunden / davon gerade für das Projekt rechnend / Summe ihrer Leistungsanteile für das Projekt; Apps bis 0.0.6: nur Geräte im Modus „Für ein Projekt“, mit ihrer gesamten Leistung; Bedeutung wie `connectedDevices`, `computingDevices` und `reportedRate.its` in `/v1/map`, also ohne bestätigte Lösungen); Projekte ohne Adresse mit `pending: true` |
| `GET /v1/miner` | Signiertes Miner-Verzeichnis: erlaubte qli-Client-Version mit SHA-256, `mandatory` (Pflicht-Update laut qli, optional). Mit `MINER_AUTO=on` und neuerer Version bei GitHub zusätzlich `latest {version, mandatory, files}` (nicht signiert, Herkunft prüft die App) |
| `GET /v1/miner/status` | Nur zur Anzeige, nicht signiert: `approved {version, mandatory, auto}` (Version, die die Apps laden; `auto` = von GitHub übernommen), `latest {version, publishedAt, url, mandatory, notes, checkedAt}` (neueste bei GitHub), `updatePending` (neuere Version noch nicht freigegeben) |
| `POST /v1/devices/register` | Gerät anmelden (`publicKey`, `mode`, `address` oder `projectId`) |
| `GET /v1/me`, `PUT /v1/me` | Eigenes Profil (Team, Land) lesen oder ändern (signiert). Ein gesendeter `name` wird übergangen. `isOwner: false`: Das Gerät nutzt noch das Profil eines anderen Geräts derselben Adresse; ändert es etwas, bekommt es ein eigenes, das andere bleibt unverändert. Weltkarte: `showOnMap` und `country` (zwei Großbuchstaben); Stadt und Koordinaten werden nicht angenommen. |
| `PUT /v1/me/rate` | Aktuelle Leistung des Geräts melden (signiert): `{its, computing, projects}`; `its` 0 bis 1.000.000, `computing` (optional, `true`/`false`): Ein Miner rechnet, auch wenn noch kein Messwert da ist; fehlt es, zählt `its` über 0. `projects` (optional, höchstens 8): `[{id, its, computing}]`, alle unterstützten Projekte mit ihrem Anteil, auch wenn das Gerät pausiert; ersetzt die vorige Liste, fehlt es, gilt das Projekt aus der Anmeldung. Nur der letzte Wert bleibt gespeichert. Von der App selbst gemeldet und deshalb nicht überprüfbar: nur zur Anzeige, nie für die Rangliste |
| `POST /v1/me/transfer-code`, `POST /v1/me/claim` | Geräte derselben Adresse in einem Profil zusammenführen (signiert): Code vom Gerät, das das Profil verwaltet; danach verwaltet es das Gerät mit der Eingabe |

Signierte Anfragen tragen die Kopfzeilen `x-device-id`, `x-timestamp` und `x-signature`. Signiert wird mit dem Ed25519-Schlüssel des Geräts über `METHODE\nPFAD\nZEITSTEMPEL\nTEXT`. Der Zeitstempel muss aktuell sein und immer größer werden.

## Sicherheit

- Seeds werden erkannt und abgelehnt, nie gespeichert.
- Nur vom Pool bestätigte Arbeit zählt; die App kann nichts selbst melden.
- Weltkarte nur pro Land und nur zusammengefasst; keine Städte, keine Koordinaten. Teilnehmer ohne Team und Land erscheinen nur als Summe, symbolisch bei den Malediven.
- Die Webseite liefert nur eine feste Liste von Dateien aus (`/`, `/index.html`, `/worldmap.js`, `/guide.js`) und die Bilder der Anleitung (`/guide/<de|en>/<name>.png|gif`, beim Start einmal eingelesen, nur Kleinbuchstaben, Ziffern und Bindestrich im Namen), keine beliebigen Pfade aus `public/`.
- Höchstens 30 schreibende Anfragen pro Minute und IP, Anfragen höchstens 10 KB.

## Tests

```
npm test
```

## Noch offen

- Adapter für qubic.li: Schnittstelle für bestätigte Arbeit pro Alias bei qubic.li anfragen.
- Zweite, unabhängige Kursquelle zur Kontrolle: report.qubic.tools und CoinGecko haben dieselbe Herkunft (Qubics Stats-Dienst bezieht von CoinGecko).

## Neue Projekte aufnehmen (auch per Pull Request)

1. Eintrag in `projekte.json` ergänzen: `id`, `name`, `short` (Kürzel im Protokoll der App: 1–5 Großbuchstaben oder Ziffern, eindeutig, nicht `ICH`, `YOU`, `ENT` oder `DEV`; Pflicht außer beim Entwickler-Eintrag; steht auf der Webseite am Projektnamen), `description_de`, `description_en`, `website` (nur https), `address` (öffentliche Qubic-ID, 60 Großbuchstaben). Ist die Adresse noch unbekannt, `address` leer lassen: Das Projekt erscheint dann nur auf der Webseite mit „Adresse folgt“, nicht in der App.
2. Vorschläge aus der Community kommen als Pull Request mit genau dieser Änderung. Vor dem Merge prüfen, ob die Adresse wirklich zum Projekt gehört (Nachweis z. B. über die offizielle Webseite oder einen Kanal des Projekts).
3. Nach dem Merge `npm run projects:sign` ausführen (signiert nur die Projektliste; `npm run setup` signiert zusätzlich das Miner-Verzeichnis). Erst dieser Schritt signiert die Liste mit dem privaten Schlüssel; ein Pull Request allein kann also keine Adresse in die App bringen.
4. Den Ordner `config/` auf den Server kopieren. Der Server lädt die Liste jede Minute neu.

Bei *Projekt vorschlagen* verlinkt die Webseite auf das öffentliche Repository. Eine andere Adresse steht in `PROJECT_SUBMIT_URL` (`.env`), `off` blendet den Link aus.

