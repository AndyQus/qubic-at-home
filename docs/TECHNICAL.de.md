[English](TECHNICAL.md) · **Deutsch**

# Qubic@home – Technische Dokumentation

## Überblick

Zwei neue Teile, alles andere existiert bereits:

1. **Computer-App** (Windows, Linux) steuert den offiziellen Miner des Pools qubic.li (qli-Client), zeigt Status, Karte und Teams und protokolliert Auszahlungen lokal.
2. **Server** liest bestätigte Arbeit beim Pool, Netzwerkzustand bei der Qubic-RPC und Kurse bei report.qubic.tools, und verteilt alles an die Apps.

```
Dein PC: App ──steuert──> Miner (qli-Client) ──> Pool (qubic.li) ──> Computoren / Aigarth
                │
                └──fragt ab──> Qubic@home-Server ──> Pool-API, Qubic-RPC, report.qubic.tools
Handy: Begleit-App (Web-App, geplant) ──> Qubic@home-Server
```

## Komponenten

| Teil | Technik (Vorschlag) | Aufgabe |
| --- | --- | --- |
| Computer-App | Tauri (Rust + Web-Oberfläche), ein Installer pro System | Miner starten/stoppen, Einstellungen, Leerlauf-Erkennung, lokales Protokoll (SQLite) |
| Miner | qubic.li `qli-Client` als Unterprozess | Rechnet für Aigarth; Konfiguration über `qubicAddress`, `amountOfThreads`, `alias` |
| Begleit-App | Web-App (installierbar auf dem Handy) – **geplant**, `companion/` ist leer | Anzeige und Fernsteuerung, kein Mining |
| Server-Dienst | `qubic-at-home-agent` (Rust, statisch für Linux x86_64) | Rechnet auf gemieteten Servern ohne Bildschirm, ferngesteuert aus der App (siehe „Meine Rechner“) |
| Server | **Ein** Container, Node.js 22 ohne fremde Abhängigkeiten, SQLite (siehe `server/README.md`) | API, Abrufdienst, Datenbank und Statusseite in einem |

## Miner-Anbindung

- Start ohne Konto (Standard): Startparameter `--ClientSettings:QubicAddress=<Adresse>`. qli meldet sich dann mit dem allgemeinen Token an, das qubic.li in der `appsettings.json` des Downloads mitliefert (laut seinen Angaben gültig bis 19.06.2027; danach braucht es einen neuen Client), und zahlt an die Adresse aus. Das ist der in der README von qubic-li/client beschriebene Weg „register-less“; gerechnet wird trotzdem im Pool von qubic.li (Gebühr laut qubic.li höchstens 7 %), nicht solo.
- Mit Konto (freiwillig, `qli_token.rs`): Ein persönliches Token (JWT von qubic.li, `accessToken`) gilt nur für den Client mit Empfänger `self`. Dann geht es als Umgebungsvariable `ClientSettings__AccessToken` an den Client, nicht als Startparameter (sonst sichtbar in der Prozessliste), und `QubicAddress` entfällt: Was qli bei beidem zugleich tut, ist nicht dokumentiert. qubic.li zahlt dann an die Adresse im Konto, die Rechner erscheinen unter platform.qubic.li. Clients für Projekte und Entwickler laufen weiter ohne Token über deren Adresse, sonst landeten sie auf dem eigenen Konto. Ein Wechsel des Tokens startet den Miner neu („Neustart: Konto bei qubic.li geändert“), erkannt über einen Fingerabdruck (`qli_token::fingerprint`), das Token selbst steht nie im Protokoll. Startzeile: „Miner gestartet mit N Kernen (Konto bei qubic.li) | CPU·ICH“.
  - Speicher: `<Datenordner>/qli-token.txt` (unter Linux 0600), bewusst nicht in `settings.json`: Die Einstellungen gehen an die Oberfläche (`get_state`), an „Meine Rechner“ (`/v1/status`, `PUT /v1/settings`, `servers_sync`) und zurück. Das Token bleibt auf dem Rechner; Server bei „Meine Rechner“ rechnen ohne Konto.
  - Prüfung beim Hinterlegen (`qli_token::parse`): drei Teile, Aussteller `https://qubic.li/`, `exp` in der Zukunft. Fehler `token_format`, `token_issuer`, `token_expired`. Die Signatur prüft nur qubic.li. Ein abgelaufenes Token bleibt gespeichert, wird aber nicht benutzt (dann wieder ohne Konto); die Oberfläche zeigt „abgelaufen“.
  - Tauri: `qli_token_status` → `{ set, expires, error }` (nie das Token), `qli_token_set { token }` (leer/`null` entfernt). Oberfläche: *Einstellungen › Info › Konto bei qubic.li* und in der Einrichtung unter *Für mich* aufklappbar. Tests: `cargo test qli_token`, `cargo test address_or_account`.
- Name pro Gerät über `alias`, damit der Pool die Arbeit pro Teilnehmer zuordnen kann (beim Pool zu bestätigen).
- Voraussetzung: CPU mit AVX2 oder AVX512; 16 GB RAM empfohlen. Prüfung beim Installieren.
- Updates des Miners automatisch, da sich der Algorithmus pro Epoche ändern kann. Das Selbst-Update des Clients ist aus (`--ClientSettings:AutoUpdate=false`); welche Version läuft, bestimmt das Miner-Verzeichnis (`GET /v1/miner`): die signierte Version (`npm run miner:release`) oder, falls neuer, das unsignierte `latest` direkt aus den qli-Releases bei GitHub (`api.rs`, `MinerManifest::from_github` und `choose`: nur Adressen `https://github.com/qubic-li/client/releases/download/v<Version>/<Datei>`, SHA-256 von GitHub, nie älter als die signierte; Schalter `MINER_AUTO` am Server, siehe `server/README.md`).
  - Abruf im Steuer-Takt (`engine.rs`, `manifest_interval`): stündlich, mittwochs ab 08:00 UTC alle 10 Minuten, 11:50–13:00 UTC alle 2 Minuten, sofort nach „Jetzt prüfen“ (`Core::request_miner_check`, Tauri `miner_check_now`, Dienst `POST /v1/miner/check`). Auch in Pausen, sobald das Gerät eingerichtet ist. Schlägt der Abruf fehl, gilt die zuletzt geprüfte Liste weiter (neuer Versuch nach 60 s).
  - Neue Version: `ensure_installed` lädt sie, während die alte weiterrechnet, und prüft die SHA-256. Danach meldet `Miner::outdated()` (laufende ≠ installierte Version) einen Neustart; er passiert sofort, mit Protokollzeile `Neustart: qli-Client A → B (neue Version)`. Grund: qli veröffentlicht Pflicht-Versionen teils kurz vor, teils Stunden nach dem Epochenwechsel und auch mitten in einer Epoche; schnelles Umstellen ist wichtiger als der Zeitpunkt.
  - Schlägt die Installation fehl (Download, Prüfsumme), rechnet die bisherige Version weiter; `status.error` nennt den Grund, neuer Versuch nach 10 Minuten oder bei „Jetzt prüfen“.
  - Beim Start einer anderen Version als zuvor: `status.miner_updated {from, to, at}` und alle Versionsordner außer der neuen und der vorigen (Rückfall) werden gelöscht.
  - Status: `miner_version` (laufend, sonst installiert), `miner_target` (laut Verzeichnis), `miner_mandatory`.
