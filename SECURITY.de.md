[English](SECURITY.md) · **Deutsch**

# Sicherheitsrichtlinie

## Sicherheitslücke melden

Bitte Sicherheitslücken **nicht** als öffentliches Issue melden, sondern privat über GitHub: *Security › Report a vulnerability* in diesem Repository. Bitte angeben, was du gefunden hast, wo (möglichst Datei und Zeile) und wie man es nachvollzieht. Du bekommst so schnell wie möglich eine Antwort; ist die Korrektur veröffentlicht, wird der Fund auf Wunsch im [CHANGELOG](CHANGELOG.de.md) genannt.

Normale Fehler und Fragen sind als gewöhnliche Issues willkommen.

## Unterstützte Versionen

Korrekturen gibt es nur für das neueste Release. Qubic@home ist in früher Entwicklung (unter 1.0.0).

## Den Code prüfen

Der Code ist offen, damit jeder ihn prüfen kann, auch mit einer KI wie Claude. Am wichtigsten für das Vertrauen sind:

| Bereich | Wo |
| --- | --- |
| An welche Adresse jeder Miner rechnet und wie die Kerne verteilt werden (auch der Entwickler-Kern) | `app/core/src/split.rs`, `app/core/src/miner.rs`, `app/core/src/settings.rs` |
| Prüfung von Signatur und Prüfsumme des Miners und der Projektliste | `app/core/src/keys.rs`, `app/core/src/api.rs`, `app/core/src/miner.rs`, `app/signing-pubkey.txt`, `server/scripts/sign.js` |
| Fernsteuerung weiterer Rechner (Kopplung, festes TLS-Zertifikat, signierte Befehle, Einrichtung per SSH) | `app/core/src/host/`, `app/core/src/remote.rs`, `app/core/src/pairing.rs`, `app/src-tauri/src/ssh.rs`, `app/agent/install.sh` |
| Server-API und Prüfung der Eingaben | `server/src/` |

Die App fragt nie nach einem Seed. Wer im Namen von Qubic@home nach deinem Seed fragt, ist ein Betrüger.
