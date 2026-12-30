[English](CHANGELOG.md) · **Deutsch**

# Änderungen

Alle Teile (App, Dienst, Server, Begleit-App) tragen eine gemeinsame Versionsnummer nach [Semantic Versioning](https://semver.org/lang/de/). Bis 1.0.0 können sich Schnittstellen noch ändern.

## [Unveröffentlicht]

- **Lizenz:** Der Quellcode steht jetzt unter der GNU General Public License v3.0 (`LICENSE`).

## [0.0.2] – 2026-12-30

- **Qubic Core-Entwicklerteam unterstützen.** Die öffentliche Qubic-ID des Teams steht jetzt in der signierten Projektliste, das Projekt (Kürzel `CORE`) ist damit in der App als Empfänger wählbar. Die App lädt die Liste vom Server, ein App-Update ist dafür nicht nötig.

## [0.0.1] – 2026-12-27

Erste öffentliche Version **0.0.1**.

- **Computer-App für Windows und Linux.** Holt den offiziellen Miner (qli-Client von qubic.li) selbst, prüft Signatur (Ed25519) und SHA-256-Prüfsumme und rechnet mit den freigegebenen Kernen: ab Werk die Hälfte der logischen Prozessoren, immer; wahlweise nur, wenn der PC nicht benutzt wird, oder nach Zeitplan. Die Grafikkarte kann mitrechnen.
- **Für wen.** Für mich (eigene Qubic-Adresse), für ein Projekt aus der signierten Projektliste, bis zu 2 weitere Empfänger mit fester Kernzahl und ab 6 freigegebenen Kernen 1 Kern für den Entwickler (bei der Einrichtung angezeigt, einstellbar, auch 0). Jeder Empfänger hat einen eigenen Miner.
- **Meine Rechner.** Weitere PCs im Netzwerk per Einmal-Code koppeln, gemietete Ubuntu-Server per SSH einrichten (Dienst `qubic-at-home-agent`), alle über TLS mit festem Zertifikat und signierten Befehlen steuern.
- **Überblick.** Laufendes Protokoll des Miners, Lösungen und Leistung, Epoche und Kurs, Rangliste und Teams, Weltkarte (nur Länder, nur mit Zustimmung), Auszahlungen mit Kursen und CSV-Export, Animationen *Neuronen* und *Gehirn*.
- **Server** als Docker-Image `andyqus/qubic-at-home` unter <https://qubic-at-home.qubic.tools> (ab Werk in die App eingebaut): signierte Projektliste und signierte Miner-Freigabe, Rangliste, Karte, Netzwerk- und Kursdaten.
- **Feste Projekt-Kürzel im Protokoll:** Jedes Projekt hat in der signierten Projektliste ein Kürzel (`short`, z. B. `CORE`, `CHURC`), das am Ende jeder Protokollzeile steht (`| CPU·CORE`). Die Server-Webseite zeigt es im Tab *Projekte* am Projektnamen, mit Erklärung von `ICH` und `ENT`. Neue Projektliste nur signieren: `npm run projects:sign`.
- **Anleitung** auf der Server-Webseite (Tab *Anleitung*, `#anleitung`): Herunterladen, Installation unter Windows und Linux, erster Start, Bedienung, häufige Fragen und Deinstallieren, mit Bildern und kurzen Animationen. Die Download-Knöpfe zeigen die neueste Version von GitHub.
- **Ertragsrechner von qubic.li.** Unter *Einstellungen › Info* öffnet **Rechner bei qubic.li** die Seite platform.qubic.li/earnings, die zeigt, was eine Leistung in it/s ungefähr einbringt. Die Anleitung auf der Server-Webseite erklärt im Abschnitt *Für wen*, wie man damit abschätzt, ob man für sich oder für ein Projekt rechnet.
- **Hinweis bei langem Warten auf den Pool.** Kommt über 30 Minuten keine Arbeit von qubic.li (auch über Neustarts des Miners hinweg), zeigen Startseite und Protokoll einen Hinweis, die Einstellungen im qubic.li-Konto zu prüfen (z. B. den Modus des Tokens).
- **Weniger Neustarts, ehrlichere Anzeige.** Nach jedem Neustart muss sich der Miner bei qubic.li neu anstellen. Deshalb hält er bei hoher Last erst nach 3 Minuten an (weiter nach 1 Minute Ruhe), im Akkubetrieb erst nach 2 Minuten, und mehrere Änderungen der Kernzahl führen nur zu einem Neustart. Die Startseite zeigt, seit wann der Miner in der Warteschlange steht, ob er beim Verteiler von qubic.li keinen Platz bekommt und wie lange heute wirklich gerechnet wurde. Warten zählt nicht mehr als Rechenzeit (*Deine Lösungen pro Stunde*).
- **Stromverbrauch in Watt.** Das Panel *Kerne* auf der Startseite zeigt, wie viel Strom der Prozessor und, solange sie mitrechnet, eine Nvidia-Grafikkarte gerade ziehen. Meldet der PC keine Werte, fehlt die Zeile.
- **Neue qli-Client-Versionen automatisch.** Der Server gibt eine neue Version aus den offiziellen qli-Releases bei GitHub direkt an die Apps weiter (mit den Prüfsummen von GitHub, ohne Freigabe von Hand, Schalter `MINER_AUTO`); mittwochs um den Epochenwechsel (11:50–13:00 UTC) prüfen Apps und Server alle 2 Minuten. Die Startseite zeigt **Neuer qli-Client …** neben dem Hinweis auf eine neue App-Version.
- Oberfläche und Dokumentation auf Deutsch und Englisch.
- Beta-Version: Abzeichen **Beta** neben der Versionsnummer; *Einstellungen › Info* und die Server-Webseite zeigen einen Haftungsausschluss mit allen Datenquellen.