- Ausgabe: Der Client läuft ohne eigenes Fenster, stdout/stderr liest `miner.rs` zeilenweise (Farbcodes entfernt). Daraus werden Leistung (Momentanwert `… it/s`, nicht `avg it/s`: Der Pool verteilt Arbeit in Schüben, der Durchschnitt seit dem Start bliebe in den Pausen über 0) und Lösungszähler (`SOLS: a/b (R:c)`, bei neueren Clients `SHARES: a/b (R:c)` → `status.sols = [a, b, c]`, nach Neustart des Clients wieder von vorn) gelesen. Die Bedeutung von a und b ist von qubic.li nicht dokumentiert; gezählt wird `a` als Lösung (bei `3/4 (R:1)` ist a = b − R, also die nicht abgelehnten).
- Lösungen je Epoche (`tally.rs`, Datei `<Datenordner>/epoch_tally.json`): Aus jeder SOLS-Zeile auf stdout (stderr zählt nicht, sonst könnte eine verspätete Zeile wie ein Zählerneustart wirken) wird nur der Zuwachs gegenüber der vorigen Zeile desselben Miner-Laufs gutgeschrieben (`RunCounter`, neu bei jedem Start; ein kleinerer Stand heißt Neustart des Zählers). Die Epoche kommt aus `E:<Nr>` in derselben Zeile, sonst aus `GET /v1/network` des Servers (alle 10 min). Eine neuere Epoche setzt alles auf 0, Zeilen einer älteren Epoche werden verworfen. Dazu die Rechenzeit der Epoche in Sekunden (Steuer-Takt, nur solange wirklich gerechnet wird: Kerne nach CPU-Nutzung, Grafikkarte bei einer Leistung über 0, `WorkWatch::computing`; Warten auf Arbeit zählt nicht). Gespeichert bei jeder neuen Lösung und jede Minute. Liefert `status.epoch_tally {epoch, solutions, rejected, seconds}`. Je Tag (Ortszeit) zählt `DayTally` (Datei `day_tally.json`, jede Minute gespeichert) Laufzeit und wirklich gerechnete Zeit: `status.today {date, running_seconds, working_seconds}`, auf der Startseite „Heute gerechnet: … von …“. Tests: `cargo test tally`.
- Protokoll: die letzten 200 Zeilen im Speicher mit fortlaufender Nummer (`miner_feed { since }` liefert nur neue Zeilen) und alles in `<Datenordner>/miner.log` (ab 2 MB und bei jeder neuen Epoche → `miner.log.1`, die ältere fällt weg; liest die Konsole unter Windows gerade mit, wird die Datei stattdessen geleert). Die neue Epoche kommt aus dem Epochen-Zähler (`tally.rs`, Miner-Zeilen oder `/v1/network`); auch wenn die App während des Wechsels aus war, beginnt beim nächsten Start eine neue Datei. Mehr als zwei Dateien (zusammen höchstens etwa 4 MB) gibt es nie; sonst wächst im Datenordner nichts. Eigene Zeilen enthalten `[Qubic@home]`: Start mit Kernzahl und Empfänger, Neustart mit Grund (andere Kernzahl, anderer Empfänger, neue Version), Anhalten mit Grund, Fehler. Jede Zeile eines Miners endet mit seinem Kürzel (siehe „Aufteilung nach Kernen und Entwickler-Kern“). Gilt auch für den Dienst auf Servern.
- Rechenprozesse (`WorkWatch` in `engine.rs`, `LoadMeter::workers` in `monitor.rs`): Der qli-Client startet je Rechenart einen Prozess `qli-worker-…` (z. B. `qli-worker-AVX2 <Threads> proxy`). Dieser holt seine Aufgaben selbst beim Gateway von qubic.li (`rgw.qubic.li:7733`, „put this machine in cluster …“) und rechnet nur, wenn von dort Arbeit kommt; seine eigene Ausgabe (u. a. „no work from the cluster for … s – it/s stays 0 until the cluster sends tasks“) gibt der Client nicht weiter. Selbst starten kann die App den Worker nicht: Der Client erkennt ihn dann nicht an und startet alle 2 s einen eigenen, der sofort endet (getestet mit 3.14.1.0). Deshalb beobachtet die App nur: Alle 5 s listet sie die Prozesse aus dem Miner-Ordner und schreibt Wechsel ins Protokoll („Rechenprozess gestartet/beendet: Name (PID)“). Daraus folgt der Zustand *rechnet* / *wartet auf Arbeit vom Pool* / *kein Rechenprozess* (`monitor::work_state`). **Kerne:** Es zählt die CPU-Nutzung aller Rechenprozesse des Miners (`LoadMeter::busy`, ab `BUSY_PERCENT` = 10 % eines Kerns), nicht die it/s. Grund (gemessen mit 3.14.1.0, Epoche 246): Ein Auftrag hat ein Zeitbudget von 25 Minuten (`STEER3942_BUDGET=1500` in der Umgebung des Rechenprozesses), und bis der erste fertig ist, meldet der Client 0 it/s bei voller Last; danach meldet er den letzten Wert weiter, auch wenn der nächste Auftrag noch fehlt. Solange noch kein Messwert da ist, sind `rate` und `cpu_rate` `null` (`monitor::shown_cpu_rate`), und die Oberfläche zeigt „–“ und `status.first_job`. **Grafikkarte:** Dort kommen Werte sofort, es entscheidet die Momentanleistung. Der Zustand gilt erst nach 3 gleichen Messungen (beim Start meldet der Client 0 it/s, bevor seine Prozesse laufen), *wartet* bei den Kernen erst nach 12 (1 Minute, `CPU_REST_TICKS`), weil die CPU zwischen zwei Aufträgen kurz ruht. Er kommt nur bei Wechseln ins Protokoll. Im Status wird `status.running` dann zu `status.waiting_pool` bzw. `status.no_worker`. Wartet ein Miner insgesamt 30 Minuten (`IDLE_WARN_TICKS` = 360 Messungen) auf Arbeit, ohne dass zwischendurch Arbeit kam, schreibt die App einmal einen Hinweis ins Protokoll, und Zustand/Status werden zu `waiting_long` / `status.waiting_pool_long`. Der Zähler übersteht Neustarts des Clients und steht nur bei Arbeit wieder auf null; Messungen ohne laufenden Client zählen nicht; er liefert auch die angezeigte Wartezeit (`waiting_seconds` in `status` und `status.parts`). Wartet der Rechenprozess und hat er 8 Messungen (40 s) lang keine stehende Verbindung zu einem anderen Rechner (`monitor::has_remote_connection`: Windows `GetExtendedTcpTable`, Linux `/proc/<pid>/net/tcp`), wird der Zustand `no_gateway` / `status.no_gateway` („kein Platz beim Verteiler“): Das Gateway ist voll („gateway at capacity“, Neuversuch alle 30 s) oder nicht erreichbar. Zurück geht es nach 2 Messungen mit Verbindung. Der Port wird nicht geprüft, damit eine Änderung bei qubic.li keine falsche Meldung auslöst. Eingriffe gibt es keine.
- Aufgaben auf Vorrat gibt es nicht (geprüft mit 3.14.1.0): Das Gateway verteilt Teilstücke mit Frist über eine stehende Verbindung („job … past its deadline …, also given to …“), der Client hat keine Einstellung zum Vorladen oder Pausieren, und das Gateway begrenzt häufiges Anmelden („rate-limited … joins“). Die App kann nur Neustarts vermeiden: Pausen mit Schonfrist (Tabelle unten) und gebündelte Änderungen der Kernzahl (`engine.rs`, `Settle`: Bei laufendem Miner gilt eine neue Kernzahl erst, wenn sie 20 s unverändert ist; Anhalten, Starten und andere Empfänger gelten sofort). Gemessen am 22./23.12.2026: 2 bis 6,5 Minuten vom Start bis zur ersten Arbeit, davon rund 20 s Programmstart.
- Stromverbrauch (`power.rs`, `status.cpu_watts` / `status.gpu_watts`, Zeile in der Kachel *Kerne*): Prozessor unter Windows über den Leistungsindikator `\Energy Meter(*)\Power` (PDH mit englischem Namen, ohne Adminrechte; Milliwatt; nur Instanzen `…_PKG`, die übrigen sind darin enthalten), unter Linux aus `/sys/class/powercap/intel-rapl:N/energy_uj` (meist nur für root lesbar, der Dienst ohne Root-Rechte liefert also nichts). Mittelwert zwischen zwei Takten der Steuerung. Grafikkarte: `nvidia-smi --query-gpu=power.draw` alle 10 s im Hintergrund (Zeitgrenze 5 s, nach einem Fehler erst nach 5 min wieder), nur solange der GPU-Miner läuft, weil die Abfrage eine schlafende Notebook-Karte wecken würde. Für AMD-Karten kein Wert. Immer der ganze Chip mit allen Programmen, nie die Steckdose. Fehlende Werte oder 0 → `null`, die Zeile bleibt leer. Geprüft am 27.12.2026 auf einem Intel-Notebook (Windows 11), noch nicht auf AMD-Prozessoren oder mit einer echten Nvidia-Karte.
- „Konsole öffnen“ (`open_console`): Ein Fenster an den laufenden Client anhängen geht nicht, weil die App seine Ausgabe liest. Stattdessen öffnet die App ein Konsolenfenster, das `miner.log` live mitlaufen lässt: Windows `powershell.exe -NoExit … Get-Content -Wait -Tail 50` (neues Konsolenfenster), Linux das erste vorhandene von `x-terminal-emulator`, `gnome-terminal`, `konsole`, `xfce4-terminal`, `mate-terminal`, `xterm` mit `tail -F` (Pfad als eigenes Argument, nie im Befehlstext). Ohne Terminal: Fehler `no_terminal|<Pfad>`, die Oberfläche zeigt den Pfad.
- Gestaltung: Farben, Schriftgrößen und Bausteine (Panel mit Wert `.card.tile`, Raster `.tiles`, ⓘ-Tooltip `.info` …) sind in `app/ui/style.css` zentral festgelegt und in [DESIGN.md](DESIGN.md) beschrieben. Neue Seiten nutzen diese Bausteine, keine Inline-Styles.
- Startseite (Reihenfolge): Kennzahlen (Kerne, Leistung mit Kurve, Lösungen dieser Epoche, Epoche mit Restzeit, Kurs), Aufgabe des Netzes als Kacheln (Tipp der Kolonie, Regeln der Aufgabe, Vergleich Dein PC / Netzwerk; Spaltenzahl = Kachelzahl, höchstens 5; unter 1180 px 3, unter 760 px 2 Spalten wie die erste Zeile; beide Zeilen nutzen dieselbe Kachel `.tile`: Überschrift 13 px, Wert 20 px, Text darunter 13 px; dieselbe Kachel auch auf Auszahlungen, Meine Rechner und Weltkarte) (siehe „Aufgabe des Netzwerks anzeigen“), Protokoll, „Alle deine Rechner“, Empfänger (nur bei Projekt oder Aufteilung; im Modus „Für mich“ ausgeblendet, Beträge stehen unter „Auszahlungen“; bei Aufteilung die Kerne je Empfänger und darunter eine Zeile je laufendem Miner aus `status.parts`). Das Protokoll holt alle 5 s neue Zeilen und zeigt sie einzeln im Sekundentakt an (feste Höhe, 10 Zeilen; mehr als 15 wartende Zeilen → Sprung auf die letzten 10). Bei `prefers-reduced-motion` keine Bewegung.

## Einstellungen und Umsetzung

