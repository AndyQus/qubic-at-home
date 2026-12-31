[English](USER-GUIDE.md) · **Deutsch**

# Qubic@home – Anleitung für Anwender

Mit Qubic@home rechnet dein Computer in seiner freien Zeit an einer offenen KI mit. Du brauchst dafür kein Technikwissen.

## In drei Schritten loslegen

1. **Herunterladen und starten.** Lade das Programm von der offiziellen Seite und führe es aus. Es prüft selbst, ob dein Computer geeignet ist.
2. **Wählen, für wen du rechnest.** Du kannst einen oder beide Haken setzen.
   - *Für mich*: Gib deine Qubic-Adresse ein. Dorthin gehen deine Belohnungen. Hast du ein Konto bei qubic.li, kannst du darunter bei *Ich habe ein Konto bei qubic.li* dein persönliches Token eintragen (freiwillig, siehe *Häufige Fragen*).
   - *Für ein Projekt*: Wähle ein Projekt aus der Liste, z. B. Entwickler, die du unterstützen möchtest.
   - *Beides*: Die Kerne werden zunächst halb und halb aufgeteilt. Das änderst du später unter *Einstellungen > Für wen*.
   - *Den Entwickler AndyQus unterstützen* ist angehakt: Ab 6 freigegebenen Kernen rechnet 1 Kern für den Entwickler AndyQus. Du kannst das jederzeit ändern.
3. **Auf „Mitmachen“ klicken.** Fertig. Das Programm startet ab jetzt mit dem Computer und läuft als kleines Symbol neben der Uhr.

## Was du siehst

Das Fenster öffnet sich fast bildschirmfüllend, mit etwas Abstand zum Rand und ohne die Taskleiste zu verdecken, höchstens aber so groß wie auf einem 26-Zoll-Monitor (1920 × 1200). Auf sehr großen oder breiten Monitoren (z. B. 49 Zoll) steht es deshalb mittig und lässt links und rechts Platz. Größer ziehen oder maximieren kannst du es jederzeit.

**Neue Version:** Gibt es auf GitHub eine neuere Version der App, steht auf der Startseite rechts neben der Statusanzeige ein gelber Hinweis **Neue Version …** (ein Klick öffnet *Einstellungen › Info* mit dem Knopf **Herunterladen**) und links unter der Versionsnummer **Neue Version … ↗** (ein Klick öffnet die Download-Seite direkt im Browser); dort lädst du die Installationsdatei herunter und installierst sie über die alte. Deine Einstellungen bleiben erhalten. Die App prüft beim Start und danach jede Stunde, auch wenn sie die ganze Zeit läuft, installiert aber nichts von selbst.

**Neuer qli-Client:** Direkt daneben erscheint ein zweiter gelber Hinweis **Neuer qli-Client …**, wenn qubic.li einen neueren Mining-Client veröffentlicht hat als den, der gerade rechnet (ein Klick öffnet *Einstellungen › Info*). Du musst nichts tun: Die App installiert den neuen Client selbst, meist innerhalb weniger Minuten (mittwochs um den Epochenwechsel um 12:00 UTC prüft sie alle 2 Minuten). Sobald er rechnet, verschwindet der Hinweis.

**ⓘ-Symbole:** An vielen Stellen siehst du ein kleines rundes **ⓘ**. Fahr mit der Maus darüber (oder drücke die Tabulatortaste, um es anzusteuern) – dann erscheint eine kurze Erklärung. So bleibt die Oberfläche übersichtlich, und ausführlichere Hinweise sind trotzdem jederzeit griffbereit.

Links unten in der Navigation stehen dein Team, darunter die installierte Version mit dem gelben Abzeichen **Beta** (Qubic@home ist noch eine Beta-Version: Funktionen können sich ändern, Fehler sind möglich) und ganz unten der Sprachumschalter **Deutsch | English** (wirkt sofort und wird gespeichert).

- **Start** (von oben nach unten):
  - ob dein Computer gerade rechnet, mit zwei Knöpfen oben rechts: *CPU pausieren* / *CPU weiter* und, wenn die Grafikkarte mitrechnen soll, *GPU pausieren* / *GPU weiter*. Ein angehaltener Teil ist gelb (*CPU weiter* / *GPU weiter*), ein rechnender grün. Beide sind unabhängig: Pausierst du die Grafikkarte, rechnen die Kerne ohne Unterbrechung weiter und umgekehrt. Hast du über das Symbol neben der Uhr alles angehalten, zeigen beide „weiter“; ein Klick startet nur diesen Teil. Neben dem Zustand steht, was die Grafikkarte gerade tut, z. B. „Grafikkarte rechnet“ oder „Grafikkarte: ruht, ein Programm läuft im Vollbild“. Rechnet sie mit, steht unter der Leistung, wie viel davon von den Kernen und wie viel von der Grafikkarte kommt. „Rechnet – erster Messwert meist nach 20 bis 25 Minuten“ heißt: Die Kerne arbeiten schon, der erste Auftrag ist aber noch nicht fertig; bis dahin steht bei der Leistung „–“. „Läuft – in der Warteschlange seit 12 Min“ heißt: Der Miner und seine Rechenprozesse laufen, aber qubic.li schickt gerade keine Aufgaben und die CPU ruht. Ein paar Minuten sind normal, siehe *Häufige Fragen*. „Kein Platz beim Verteiler von qubic.li“ heißt: Der Miner bekommt dort keine Verbindung, weil der Verteiler voll oder nicht erreichbar ist; er versucht es von selbst weiter;
  - ein gelber Hinweis, wenn es einen neuen Mining-Client gibt: „Neuer Mining-Client … wird installiert“ (danach startet der Miner kurz neu) und anschließend einen Tag lang „Mining-Client aktualisiert: alt → neu“. Du musst nichts tun. Bei „(Pflicht-Update)“ verlangt qubic.li die neue Version, meist für die neue Epoche;
  - darunter **Kerne** ⓘ mit der Zeile **Heute gerechnet: 3 Std 10 Min von 4 Std** (so lange hat dieser PC heute wirklich gerechnet, von der Zeit, in der der Miner lief; der Rest war Warten auf Aufgaben, Pausen zählen nicht mit) und darüber zum Beispiel **CPU 65 W · GPU 180 W** (so viel Strom ziehen Prozessor und Grafikkarte gerade, mit allen laufenden Programmen; an der Steckdose ist es mehr, weil Mainboard, Lüfter, Bildschirm und Netzteil fehlen; die Grafikkarte erscheint nur bei Nvidia und solange sie mitrechnet; meldet dein PC keine Werte, fehlt die Zeile, das ist bei vielen Linux-PCs und virtuellen Servern normal), **Leistung** (it/s) mit einer kleinen Kurve der letzten 10 Minuten daneben, **Deine Lösungen (Epoche)** ⓘ (alle Lösungen dieses PCs in der laufenden Epoche; die Zahl bleibt auch nach einem Neustart von Miner oder App erhalten und beginnt erst mit der neuen Epoche wieder bei 0; steht dort 0, erinnert eine Zeile daran, dass qubic.li nach Work Points zahlt, siehe *Häufige Fragen*), **Epoche** ⓘ mit Balken und Restzeit bis Mittwoch 12:00 Uhr UTC, **Kurs** ⓘ;
  - die Aufgabe, an der das ganze Netzwerk gerade trainiert (Überschrift z. B. „Bitcoin-Richtung, Stunde für Stunde“), in kleinen Kacheln wie in der Zeile darüber. Hinter jedem **ⓘ** steht eine kurze Erklärung: Fahr mit der Maus darüber oder tippe es an (auch mit der Tabulatortaste erreichbar). Das ⓘ neben der Überschrift erklärt, wie die Aufgabe funktioniert.

    | Kachel | Was sie zeigt |
    | --- | --- |
    | Tipp der Kolonie jetzt | gemeinsame Vorhersage aller Miner (nicht die deines PCs) für die laufende Stunde, ▲ steigt oder ▼ fällt; darunter die Uhrzeit und der Tipp für die Stunde danach |
    | Höchstens Fehler (von 8.760) | so oft darf ein Netz über ein Jahr Stundenwerte falsch liegen, um angenommen zu werden |
    | Live-Stunden dieser Epoche | wie viele echte, neue Bitcoin-Stunden schon in die Bewertung eingeflossen sind (von 168) |
    | Lösungen im Netzwerk (Epoche) | alle angenommenen Netze aller Miner; darunter **Dein PC** (dieselbe Zahl wie oben bei „Deine Lösungen“) und dein **Anteil**, z. B. „1 : 193.436“ = etwa eine von 193.436 Lösungen stammt von deinem PC |
    | Deine Lösungen pro Stunde | Schnitt über die Zeit, die dein PC in dieser Epoche wirklich gerechnet hat (ohne Warten auf Aufgaben), erst ab 1 Stunde Rechenzeit; darunter der aktuelle Wert des ganzen Netzwerks |

    Alle Zahlen gelten für die laufende Epoche. Kurz nach dem Epochenwechsel steht unter „Lösungen im Netzwerk“: „Netzwerkzahlen der neuen Epoche kommen in wenigen Minuten“.
  - *Was dein PC gerade macht*: links immer die letzten 13 Zeilen aus dem Protokoll des Miners. Neue Zeilen schieben sich etwa eine pro Sekunde von unten herein, ein paar Sekunden nach dem echten Protokoll. Die Zeilen des Miners sind grün. Am Zeilenanfang steht **[CPU]** oder **[GPU]**, je nachdem, ob die Zeile von den Prozessorkernen oder von der Grafikkarte kommt. Gelbe Zeilen kommen von Qubic@home selbst, z. B. warum der Miner angehalten oder mit anderer Kernzahl neu gestartet wurde. **Konsole öffnen** zeigt das vollständige Protokoll live in einem eigenen Fenster (Windows: PowerShell, Linux: Terminal). Das Fenster kannst du jederzeit schließen, der Miner rechnet weiter. Rechts daneben die Animation, die du unter *Einstellungen › Info* gewählt hast: **Neuronen** oder **Gehirn** (siehe unten); ein Klick darauf zeigt sie groß.
  - *Alle deine Rechner*, wenn du gemietete Server eingerichtet hast;
  - ganz unten, für wen du rechnest, wenn du für ein Projekt rechnest oder aufteilst. Was du erhalten hast, steht unter *Auszahlungen*.
