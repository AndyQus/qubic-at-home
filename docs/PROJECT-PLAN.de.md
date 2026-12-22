[English](PROJECT-PLAN.md) · **Deutsch**

# Qubic@home – Leitfaden für die Projektleitung

## Ziel

Mehr Miner für Qubic gewinnen, indem das Mitmachen so einfach und sinnstiftend wird wie bei SETI@home. Erfolg heißt: Menschen ohne Technikwissen installieren die App in unter zwei Minuten und bleiben dabei.

## Leitprinzip

Einfachheit zuerst. Jede Funktion muss die Frage bestehen: Versteht ein normaler Mensch sie ohne Anleitung? Wenn nicht, kommt sie nicht in die erste Version.

## Phasen

| Phase | Dauer | Ergebnis | Weiter nur, wenn |
| --- | --- | --- | --- |
| 1. Klären | 2–4 Wochen | qubic.li-Konto reaktiviert, Schnittstelle pro Adresse und Name angefragt, Erlaubnis zum Einbinden des Clients | Pool liefert bestätigte Daten |
| 2. Test zu Hause | 4–6 Wochen | Mining mit eigenem Rechner, Server lokal per `docker compose` | Alles läuft stabil auf dem eigenen PC |
| 3. Erste Version | 2–3 Monate | Windows- und Linux-App, Begleit-App, Rangliste, Karte, Projekte | 50 Testnutzer laufen stabil |
| 4. Öffentlicher Server | 1–2 Wochen | Docker-Instanz unter qubic-at-home.qubic.tools (Image `andyqus/qubic-at-home`) | Core-Team stellt Instanz bereit |
| 5. CCF-Vorschlag | 1 Epoche | Förderung der Weiterentwicklung und später Team-Töpfe | Computoren stimmen zu |

## Rollen

| Rolle | Wer |
| --- | --- |
| Projektleitung, Community, Pool- und Core-Team-Kontakt | andyqus |
| Entwicklung | andyqus mit Claude; später Freiwillige oder CCF-finanziert |
| Prüfer für Projekte in der Liste | zuerst andyqus, später eine Community-Gruppe |

## Kosten (grob, noch keine Angebote)

| Posten | Betrag |
| --- | --- |
| Code-Signatur Windows | ca. 300–600 € pro Jahr |
| Server | Docker-Instanz über qubic.tools (Core-Team) |
| Steuerberatung für die Texte | ca. 500–1.000 € einmalig |

## Risiken

| Risiko | Gegenmaßnahme |
| --- | --- |
| Gefälschte App mit Schadsoftware | Signierte Downloads, offizielle Seite, App fragt nie nach dem Seed |
| Falsche Projekte in der Liste | Adressnachweis per Kleinstüberweisung, Prüfung vor Freigabe |
| Ausgetauschte Projektadressen | Signierte Projektliste, Nutzer bestätigt jede Adressänderung |
| Betrug in der Rangliste | Nur vom Pool bestätigte Arbeit zählt, kein Geld pro Platz |
| Pool liefert keine Daten pro Name | Früh klären; notfalls nur Rangliste pro Adresse |
| Ältere PCs ohne AVX2 | Ehrliche Prüfung bei der Installation |

## Erweiterungen nach Version 1

| Erweiterung | Nutzen | Stand |
| --- | --- | --- |
| „Meine Rechner”: gemietete Server per IP einrichten und fernsteuern, mehrere Rechner in einer App | Erreicht Miner mit Servern im Rechenzentrum (meist Ubuntu ohne Bildschirm) | Umgesetzt (Installation per SSH aus der App). Getestet gegen Ubuntu 24.04 im Container; Test auf einem echten gemieteten Server steht aus. Details: [TECHNICAL.de.md](TECHNICAL.de.md) |
| Bildschirmschoner: zeigt im Leerlauf die wichtigsten Kernzahlen der App im gleichen Design (läuft, Kerne, Leistung, Epoche, Kurs, Auszahlungen) | Macht das Mitrechnen sichtbar, gerade dann, wenn der PC rechnet; Wiedererkennung wie bei SETI@home | Idee, Machbarkeit geprüft: machbar. Windows als echter Bildschirmschoner (`.scr`), Linux als Vollbild-Ansicht der App im Leerlauf. Details unten |