| Einstellung | Umsetzung |
| --- | --- |
| Anzahl Kerne | `amountOfThreads`, Standard: Hälfte der Kerne |
| Nur im Leerlauf | Keine Maus-/Tastatureingabe seit `idle_minutes` (Standard 30, 1–120) → Miner starten, sonst stoppen |
| Wann (`when`, Standard `always`) | `always`: eingestellte Kerne, solange keine Pause greift. `idle`: siehe oben. `schedule`: nur im Zeitfenster. Ältere `settings.json` (ohne `settings_version`) mit dem früheren Standard 3 für `idle_minutes` werden beim Laden auf 30 gehoben |
| Zwei Stufen (entfernt) | `two_stage`/`threads_in_use` bleiben im Dateiformat (ältere App-Versionen auf gekoppelten Rechnern lesen sie), werden aber nicht mehr ausgewertet; `Settings::migrate` setzt `two_stage` ab `settings_version` 3 auf `false`, die Oberfläche speichert immer `false` |
| Pause bei Fremdlast (`pause_on_load`, Standard aus) | CPU-Last anderer Prozesse > `load_threshold` (Standard 85 %) 3 Minuten durchgehend → Pause; weiter nach 1 Minute durchgehend darunter (`controller::LoadGate`). Grund: Jede Pause kostet einen neuen Platz in der Warteschlange; der Miner läuft ohnehin mit niedriger Priorität. Zum Miner zählt jedes Programm, dessen Datei im Miner-Ordner liegt (`monitor::LoadMeter`), also auch die Rechenprozesse `qli-worker-…` des Clients |
| Miner beenden | Der qli-Client startet eigene Rechenprozesse, die beim Beenden des Clients weiterlaufen. `Miner::stop` und `Miner::start` beenden deshalb alle Prozesse aus dem Miner-Ordner (`kill_strays`), auch Reste nach einem Absturz der App |
| Zeitplan, Akkubetrieb (`pause_on_battery`, Standard aus) | Systemzeit bzw. Energiestatus. Akkubetrieb gilt erst nach 2 Minuten ohne Strom (`controller::BatteryGate`); startet die App im Akkubetrieb, sofort |
| Energiesparmodus verhindern (`keep_awake`, Standard an) | Windows: `PowerCreateRequest` + `PowerSetRequest(PowerRequestSystemRequired)`, solange der Miner läuft; sonst `PowerClearRequest`. Nur System, nicht Bildschirm. Grund in `powercfg /requests`: „Qubic@home: Mining läuft“. Linux: noch ohne Wirkung |
| Grafikkarte (`gpu`, Standard aus; `gpu_idle_only`, Standard an, Server-Profil aus; `gpu_pause_fullscreen`, Standard an, Server-Profil aus; `gpu_wait_minutes`, Standard 10, 1–120; Pause-Knöpfe `cpu_paused`/`gpu_paused`) | **Zwei qli-Clients:** Kerne und Grafikkarte laufen als getrennte Prozesse (`miner::Kind::Cpu/Gpu`, `Miner::gpu_twin`, gleicher Versionsordner, gemeinsames Protokoll mit Vorsilbe `[CPU] `/`[GPU] ` und gemeinsamer Epochen-Zähler). So startet ein GPU-Wechsel die Kerne nicht neu. Kerne: `Trainer:Cpu=true`, `CpuThreads=n`, `Gpu=false`, Alias wie bisher. Grafikkarte: `Trainer:Cpu=false`, `Gpu=true`, Alias `<alias>-gpu` (beim Pool getrennt sichtbar). Geprüft mit qli 3.14.1.0: zwei Clients nebeneinander, auch aus demselben Ordner, verbinden sich beide mit dem Pool und rechnen mit eigenen Rechenprozessen. Rechenprozesse hängen (auch verschachtelt) unter ihrem Client; `miner::tree_root` ordnet sie zu, `kill_strays` beendet nur Prozesse, die zu keinem anderen laufenden Client gehören (Liste `clients`). Startparameter `--ClientSettings:Trainer:Gpu=true\|false` immer ausdrücklich (`miner::client_args`): Ohne Angabe nimmt qli die GPU von sich aus. Bei eingeschalteter GPU gibt die App zusätzlich `--ClientSettings:Trainer:GpuVersion=CUDA|AMD` mit (`hardware::gpu_version`: Nvidia vor AMD; ohne erkannte Karte keine Angabe, dann erkennt qli selbst). Grund: Die eigene Erkennung von qli 3.14.1.0 findet Karten nicht zuverlässig (gemessen: RTX 4060 Ti, Treiber 610.88, ohne Angabe „GPU: Disabled“, mit `GpuVersion=CUDA` „Enabled with CUDA“). Ohne passende Karte meldet qli für die GPU nichts, die CPU rechnet weiter (geprüft mit 3.14.1: nur GPU ohne Karte → „No active trainers (CPU or GPU)“). Entscheidung `controller::decide_gpu`, unabhängig von den Kernen: Hauptschalter `enabled`, `gpu_paused`, Zeitplan, Akku und Fremdlast wie bei den Kernen; mit `gpu_pause_fullscreen` nicht, solange Windows ein Vollbild-Programm meldet (`monitor::fullscreen_app`, `SHQueryUserNotificationState` = `QUNS_BUSY` oder `QUNS_RUNNING_D3D_FULL_SCREEN`; erkennt auch Spiele mit Controller), und erst `gpu_wait_minutes` nach dessen Ende; mit `gpu_idle_only` erst nach `gpu_wait_minutes` ohne Eingabe (unbekannter Leerlauf = benutzt). Der Modus „Nur im Leerlauf“ der Kerne gilt für die GPU nicht. Pause-Knöpfe: Tauri `set_paused { part: "cpu"|"gpu", paused }` (`Core::set_paused`); ist `enabled` aus, setzt „weiter“ `enabled` und pausiert den anderen Teil. `set_enabled(true)` (Symbol neben der Uhr, Konsole `start`) hebt beide Pausen auf. Status: `running` (irgendein Teil), `threads`, `gpu` (GPU-Client läuft), `reason` (Kerne, z. B. `status.paused_cpu`), `gpu_reason` (None, wenn `gpu` aus; z. B. `status.gpu_fullscreen`, `status.gpu_after_fullscreen`, `status.gpu_waiting_idle`, `status.paused_gpu`), `rate` (Summe), `cpu_rate`, `gpu_rate`, `sols` (Summe beider Clients). Erkennung zur Anzeige (`hardware.gpus [{name, vendor}]`, `vendor` = nvidia/amd/other): Windows `reg query` der Geräteklasse `{4d36e968-…}` (`DriverDesc`), Linux `lspci`, sonst Hersteller-ID aus `/sys/class/drm`. Die GPU-Last zählt nicht zur Fremdlast-Messung (nur CPU) |
| Priorität | Miner-Prozess immer mit niedriger Priorität |
| Start mit dem Computer (`autostart`, Standard an) | `tauri-plugin-autostart` mit Argument `--minimized`. Fenster beim Autostart zeigen (`show_on_autostart`, Standard an; fehlt das Feld in älteren Dateien, gilt an): ohne Haken bleibt das Fenster beim Start mit `--minimized` versteckt (nur Symbol neben der Uhr), sonst `show` + `set_focus`. Wirkt nur in der Computer-App |
| Fenstergröße beim Start | `fit_to_screen`/`start_rect` in `src-tauri/src/lib.rs`: nutzbare Fläche (ohne Taskleiste) mit 10 px Abstand, höchstens 1920 × 1200 logische Pixel (etwa ein 26-Zoll-Monitor), mittig. So füllt die App auf Ultrawide-Monitoren (49 Zoll, 32:9) nicht die ganze Breite |
| Hinweis auf neue App-Version | Befehl `app_update`: `GET https://api.github.com/repos/AndyQus/qubic-at-home/releases/latest` (ohne Anmeldung, nur veröffentlichte Releases, keine Entwürfe/Vorabversionen), vergleicht `tag_name` numerisch mit der eigenen Version (`is_newer`). Die Oberfläche prüft beim Start und danach stündlich und zeigt bei einer neueren Version einen Link in der Seitenleiste und *Herunterladen* im Info-Tab; beides öffnet die feste Adresse `…/releases/latest` (`open_release_page`). Nichts wird automatisch geladen oder installiert. Voraussetzung: Das Repository ist öffentlich, sonst antwortet GitHub ohne Anmeldung mit 404 und es erscheint kein Hinweis. GitHub erlaubt ohne Anmeldung 60 Anfragen je Stunde und IP |

Bewusst **nicht**: „X % CPU-Zeit“ per An/Aus-Takt (Temperaturwechsel, Hardwarebelastung).

## Kursdaten

- USD: `https://report.qubic.tools/v1/price/at?t=<unix>` (Quelle: Qubic `/v1/latest-stats`), höchstens 1 Abfrage pro Minute → nur der Server fragt ab.
- EUR: Umrechnung mit EZB-Referenzkurs des Tages.
- Gegenprobe: **nicht** CoinGecko – report.qubic.tools und CoinGecko haben dieselbe Herkunft (Qubics Stats-Dienst bezieht von CoinGecko). Eine unabhängige zweite Quelle ist noch zu wählen. Falls doch CoinGecko: nur mit fester Kennung `qubic-network` (es gibt mehrere andere Token namens „QUBIC“).
- Pro Auszahlung gespeichert: Zeit (UTC), Menge, Kurs EUR/USD, Wert EUR/USD, Kursquelle, Absender, Transaktions-ID.

## Konto, Team und Projekte

- Keine Registrierung; die Qubic-Adresse dient nur der Auszahlung. Nie einen Seed verarbeiten.
- Team und Land stehen in einem Profil (Tabelle `participants`), abgesichert über den lokal erzeugten Geräteschlüssel. Ein weiteres Gerät derselben Adresse nutzt zunächst deren Profil (`isOwner: false`). Ändert es etwas, legt der Server ein eigenes Profil an (`updateProfile` in `accounts.js`); das bisherige bleibt unverändert, denn die Adresse ist öffentlich und reicht nie, um fremde Angaben zu ändern. Die App sendet deshalb nur echte Änderungen (`profileChanges` in `app.js`). Der Übertragungscode führt Geräte derselben Adresse wieder in einem Profil zusammen; das Gerät mit der Eingabe verwaltet es, ein leer gewordenes Profil wird gelöscht.
- Namen von Personen speichert der Server nicht: Einen Namen, den Apps bis 0.0.5 noch senden, übergeht er, früher eingetragene löscht `migrate` in `db.js` beim Start. `GET /v1/leaderboard` ohne `by=team` gibt es nur noch für diese Apps und liefert Kennungen wie `Anonym-ab12`.
- Teams: Der Server stellt unter `GET /v1/teams` alle vorhandenen Teams bereit; App und Webseite bieten sie zur Auswahl bzw. Anzeige an. Gleiche Namen in anderer Groß-/Kleinschreibung werden beim Speichern auf das vorhandene Team abgebildet. Teilnehmer ohne Team bilden auf der Webseite die Gruppe „Anonymous“ (eigenes Feld `anonymous`, nur ausgewertet, nie gespeichert); die App zeigt sie nicht.
- Gesamtleistung: `engine::rate_loop` (App und Dienst) sendet einmal pro Minute signiert die aktuelle Leistung des Geräts (`{its, computing, projects}`, Kerne und Grafikkarte zusammen, alle Empfänger; `computing`: mindestens ein Miner hat den Zustand `working`) an `PUT /v1/me/rate`. Der Server behält nur den letzten Wert je Gerät und veröffentlicht Summen (gesamt und je Team) aus Meldungen, die höchstens 5 Minuten alt sind. Bis zum ersten Messwert meldet ein Gerät 0 it/s, zählt mit `computing: true` aber schon als rechnend (Apps bis 0.0.5 senden das Feld nicht, bei ihnen zählt eine Leistung über 0). Die Summe eines Teams erscheint auch, wenn nur ein Mitglied rechnet (`teamRates` in `stats.js`); da es keine Namen gibt, ist sie nur dem selbst gewählten Teamnamen zugeordnet. „Rechnen gerade“ (gesamt und je Projekt, `LIVE` in `stats.js`) stützt sich auf `busy_at`, die letzte Meldung als rechnend innerhalb von 5 Minuten, damit die Anzeige zwischen zwei Arbeitsschüben des Pools nicht flackert. `projects` nennt je unterstütztem Projekt `{id, its, computing}` mit dessen Anteil (`Settings::supported_projects`: gewählter Empfänger, `alloc`, eingeschaltete Grafikkarte; auch pausiert, ohne „self“ und Entwickler). Der Server ersetzt damit die Zeilen des Geräts in `device_projects`; `projectSupport` in `stats.js` zählt daraus. Für Apps bis 0.0.6, die das Feld nicht senden (`devices.reports_projects` = 0), gilt das Projekt aus der Anmeldung mit der gesamten Leistung. Die Tabelle `rate_history` hält Stundenmittelwerte über alle Geräte für eine spätere Kurve fest. Nicht überprüfbar, deshalb nie für die Rangliste.
- Projektliste: Adressnachweis + Freigabe durch Prüfer; Liste signiert mit einem Schlüssel, der nicht auf dem Server liegt; App prüft die Signatur; Adressänderungen muss der Nutzer bestätigen.