- **Neuronen** oder **Gehirn** (zweiter Menüpunkt): Welche der beiden Animationen du siehst, wählst du unter *Einstellungen › Info › Animation* mit einem Knopf. Der Menüpunkt und die Überschrift heißen wie die gewählte Animation; die Stufe (*Lebhaft*, *Sparsam*, *Standbild*) gilt für beide.
- **Neuronen:** ein lebendiges Bild davon, was deine Rechner tun. Aigarth-Miner trainieren neuronale Netze; die Animation zeigt ein solches Netz mit 10.000 Neuronen, von den Eingängen (links) bis zum Ausgang (rechts). Aussehen und Idee stammen vom „ann-visualizer“ von Christos Dukakis, einem der ersten Werkzeuge der Qubic-Community; der Link neben der Überschrift öffnet sein Projekt im Browser. Es ist ein **Beispielnetz, nicht das echte Netz deines Miners** – das gibt der Miner nicht heraus. Echt ist, was es antreibt:
  - **Alle deine Rechner bauen gemeinsam** an dem Netz, von links nach rechts. Je mehr sie zusammen leisten (it/s), desto schneller, aber bewusst langsam wie damals: bei 1.000 it/s etwa 3 Minuten je Netz, sehr kräftige Rechner etwa 1 Minute, schwache bis zu 10 Minuten.
  - **Jeder Rechner hat eine Farbe:** dieser PC rot, die weiteren cyan, orange, grün, blau, pink … Die Legende unten links zeigt Farbe, Name, Leistung, Kerne und Lösungen der Epoche je Rechner (auf der Startseite nur, wenn du mehrere Rechner hast). Wer mehr leistet, baut mehr Neuronen, seine Farbe ist häufiger zu sehen.
  - **Grau** sind alle Neuronen und Verbindungen, **farbig** alles, wovon die Spitze des Netzes abhängt. Neuronen, die neu dazukommen, pulsieren auf.
  - Ist ein Netz fertig, bleibt es kurz stehen, dann beginnt ein neues – wie der Miner, der ständig neue Netze ausprobiert.
  - **Findet ein Rechner eine Lösung**, leuchtet das Rote als Welle in seiner Farbe auf, eine **abgelehnte Lösung** lila. Der Aufbau läuft dabei weiter: Das Netz wandert immer bis ganz rechts, verblasst dann in etwa 10 Sekunden und ein neues beginnt.
  - **Maus über einem Neuron** (große Ansicht): gelb, wovon es abhängt; lila, was davon abhängt; dazu seine Nummer.
  - Rechnet kein Rechner, ist das Bild gedimmt und steht still. Als „rechnet“ zählt nur ein Rechner, der Leistung meldet: Läuft der Miner, steht aber bei 0 it/s oder „–“ (z. B. nach dem Start, bis der erste Messwert da ist, oder wenn der Pool gerade keine Arbeit verteilt), wächst das Netz nicht.
  - **Stufe** (Knöpfe oben rechts, gilt auch für die Startseite, wird gespeichert): **Lebhaft** – volle Animation wie im Original; **Sparsam** – das Netz wächst weiter, Farben und Lösungen bleiben echt, aber ohne Pulsieren beim Aufbau; **Standbild** – das fertige Netz ohne Bewegung, braucht keine Rechenzeit.
- **Gehirn:** ein Blick ins Innere eines Gehirns, über die ganze Fläche – wie hineingezoomt. Ein Sinnbild dafür, dass deine Rechner neuronale Netze trainieren, nicht das echte Netz deines Miners.
  - **Zu sehen:** ein schwarzer Raum, darin rund 1.000 Neuronen als kleine Kugeln (vorn größer und heller, hinten kleiner und blasser), ein feines Geflecht aus Verbindungen und einige lange Nervenbahnen, die über den Rand hinauslaufen – alles in dezentem Rot wie bei der Neuronen-Animation. Die Blitze darüber leuchten grell.
  - **Neuronen feuern:** Ein Neuron leuchtet auf, helle, verästelte Lichtblitze zucken zu seinen Nachbarn, die weiterfeuern können. Trifft ein Blitz eine Nervenbahn, rast er an ihr entlang quer durchs Bild.
  - **Wie viel feuert, folgt der Leistung** aller deiner Rechner zusammen, aber gestaucht: Ein Notebook mit ein paar hundert it/s zeigt ruhige, gut sichtbare Aktivität (etwa 6 Impulse je Sekunde), ein normaler PC mit 1.000 it/s etwa 10, ein sehr starker Rechner mit 100.000 it/s flackert stark (etwa 26, mit langen Kaskaden und öfter über die Nervenbahnen). Oben rechts steht, wie viele Impulse es gerade sind.
  - **Farben:** Die Blitze leuchten grell in der Farbe des Rechners, der sie antreibt, mit aufgehelltem Kern: dieser PC im kräftigen Rot wie bei der Neuronen-Animation, weitere Rechner cyan, orange, grün, blau, pink … (dieselben Farben wie bei *Neuronen* und in der Legende). Das Netz darunter ist gedämpft rot, die Blitze heben sich hell davon ab. **Alle deine Rechner zählen zusammen:** Ihre Leistung wird addiert, je mehr Rechner laufen, desto mehr feuert das Gehirn, und wer mehr leistet, ist häufiger zu sehen.
  - **Lösung:** eine goldene Welle läuft von einem Punkt aus durch das ganze Bild, mit Blitzen. **Abgelehnte Lösung:** eine schwache lila Welle.
  - Rechnet kein Rechner, ist das Bild gedimmt und still. *Sparsam* zeigt halb so viele Impulse mit weniger Bildern je Sekunde, *Standbild* nur das ruhende Bild.

  Die Werte der anderen Rechner holt die App alle 15 Sekunden; eine Lösung dort erscheint also mit etwas Verzögerung. Die Animation braucht wenig Rechenzeit (Lebhaft etwa 2 % eines Prozessorkerns, Sparsam etwa 1 %) und hält an, sobald du eine andere Seite öffnest oder das Fenster minimierst. Hast du in Windows oder Linux „Animationen ausschalten“ bzw. „weniger Bewegung“ eingestellt, zeigt sie nur das fertige Netz als Standbild.
