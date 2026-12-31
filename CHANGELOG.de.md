[English](CHANGELOG.md) · **Deutsch**

# Änderungen

Alle Teile (App, Dienst, Server, Begleit-App) tragen eine gemeinsame Versionsnummer nach [Semantic Versioning](https://semver.org/lang/de/). Bis 1.0.0 können sich Schnittstellen noch ändern.

## [Unreleased]

## [0.0.7] – 2026-12-31

- **Weltkarte der App zeigt alle Angemeldeten:** wie die Server-Webseite, sofort und unabhängig von bestätigten Lösungen (Länder nur mit Zustimmung, „Anonymous“ symbolisch bei den Malediven). Bisher blieb sie leer, solange qubic.li keine bestätigten Lösungen je Gerät liefert. Darüber stehen dieselben Kennzahlen wie oben auf der Server-Webseite, in gleicher Reihenfolge: *Epoche*, *Gerade verbunden*, *Rechnen gerade*, *Gesamtleistung*, *Angemeldete Geräte*.
- **Erklärungen hinter ⓘ werden nicht mehr abgeschnitten:** In der App verschwand ihr Text an vielen Stellen links hinter der Navigation. Er bleibt jetzt auf allen Seiten vollständig sichtbar.
- **Mehr Platz für den Inhalt:** Die Navigation der App ist schmaler, und die Weltkarte nutzt in schmalen Fenstern die volle Breite.
- **0 Lösungen verständlich erklärt:** Steht bei *Deine Lösungen* 0, sagt die Kachel jetzt dazu, dass qubic.li nach geleisteter Arbeit zahlt. Mehr dazu (Work Points) steht hinter dem ⓘ und im Benutzerhandbuch. Die Zählung selbst ist unverändert.
- **Flachere Kacheln auf der Startseite:** *Heute gerechnet* steht jetzt oben neben dem Zustand statt unter den Kernen. Beim *Tipp der Kolonie* steht die Uhrzeit neben dem Tipp und der Tipp für die nächste Stunde in einer Zeile darunter. Auch *Leistung*, *Deine Lösungen* und *Lösungen im Netzwerk* kommen mit einer Zeile unter dem Wert aus.
- **Server-Webseite übersichtlicher:** Oben steht jetzt in drei Sätzen, worum es geht; Serverstatus und Versionen stehen ganz unten. Auf dem Handy stehen die Kacheln zu zweit nebeneinander und die Team-Tabelle passt auf den Bildschirm. Die Spalte *Bestätigte Lösungen* erscheint erst, wenn qubic.li sie je Gerät liefert. Im Tab *Projekte* stehen die Erklärungen zu den Zahlen und zu den Kürzeln im App-Protokoll hinter einem ⓘ, die Zahlen in derselben Reihenfolge wie oben. Bei *Projekt vorschlagen* führt ein Link zum Repository.
- **Server-Webseite erklärt ihre Kennzahlen:** Hinter einem ⓘ in jeder Kachel steht, was *Epoche*, *Rechnen gerade*, *Gesamtleistung*, *Angemeldete Geräte* und *Gerade verbunden* bedeuten.
- **Projekte zählen alle Unterstützer:** Die Server-Webseite zeigt bei jedem Projekt jetzt auch Geräte, die ihm nur einen Teil der Kerne oder die Grafikkarte geben, zum Beispiel bei „für mich und ein Projekt“, und zwar mit dem Leistungsanteil für dieses Projekt. Bisher zählte nur, wer ausschließlich für ein Projekt eingerichtet war. Dafür melden die App und der Dienst dem Qubic@home-Server jede Minute zusätzlich, welche Projekte sie mit welcher Leistung unterstützen. Geräte mit App 0.0.6 oder älter zählen weiter wie bisher.

## [0.0.6] – 2026-12-30

- **Teams unter der Weltkarte, keine Rangliste mehr:** Die Ansicht *Rangliste* der App entfällt. Unter der *Weltkarte* stehen jetzt alle Teams mit Mitgliedern, aktueller Leistung und bestätigten Lösungen, ohne Plätze. Karte und Teams aktualisieren sich alle 30 Sekunden, solange die Ansicht offen ist.
- **Server-Webseite aktualisiert sich von selbst:** alle 15 statt 30 Sekunden, dafür nur, solange sie sichtbar ist. Gibt es eine neue Fassung der Seite, lädt sich eine offene Seite neu. Antwortet der Server kurz nicht, bleiben die letzten Werte stehen.
- **App ohne Namen von Personen:** Das Feld *Name (öffentlich)* entfällt. Der Reiter in den Einstellungen heißt *Team und Karte*.
- **Die App erkennt, ob die Kerne wirklich rechnen:** Nach dem Start meldet der qli-Client 0 it/s, bis der erste Auftrag fertig ist, meist nach 20 bis 25 Minuten. Bisher stand in dieser Zeit „in der Warteschlange“, obwohl der PC rechnete. Jetzt richtet sich die App bei den Kernen nach der CPU-Nutzung der Rechenprozesse und zeigt „Rechnet – erster Messwert meist nach 20 bis 25 Minuten“ und „–“ statt 0 it/s. „In der Warteschlange“ erscheint erst, wenn die CPU eine Minute lang ruht. *Heute gerechnet*, *Deine Lösungen pro Stunde* und der Hinweis nach 30 Minuten ohne Arbeit richten sich ebenfalls danach. Bei der Grafikkarte bleibt alles wie bisher.
- **Server-Webseite zählt rechnende PCs sofort:** Die App meldet dem Server zusätzlich, ob sie gerade rechnet. *Rechnen gerade* zählt einen PC damit schon vor dem ersten Messwert. Bei App 0.0.5 gilt weiter eine Leistung über 0.
- **Hinweis nach 30 Minuten ohne Arbeit:** Er verweist nicht mehr auf das Token, sondern sagt, dass es meist an qubic.li liegt und der Miner einfach weiterlaufen soll.

## [0.0.5] – 2026-12-30

- **Team und Land auf jedem PC frei wählbar:** Bisher konnte nur das erste Gerät einer Qubic-Adresse sie ändern, auf allen anderen waren die Felder gesperrt, auch nach einem Wechsel des Empfängers oder einer Neuinstallation. Jetzt übernimmt ein weiteres Gerät zunächst das vorhandene Profil und bekommt ein eigenes, sobald du dort etwas änderst. Das Profil der anderen Geräte bleibt dabei unverändert. Mit dem Übertragungscode nutzen PCs mit derselben Adresse wieder ein gemeinsames Profil.
- **Keine Namen von Personen mehr auf dem Server:** Er speichert keine Namen, zeigt keine an und hat früher eingetragene gelöscht. Das Feld *Name (öffentlich)* gibt es in der App 0.0.5 noch, es hat aber keine Wirkung. Die Rangliste nach Personen auf der Server-Webseite entfällt; der Tab *Teams* zeigt stattdessen die Plätze, sobald qubic.li bestätigte Lösungen liefert.
- Das Speichern anderer Einstellungen überschreibt das Team nicht mehr, wenn der Server beim Öffnen der Einstellungen nicht erreichbar war.
- **Gesamtleistung auf der Server-Webseite:** Eine neue Kachel zählt die aktuelle Leistung (it/s, Kerne und Grafikkarte) aller Geräte zusammen, und der Tab *Teams* zeigt sie je Team in einer eigenen Spalte, auch wenn nur ein Mitglied rechnet. Dafür melden die App und der Dienst für gemietete Server dem Qubic@home-Server einmal pro Minute ihre aktuelle Leistung, sonst nichts. Ältere App-Versionen melden sie nicht und fehlen in der Summe.
- **Gerade verbunden** zählt auch gemietete Server mit dieser Version.
- Die Server-Webseite und `/health` zeigen die Version des Servers.
- Die beiden Kurs-Kacheln auf der Server-Webseite sind entfallen; die App zeigt den Kurs weiter.
- **Leichterer Einstieg auf der Server-Webseite:** Ein Knopf **App herunterladen** ganz oben führt direkt zu den Downloads, und die Seite startet mit dem Tab *Teams*.
- **Server-Webseite zeigt live, was gerade läuft:** Die Kachel **Rechnen gerade** (statt *Gerade aktiv*) und jedes Projekt im Tab *Projekte* zeigen, wie viele Geräte rechnen, dazu je Projekt die verbundenen Geräte und die Leistung in it/s. Die Werte kommen aus den Meldungen der Apps, bestätigte Lösungen vom Pool sind dafür nicht nötig.
- Der Server schreibt den Stundenmittelwert der Gesamtleistung für eine spätere Kurve mit: nur Summen, keine Geräte oder Personen.

## [0.0.4] – 2026-12-30

Nur Server; die App bleibt bei 0.0.3.

- **Server-Webseite: Anmeldungen sind sofort sichtbar.** Neue Kacheln **Angemeldete Geräte** mit der Gesamtzahl und **Gerade verbunden** mit den Geräten, deren App läuft und sich in den letzten 15 Minuten beim Server gemeldet hat, beides unabhängig vom Pool. Auch die Weltkarte der Webseite zeigt sofort alle Angemeldeten (Länder nur mit Zustimmung), statt auf bestätigte Lösungen zu warten. Die Rangliste zählt weiter nur bestätigte Lösungen.
- **Gruppe „Anonymous“ auf der Server-Webseite:** Wer kein Team eingetragen hat, zählt dazu. Wer auch kein Land eingetragen hat, steht auf der Weltkarte der Webseite bei den Malediven, als symbolisch gekennzeichnet. Die App ist unverändert.
- Die Tabs *Teams* und *Weltkarte* der Server-Webseite erklären, wo man in der App ein Team oder Land einträgt.

## [0.0.3] – 2026-12-30

Erste öffentliche Version **0.0.3**.

- **Computer-App für Windows und Linux.** Holt den offiziellen Miner des Pools qubic.li (qli-Client) selbst, prüft Signatur (Ed25519) und SHA-256-Prüfsumme und rechnet mit den freigegebenen Kernen: ab Werk die Hälfte der logischen Prozessoren, immer; wahlweise nur, wenn der PC nicht benutzt wird, oder nach Zeitplan. Die Grafikkarte kann mitrechnen.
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
- **Rangliste und Weltkarte** zeigen nur Lösungen, die der Pool bestätigt hat. Bis qubic.li sie je Gerät bereitstellt, steht dort ein Hinweis statt Zahlen.
- **Projekte zum Start:** *Qubic Core Team* (`CORE`) und *Qubic Church* (`CHURC`).
- **Lizenz:** Der Quellcode steht unter der GNU General Public License v3.0 (`LICENSE`).