## Sicherheitsregeln

1. Niemals Seeds anfordern, speichern oder übertragen. Das freiwillige Token für qubic.li bleibt auf dem Rechner: nicht in `settings.json`, nicht an die Oberfläche, nicht an andere Rechner, nicht ins Protokoll, nicht als Startparameter.
2. Nur vom Pool bestätigte Arbeit zählt für Rangliste und Belohnungen.
3. Kein unsichtbarer Modus; Mining nur nach ausdrücklicher Zustimmung.
4. Zufallszahlen nur aus dem sicheren Zufallsgenerator des Systems.
5. Weltkarte nur mit Zustimmung und nur pro Land (ISO-Code, z. B. `DE`): keine Stadt, keine Koordinaten; der Server gibt nur die Anzahl je Land aus. Zählt nie für Belohnungen. Frühere Stadtangaben löscht der Server beim Start. Teilnehmer ohne Team und Land erscheinen in App und Webseite nur als Summe, symbolisch bei den Malediven (`MV`) und so beschriftet.

## Lokal testen

1. qli-Client unter Windows mit eigener Adresse starten.
2. Im Ordner `server/`: `docker compose up -d --build` (Docker Desktop), dann <http://localhost:8080> öffnen. Für erfundene Beispielzahlen in der Rangliste `POOL_ADAPTER=demo` in `server/.env` setzen.
3. Öffentlich: Image `andyqus/qubic-at-home` von Docker Hub unter qubic-at-home.qubic.tools, mit `server/docker-compose.hub.yml` (siehe [server/README.de.md](../server/README.de.md), „Veröffentlichung auf Docker Hub“).

Startgröße der Instanz (Schätzung): 2 vCPU, 4 GB RAM, 40 GB SSD, HTTPS, tägliche Sicherung.

## Plattformen

| Gerät | Status |
| --- | --- |
| Windows x64 | Geplant |
| Linux x64/arm64 | Geplant |
| iPhone, Android | Begleit-App ohne Mining (Store-Regeln) – geplant |
| Mac | Nicht geplant |

## Wenn Qubic den Mining-Algorithmus ändert

Die Anpassung an einen neuen Algorithmus ist Aufgabe des Pools, nicht von Qubic@home. Der qli-Client lädt zu jeder Epoche selbst den passenden Rechenteil (Runner) vom Pool und startet ihn. Qubic@home baut deshalb **keinen eigenen Miner** und liefert keinen Runner mit.

Was trotzdem bei Qubic@home liegt:

| Aufgabe | Wann |
| --- | --- |
| Nach jeder Qubic-Änderung einmal testen, ob App und Client noch zusammenspielen | Bei jeder angekündigten Änderung |
| Neue Client-Version ausliefern, falls der Pool eine verlangt (nicht nur einen neuen Runner) | Selten |
| Neue Konfigurationsschlüssel oder Anforderungen (RAM, Treiber) in der App übernehmen | Bei Bedarf |
| In der App anzeigen: „Qubic stellt gerade um, Mining kann kurz ruhen“ | Während einer Umstellung |
| Hardware-Prüfung bei der Installation an neue Mindestanforderungen anpassen | Bei steigenden Anforderungen |

Regel: Kein eigener Pool und kein eigener Runner in der ersten Version. Sonst läge die Anpassung bei jedem Algorithmuswechsel bei uns.

## Mehrere Pools

Die App ist eine schöne Oberfläche über den offiziellen Minern der Pools. Jeder Pool bekommt einen eigenen **Adapter**: Er startet das Programm des Pools mit der richtigen Konfiguration, liest dessen Ausgabe und fragt die Statistik beim Pool ab.

| Pool | Programm | Konto | Für-ein-Projekt-Modus |
| --- | --- | --- | --- |
| qubic.li | `qli-Client` | Nur Qubic-Adresse, ohne Anmeldung möglich | Ja, Projektadresse als Auszahlungsadresse |
| apool | `apoolminer` (GitHub apool-io) | E-Mail-Registrierung und Unterkonto nötig | Nein, Auszahlung erst auf das apool-Konto |
| Qubic-Solutions | `rqiner` | Qubic-ID und Label | Zu prüfen |
| Jetski | `qubjetski` (GitHub jtskxx) | Wallet-Adresse und eindeutiger Worker-Name; die Anleitung nennt keine Registrierung | Zu prüfen |
| Singularity | Noch nicht bekannt, der Pool öffnet laut seiner Webseite Mitte Januar | Modus ohne Konto angekündigt | Zu prüfen |

Regeln:

- **Version 1: nur qubic.li.** Ohne Anmeldung, und Projekte lassen sich direkt unterstützen. Das passt zu „Einfachheit zuerst“.
- **Version 2: apool als Expertenoption** für Leute, die dort schon ein Konto haben: Unterkonto eintragen, fertig.
- **Kandidaten: Jetski und Singularity** (Stand 30. Dezember 2026), weil beide ohne Konto zu „Einfachheit zuerst“ passen. Reihenfolge und Version sind offen. Bei Jetski zu klären: Die Lizenz des Miners ist proprietär und verbietet die Weitergabe, die App müsste ihn also direkt beim Pool laden; Prüfsummen oder Signaturen und eine Statistik-Schnittstelle sind nicht dokumentiert.
- Weitere Pools nur, wenn sie eine Statistik-Schnittstelle haben und dem Einbinden zustimmen. Jeder Pool bedeutet eigene Updates und eigene Tests.
- Rangliste über Pools hinweg nur mit einer vergleichbaren Größe (z. B. bestätigte Lösungen pro Epoche), nie mit pool-eigenen Punkten.
- Manche Pool-Programme minen im Leerlauf zusätzlich andere Coins (z. B. XMR, Quai, Aleo). Die App schaltet das aus oder zeigt es deutlich an.

## Linux ohne Bildschirm

Ein Programmkern, mehrere Oberflächen:

| Oberfläche | Für wen |
| --- | --- |
| Fenster mit Symbol neben der Uhr | Linux-Desktop, wie unter Windows |
| `qubic-at-home` in der Konsole (`status`, `start`, `stop`, `setup`, …) | Server und Bastler (umgesetzt) |
| Hintergrunddienst (systemd), Installation aus der App per SSH | Rechner ohne Bildschirm (umgesetzt, siehe „Meine Rechner“) |
| Verwaltung über die Begleit-App oder den Browser | Alle, auch von unterwegs |
| Docker-Image (später) | Home-Server |

Sicherheit: Die Browser-Verwaltung ist standardmäßig nur am eigenen Rechner erreichbar. Zugriff aus dem Heimnetz nur nach Kopplung mit einem Code. Eine neue Auszahlungsadresse muss zusätzlich bestätigt werden, damit niemand im Netzwerk die Belohnungen umleiten kann.

## Mehrere Rechner verwalten („Meine Rechner“): PCs im Netzwerk und gemietete Server

Eine App steuert beliebig viele weitere Rechner. Zwei Arten (`kind` in `servers.json`):

- **`lan` – PC im eigenen Netzwerk:** ein anderer Windows- oder Linux-PC mit der Qubic@home-App. Er wird per Einmal-Code gekoppelt; seine App bietet dann dieselbe HTTPS-Schnittstelle wie der Server-Dienst, nur aus dem eigenen Netzwerk erreichbar.
- **`ssh` – gemieteter Linux-Server** (meist Ubuntu ohne Bildschirm): Die App richtet ihn per SSH ein (Dienst `qubic-at-home-agent`).

Danach sind beide Arten gleich: verschlüsselte Verbindung mit festem Zertifikat, signierte Befehle, dieselbe Liste, derselbe Haken „Wie dieser PC“.

### Aufbau

```
Dein PC: App ──(HTTPS, festes Zertifikat, signierte Anfragen)──> Server 1: qubic-at-home-agent (systemd) ──> qli-Client ──> Pool
             ├──────────────────────────────────────────────────> PC im Netzwerk: Qubic@home-App (Fernsteuerung an) ──> qli-Client ──> Pool
             ├── nur beim Hinzufügen eines Servers: SSH ─────────> Server n
             └── nur beim Koppeln eines PCs: POST /v1/pair ──────> PC n
```

| Teil | Ort | Aufgabe |
| --- | --- | --- |
| Programmkern | `app/core` | Einstellungen, Regeln, Miner, Aufteilung, Steuer-Takt (`engine.rs`), Protokoll der Fernsteuerung (`remote.rs`), Kopplung per Code (`pairing.rs`), fernsteuerbarer Rechner (`host/`: HTTPS-Schnittstelle `server.rs`, Besitzer `config.rs`, Zertifikat `tls.rs`). Gemeinsam für App und Dienst. |
| Dienst | `app/agent` | `qubic-at-home-agent`: statisches Linux-Programm (x86_64, musl). Läuft als systemd-Dienst, rechnet selbstständig, bietet die HTTPS-Schnittstelle (`qubic_at_home_core::host`) und die Konsole `qubic-at-home`. |
| Installationsskript | `app/agent/install.sh` | Legt Benutzer, Dateien, systemd-Dienst und Konsole an, koppelt die App, öffnet optional die Firewall. In die App eingebaut. |
| App | `app/src-tauri/src/ssh.rs`, `servers.rs`, `lib.rs` | Installation per SSH, Kopplung per Code (`lan_add`), Liste der Rechner (`servers.json`), Fernsteuerung dieses PCs durch andere (`host_*`), Befehle für die Oberfläche. |

Ein gemieteter Server rechnet auch, wenn der PC aus ist. Ein PC im Netzwerk ist nur steuerbar, solange er an ist und seine App läuft (Autostart wird beim Einschalten der Fernsteuerung gesetzt). Die steuernde App ist nur Fernbedienung und Anzeige.

### PC im eigenen Netzwerk koppeln (Kopplung per Code)