- **Weltkarte:** wie viele Teilnehmer aus jedem Land angemeldet sind, auch wenn sie gerade nicht rechnen. Darüber stehen dieselben Kennzahlen aller Teilnehmer wie oben auf der Server-Webseite: *Epoche*, *Gerade verbunden*, *Rechnen gerade*, *Gesamtleistung* und *Angemeldete Geräte*, jeweils mit Erklärung hinter dem ⓘ. Teilnehmer ohne Team und ohne Land stehen als „Anonymous (symbolisch)“ bei den Malediven, das ist nicht ihr Standort. Die Karte zeigt alle Länder mit ihren Grenzen; Länder mit Teilnehmern sind grün, je kräftiger, desto mehr Teilnehmer. Fährst du mit der Maus über ein Land, siehst du Namen und Anzahl. Sehr kleine Länder (z. B. Singapur, Liechtenstein) erscheinen als Punkt. Nur mit deiner Zustimmung und nur das Land: keine Stadt, kein Standort, kein Name. **Auf der Serverseite öffnen ↗** unter der Karte zeigt dieselbe Karte im Browser.
- **Auszahlungen** (nur im Modus „Für mich“):
  - oben vier Kacheln: **Erhalten dieses Jahr** (Wert in EUR, darunter Menge in QUBIC, Anzahl Eingänge, in Deutschland wie viel Prozent der Freigrenze von 256 € erreicht sind), **Erhalten diesen Monat**, **Erhalten insgesamt** (seit wann die App mitzählt) und **Letzte Auszahlung**;
  - **Nach Jahr und Monat**: Oben rechts wählst du das Jahr, jeder Knopf zeigt die Jahressumme. Die Balken zeigen den Wert in EUR je Monat; fahr mit der Maus über einen Balken (oder wähle ihn mit der Tabulatortaste), dann siehst du Wert, Menge und Anzahl Eingänge. Darunter stehen dieselben Zahlen als Tabelle mit der Summe des Jahres. Ein * beim Wert heißt: Für mindestens einen Eingang fehlt noch der Kurs, er zählt beim Wert erst mit, wenn der Kurs nachgetragen ist;
  - **Alle Eingänge**: jede einzelne Auszahlung mit Datum, Menge und Wert; *Als CSV speichern* exportiert sie für die Steuer.