Einordnung: In der Oberfläche als eigener Bereich *Meine Rechner*. Wer nur einen PC hat, muss ihn nie öffnen; der Einstieg bleibt so einfach wie vorher.

Risiko: Viele Server-Anbieter verbieten Mining in ihren Geschäftsbedingungen. Die App lässt sich das vor jeder Installation bestätigen.

### Bildschirmschoner

Der Bildschirmschoner passt gut zur App: Er springt an, wenn niemand den PC benutzt, und genau dann rechnet der Miner (Leerlauf-Erkennung, ab Werk nach 30 Minuten). Er zeigt dieselben Kernzahlen wie die Startseite.

- **Windows:** Ein Bildschirmschoner ist dort eine normale Programmdatei mit der Endung `.scr`, die Windows mit festen Startparametern aufruft (Vorschau, Einstellungen, Vollbild). Er wird mit dem Installer mitgeliefert und lässt sich in den Windows-Einstellungen auswählen. Er rechnet selbst nichts, sondern liest nur die Zahlen der laufenden App.
- **Linux:** Es gibt keine einheitliche Schnittstelle für Bildschirmschoner (GNOME z. B. hat keine). Deshalb dort eine Vollbild-Ansicht der App, die sich im Leerlauf von selbst öffnet und bei Maus oder Tastatur schließt (abschaltbar in den Einstellungen).
- **Design:** Gleiche Web-Oberfläche und Farben wie die App, wenige große Zahlen, ruhige Bewegung gegen Einbrennen.
- **Grenzen:** Er darf kaum Rechenleistung oder Grafikkarte belasten, sonst bremst er den Miner. Bildschirmsperre und Kennwort beim Aufwachen bleiben Sache von Windows.
- **Technik:** Die App stellt ihre Kernzahlen nur lokal und nur lesend bereit (z. B. Schnittstelle auf `127.0.0.1` oder Statusdatei). Ohne laufende App zeigt der Bildschirmschoner einen Hinweis statt alter Zahlen.

## Offene Aufgaben

- [ ] qubic.li-Konto reaktivieren und Schnittstelle anfragen
- [ ] Erlaubnis zum Einbinden des qli-Clients schriftlich einholen
- [ ] Core-Team: Docker-Instanz und Subdomain anfragen
- [ ] Idee in der Qubic-Community vorstellen
- [ ] Steuertexte von einem Steuerberater prüfen lassen
- [ ] „Meine Rechner“ auf einem echten gemieteten Ubuntu-Server testen (Firewall des Anbieters, Port 7451)
- [ ] Bildschirmschoner: Kernzahlen festlegen (Vorschlag: läuft/pausiert, Kerne, Leistung, Epoche, Kurs, letzte Auszahlung, Empfänger)
- [ ] Bildschirmschoner: Entwurf im Design der App (Vollbild, wenige große Zahlen, Schutz gegen Einbrennen)
- [ ] Bildschirmschoner: App stellt die Kernzahlen lokal und nur lesend bereit
- [ ] Bildschirmschoner Windows: `.scr` bauen (Vorschau, Einstellungen, Vollbild) und im Installer mitliefern
- [ ] Bildschirmschoner Linux: Vollbild-Ansicht der App im Leerlauf, abschaltbar in den Einstellungen
- [ ] Bildschirmschoner: messen, dass er den Miner nicht spürbar bremst
- [ ] Bildschirmschoner: Benutzerhandbuch (`docs/USER-GUIDE.de.md`) und `docs/TECHNICAL.de.md` ergänzen, sobald umgesetzt