Auf dem PC, der gesteuert werden soll (B), schaltet der Nutzer *Meine Rechner › Von einem anderen PC steuern lassen* ein oder wählt **Kopplungscode anzeigen** (auch aus der Ersteinrichtung: „Von anderem PC einrichten“). Auf dem steuernden PC (A) gibt er unter *+ Rechner hinzufügen › PC in meinem Netzwerk* Rechnername oder IP und den Code ein.

1. **B** startet die Schnittstelle (`host_server::serve_on`) auf `0.0.0.0:7451` mit eigenem TLS-Zertifikat im App-Ordner (`tls-cert.der`, `tls-key.der`) und erzeugt einen Code: 12 Zeichen Crockford-Base32 (60 Bit, ohne I, L, O, U), angezeigt als `XXXX-XXXX-XXXX`, 10 Minuten gültig, nur im Speicher.
2. **A** liest das Zertifikat von B ohne ihm zu vertrauen (`remote::peek_fingerprint`) und sendet mit festem Fingerabdruck eine mit dem eigenen `remote.key` signierte Anfrage `POST /v1/pair` mit `{ name, proof }`, `proof = HMAC-SHA256(Code, "AH-PAIR-1/request\n" + Schlüssel + "\n" + Fingerabdruck)`. Der Code selbst geht nie über das Netz.
3. **B** prüft Signatur (der Absender besitzt den Schlüssel) und Beweis mit dem **eigenen** Fingerabdruck. Stimmt beides, trägt B den Schlüssel in `agent.json` als Besitzer ein, verwirft den Code und antwortet mit dem Gegenbeweis (`AH-PAIR-1/reply`).
4. **A** prüft den Gegenbeweis (sonst `bad_reply`: an der Adresse antwortet ein anderes Gerät), speichert den Rechner mit `kind: "lan"` und festem Fingerabdruck und richtet ihn wie diesen PC ein (`setup_like_this_pc`). War B noch nicht eingerichtet, ist B damit fertig; die Oberfläche von B bemerkt das und verlässt die Ersteinrichtung.

Ein Angreifer im Netzwerk, der sich dazwischenschaltet, hätte ein anderes Zertifikat: Der Beweis passt dann nicht zum Fingerabdruck von B, und den Code kennt er nicht. Fehlversuche: 5 falsche Beweise verbrauchen den Code (`bad_code`, danach `no_pairing`); zusätzlich gilt die IP-Sperre der Schnittstelle. Koppeln mit sich selbst erkennt A am eigenen Fingerabdruck (`self_pair`). Ein erneutes Koppeln desselben PCs (gleiches Zertifikat oder gleiche Adresse) ersetzt den Eintrag; Haken und Name bleiben.

Auf B gilt zusätzlich: Die Schnittstelle nimmt nur Verbindungen aus dem eigenen Netzwerk an (`host::is_local`: private IPv4-Bereiche, link-lokal, `fc00::/7`, `fe80::/10`, Loopback). B behält sein eigenes Einstellungsprofil (z. B. „Nur im Leerlauf“); die Detailansicht auf A bietet dafür zusätzlich „Nur, wenn der PC nicht benutzt wird“ und erzwingt die Server-Werte (immer, keine Akku-Pause) nur bei `kind: "ssh"`. Die Windows-Firewall fragt beim ersten Start der Schnittstelle nach; die Oberfläche bittet, den Zugriff für private Netzwerke zu erlauben.

Befehle der App: `lan_add` (A), `host_status`, `host_set_enabled`, `host_pair_start`, `host_pair_stop`, `host_remove_owner` (B).

### Server hinzufügen (Installation per SSH)

1. Nutzer bestätigt, dass sein Anbieter Mining erlaubt, und gibt Name, IP, SSH-Port, Benutzer und Passwort bzw. Pfad zum SSH-Schlüssel ein (bei Nicht-root mit Schlüssel zusätzlich das sudo-Passwort).
2. Die App liest den SSH-Hostschlüssel **ohne Anmeldung** und zeigt dessen Fingerabdruck (`SHA256:…`). Erst nach Bestätigung wird ein Passwort gesendet. Weicht der Schlüssel beim eigentlichen Verbinden ab, bricht die App ab (`host_key_changed`).
3. Anmelden, Hardware prüfen (`x86_64`, AVX2, systemd, RAM, root/sudo).
4. `qubic-at-home-agent` und `install.sh` nach `~/.qubic-at-home-install` hochladen, Skript als root ausführen (direkt, `sudo -n` oder `sudo -S` mit Passwort über die Standardeingabe, nie in der Befehlszeile). Danach wird der Ordner gelöscht und die SSH-Verbindung getrennt.
5. Das Skript gibt den SHA-256-Fingerabdruck des TLS-Zertifikats aus. Die App speichert ihn. Er kam über den geprüften SSH-Kanal, deshalb ist kein Vertrauen beim ersten Kontakt nötig.
6. Die App prüft die Verbindung und richtet den Server so ein wie diesen PC (Empfänger, Aufteilung, Entwickler-Kern, Grafikkarte, Qubic@home-Server).

Erneutes Hinzufügen derselben Adresse aktualisiert den Dienst; Zertifikat, Kopplung und Einstellungen bleiben erhalten.

Was auf dem Server entsteht:

| Pfad | Inhalt |
| --- | --- |
| `/opt/qubic-at-home/qubic-at-home-agent` | Programm |
| `/var/lib/qubic-at-home/` (0700, Benutzer `qubic-at-home`) | Einstellungen, Geräteschlüssel, TLS-Schlüssel (0600), `agent.json` (Port, Besitzer), `status.json`, Miner |
| `/etc/systemd/system/qubic-at-home.service` | Dienst als Benutzer `qubic-at-home`, `NoNewPrivileges`, `ProtectSystem=full`, `ProtectHome`, `PrivateTmp` |
| `/usr/local/bin/qubic-at-home` | Konsole |

### Authentifizierung und Sicherheit

- **Schlüssel der App:** eigener Ed25519-Schlüssel `remote.key` im App-Ordner (getrennt vom Geräteschlüssel beim Qubic@home-Server, der sich beim Moduswechsel ändert). Bei der Installation wird sein öffentlicher Teil als Besitzer in `agent.json` eingetragen.
- **Jede Anfrage signiert:** `AH-REMOTE-1\nMETHODE\nPFAD\nZEIT\nNONCE\nINHALT`, Kopfzeilen `x-ah-key`, `x-ah-ts`, `x-ah-nonce`, `x-ah-sig`. Zeit höchstens ± 5 Minuten, jede Nonce nur einmal (Schutz gegen Wiederholung). Fremde Schlüssel: `not_paired`.
- **TLS:** selbst erzeugtes Zertifikat des Dienstes, die App vergleicht den SHA-256-Fingerabdruck (Certificate Pinning). Abweichung: `fingerprint_mismatch`, keine Verbindung. Kryptobibliothek: rustls mit ring.
- **Sperre:** 20 Fehlversuche einer IP in 10 Minuten → 10 Minuten gesperrt. Höchstens 32 gleichzeitige Verbindungen, Anfragen bis 64 KiB.
- **Keine gespeicherten Passwörter:** SSH-Passwort, Passphrase und sudo-Passwort leben nur während der Installation im Speicher; die Oberfläche leert die Felder danach.
- **Seeds:** Dienst und App lehnen Seeds ab (Schnittstelle, Konsole, Oberfläche).
- **Eingaben:** Rechnername, Benutzer und Name werden geprüft; Argumente an die Shell sind in Anführungszeichen gesetzt.
- **Austragen:** in der App („Aus der Liste entfernen“, trägt den PC auf dem Server aus) oder auf dem Server mit `qubic-at-home unpair --all` (wirkt sofort).
- Bewusst nicht: dauerhafte Steuerung über SSH, Steuerung über den zentralen Qubic@home-Server als Vermittler.

### Netzwerk und Firewall

- Standard-Port **7451/TCP**, für Server und PCs im Netzwerk. Der Dienst hört nur auf `127.0.0.1`, bis die Installation die Fernsteuerung einschaltet (`qubic-at-home remote enable`).
- Bei der Installation wählbar: Port in `ufw` für alle öffnen (Standard), nur für die IP dieses PCs (aus `$SSH_CLIENT`), oder nichts ändern. Ist `ufw` nicht aktiv, ändert das Skript nichts.
- Eine Firewall des Anbieters im Kundenbereich kann die App nicht ändern; die Oberfläche weist darauf hin, wenn der Server nach der Installation nicht erreichbar ist.

### Schnittstelle des Dienstes

| Methode | Pfad | Zweck |
| --- | --- | --- |
| `GET` | `/v1/status` | Zustand, Hardware, Einstellungen, Version, `apiVersion`, Rechnername, `os` |
| `POST` | `/v1/enabled` | Rechnen ein/aus: `{ "enabled": bool }` |
| `PUT` | `/v1/settings` | Einstellungen (gleiche Prüfung wie in der App: Adresse nur ergänzen, weitere Empfänger gültig, kein Seed) |
| `POST` | `/v1/setup` | Für wen rechnen: `{ mode, address, projectId, supportDev, serverUrl }` |
| `GET` | `/v1/log` | Letzte 100 Zeilen des Miners |
| `POST` | `/v1/miner/check` | Miner-Verzeichnis sofort neu holen, neue qli-Version gleich installieren (ältere Dienste antworten mit „Unbekannter Pfad“, die App zeigt dann `agent_too_old`) |
| `POST` | `/v1/unpair` | Den anfragenden PC austragen |
| `POST` | `/v1/pair` | Kopplung per Code: `{ name, proof }`, signiert mit dem einzutragenden Schlüssel, aber ohne Besitzerprüfung. Nur solange ein Code angezeigt wird (`no_pairing`, `bad_code`). Antwort `{ paired, proof, hostname, apiVersion }`. Seit 0.1.4; der Linux-Dienst zeigt keinen Code und antwortet immer `no_pairing`. |

`apiVersion` (derzeit 1) steigt nur bei inkompatiblen Änderungen; die App zeigt dann „Server neu hinzufügen“ (aktualisiert ihn).

### Konsole auf dem Server

`qubic-at-home status | start | stop | threads <N> | setup --address <ID> | setup --project <ID> [--no-dev] | owners | unpair --all | remote enable [--port N] | remote disable | fingerprint | version`

Die Konsole schreibt in dieselben Dateien wie der Dienst; der Dienst liest Änderungen alle 5 Sekunden nach.

### Mehrere Rechner in der App