- **Teams** (unter der Weltkarte): alle vorhandenen Teams mit Mitgliedern, aktueller Leistung und bestätigten Lösungen der Epoche, ohne Plätze und ohne einzelne Personen. „Anonymous“ sind alle ohne Team. Solange qubic.li keine bestätigten Lösungen je Gerät bereitstellt, steht in dieser Spalte „–“. Karte und Teams aktualisieren sich alle 30 Sekunden, solange die Ansicht offen ist. Steht dort „Noch keine echten Daten vom Pool“, läuft der Server im Demo-Modus; die App zeigt dann absichtlich keine Teams. **Teams auf der Serverseite öffnen ↗** öffnet die Teams auf der Webseite des Servers im Browser.
- **Einstellungen** in fünf Tabs:
  - *Wie viel und wann*: Kerne, *Grafikkarte mitrechnen lassen* (ab Werk aus, darunter die erkannte Karte) mit *Grafikkarte nur, wenn ich den PC nicht benutze* (ab Werk an), *Grafikkarte ruht, solange ein Programm im Vollbild läuft* (ab Werk an) und *Wartezeit, bevor die Grafikkarte startet* (ab Werk 10 Minuten, 1 bis 120), *Wann?*: immer (ab Werk), nur, wenn ich den PC nicht benutze, oder nach Zeitplan. Die eingestellten Kerne gelten immer, sobald gerechnet wird. *Minuten ohne Eingabe* (ab Werk 30: so lange darf niemand Maus oder Tastatur benutzt haben, bis die App im Modus „Nur, wenn ich den PC nicht benutze“ startet; einstellbar von 1 bis 120), Pause im Akkubetrieb (2 Minuten nach dem Abziehen des Stromkabels, damit kurzes Umstecken nicht stört) oder bei hoher Last (wenn andere Programme 3 Minuten lang durchgehend viel rechnen; weiter geht es nach 1 Minute Ruhe; beide Pausen ab Werk aus). Eine neue Kernzahl gilt bei laufendem Miner nach etwa 20 Sekunden: So führen mehrere Änderungen hintereinander nur zu einem Neustart. Ebenso einstellbar: Energiesparmodus verhindern, solange gerechnet wird, Start mit dem Computer und darunter *Fenster dabei gleich anzeigen* (ab Werk an: Startet die App mit Windows oder Linux, erscheint das Fenster sofort im Vordergrund; ohne Haken läuft sie nur als Symbol neben der Uhr).
  - *Für wen*: Empfänger, Kerne für bis zu 2 weitere Empfänger, Kerne für den Entwickler und für wen die Grafikkarte rechnet.
  - *Team und Karte* (bis Version 0.0.5 *Name, Team und Karte*; der Name dort hat keine Wirkung mehr): Team, Land und ob du auf der Weltkarte mitgezählt wirst. Das kannst du auf jedem PC selbst eintragen, siehe [Mehrere PCs, ein Profil oder mehrere](#mehrere-pcs-ein-profil-oder-mehrere). Beim Team wählst du aus der Liste aller Teams, die es schon gibt (mit Anzahl der Mitglieder), oder „Eigenes Team anlegen …“ und gibst einen neuen Namen ein. Schreibst du einen vorhandenen Namen nur anders groß oder klein, landest du im vorhandenen Team.
  - *Server*: Adresse des Qubic@home-Servers, Protokoll des Miners.
  - *Info*: installierte Version, **Neueste App-Version** (bei einer neueren Version mit dem Knopf **Herunterladen**, der die Download-Seite bei GitHub öffnet) und darunter **Jetzt prüfen**, der sofort nachsieht, ob es eine neuere App-Version gibt; durch eine Linie getrennt die Version des Miners (während einer Aktualisierung „alt → neu“), **Neueste Version bei qli** mit „freigegeben“ oder „noch nicht freigegeben“, der Knopf **Jetzt prüfen** (holt eine freigegebene neue Version sofort statt erst innerhalb der nächsten Stunde) und **Was bringen meine it/s?** mit dem Knopf **Rechner bei qubic.li** (öffnet platform.qubic.li/earnings im Browser: Dort gibst du die Leistung von der Startseite ein und siehst, was sie ungefähr pro Epoche einbringt, für dich oder für ein Projekt; Schätzung von qubic.li, ohne Stromkosten); nach einer weiteren Linie die Adresse des Servers (ein Klick öffnet seine Webseite im Browser: Teams, vorgestellte Projekte und Weltkarte aller Teilnehmer), Verbindung zum Server, Prozessor, Grafikkarte, **Animation** (Knöpfe *Neuronen* und *Gehirn*, ab Werk *Gehirn*; gilt sofort, ohne Speichern) und ein Knopf zur Projektseite bei GitHub (Anleitung, Neuigkeiten, neue Versionen, Hilfe). Darunter nennt der Kasten **Hinweise und Datenquellen**, woher die Daten in der App stammen (Qubic@home-Server, rpc.qubic.org, report.qubic.tools, Europäische Zentralbank, qubic.li, GitHub, Natural Earth), und dass Qubic@home ein unabhängiges Community-Projekt in der Beta-Phase ist, ohne Gewähr und ohne Finanz- oder Steuerberatung.

## Wichtig für deine Sicherheit

- Qubic@home fragt **nie** nach deinem Seed. Wer danach fragt, ist ein Betrüger.
- Lade das Programm nur von der offiziellen Seite.
- Der Computer bleibt flüssig: Das Programm rechnet mit niedriger Priorität und nur mit so vielen Kernen, wie du einstellst (ab Werk die Hälfte). Soll es nur rechnen, wenn du den Computer nicht benutzt, wähle unter *Wie viel und wann* „Nur, wenn ich den PC nicht benutze“.

## Neuer Computer

Gib auf dem neuen Computer dieselbe Qubic-Adresse ein. Er übernimmt dann Team und Land, die zu dieser Adresse schon eingetragen sind.

### Mehrere PCs, ein Profil oder mehrere

Die Qubic-Adresse bestimmt nur, wohin ausgezahlt wird. Team und Land gehören zum Gerät:

- **Gemeinsames Profil:** Ein weiterer PC mit derselben Adresse nutzt zunächst das vorhandene Profil. Alle diese PCs zählen im Team als ein Mitglied.
- **Eigenes Profil:** Ändere auf dem PC unter *Einstellungen › Team und Karte* das Team, das Land oder den Haken für die Weltkarte und klicke auf *Speichern*. Er erscheint dann als eigener Teilnehmer im Team und auf der Karte. Die anderen PCs behalten ihr Profil.
- **Wieder zusammenlegen:** Klicke auf dem PC, dessen Team und Land gelten sollen, auf *Übertragungscode erzeugen* und gib den Code innerhalb von 15 Minuten auf dem anderen PC ein. Beide brauchen dieselbe Qubic-Adresse. Danach änderst du das gemeinsame Profil auf dem PC, auf dem du den Code eingegeben hast.

Rechnest du für ein Projekt, hat jeder PC immer sein eigenes Profil. Gemietete Server haben keine eigene Eingabe für Team und Land: Rechnen sie für deine Adresse, nutzen sie das Profil, das zuerst zu dieser Adresse eingetragen wurde.

## Steuern (nur Deutschland)

Mit deutscher Ländereinstellung warnt die App, bevor die Freigrenze von 256 € im Jahr erreicht ist, und erstellt am Jahresende eine Datei für die Anlage SO. Das ist eine Hilfe, keine Steuerberatung. In anderen Ländern speichert die App nur die Daten (Datum, Menge, Kurs in EUR und USD).

## Häufige Fragen

**Verdiene ich damit Geld?** Wahrscheinlich wenig, oft weniger als der Strom kostet. Die App zeigt dir das ehrlich. Man macht mit, weil man die Sache unterstützen will, wie damals bei SETI@home.

**Geht es auf dem Handy?** Minen nicht, weil Apple und Google das verbieten. Eine Begleit-App, mit der du alles ansehen und deine Computer steuern kannst, ist geplant, aber noch nicht verfügbar.

**Muss ich den Miner selbst aktualisieren?** Nein. Die App und die Dienste auf deinen Servern holen neue Versionen des qli-Clients selbst, sobald qubic.li sie veröffentlicht: stündlich, mittwochs alle 10 Minuten und um den Epochenwechsel (11:50–13:00 UTC) alle 2 Minuten, oder sofort mit *Jetzt prüfen*. Die alte Version rechnet weiter, bis die neue geladen und geprüft ist; dann startet der Miner einmal neu. Das geht auch mitten in einer Epoche.

**Was heißt „wird automatisch installiert“ und „noch nicht freigegeben“?** Die App lädt qli-Clients nur aus den offiziellen Releases von qubic.li bei GitHub und prüft die Prüfsumme jeder Datei. *Wird automatisch installiert*: Die neueste Version kommt direkt von dort. *Noch nicht freigegeben*: Der Betreiber deines Qubic@home-Servers hat die automatische Übernahme abgeschaltet, oder GitHub liefert für diese Version keine Prüfsumme; dann wartet die App, bis der Betreiber sie geprüft und signiert hat. So oder so kann niemand der App ein fremdes Programm unterschieben.

**Kann ich mehrere Rechner verwalten?** Ja, unter *Meine Rechner*: andere PCs in deinem Netzwerk (Windows oder Linux, gekoppelt per Code) und gemietete Server, so viele du willst. Siehe „Mehrere Rechner: PCs im Netzwerk und gemietete Server“ unten.

**Rechnen alle meine Rechner für dieselbe Qubic-Adresse? Wie unterscheide ich sie dann?** Ja. Neu hinzugefügte Rechner haben den Haken *Wie dieser PC* und rechnen damit für dieselbe öffentliche ID (Qubic-Adresse) wie dein PC. Beim Pool meldet sich trotzdem jeder Rechner mit einem eigenen, automatisch vergebenen Namen an (zum Beispiel `ah3k9x7m2q`). Er steht in der Detailansicht unter *Name beim Pool*. In der App unterscheidest du die Rechner an ihrem Namen in der Liste: Ohne eigene Eingabe ist das der Rechnername (zum Beispiel `WOHNZIMMER-PC`), ändern kannst du ihn jederzeit. Die Auszahlungen gehen gesammelt an deine Adresse.

**Ich habe „Immer“ und 16 Kerne eingestellt, aber der Task-Manager zeigt nur ab und zu volle Last. Warum?** „Immer“ legt nur fest, *wann* gerechnet wird. *Pause, wenn andere Programme viel rechnen* und *Pause im Akkubetrieb* unter *Wie viel und wann* greifen trotzdem, wenn du sie eingeschaltet hast (ab Werk sind beide aus). Nach jeder Pause startet der Miner neu und muss sich bei qubic.li wieder anstellen, das dauert meist einige Minuten. Deshalb greift die Pause bei hoher Last erst, wenn andere Programme 3 Minuten lang durchgehend viel rechnen, und endet nach 1 Minute Ruhe. Die Pause im Akkubetrieb beginnt 2 Minuten nach dem Abziehen des Stromkabels. Den Grund siehst du neben dem Punkt oben auf der Startseite und als gelbe Zeile im Protokoll. Soll der PC durchgehend voll rechnen, lass beide Haken aus. Außerdem zählt die App logische Prozessoren (Threads): Bei einer CPU mit 32 Threads sind 16 die Hälfte.

**Der Task-Manager zeigt „Qubic@home“ mit viel CPU. Braucht die App so viel?** Nein. Der Task-Manager zählt den Miner zur App, weil die App ihn startet. Klappst du den Eintrag auf, siehst du `qli-Client` und `qli-worker-…`: Das ist die eigentliche Rechenarbeit. Die App selbst mit ihrem Fenster braucht im Schnitt etwa 1–2 % CPU.

**Mein PC geht in den Energiesparmodus, obwohl der Miner rechnet. Was tun?** Windows zählt nur Maus und Tastatur als Aktivität, nicht die Rechenlast. Deshalb gibt es unter *Wie viel und wann* den Haken *Energiesparmodus verhindern, solange gerechnet wird* (ab Werk an). Solange der Miner rechnet, bleibt der PC wach; der Bildschirm darf trotzdem ausgehen. Ruht der Miner (Pause, außerhalb des Zeitplans, Akkubetrieb, App beendet), gilt wieder deine normale Energiespar-Einstellung von Windows, und auch Wake-on-LAN funktioniert wie gewohnt. „Energie sparen“ über das Startmenü wirkt immer sofort. Nachprüfen kannst du es in einer Eingabeaufforderung als Administrator mit `powercfg /requests`: Unter *SYSTEM* steht dann „Qubic@home: Mining läuft“. Unter Linux hat der Haken noch keine Wirkung.

**Kann meine Grafikkarte mitrechnen?** Ja, wenn es eine Nvidia- oder AMD-Karte ist. Setze unter *Einstellungen › Wie viel und wann* den Haken *Grafikkarte mitrechnen lassen*; darunter steht, welche Karte die App erkannt hat. Du musst nicht angeben, ob es Nvidia oder AMD ist, das erkennt die App und sagt es dem Miner. Ob die Karte wirklich mitrechnet, siehst du unter *Einstellungen › Server › Protokoll des Miners* im Kasten beim Start des Miners: „GPU: Enabled with CUDA“ (bzw. AMD) heißt ja, „GPU: Disabled“ heißt nein. Nvidia-Karten (GeForce, RTX) laufen über CUDA und brauchen nur einen aktuellen Grafiktreiber. AMD-Karten bietet qubic.li nicht in jeder Epoche an; dann rechnet nur die CPU. Die Grafikkarte rechnet in einem eigenen Miner neben dem der Kerne. Wird sie an- oder ausgeschaltet, rechnen die Kerne ohne Neustart weiter. Ab Werk rechnet sie nur, wenn du den PC nicht benutzt, und ruht, solange ein Programm im Vollbild läuft (Spiel, Video). Sobald du Maus oder Tastatur anfasst oder ein Spiel im Vollbild startest, gibt der Miner die Grafikkarte frei. Danach wartet sie die *Wartezeit* ab (ab Werk 10 Minuten), bevor sie wieder anfängt; so geht sie bei kurzen Pausen nicht ständig an und aus. Auf der Startseite steht „Grafikkarte rechnet“, solange sie mitrechnet, sonst der Grund. Bedenke: Eine Grafikkarte unter Volllast braucht viel Strom (oft mehr als der Prozessor) und wird warm und laut.

**Kann ich einstellen, wie viel Prozent der Grafikkarte genutzt werden?** Nein. Der Miner von qubic.li kennt für die Grafikkarte nur an oder aus; läuft er auf ihr, nutzt er sie voll. Damit sie dich beim Spielen nicht stört, gibt es drei Wege: *Grafikkarte ruht, solange ein Programm im Vollbild läuft* (erkennt auch Spiele, die du nur mit Controller spielst; Controller zählen für Windows nicht als Eingabe), *Grafikkarte nur, wenn ich den PC nicht benutze* und den Knopf *GPU pausieren* auf der Startseite, z. B. für Spiele im Fenster, die Windows nicht als Vollbild meldet.

**Stammen die Zahlen auf der Startseite von meinem PC?** Kerne, Leistung und *Deine Lösungen* kommen von deinem PC. In den Kacheln der Aufgabe steht bei *Dein PC* dein Rechner und bei *Netzwerk* bzw. *Lösungen im Netzwerk* das gesamte Qubic-Netzwerk (Quelle: report.qubic.tools). Der *Tipp der Kolonie* ist die gemeinsame Vorhersage des Netzwerks.

**Warum steht bei der Leistung nach dem Start „–“?** Dein PC rechnet schon, es gibt nur noch keinen Messwert. Die Kerne bekommen einen großen Auftrag, und der qli-Client meldet seine Leistung erst, wenn der erste fertig ist, meist nach 20 bis 25 Minuten. Bis dahin steht in seinen eigenen Zeilen im Protokoll 0 it/s. Die App prüft deshalb, ob die Rechenprozesse die CPU nutzen, und zeigt dann „Rechnet – erster Messwert meist nach 20 bis 25 Minuten“. Du kannst es selbst nachsehen: Im Task-Manager braucht `qli-worker-…` dann CPU. Lass den Miner einfach laufen, denn ein Neustart unterbricht den Auftrag. Auch `SHARES: 0/0` im Protokoll heißt nicht, dass nichts zählt: Mit einem Konto bei qubic.li siehst du auf platform.qubic.li in der Spalte *Work Points* die Punkte deines PCs.

**Warum steht bei „Deine Lösungen“ 0, obwohl mein PC rechnet?** Lösungen und bezahlte Arbeit sind zwei verschiedene Zahlen. *Deine Lösungen* zählt nur, was der Miner als Lösung meldet, und das ist zurzeit oft über die ganze Epoche 0 (Stand Ende Dezember 2026). qubic.li zahlt nach *Work Points*: Sie zeigen, wie viel dein PC gearbeitet hat. Nach der Epoche verteilt qubic.li den Topf nach diesen Punkten; wie viel du bekommst, hängt von deinen Punkten, der Größe des Topfs und der Arbeit aller anderen ab. Ist die garantierte Mindestauszahlung höher als dein Anteil, bekommst du diese. Der Miner gibt die Punkte nicht aus, deshalb kann die App sie nicht anzeigen. Mit einem Konto bei qubic.li siehst du sie auf platform.qubic.li in der Spalte *Work Points*. Dort stehen nur die Miner, die mit deinem Token rechnen, also nicht die Kerne für Projekte oder den Entwickler. Ohne Konto siehst du die Punkte nicht, bezahlt wirst du laut qubic.li trotzdem: Die Auszahlung geht automatisch an deine Qubic-Adresse.

**Warum steht meine Leistung manchmal bei 0 it/s, und warum läuft die Grafikkarte nur kurz?** qubic.li verteilt die Arbeit in Schüben. Die Rechenprozesse des Miners melden sich beim Pool an und rechnen nur, wenn er ihnen Aufgaben schickt; dazwischen warten sie, ohne Strom zu verbrauchen. Das kann Minuten bis Stunden dauern, und eine Grafikkarte kann auch nur 30 Sekunden auf 100 % gehen und dann wieder ruhen. Das ist kein Fehler deines PCs und keiner der App. Stand Ende Dezember 2026 sind die Pausen länger als sonst: Laut qubic.li lässt sich mit dem aktuellen Qubic-Algorithmus kaum sinnvoll minen, weil das Endergebnis weitgehend vom Zufall abhängt. Es kommt aber immer wieder Arbeit, und dein PC rechnet dann von selbst weiter. Oben auf der Startseite steht dann „Läuft – in der Warteschlange seit …“, im Protokoll gelb „Keine Arbeit vom Pool …“ und, sobald wieder gerechnet wird, „Miner rechnet: … it/s“ (Grafikkarte: „Pool schickt Arbeit: … it/s“). Die Leistung zeigt immer den aktuellen Wert, nicht den Durchschnitt seit dem Start. Kommt insgesamt über 30 Minuten keine Arbeit (auch über Neustarts des Miners hinweg), zeigt die Startseite „Läuft – seit … keine Arbeit vom Pool“ und das Protokoll einmal einen Hinweis. Das liegt meist an qubic.li und nicht an deinem PC. Lass den Miner einfach laufen, er rechnet von selbst weiter, sobald Arbeit kommt. Steht dort „Läuft – Rechenprozess fehlt“, startet der Miner seine Rechenprozesse nicht; bleibt das länger als ein paar Minuten, den Miner einmal pausieren und weiterrechnen lassen.

**Brauche ich ein Konto bei qubic.li?** Nein. Ohne Konto rechnet der Miner im Pool von qubic.li, und qubic.li zahlt an deine Qubic-Adresse aus. Diesen Weg beschreibt qubic.li selbst („register-less“). Ein Konto hat einen Vorteil: Deine Rechner erscheinen dann auf platform.qubic.li, und du siehst dort Leistung und Erträge aus Sicht des Pools. Ohne Konto zeigt dir das Dashboard dort „0 Worker“, auch wenn deine Rechner arbeiten. Registrieren kannst du dich auf platform.qubic.li; die Schaltfläche *Registrieren* unter *Einstellungen › Info › Konto bei qubic.li* öffnet die Seite im Browser.

**Wie verbinde ich die App mit meinem Konto bei qubic.li?** Melde dich auf platform.qubic.li an, öffne *Client Einrichtung* und dort *appsettings.json*. Kopiere den langen Wert hinter `"accessToken"` (Anführungszeichen dürfen mit, die App entfernt sie). Trag ihn in der App unter *Einstellungen › Info › Konto bei qubic.li* ein und klick auf *Speichern*. Dort steht dann, bis wann das Token gilt. Ab dem nächsten Start rechnet dein eigener Miner für dein Konto, im Protokoll steht „Miner gestartet mit … Kernen (Konto bei qubic.li)“. qubic.li zahlt dann an die Adresse aus, die du in deinem Konto hinterlegt hast. Trag dort dieselbe Adresse ein wie in der App, dann siehst du die Auszahlungen weiter unter *Auszahlungen*. Das Token bleibt auf diesem Rechner. Für jeden weiteren PC trägst du es dort selbst ein; Server unter *Meine Rechner* rechnen ohne Konto. Gib das Token niemandem: Wer es hat, kann unter deinem Konto rechnen. *Entfernen* stellt auf „ohne Konto“ zurück.

**Brauche ich mit Token noch meine Qubic-Adresse?** Ja. Das Token enthält keine Adresse. Die App braucht sie weiter für die Anzeige der Auszahlungen und für den Fall, dass das Token abläuft: Dann rechnet der Miner von selbst wieder ohne Konto für deine Adresse.

**Rechnen die Kerne für Projekte und den Entwickler dann auch für mein Konto?** Nein. Das Token gilt nur für deine eigenen Kerne. Die Miner für ein Projekt oder den Entwickler rechnen weiter für deren Adresse.

**Rechne ich „solo“ und bekomme alles? Darf ich qubic.li so nutzen?** Nein und ja. Die App startet den offiziellen Miner von qubic.li unverändert, und er rechnet immer im Pool von qubic.li: qubic.li verteilt die Aufgaben, reicht die Lösungen ein und zahlt dir deinen Anteil aus, abzüglich seiner Gebühr (laut qubic.li höchstens 7 %, die aktuelle steht in deren Dashboard). 100 % bekommst du also nicht. Mit und ohne Konto sind beides Wege, die qubic.li selbst anbietet.

**Wird die App mit der Zeit immer größer?** Nein. Das Protokoll des Miners ist die einzige Datei, die wächst. Zu Beginn jeder Epoche (mittwochs 12:00 Uhr UTC) beginnt die App eine neue Datei. Die der vorigen Epoche bleibt als `miner.log.1` für Rückfragen, alles davor wird gelöscht. Zusätzlich ist jede Datei auf 2 MB begrenzt. Deine Lösungszahlen und Auszahlungen bleiben davon unberührt.

**Kann die App Aufgaben auf Vorrat laden, damit der PC sofort losrechnet?** Nein, das lässt der Rechenverbund von qubic.li nicht zu. Er verteilt die Arbeit laufend in kleinen Stücken über eine ständige Verbindung, und jedes Stück hat eine Frist. Kommt das Ergebnis nicht rechtzeitig, bekommt ein anderer Rechner das Stück. Auf Vorrat geladene Aufgaben wären also längst vergeben. Nach einem Start können deshalb einige Minuten vergehen, bis die erste Aufgabe kommt. Die App hält diese Wartezeiten selten: Sie startet den Miner nur neu, wenn es nötig ist, und wartet bei kurzen Lastspitzen, kurzem Umstecken und mehreren Änderungen hintereinander erst ab. Wie viel dein PC wirklich gerechnet hat, steht auf der Startseite unter *Kerne*.

**Warum steht bei „Lösungen pro Stunde“ für meinen PC noch nichts?** Der Wert erscheint erst, wenn dein PC in dieser Epoche mindestens eine Stunde gerechnet hat. Vorher wäre der Schnitt zu ungenau.

**Warum steht meine Lösungszahl plötzlich auf 0?** Eine neue Epoche hat begonnen (jeden Mittwoch um 12:00 Uhr UTC). Dann zählen alle wieder von vorn, auch das Netzwerk.

**Zählt „Meine Rechner“ hier mit?** Nein. Der Vergleich zeigt nur diesen PC. Andere Rechner zählen jeweils für sich.

**Wie aktualisiere ich die App?** Steht links **Neue Version … ↗** (oder unter *Einstellungen › Info* der Knopf **Herunterladen**), klick darauf. Auf der GitHub-Seite lädst du für Windows die Datei `…setup.exe`, für Linux `.deb` oder `.AppImage` herunter und installierst sie einfach über die alte Version. Einstellungen, Auszahlungsliste und Miner bleiben erhalten. Beende die App vorher über das Symbol neben der Uhr (*Beenden*).

**Ich will nicht, dass sich das Fenster beim Hochfahren öffnet.** Nimm unter *Einstellungen › Wie viel und wann* den Haken bei *Fenster dabei gleich anzeigen* heraus und speichere. Die App startet dann weiter mit dem Computer und rechnet, zeigt sich aber nur als Symbol neben der Uhr.

**Mein Computer wird nicht unterstützt?** Der Prozessor muss AVX2 beherrschen (fast alle Computer ab etwa 2013/2015). Die App sagt dir das direkt bei der Installation. Du kannst die Einrichtung trotzdem abschließen: Dieser Computer rechnet dann nicht mit, aber du fügst unter *Meine Rechner* andere Rechner oder Server hinzu und steuerst sie von hier.

## Kerne verteilen

Unter *Einstellungen > Für wen* verteilst du die freigegebenen Kerne (unter *Wie viel und wann*) auf mehrere Empfänger. Jeder Empfänger bekommt seinen eigenen Miner, und **alle rechnen gleichzeitig**. Auch wenn dein PC nur eine Stunde läuft, rechnet er in dieser Stunde für alle.

- **Oben steht der Empfänger, den du beim Einrichten gewählt hast** (meist du selbst). Er bekommt immer den Rest der Kerne.
- **Bis zu 2 weitere Empfänger**, zum Beispiel zwei Projekte, mit fester Kernzahl (mindestens 1 Kern). Sie behalten ihre Kerne, auch wenn du unter *Wie viel und wann* weniger Kerne freigibst. Dann bekommst du selbst weniger.
- **Den Entwickler AndyQus unterstützen:** Ab 6 freigegebenen Kernen rechnet 1 Kern für AndyQus, den Entwickler von Qubic@home. Direkt unter der Zeile steht ein kurzer Hinweis mit Dank. Du kannst ihm mehr Kerne geben oder ihn auf 0 setzen. Unter 6 Kernen ist er ab Werk aus, du kannst ihn aber selbst einschalten. Der Entwickler-Kern wird beim Verteilen auf Projekte nicht weggenommen: Willst du einem Projekt mehr geben, nimm bei dir oder dem anderen Projekt Kerne weg. Darunter steht, wie viel Prozent der Entwickler-Kern gerade ausmacht. Damit unterstützt du die Arbeit an Qubic@home, und davon profitieren alle Projekte: Die App bleibt kostenlos, werbefrei und wird weiterentwickelt.
- **Weniger als 6 Kerne freigegeben:** Ein automatisch gesetzter Entwickler-Kern fällt weg. Gibst du später wieder 6 oder mehr Kerne frei, fragt die App beim Speichern, ob der Entwickler wieder 1 Kern bekommen soll (*Ja, 1 Kern* / *Nein*). Hast du die Kerne des Entwicklers selbst eingestellt, auch auf 0, bleibt es dabei und die App fragt nicht.
- **Grafikkarte rechnet für:** Eine Grafikkarte lässt sich nicht aufteilen. Sie rechnet fest für einen der gewählten Empfänger, bis du es hier änderst.

Beispiel mit 12 freigegebenen Kernen: Projekt A 2, Projekt B 2, Entwickler 1, also bleiben 7 Kerne für dich.

Auf der Startseite steht unter *Aufgeteilt* die Verteilung und darunter je Miner eine Zeile: für wen, wie viele Kerne (oder Grafikkarte), ob er rechnet oder seit wann er in der Warteschlange steht, und seine Leistung. Im Protokoll steht am Ende jeder Zeile, zu welchem Miner sie gehört, z. B. `| CPU·ICH`, `| CPU·CORE` (das Kürzel des Projekts, höchstens fünf Zeichen; welches Projekt welches Kürzel hat, steht auf der Webseite des Servers im Tab *Projekte*) oder `| GPU·ENT` (Entwickler). Zeilen mit `[Qubic@home]` schreibt die App selbst, die übrigen kommen vom qli-Client.

**Warum nicht mehr nach Prozent der Rechenzeit?** Früher wechselte ein einzelner Miner zwischen den Empfängern. Nach jedem Wechsel musste er sich beim Pool neu anstellen und wartete oft Minuten bis über eine Stunde auf Arbeit. Mit einem Miner je Empfänger gibt es keinen Wechsel mehr. Alte Einstellungen in Prozent übernimmt die App beim ersten Start in Kerne.

## Projekte ansehen und vorschlagen

Auch die Webseite des Servers hat diese Weltkarte im Tab *Weltkarte*. Beide zeigen alle Angemeldeten, die ihr Land freigegeben haben, auch wenn sie gerade nicht rechnen. Zusätzlich erscheinen alle Angemeldeten ohne Team und ohne Land als „Anonymous (symbolisch)“ bei den Malediven. Das ist nicht ihr Standort. Im Tab *Teams* zählen alle ohne Team zur Gruppe „Anonymous“. Ändern kannst du das in der App unter *Einstellungen › Team und Karte*, indem du ein Team oder Land einträgst. Die Kachel **Angemeldete Geräte** zeigt, wie viele Anmeldungen es insgesamt gab, auch wenn ein Gerät gerade nicht rechnet. **Gerade verbunden** zählt die Geräte, auf denen die App läuft (Kontakt in den letzten 15 Minuten). **Rechnen gerade** zählt die Geräte, die in den letzten 5 Minuten gerechnet haben, auch wenn sie noch keine Lösung gefunden haben. Das melden Apps ab Version 0.0.5 (bei 0.0.5 selbst erst ab dem ersten Messwert, also bis zu 25 Minuten nach dem Start); sind nur ältere verbunden, steht dort „–“.

Neben der Überschrift jeder Kachel oben auf der Seite steht ein **ⓘ**. Fahr mit der Maus darüber oder tippe es an, dann erklärt es kurz, was die Zahl bedeutet.

Die Webseite aktualisiert sich von selbst alle 15 Sekunden, solange sie sichtbar ist. Gibt es eine neue Fassung der Seite, lädt sie sich neu.

Die Kachel **Gesamtleistung** zählt die aktuellen it/s aller Geräte zusammen, der Tab *Teams* zeigt die Leistung je Team. Dafür meldet die App dem Qubic@home-Server einmal pro Minute die aktuelle Leistung deines Computers, ob er gerade rechnet und welche Projekte du mit welchem Anteil unterstützt. Wie viel du für dich selbst und für den Entwickler rechnest, schlüsselt sie nicht auf. Die Webseite zeigt nur Summen. Namen von Personen speichert und zeigt der Server nicht. Bist du allein in einem Team, ist dessen Summe allerdings deine Leistung; wähle dann keinen Teamnamen, an dem man dich erkennt, wenn du das nicht möchtest. Die Werte kommen von den Apps selbst und zählen nie als bestätigte Lösung. Geräte mit einer älteren App-Version fehlen darin.

Eine bebilderte Anleitung zum Herunterladen, Installieren und Einrichten (mit Bildern und kurzen Animationen) steht auf der Webseite des Servers im Tab *Anleitung*: <https://qubic-at-home.qubic.tools/#anleitung>.

Auf der Webseite des Servers (Tab *Projekte* neben *Teams*, auf Deutsch und Englisch) werden alle Projekte vorgestellt, für die du in der App rechnen kannst: Name, kurze Beschreibung, öffentliche Qubic-ID und Webseite. Dazu steht bei jedem Projekt, was dort gerade läuft: wie viele Geräte ihm Kerne oder die Grafikkarte geben (*Angemeldete Geräte*), bei wie vielen davon die App läuft (*Gerade verbunden*), wie viele gerade für das Projekt rechnen (*Rechnen gerade*) und mit welcher *Leistung* zusammen. Die Werte kommen live von den Apps, eine bestätigte Lösung ist dafür nicht nötig. Rechnest du für dich und für Projekte, zählt dein Gerät bei jedem dieser Projekte mit, aber nur mit dem Teil der Leistung, der für das Projekt rechnet. Das melden Apps nach Version 0.0.6. Bis dahin zählt ein Gerät nur, wenn du bei der Einrichtung ausschließlich „Für ein Projekt“ gewählt hast, und dann mit seiner gesamten Leistung. Es sind nur Anzahlen und Summen, keine Namen. Unterstützt nur ein Gerät ein Projekt, ist die Summe allerdings dessen Leistung. Was die Zahlen und die Kürzel im Protokoll der App bedeuten, steht über den Projekten hinter einem ⓘ. Steht bei einem Projekt „Adresse folgt“, ist es angekündigt, aber noch nicht in der App wählbar.

Du kennst ein Projekt, das Unterstützung verdient? Schlage es per Pull Request im Repository vor. Nach einer Prüfung wird es aufgenommen.

## Mehrere Rechner: PCs im Netzwerk und gemietete Server

Unter *Meine Rechner* steuerst du von einem PC aus weitere Rechner, beliebig viele:

- **PC in deinem Netzwerk:** ein anderer Windows- oder Linux-PC zu Hause oder im Büro, auf dem die Qubic@home-App läuft. Du koppelst ihn mit einem Code, ganz ohne Passwörter.
- **Gemieteter Linux-Server:** ein Server im Rechenzentrum (zum Beispiel Ubuntu ohne Bildschirm). Die App richtet ihn per SSH ein. Er rechnet rund um die Uhr, auch wenn dein PC aus ist.

In beiden Fällen rechnet der neue Rechner danach für dieselbe Qubic-Adresse wie dein PC (Haken *Wie dieser PC*). Beim Pool hat jeder Rechner seinen eigenen Namen.

### PC in deinem Netzwerk hinzufügen

Auf dem **anderen PC** (der gesteuert werden soll):

1. Qubic@home installieren und öffnen.
   - Ist die App dort neu, klicke bei der Einrichtung im Schritt *Für wen möchtest du rechnen?* unten auf **Von anderem PC einrichten**.
   - Ist sie schon eingerichtet, öffne *Meine Rechner* und klicke unter *Von einem anderen PC steuern lassen* auf **Kopplungscode anzeigen**.
2. Die App zeigt den **Rechnernamen**, die **IP-Adresse** und einen **Kopplungscode** (zum Beispiel `K7QM-4XPA-9TBR`). Der Code gilt 10 Minuten.
3. Fragt Windows, ob Qubic@home im Netzwerk kommunizieren darf, erlaube es für **private Netzwerke**.

Auf **deinem PC** (der steuert):

1. Öffne *Meine Rechner*, klicke auf **+ Rechner hinzufügen** und wähle **PC in meinem Netzwerk**.
2. Trage den Rechnernamen (oder die IP-Adresse) und den Code ein. Der Name in der Liste ist frei wählbar; lässt du ihn leer, nimmt die App den Rechnernamen.
3. Klicke auf **Koppeln**. Der andere PC erscheint in der Liste und rechnet ab jetzt für dieselbe Qubic-Adresse wie dein PC. War er neu, ist seine Einrichtung damit auch abgeschlossen.

Gut zu wissen:

- Der andere PC behält sein eigenes Verhalten (zum Beispiel „Nur, wenn der PC nicht benutzt wird“). Du kannst es in der Detailansicht ändern.
- Gesteuert werden kann er nur, solange er an ist und die App dort läuft. Die App startet dafür mit Windows (Autostart).
- Nur gekoppelte PCs dürfen ihn steuern, die Verbindung ist verschlüsselt und nur aus deinem eigenen Netzwerk möglich. Auf dem anderen PC siehst du unter *Von einem anderen PC steuern lassen*, welche PCs gekoppelt sind, und kannst jeden **austragen**. Nimmst du dort den Haken heraus, kann ihn kein PC mehr steuern.
- Ein PC kann auch von mehreren PCs gesteuert werden: einfach auf jedem steuernden PC koppeln, mit jeweils neuem Code.

### Gemieteten Server hinzufügen

**Vorher prüfen:** Viele Server-Anbieter verbieten Krypto-Mining in ihren Geschäftsbedingungen und kündigen sonst den Server. Lies das bei deinem Anbieter nach.

1. Öffne *Meine Rechner*, klicke auf **+ Rechner hinzufügen** und wähle **Gemieteter Linux-Server**.
2. Bestätige, dass dein Anbieter Mining erlaubt.
3. Trage ein:
   - **Name:** frei wählbar, zum Beispiel „Miner 1“.
   - **IP-Adresse** des Servers (steht im Kundenbereich deines Anbieters).
   - **SSH-Benutzer** (meist `root`) und **SSH-Port** (meist 22).
   - Anmeldung mit **Passwort** oder mit **SSH-Schlüssel** (Pfad zur Schlüsseldatei, zum Beispiel `~/.ssh/id_ed25519`). Meldest du dich nicht als `root` an und benutzt einen Schlüssel, trage zusätzlich das **sudo-Passwort** ein.
4. Klicke auf **Verbinden**. Die App zeigt den Fingerabdruck des Servers (`SHA256:…`). Wenn du sichergehen willst, vergleiche ihn mit der Angabe deines Anbieters. Erst wenn du bestätigst, wird dein Passwort gesendet.
5. Wähle, ob die App den Port 7451 in der Firewall des Servers öffnen soll (empfohlen), und klicke auf **Installieren**.
6. Die App zeigt jeden Schritt. Am Ende rechnet der Server für denselben Empfänger wie dein PC.

Deine Passwörter werden **nicht gespeichert**. Sie werden nur für diese eine Installation benutzt.

### Was du in „Meine Rechner“ siehst

- **Oben:** wie viele Rechner du hast, wie viele gerade rechnen, die Leistung und die Kerne zusammen.
- **Liste:** dein PC und jeder weitere Rechner mit Haken „Wie dieser PC“, Adresse und Art (*Netzwerk* oder *Server*), Zustand, Kernen, Leistung und Empfänger. Ist ein Server bei *Für wen* anders eingestellt als dein PC, steht hinter dem Empfänger **≠ Dieser PC**. Fährst du mit der Maus darüber, oder klickst du den Server an, siehst du, was abweicht: Empfänger, Aufteilung, Entwickler-Kern, Qubic@home-Server oder „nicht eingerichtet“.
- **Update läuft:** steht hinter dem Zustand, solange ein Server einen neuen Mining-Client installiert.
- **Klick auf einen Rechner:** öffnet darunter seine Einstellungen in einem leicht blauen Panel, damit du sie nicht mit denen dieses PCs verwechselst; **Schließen** blendet es aus. Oben stehen *Name beim Pool*, Zustand und Pause/Weiter. Darunter dieselben Tabs wie unter *Einstellungen*:
  - *Wie viel und wann*: Anzahl Kerne, *Grafikkarte mitrechnen lassen* mit der dort erkannten Karte (nur bei Rechnern mit aktueller App; gemietete Server rechnen mit der Grafikkarte immer, solange der Miner läuft), „Immer“ oder „Nach Zeitplan“ (bei PCs im Netzwerk auch „Nur, wenn der PC nicht benutzt wird“).
  - *Für wen*: Empfänger, „Für wen wie dieser PC“, „So einrichten wie dieser PC“, Kerne für den Entwickler. Gibst du dort wieder 6 oder mehr Kerne frei, fragt die App wie bei deinem PC nach.
  - *Info*: Name ändern, Version des Mining-Clients mit **Jetzt prüfen** (der Rechner holt eine neue Version sofort), Protokoll des Miners.
- **„So einrichten wie dieser PC“:** übernimmt Empfänger, Kerne der weiteren Empfänger, Entwickler-Kern und Grafikkarte von deinem PC. Die freigegebenen Kerne und der Zeitplan des Servers bleiben. Hat der Server weniger Kerne frei, werden die Projekte von hinten gekürzt.
- **Zeitplan auf alle Rechner übertragen:** übernimmt Zeitplan und Entwickler-Kern für alle Rechner auf einmal. Die Kerne bleiben je Rechner. Gemietete Server rechnen statt „Nur, wenn der PC nicht benutzt wird“ immer.
- **Aus der Liste entfernen:** Dein PC wird auf dem Rechner ausgetragen. Der Rechner rechnet weiter; drücke vorher *Pause*, wenn er aufhören soll.
- **Von einem anderen PC steuern lassen:** unter der Liste. Hier erlaubst du anderen PCs, diesen PC zu steuern, zeigst den Kopplungscode an und trägst gekoppelte PCs wieder aus.

### „Für wen“ auf ausgewählte Rechner übertragen

In der Liste unter *Meine Rechner* hat jeder Rechner vorne den Haken **Wie dieser PC**. Denselben Schalter findest du auch, wenn du einen Rechner anklickst („Für wen wie dieser PC“). PCs im Netzwerk und gemietete Server behandelt die App gleich.

- **Haken gesetzt:** Speicherst du unter *Einstellungen > Für wen*, bekommt dieser Rechner dieselben Empfänger, dieselbe Aufteilung, denselben Entwickler-Kern und dieselbe Wahl für die Grafikkarte wie dein PC. Setzt du den Haken neu, wird der Rechner sofort angeglichen. Ein Rechner, der gerade aus ist, wird angeglichen, sobald die App ihn wieder erreicht. Das gilt auch, wenn du mit *Ändern* den Empfänger wechselst.
- **Haken nicht gesetzt:** Der Rechner behält, was du für ihn eingestellt hast. Weicht er von deinem PC ab, steht in der Liste ein graues **≠ Dieser PC**, das ist dann gewollt. Mit *So einrichten wie dieser PC* gleichst du ihn bei Bedarf einmalig an.
- **Neu hinzugefügte Rechner** haben den Haken gesetzt. Entfernst du ihn, bleibt er auch nach einer Neuinstallation entfernt.

Unter *Einstellungen > Für wen* steht, an wie viele Rechner beim Speichern übertragen wird; **Auswählen** führt zur Liste. Nach dem Speichern steht dort, wie viele Rechner erreicht wurden.

Kerne und Zeitplan überträgt der Haken nicht, die stellst du je Rechner ein. Wechselst du den Empfänger (zum Beispiel von „für mich“ auf ein Projekt), wird jeder Rechner mit Haken beim Qubic@home-Server neu angemeldet. Dort zählt er dann wie ein neues Gerät. Änderst du nur die Aufteilung oder den Entwickler-Kern, bleibt er dasselbe Gerät.

Andere PCs mit der App bekommen nur etwas übertragen, wenn du sie per Code gekoppelt hast (siehe oben). Übertragen wird nur, solange die App auf diesem PC läuft.

### Auszahlungen

Belohnungen gehen an deine Qubic-Adresse, nicht an einen bestimmten Rechner. Rechnen deine Rechner für dieselbe Adresse wie dein PC, siehst du alle Auszahlungen einmal unter *Auszahlungen*.

### Direkt auf dem Server (für Fortgeschrittene)

Per SSH auf dem Server:

| Befehl | Wirkung |
| --- | --- |
| `qubic-at-home status` | Zeigt, ob und für wen gerechnet wird, und die Version des Mining-Clients |
| `qubic-at-home stop` / `start` | Rechnen aus- bzw. einschalten |
| `qubic-at-home threads 8` | Anzahl Kerne |
| `qubic-at-home gpu on` / `off` | Grafikkarte mitrechnen lassen (zeigt die erkannte Karte) |
| `qubic-at-home unpair --all` | Alle PCs austragen (danach keine Steuerung aus der App mehr) |

### Hilfe bei Fehlern

| Meldung | Was tun? |
| --- | --- |
| Keine Antwort vom Server | IP-Adresse und SSH-Port prüfen. Läuft der Server? |
| Anmeldung fehlgeschlagen | Benutzer und Passwort bzw. Schlüssel prüfen |
| Der Server hat einen anderen SSH-Schlüssel | Abgebrochen, kein Passwort gesendet. Wurde der Server gerade neu aufgesetzt? Sonst nicht weitermachen und den Anbieter fragen. |
| Bitte das sudo-Passwort eintragen | Du meldest dich nicht als `root` an: sudo-Passwort im Feld unter „SSH-Schlüssel“ eintragen |
| Prozessor kann kein AVX2 | Dieser Server kann nicht mitrechnen |
| Installiert, aber nicht erreichbar | Im Kundenbereich deines Anbieters Port **7451/TCP** in der Firewall freigeben |
| Anderes Zertifikat als bei der Installation | Wurde der Server neu aufgesetzt, entferne ihn aus der Liste und füge ihn neu hinzu. Sonst nicht verbinden. |
| Server und App haben unterschiedliche Versionen | Den Server noch einmal hinzufügen (gleiche IP). Das aktualisiert ihn, Einstellungen bleiben. |
| Uhrzeit weicht ab | Uhrzeit von PC und Server prüfen (automatische Zeit einschalten) |
| Dienst ist älter und kennt „Jetzt prüfen“ noch nicht | Nicht schlimm: Der Server übernimmt neue Versionen trotzdem selbst, spätestens nach einer Stunde. Zum Aktualisieren den Server noch einmal hinzufügen (gleiche IP). |
| PC im Netzwerk: Nicht erreichbar | Ist der andere PC an und läuft dort die App (Symbol neben der Uhr)? Ist dort *Von einem anderen PC steuern lassen* eingeschaltet? Ist das Netzwerk in Windows als **Privat** eingestellt (Einstellungen › Netzwerk und Internet)? Statt des Rechnernamens die IP-Adresse versuchen, die der andere PC anzeigt. |
| Der andere PC zeigt gerade keinen gültigen Code | Dort **Kopplungscode anzeigen** bzw. **Neuer Code** wählen. Ein Code gilt 10 Minuten und koppelt genau einen PC. |
| Der Code stimmt nicht | Noch einmal abtippen. Verwechslungen wie O und 0 oder I und 1 gleicht die App aus. Nach 5 Fehlversuchen braucht es einen neuen Code. |
| Der Rechner unter dieser Adresse kennt den Code nicht | Die Adresse gehört zu einem anderen Gerät. Rechnername bzw. IP-Adresse prüfen. |
| Port 7451 ist auf diesem PC schon belegt | Ein anderes Programm (oder der Qubic@home-Server-Dienst) nutzt den Port. Dieses Programm beenden. |
| PC im Netzwerk hat eine neue IP-Adresse | Den PC noch einmal mit neuem Code hinzufügen; Haken und Name bleiben. Mit dem Rechnernamen statt der IP-Adresse passiert das seltener. |
| qli-Client … konnte nicht installiert werden | Die bisherige Version rechnet weiter. Die App versucht es nach 10 Minuten erneut; *Jetzt prüfen* versucht es sofort. Bleibt der Fehler (z. B. „Prüfsumme stimmt nicht“), den Betreiber des Qubic@home-Servers informieren. |

## Begriffe

| Begriff | Bedeutung |
| --- | --- |
| Qubic-Adresse | Deine öffentliche ID (60 Großbuchstaben). Dorthin gehen Belohnungen. Darf jeder kennen. |
| Token (qubic.li) | Persönlicher Zugangsschlüssel zu deinem Konto bei qubic.li (`accessToken`). Freiwillig. Geheim halten. |
| Lösung | Ein kleines neuronales Netz, das dein Miner gefunden hat und das weniger Fehler macht als sein Vorgänger. Das Netzwerk nimmt es an. |
| Work Points | Punkte bei qubic.li für geleistete Arbeit. Nach ihnen wird die Auszahlung einer Epoche verteilt. |
| Epoche | Eine Woche im Qubic-Netzwerk, von Mittwoch 12:00 Uhr UTC bis zum nächsten Mittwoch. Danach beginnen alle Zähler neu. |
| Seed | Dein geheimer Schlüssel zur Wallet (55 Kleinbuchstaben). Gibst du **nie** irgendwo ein. |
| SSH | Verschlüsselter Zugang zu einem Server über das Internet |
| Fingerabdruck | Kurze Kennung, an der du erkennst, dass du mit dem richtigen Server sprichst |
| Port 7451 | Der Zugang, über den die App deinen Server oder anderen PC steuert |
| Kopplungscode | Einmal-Code (12 Zeichen, 10 Minuten gültig), mit dem du einen PC im Netzwerk mit deinem PC verbindest |
| Name beim Pool | Automatisch vergebener Name, unter dem ein Rechner beim Pool rechnet. Jeder Rechner hat einen eigenen, auch wenn alle für dieselbe Qubic-Adresse rechnen. |
