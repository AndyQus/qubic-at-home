[English](GETTING-STARTED.md) · **Deutsch**

# Erste Schritte

## Für Anwender: 1 Minute

1. Installationsdatei herunterladen und doppelklicken.
2. Wählen, für wen dein PC rechnet:
   - **Für ein Projekt**: aus der Liste wählen (zum Beispiel die Qubic Core-Entwickler oder den Entwickler von Qubic@home), sonst nichts eingeben.
   - **Für mich**: deine Qubic-Adresse einfügen (nie den Seed).
3. Fertig. Die App holt den Miner selbst, trägt alle Einstellungen ein und rechnet ab sofort – standardmäßig immer, mit der Hälfte der logischen Prozessorkerne. Unter *Einstellungen › Wie viel und wann* kannst du das jederzeit ändern, zum Beispiel auf „Nur, wenn ich den PC nicht benutze".

Kein Konto, keine Registrierung, keine Konfigurationsdatei.

---

## Für dich als Betreiber: einmalig, 3 Befehle

Voraussetzung: Docker Desktop und Node.js sind installiert.

```powershell
cd qubic-at-home\server
npm run setup
```

Das Skript fragt einmal nach deiner Qubic-Adresse und erledigt dann alles selbst:

- Schlüssel erzeugen. Er liegt in `%USERPROFILE%\.qubic-at-home\`. Bitte einmal auf einen USB-Stick sichern.
- Neueste qli-Client-Version samt Prüfsummen von GitHub holen und signieren.
- Projektliste anlegen und signieren.
- Server mit Docker starten. Danach läuft er unter <http://localhost:8080>.

Dann die App bauen lassen:

```powershell
cd ..
git tag vX.Y.Z ; git push origin vX.Y.Z
```

GitHub baut die Installationsdateien für Windows und Linux selbst, sobald ein Tag wie `vX.Y.Z` (z. B. `v0.0.1`) hochgeladen wird (oder unter *Actions > Build > Run workflow*). Du findest sie nach etwa 15 Minuten unter *Actions*. Die Bauanleitung liegt in `.github/workflows/build.yml`. Schritt für Schritt zum Release: [README, Abschnitt „Release erstellen”](README.de.md#release-erstellen).

### Später

| Wann | Was |
| --- | --- |
| qubic.li veröffentlicht eine neue Version | `npm run setup` erneut ausführen. Die Apps übernehmen sie automatisch. |
| Neues Projekt aufnehmen | Eintrag in `server/projekte.json` ergänzen, dann `npm run setup`. |
| Adresse eines Projekts nachtragen | In `server/projekte.json` bei `address` eintragen, dann `npm run setup`. Projekte mit leerer Adresse erscheinen nicht in der App. |
| Öffentlichen Server aktualisieren | Nach Änderungen an Projekten oder der Miner-Freigabe: im Ordner `server` `.\publish-dockerhub.ps1 -Push`, dann auf dem Server `docker compose -f docker-compose.hub.yml pull && docker compose -f docker-compose.hub.yml up -d` (siehe [server/README.de.md](server/README.de.md#veröffentlichung-auf-docker-hub-qubic-at-homequbictools)). |
| Anderen Server verwenden | Ab Werk nutzen die Apps `https://qubic-at-home.qubic.tools`. Für einen anderen Server in GitHub unter *Settings > Variables* `AH_SERVER_URL` setzen und neu bauen. |

### Wenn etwas nicht klappt

| Anzeige | Lösung |
| --- | --- |
| „Docker konnte den Server nicht starten“ | Docker Desktop öffnen und `npm run setup` wiederholen. |
| „Signatur ungültig“ in der App | Die App wurde vor dem Setup gebaut. Neu bauen lassen (pushen). |
| „Server nicht erreichbar“ | Läuft der Server? <https://qubic-at-home.qubic.tools/health> (öffentlich) bzw. <http://localhost:8080> (lokal) im Browser öffnen. |
| „Wartet, bis du den PC nicht benutzt” | Du hast unter *Einstellungen › Wie viel und wann* „Nur, wenn ich den PC nicht benutze” gewählt. Standard ist „Immer”. |