| Bereich | Umsetzung |
| --- | --- |
| „Meine Rechner“ | Dieser PC und alle weiteren Rechner: Adresse mit Art (*Netzwerk* oder *Server*), Zustand, Kerne, Leistung, Empfänger. Abfrage alle 15 Sekunden, solange die Ansicht offen ist. Darunter die Karte „Von einem anderen PC steuern lassen“ für diesen PC. |
| Gesamtansicht | Anzahl Rechner, davon rechnend, Leistung und Kerne gesamt |
| Pro Rechner | Pause/Weiter, Kerne, Immer/Zeitplan (bei `lan` auch Leerlauf), Kerne für den Entwickler (mit Rückfrage wie am PC), „So einrichten wie dieser PC“, Name, Name beim Pool (`device.alias`), Protokoll, Entfernen |
| Für alle | „Zeitplan auf alle Rechner übertragen“ (Zeitplan und Entwickler-Kern; Kerne bleiben je Rechner; Server bekommen statt Leerlauf „immer“) |
| „Für wen“ abgleichen | Je Rechner `followPc` in `servers.json` (Haken „Wie dieser PC“, nur in der App gespeichert; Befehl `server_follow_pc`). Neue Rechner: an; nach Neuinstallation bleibt der bisherige Wert. Ältere Listen ohne den Wert übernehmen beim Start einmal die frühere Einstellung `sync_servers` (`servers::migrate`), die sonst nicht mehr ausgewertet wird. Nach dem Speichern ruft die Oberfläche `servers_sync` auf, das nur für Rechner mit `followPc` `setup_like_this_pc` ausführt; neu gesetzter Haken gleicht sofort an. Ein erreichbarer Rechner mit `followPc`, der noch abweicht, wird beim nächsten Abfragen (Startseite oder „Meine Rechner“) einmal je Stand nachgezogen. |
| Abweichungen | `server_status` liefert zusätzlich `differs` aus `settings::recipient_diff(PC, Server)`: `not_setup`, `recipient`, `split`, `developer`, `server`. Die Liste zeigt dann „≠ Dieser PC“ (gelb mit `followPc`, sonst grau, weil gewollt), die Detailansicht die Punkte. Kerne und Zeitplan zählen nicht. |
| „So einrichten wie dieser PC“ | `setup_like_this_pc`: `POST /v1/setup` nur bei `settings::needs_registration` (Server nicht eingerichtet, anderer Modus oder Empfänger, anderer Qubic@home-Server, andere eigene Adresse), denn das erzeugt beim Server einen neuen Geräteschlüssel. Sonst nur `PUT /v1/settings` mit `alloc`, `dev_cores`, `dev_manual`, `dev_ask`, `gpu_target` (dazu `shares`/`support_dev` für ältere Dienste) und fehlender eigener Adresse, und nur bei Abweichung. Hat der Server weniger Kerne frei, kürzt er die weiteren Empfänger von hinten (kein Fehler). |
| Profil „Dauerbetrieb“ | Voreinstellung auf Servern: immer rechnen, alle Kerne außer einem, keine Leerlauf-, Akku- oder Lasterkennung |
| Zählung beim Server | Jeder Rechner ist ein eigenes Gerät mit eigenem `alias` (Name beim Pool), zusammengefasst über das Profil: ab Werk das der Qubic-Adresse, siehe *Konto, Team und Projekte*. So rechnen alle für dieselbe öffentliche ID und bleiben beim Pool unterscheidbar. |
| Auszahlungen | Pro Adresse, nicht pro Rechner. Rechner, die für die Adresse dieses PCs rechnen, sind damit erfasst. Eigene Adressen nur auf anderen Rechnern werden hier nicht protokolliert. |

### Grenzen der ersten Version

- Nur x86_64 (der qli-Client braucht AVX2), nur Linux mit systemd (Ubuntu, Debian und Verwandte).
- Server hinter einem Heimrouter ohne Portfreigabe sind nicht erreichbar (dafür bräuchte es später einen Vermittler mit Ende-zu-Ende-Signatur). PCs im Netzwerk nur im selben Netzwerk (kein Zugriff von unterwegs).
- PCs im Netzwerk: nur IPv4 (die Schnittstelle hört auf `0.0.0.0`); ändert sich die IP-Adresse, hilft der Rechnername oder erneutes Koppeln.
- Kein automatisches Update des Dienstes; „Server hinzufügen“ mit derselben Adresse aktualisiert ihn.

### Tests

| Test | Befehl |
| --- | --- |
| Kern (Protokoll, Wiederholungsschutz, Nachladen, Kopplungscode) und Schnittstelle inkl. TLS-Pinning, Besitzer-Prüfung und Kopplung per Code über echte Verbindung (`host::server::tests`) | `cd app/core && cargo test` |
| Dienst (baut gegen den Kern) | `cd app/agent && cargo test` |
| App (SSH-Eingaben, Hardware-Prüfung, Liste) | `cd app/src-tauri && cargo test` |
| Ganzer Ablauf gegen einen echten Server | `AH_IT_SSH_HOST=… AH_IT_SSH_USER=… AH_IT_SSH_PASSWORD=… AH_AGENT_BINARY=… [AH_IT_API=http://…:8080] cargo test install_on_real_server -- --ignored` |

Für den letzten Test eignet sich ein Container mit Ubuntu 24.04, systemd und SSH (`--privileged --cgroupns=host`). Geprüft werden: falscher Hostschlüssel und falsches Passwort werden abgewiesen, Installation per sudo mit Passwort, Verbindung mit festem Zertifikat, Einrichtung aus der Ferne (Seed abgelehnt), Neuinstallation behält Zertifikat und Kopplung.

## Aufgabe des Netzwerks anzeigen (BPP-9000 und spätere Aufgaben)

- Der Server liest alle 60 s `report.qubic.tools/v1/mining` und `/v1/btc` und liefert unter `GET /v1/task` eine einfache Form:
  `type`, `title {de,en}`, `explain {de,en}`, `epoch`, `network {solutions, perMinute}`, `highlights [{key, label {de,en}, value, hint {de,en}}]` (`hint` = Erklärung hinter dem ⓘ der Kachel; fehlt sie, nimmt die App ihren eigenen Text `tip.<key>`, sonst kein ⓘ), `colonyCall {running, next}` (Richtung `up`/`down`, Stundenbeginn als Unix-Zeit).
- Vergleich in der App: `network.solutions` (= `colony.solution_count`, angenommene Netze der Epoche im ganzen Netzwerk) neben `status.epoch_tally.solutions`; `network.perMinute` (= `colony.delta_per_min`) × 60 neben dem eigenen Schnitt `solutions / (seconds / 3600)`, erst ab 3600 s Rechenzeit. Regeln gegen Unstimmigkeiten: Beide Spalten gelten immer für dieselbe Epoche. Ist die Epoche des Netzwerks noch unbekannt (kurz nach dem Start), zeigt die App „–“. Ist der eigene Zähler älter als die Epoche des Netzwerks, zeigt die App 0 (in der neuen Epoche noch nichts gefunden). Ist er neuer, werden die Netzwerkzahlen bis zur nächsten Abfrage nicht angezeigt. Highlights mit `key` `solutions` und `per_minute` stehen schon im Vergleich und werden nicht doppelt angezeigt. Der Vergleich gilt nur für diesen PC, nicht für „Meine Rechner“.
- Die App zeigt nur diese Felder an. Texte und Werte kommen vom Server, deshalb braucht eine neue Netzwerk-Aufgabe **kein App-Update**: nur `server/src/tasks.js` erweitern.
- Unbekannte Aufgaben werden neutral angezeigt („Aktuelle Aufgabe des Netzwerks“), die App stürzt nicht ab.
- Die Kachel ist nur Information. Der Miner selbst wird davon nicht gesteuert; Algorithmus-Wechsel übernimmt weiterhin der Pool (qubic.li).

## Neuronen-Animation

`app/ui/neural.js` zeichnet die Animation auf der Startseite (rechts neben dem Protokoll) und auf der Seite *Neuronen*. Ohne Bibliothek, Canvas 2D, die CSP bleibt unverändert. Aussehen und Prinzip nach [ann-visualizer](https://github.com/computor-tools/ann-visualizer) von Christos Dukakis (2022), der damals das echte Netz von Qiner.exe gezeichnet hat; eigenständig umgesetzt, kein Code übernommen (das Repository hat keine Lizenz). Die Nennung steht im Kopf von `neural.js`, hinter dem ⓘ und als Link rechts neben der Überschrift der Seite; der Link öffnet über den Befehl `open_credit_page` eine fest eingebaute Adresse (`CREDIT_URL` in `src-tauri/src/lib.rs`), die Oberfläche kann wie bei `open_project_page` keine beliebigen Adressen öffnen.

- **Wie im Original:** 10.000 Neuronen, die ersten 55 sind Eingänge, je Neuron bis zu 3 Eingänge. Raster: rechts ein Ausgang, Spaltenhöhe nach links um 3 wachsend, bis 20 % der Neuronen verteilt sind, dann gleich, ab 50 % um 1 fallend. Farben (Tokens `--viz-*` in `style.css`): Hintergrund `#111`, Raster und Verbindungen `#444`, lebende Neuronen rot, Maus gelb (Vorgänger), lila (Nachfolger), weiß (Neuron). Neu lebende Neuronen pulsieren (Alpha auf und ab).
- **Kein echtes Netz.** Der qli-Client gibt die Struktur nicht heraus. Das Netz wird zufällig aufgebaut: 10 % der Eingänge leer, 65 % der Verbindungen zu nahen Neuronen (`i·(1−r³)`), der Rest gleichmäßig links davon. So hängen im fertigen Netz im Mittel rund 3.000 Neuronen vom Ausgang ab, gut 80 % im linken Drittel, wie im Bild des Originals; mit nur gleichmäßigen Verbindungen wären es einige hundert. `NO_LINK` und `LOCAL` nach Änderungen nachmessen.
- **Ablauf:** Das Netz wächst von links nach rechts; Aufbauzeit aus der Summe der Leistung aller laufenden Rechner (`buildMs`: 1.000 it/s ≈ 3 Min., 8.000 ≈ 1 Min., 250 ≈ 6 Min., zwischen 1 und 10 Min.; bewusst langsam wie MyLedger, dort 100 s je Netz). Lebend sind beim Aufbau die Neuronen, von denen die drei neuesten abhängen, im fertigen Netz die, von denen der Ausgang abhängt (Breitensuche, jede Sekunde neu). Fertig: 2 s voll zeigen, dann in 8 s verblassen lassen (Deckkraft der Ebenen, `fade()`), dann neues Netz. „Gedimmt“ (kein Rechner rechnet) ist deshalb ein Abdunkeln (`filter: brightness`), keine Deckkraft. Bei Christos gab es keinen Aufbau (er holte alle 2,5 s das fertige Netz vom Miner); das Wandern von links nach rechts stammt aus der MyLedger-Fassung.
- **Mehrere Rechner:** `NeuralViz.update(liste)` mit allen Rechnern (dieser PC zuerst; `neuralMachines()` in `app.js` aus `state.status` und `srvStatus`). Jedes neue Neuron gehört einem Rechner, zufällig gewichtet nach Leistung, und wird in dessen Farbe gezeichnet (`--viz-c1` … `--viz-c8`, ab dem 9. wiederholt). Steigt bei einem Rechner `sols[0]` (sonst `epoch_tally.solutions`), leuchten alle lebenden Neuronen als Welle in seiner Farbe auf; steigt `sols[2]`, lila. Der Aufbau wird dadurch nicht verändert, das Netz wandert immer bis ganz rechts (früher wurde es bei einer Lösung sofort fertig; da Rechner öfter Lösungen finden, als ein Netz zum Aufbau braucht, kam es dann nie rechts an). Fällt ein Zähler (Neustart, neue Epoche), wird er nur neu gemerkt. Andere Rechner werden auf der Seite *Neuronen* und auf der Startseite alle 15 s abgefragt (`loadFleet`).
- **Stufen** (`NeuralViz.setMode`, Knöpfe auf der Seite *Neuronen*, gespeichert in `localStorage` unter `ah.vizMode`): `live` 24 Bilder/s, Rot jede Sekunde neu, Pulsieren; `calm` 8 Bilder/s, Rot alle 3 s, kein Pulsieren beim Aufbau (Lösungen schon); `still` fertiges Netz ohne Schleife (auch bei `prefers-reduced-motion`). Wechsel vom Standbild beginnt ein neues Netz.
- **Kleine Fläche** (`compact`, Startseite): Raster und lebende Neuronen als einzelne Bildpunkte statt Kreise, dünnere Linien, kleinere und schwächere Leuchtpunkte, halb so viele – sonst verschwimmt das dichte Raster.
- **Sparsam:** Raster mit grauen Verbindungen (wächst nur um die neu gebauten Neuronen) und lebende Neuronen liegen als eigene Ebenen (`.viz-layer`) unter der Fläche; je Bild wird nur das Pulsieren gezeichnet (vorgerenderte Leuchtpunkte, höchstens 120 neue je Sekunde), höchstens 24 Bilder/s. Die Schleife hält an, wenn kein Rechner rechnet und nichts mehr pulsiert, wenn keine Fläche sichtbar ist (`ResizeObserver` meldet Größe 0) oder das Fenster minimiert ist (`visibilitychange`). Bei `prefers-reduced-motion` nur das fertige Netz. Gemessen in der Browser-Vorschau (Chromium mit Grafikbeschleunigung, 1280 × 900, 1.000 it/s), Seite *Neuronen*: Lebhaft 1,8 % eines Kerns, Sparsam 1,0 %, Standbild 0,2 %; während einer Lösungswelle kurz mehr. Die Startseite braucht rund 7 % auch im Standbild: das kommt vom gleitenden Protokoll, nicht von der Animation. Ohne Grafikbeschleunigung etwa das Doppelte bis Dreifache; andere Seite oder Pause unter 0,1 %.
- Später geplant: dieselbe Animation mit Kerndaten als Bildschirmschoner.

## Animation „Gehirn“

`app/ui/brain.js` (`window.BrainViz`), Schnittstelle wie `NeuralViz`. Sinnbild, angetrieben von der Leistung; Canvas 2D ohne Bibliothek.

- **Auswahl:** *Einstellungen › Info › Animation*, Knöpfe `button[data-vizstyle]` (`neural` oder `brain`, ab Werk), gespeichert in `localStorage` unter `ah.vizStyle`, gilt sofort. `setVizStyle()` in `app.js` setzt `data-vizstyle` am `<html>`; CSS blendet die andere Zeichenfläche samt Ebenen aus (`.viz-neural` und `.viz-layer` bzw. `.viz-brain`). Die ausgeblendete Animation hat Größe 0 und hält ihre Schleife an. Menüpunkt, Überschrift und ⓘ wechseln den i18n-Schlüssel (`VIZ_KEYS`), die Nennung von Christos Dukakis steht nur bei *Neuronen*. Der Ansichtsname bleibt intern `neural`. Beide bekommen bei jedem `renderNeural()` dieselbe Rechnerliste. Ein gespeicherter unbekannter Wert (z. B. der entfernte `stream`) fällt auf `neural` zurück.
- **Bild:** Blick ins Innere eines Gehirns über die ganze Fläche (Einheitsraum 1,6 × 1, auf die Fläche gestreckt), einmal beim Laden mit festem Startwert aufgebaut (rund 0,1 s). 9 Nervenbahnen: Catmull-Rom-Kurven quer durchs Bild, Anfang und Ende außerhalb, alle 0,03 abgetastet, Neuronen der Reihe nach verbunden. Dazwischen Neuronen mit Mindestabstand 0,036 (Raster), je mit den 3 nächsten verbunden, mit 5 % eine weite (0,15–0,4). Jedes Neuron hat eine Tiefe (Größe 2,2–7,2 px und Helligkeit der Glaskugel). Grundebene (`.viz-brain-base`): schwarz (`--viz-bg` wie bei den Neuronen), 7 kaum sichtbare rote Nebelflecken (2,5 %), Geflecht in `--viz-brain` (Rot wie bei Christos) mit 16 % Deckkraft, Nervenbahnen 32 %, Kugeln als vorgerendertes Sprite in gedämpftem Rot (Licht von links oben, Deckkraft 25–70 % nach Tiefe). Die Blitze darüber leuchten grell in der Farbe des Rechners.
- **Blitze:** gezackt mit 5 bis 12 Knicken je nach Länge, zucken bei jedem Bild (40 % neu gewürfelt), 45 % mit einem Ästchen. Drei Striche je Gruppe: Schein in der Farbe des Rechners (10 px, 25 %), Saum (2,4 px, 70 %), Kern in derselben Farbe, um 35 % zu Weiß aufgehellt (1 px, `core()`). Farben je Rechner wie bei den Neuronen (`--viz-c1` … `--viz-c8`, dieser PC rot `#FF0000`); `BrainViz.color(i)` und `vizColor()` in `app.js` liefern dieselben. Leuchtflecken: vorgerenderter Stern (aufgehellter Kern, farbiger Schein, feine Strahlen).
- **Nervenbahnen:** Ein Blitz auf einer Bahn läuft mit 93 % weiter (bis 60 Schritte, schneller als im Geflecht); Abzweige ins Geflecht seltener. Anteil der Anstöße, die auf einer Bahn beginnen: `0,08 + 0,3·a` (mehr Leistung, mehr lange Blitze). Leuchtflecken auf Bahnen nur an jedem dritten Neuron.
- **Aktivität:** Leistung aller laufenden Rechner `R` (gleitend, 1,5 s) → `a = clamp((log10 R − 1) / 4, 0,05, 1)`; Anstöße je Sekunde `0,8 + 25·a^1,5` (250 it/s ≈ 6, 1.000 ≈ 9,6, 10.000 ≈ 17, 100.000 ≈ 26). Ein feuerndes Neuron schickt mit Wahrscheinlichkeit `0,28 + 0,4·a` je Nachbar einen Blitz (Laufzeit `80 ms + Abstand·2200`), das Ziel feuert beim Ankommen; Tiefe höchstens `2 + 3a`, Ruhezeit je Neuron 350 ms. Farbe je Anstoß: Rechner zufällig gewichtet nach Leistung.
- **Lösungen** (Erkennung wie bei den Neuronen): Welle von einem zufälligen Neuron, Leuchtflecken und Blitze (alle Bahnen, 22 % des Geflechts) nach Abstand verzögert (1,8 s durch das ganze Bild), gold (`--viz-sol`); abgelehnt lila und schwächer. Nur wenn eine Fläche sichtbar ist.
- **Sparsam:** Raum, Geflecht und Kugeln liegen vorgezeichnet auf einer eigenen Ebene (gedimmt über `opacity`); je Bild nur Blitze und Leuchtflecken. Blitze werden je Farbe und einer von 3 Helligkeitsstufen in einem `Path2D` gesammelt (drei Striche je Gruppe statt je Blitz). Höchstens 260 Blitze gleichzeitig (`calm`: 120, halb so viele Anstöße, 8 Bilder/s); `live` 20 Bilder/s; `still` und `prefers-reduced-motion` nur das ruhende Bild. Ist nichts aktiv, wird die kleine Fläche nicht neu gezeichnet. Am teuersten sind die Leuchtflecken (gemessen: ohne sie rund 3 Prozentpunkte weniger), deshalb klein und auf Bahnen sparsam. Gemessen in der Browser-Vorschau (Chromium headless ohne Grafikbeschleunigung, 1280 × 900, Hauptthread, 5 Durchgänge im Wechsel, Rechner nebenbei ausgelastet): Gehirn *Lebhaft* bestenfalls 3,4 %, Median 4,7 % eines Kerns; Neuronen im selben Lauf 2,8 % / 3,4 %; *Sparsam* rund 2–3 %, *Standbild* 0,1 %. Mit Grafikbeschleunigung deutlich weniger.

## Aktualisierung der Server-Webseite

- `load` in `server/public/index.html` fragt alle 15 Sekunden sechs Endpunkte ab (zusammen etwa 3 KB), nur solange die Seite sichtbar ist, und beim Zurückkehren sofort. Neu gezeichnet wird nur bei geänderten Werten; schlägt eine Abfrage fehl, bleibt ihr letzter Stand stehen.
- `/health` liefert mit `page` eine Prüfsumme über `index.html`, `worldmap.js` und `guide.js`. Ändert sie sich, lädt sich eine offene Seite neu, auch bei gleicher Versionsnummer. Der Tab steht in der Adresse, die gewählte Sprache geht einmalig über `sessionStorage` mit.
- Abfragen statt einer offenen Verbindung (SSE, WebSocket): Die Apps melden sich ohnehin nur einmal pro Minute, und der Server muss so keine Verbindungen halten.
- Die App aktualisiert Weltkarte und Teams alle 30 Sekunden, solange die Ansicht offen ist.

## Anleitung auf der Server-Webseite

Der letzte Tab der Server-Webseite (`#anleitung`, auch `#guide`) erklärt Herunterladen, Installation, ersten Start und Bedienung für Laien.

- Inhalt und Texte (Deutsch und Englisch): `server/public/guide.js`. Die Seite ruft `window.renderGuide(panel, lang)` erst auf, wenn der Tab geöffnet wird, und beim Sprachwechsel.
- Download-Knöpfe: `guide.js` fragt im Browser `api.github.com/repos/AndyQus/qubic-at-home/releases/latest` ab (10 Minuten im `sessionStorage` zwischengespeichert) und verlinkt direkt `…setup.exe`, `.deb` und `.AppImage`. Gibt es kein öffentliches Release (z. B. solange das Repo privat ist), zeigen die Knöpfe auf die Release-Seite, mit dem Hinweis „Download bald verfügbar“.
- Bilder und GIFs: `server/public/guide/<de|en>/`, erzeugt mit `tools/guide-media/capture.py` aus der App-Vorschau (`app/preview`). Das Skript blendet die Hinweisleiste der Vorschau aus und zeichnet in den GIFs einen sichtbaren Klickpunkt. Voraussetzungen: lokaler Server auf Port 8080, `node app/preview/serve.mjs`, Python mit Playwright, ffmpeg. Nach Änderungen an der Oberfläche neu erzeugen und das Server-Image neu veröffentlichen.
- Die SmartScreen-Warnung ist eine schematische Darstellung in HTML/CSS, kein Bildschirmfoto.
- Der Server liefert nur `/guide.js` und Bilder mit Namen `[a-z0-9-]+.png|gif` aus diesen beiden Ordnern aus (Liste beim Start eingelesen, Cache 1 Tag).

## Weltkarte

App und Webseite des Servers zeichnen dieselbe Karte aus einer Datei: `app/ui/worldmap.js` und `server/public/worldmap.js` sind identisch. Beide werden von `tools/worldmap/build.mjs` erzeugt und nicht von Hand geändert. Die Datei enthält einen fertigen SVG-Pfad pro Land (ISO-3166-Code, Projektion „Natural Earth“, ohne Antarktis), Punkte für Kleinstaaten ohne eigene Fläche und die Zeichenfunktion `drawWorldMap` (Quelle: `tools/worldmap/render.js`).

- Keine Bibliothek und kein Kartendienst zur Laufzeit: Die Karte funktioniert offline, die strenge CSP der App bleibt unverändert, und kein Dritter sieht, wer die Karte öffnet.
- Datenquelle: Natural Earth, Admin 0 Countries 1:110 Mio., Version 5.1.2, gemeinfrei („Made with Natural Earth“). Grenzen nach dem tatsächlichen Verlauf (de facto). Gebiete ohne ISO-Code (Nordzypern, Somaliland) werden als Fläche ohne Code gezeichnet und nie eingefärbt.
- Wer zählt: alle angemeldeten Teilnehmer mit Zustimmung und Land (`registered`), unabhängig vom Pool, dazu `anonymous` als Summe. Apps bis 0.0.6 zeigen stattdessen `countries`: nur wer in den letzten 24 Stunden (`MAP_HOURS`) bestätigte Lösungen geliefert hat, also leer, solange der Pool nichts liefert.
- Einfärbung: Länder mit Teilnehmern grün, Deckkraft logarithmisch nach Anzahl (35–100 %). Tooltip mit Landesname (`Intl.DisplayNames`) und Anzahl.
- Neu erzeugen (z. B. bei neuer Natural-Earth-Version oder neuen Kleinstaaten in `app/ui/countries.js`): in `tools/worldmap` einmal `npm install`, dann `npm run build`. d3-geo wird nur dort gebraucht.

## Signierte Dateien

Projektliste und Miner-Verzeichnis haben das Format `{ "payload": "<JSON als Text>", "signature": "<base64 Ed25519>" }`.
Erstellt und signiert werden beide Dateien von `npm run setup` (Server-Ordner); der öffentliche Schlüssel gelangt über `app/signing-pubkey.txt` in die App, ein GitHub-Secret ist nicht nötig. Einzeln signieren geht weiterhin mit `node scripts/sign.js <schlüssel.json> <eingabe.json> <ausgabe.json>`. `scripts/projects-sign.js` ist veraltet und kann gelöscht werden.

## Kursquelle

report.qubic.tools liest den Preis aus Qubic `/v1/latest-stats`, und dieser kommt von CoinGecko. CoinGecko ist also **keine** unabhängige Gegenprobe; eine zweite Quelle ist noch offen.

## Aufteilung nach Kernen und Entwickler-Kern

- Ein qli-Client rechnet immer für genau eine Adresse. Deshalb läuft **je Empfänger ein eigener Client** mit fester Kernzahl, alle gleichzeitig (`core/src/split.rs`, `engine.rs`). Grund: Nach jedem Neustart stellt sich ein Client beim Rechenverbund von qubic.li neu an und bekommt oft erst nach Minuten bis über einer Stunde wieder Arbeit (gemessen in den Protokollen vom 21./22.12.2026). Die frühere Zeit-Rotation (ein Client, Wechsel der Adresse höchstens stündlich, `rotation.json`) ist entfallen. Gemessen am 22.12.2026: Ein zweiter Client mit 1 Kern neben dem laufenden bekam nach rund 9 Minuten Arbeit, kleine Clients werden also bedient.
- Einstellungen (`settings_version` 4): `alloc` = bis zu 2 weitere Empfänger `{target, cores}` (`"self"` oder Projekt-ID, je ≥ 1 Kern, nicht der gewählte Empfänger, keiner doppelt). Der gewählte Empfänger (`Settings::primary`) bekommt den Rest. `dev_cores` = Kerne für den Entwickler, `dev_manual` = vom Nutzer selbst eingestellt (auch 0), `dev_ask` = automatischer Entwickler-Kern fiel weg, beim nächsten Mal mit ≥ 6 Kernen nachfragen. `gpu_target` = Empfänger der Grafikkarte (`None` = gewählter Empfänger).
- Verteilung (`split::allocate`): zuerst der Entwickler (höchstens alle Kerne), dann die weiteren Empfänger in ihrer Reihenfolge (reicht es nicht, von hinten gekürzt, `fit_alloc`), der Rest an den gewählten Empfänger. Empfänger mit 0 Kernen bekommen keinen Client. Ein Empfänger ohne bekannte Adresse (Projekt nicht mehr in der signierten Liste) gibt seine Kerne an den gewählten Empfänger ab.
- Entwickler-Regel (`Settings::dev_rule`, `DEV_AUTO_MIN_THREADS` = 6): ab Werk 1 Kern ab 6 freigegebenen Kernen. Unter 6 und nicht selbst eingestellt: `dev_cores` = 0, `dev_ask` = true. `Settings::dev_question()` (≥ 6 Kerne, `dev_ask`, nicht selbst eingestellt, 0 Kerne) → die Oberfläche fragt beim Speichern (Modal `dev-modal`); *Ja* setzt 1 Kern, beide Antworten löschen `dev_ask`. Selbst eingestellte Werte (`dev_manual`) bleiben immer und lösen keine Frage aus. Konsole: `qubic-at-home dev <N>`. Der alte Haken (`support_dev`, Einrichtung, `/v1/setup`) wird über `engine::set_support_dev` übersetzt: an = Regel ab Werk, aus = 0 und `dev_manual`. Adresse aus dem Eintrag `"developer": true` der signierten Projektliste (`npm run setup` legt ihn an, ID `entwickler`).
- Plätze (`engine::assign_slots`, `split::MAX_CPU_SLOTS` = 4): Jeder Empfänger behält seinen Platz, solange er Kerne bekommt. Ändert sich nur ein anderer Empfänger, startet sein Client nicht neu. Der gewählte Empfänger nimmt bevorzugt Platz 0. Platz 0 meldet sich beim Pool mit dem Namen des Rechners (`device.alias`), Platz N mit `alias-(N+1)`, die Grafikkarte mit `alias-gpu`.
- Ordner: Der qli-Client legt seinen Rechenprozess `qli-worker-…` und eine Sperrdatei `workerConfig-….lock` zur Laufzeit **in seinem eigenen Ordner** an (beobachtet mit 3.14.1.0). Zwei CPU-Clients im selben Ordner würden sich diese Dateien überschreiben. Platz 0 und die Grafikkarte laufen deshalb aus `miner/<Version>/`, Platz N aus `miner/<Version>/slotN/` mit fest verlinkten (sonst kopierten) Dateien der Version (`miner::slot_exe`). Die Installationssuche überspringt `slot*`. Beim Löschen alter Versionen fallen die Unterordner mit weg.
- Protokoll: Am Ende jeder Zeile steht `| <Teil>·<Empfänger>`, z. B. `| CPU·ICH` (en `YOU`), `| CPU·CORE` (festes Kürzel `short` aus der signierten Projektliste, 1–5 Großbuchstaben/Ziffern, `split::project_short`; fehlt es, ist es ungültig, reserviert (`ICH`, `YOU`, `ENT`, `DEV`) oder schon vergeben, die ersten 5 Zeichen des Projektnamens, `split::short_name`, gleicher Anfang → `SOLA2`), `| CPU·ENT` (en `DEV`), `| GPU·SOLAR`. Meldungen ohne bestimmten Miner (z. B. neue Version freigegeben) haben kein Kürzel. Eigene Meldungen folgen der Sprache der App (`Miner::set_english`), die Zeilen des qli-Clients bleiben, wie er sie schreibt.
- Status: `status.parts` = je laufendem Client `{target, gpu, threads, rate, state, waiting_seconds}` mit `state` `working` / `waiting` / `waiting_long` / `no_gateway` / `no_worker`. `threads`, `cpu_rate` und `sols` sind die Summen aller CPU-Clients; `rate` und `cpu_rate` sind `null`, solange noch kein Messwert da ist. `status.reason` ist `running`, sobald ein Client rechnet, sonst `waiting_pool` bzw. nach 30 Minuten ohne Arbeit `waiting_pool_long`, wenn einer wartet.
- Ältere Einstellungen (bis Version 3, Prozent): `Settings::migrate` übersetzt `shares` in Kerne (`split::from_legacy`; der gewählte Empfänger behält mindestens 1 Kern) und `support_dev` in die Entwickler-Regel. Für ältere App-Versionen auf anderen Rechnern schreibt `sanitize` weiter `shares` (Prozent, `split::legacy_shares`) und `support_dev` mit. Gelesene Einstellungen eines Rechners werden vor dem Vergleich ebenso übersetzt.
- Tests: `cargo test split`, `cargo test settings`, `cargo test engine`.
- Adressen kommen nur aus der signierten Liste oder vom Nutzer selbst („Für mich“). Ohne geprüfte Liste rechnet die App wie früher für den beim Server hinterlegten Empfänger.
