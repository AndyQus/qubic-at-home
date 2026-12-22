//! Steuert den offiziellen qli-Client von qubic.li.
//! Wir bauen keinen eigenen Miner: Den Rechenteil für jede Epoche lädt der qli-Client selbst vom Pool.
//! Der Client wird nur geladen, wenn das signierte Miner-Verzeichnis ihn erlaubt UND die SHA-256 stimmt.

use crate::api::MinerManifest;
use crate::tally::{EpochTally, RunCounter};
use regex::Regex;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

const LOG_LINES: usize = 200;
/// Ab dieser Größe wird die Protokolldatei zu `miner.log.1` (die ältere fällt weg)
const LOG_FILE_MAX: u64 = 2 * 1024 * 1024;

/// Pfad der Protokolldatei des Miners im Datenordner (für „Konsole öffnen“).
pub fn log_path(data_dir: &Path) -> PathBuf {
    data_dir.join("miner.log")
}

/// Protokoll des Miners: die letzten Zeilen im Speicher mit fortlaufender Nummer, dazu alles in einer Datei.
struct Log {
    lines: VecDeque<String>,
    /// Nummer der zuletzt angefügten Zeile (seit Start des Programms, beginnt bei 1)
    seq: u64,
    path: PathBuf,
    file: Option<std::fs::File>,
    written: u64,
}

impl Log {
    fn new(path: PathBuf) -> Self {
        Log { lines: VecDeque::new(), seq: 0, path, file: None, written: 0 }
    }

    fn push(&mut self, line: String) {
        self.write_file(&line);
        if self.lines.len() >= LOG_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
        self.seq += 1;
    }

    /// Zeilen nach Nummer `since`; Ergebnis: (Nummer der letzten Zeile, Zeilen).
    fn since(&self, since: u64) -> (u64, Vec<String>) {
        let first = self.seq - self.lines.len() as u64; // Nummer vor der ältesten Zeile im Speicher
        let skip = since.saturating_sub(first).min(self.lines.len() as u64) as usize;
        (self.seq, self.lines.iter().skip(skip).cloned().collect())
    }

    /// Beginnt eine neue Datei: Die bisherige wird zu `miner.log.1`, die noch ältere fällt weg.
    fn rotate(&mut self) {
        self.file = None;
        if std::fs::rename(&self.path, self.path.with_extension("log.1")).is_err() {
            // Unter Windows scheitert das Umbenennen, solange die Konsole die Datei liest: dann leeren
            let _ = std::fs::File::create(&self.path);
        }
        self.written = 0;
    }

    /// Schreibt eine Zeile in die Datei. Fehler sind egal: Die Anzeige in der App funktioniert auch ohne Datei.
    fn write_file(&mut self, line: &str) {
        use std::io::Write;
        if self.file.is_some() && self.written > LOG_FILE_MAX {
            self.rotate();
        }
        if self.file.is_none() {
            if let Some(p) = self.path.parent() {
                let _ = std::fs::create_dir_all(p);
            }
            self.file = std::fs::OpenOptions::new().create(true).append(true).open(&self.path).ok();
            self.written = std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        }
        if let Some(f) = &mut self.file {
            if writeln!(f, "{line}").is_ok() {
                self.written += line.len() as u64 + 1;
            }
        }
    }
}

/// Eine Aktualisierung des qli-Clients: von welcher auf welche Version, wann (Unix-Sekunden).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct MinerUpdate {
    pub from: String,
    pub to: String,
    pub at: i64,
}

/// Welcher Teil: Kerne und Grafikkarte rechnen in zwei getrennten qli-Clients. So startet das Ein- und Ausschalten der
/// Grafikkarte (z. B. beim Spielen) die Kerne nicht neu und umgekehrt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cpu,
    Gpu,
}

pub struct Miner {
    pub kind: Kind,
    dir: PathBuf,
    child: Option<Child>,
    /// Kerne, mit denen gestartet wurde (nur `Kind::Cpu`)
    pub threads: u32,
    /// Installierte, vom Miner-Verzeichnis erlaubte Version (wird beim nächsten Start verwendet)
    pub version: Option<String>,
    /// Version des gerade laufenden Prozesses. Weicht sie von `version` ab, steht ein Neustart an.
    pub running_version: Option<String>,
    /// Zuletzt gestartete Version (bleibt nach dem Anhalten erhalten)
    last_started: Option<String>,
    /// Letzte Aktualisierung, für den Hinweis in der App
    pub last_update: Option<MinerUpdate>,
    log: Arc<Mutex<Log>>,
    rate: Arc<Mutex<Option<f64>>>,
    sols: Arc<Mutex<Option<[u32; 3]>>>,
    /// Lösungen dieses PCs in der laufenden Epoche (übersteht Neustarts, siehe `tally.rs`). Beide Teile zählen hinein.
    tally: Arc<Mutex<EpochTally>>,
    /// PIDs der gerade laufenden Clients aller Miner. Beim Aufräumen bleibt, was zu einem anderen gehört.
    clients: Arc<Mutex<Vec<u32>>>,
    /// Kürzel am Ende jeder Protokollzeile dieses Miners, z. B. `CPU·ICH`, `CPU·SOL`, `GPU·ENT` (Teil und Empfänger)
    pub label: String,
    /// Platz des Miners: Jeder Platz außer 0 rechnet aus einem eigenen Unterordner `slotN` der Version, weil der
    /// qli-Client seinen Rechenprozess und eine Sperrdatei zur Laufzeit in seinen eigenen Ordner schreibt.
    slot: usize,
    /// Eigene Meldungen auf Englisch statt Deutsch (gilt für alle Miner, folgt der Sprache der App)
    english: Arc<AtomicBool>,
}

impl Miner {
    pub fn new(data_dir: &Path) -> Self {
        Miner {
            kind: Kind::Cpu,
            dir: data_dir.join("miner"),
            child: None,
            threads: 0,
            version: None,
            running_version: None,
            last_started: None,
            last_update: None,
            log: Arc::new(Mutex::new(Log::new(log_path(data_dir)))),
            rate: Arc::new(Mutex::new(None)),
            sols: Arc::new(Mutex::new(None)),
            tally: Arc::new(Mutex::new(EpochTally::load(data_dir))),
            clients: Arc::new(Mutex::new(Vec::new())),
            // Der gemeinsame Miner rechnet nie selbst: seine Meldungen (z. B. neue Version) haben kein Kürzel
            label: String::new(),
            slot: 0,
            english: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Miner für die Grafikkarte: gleicher Ordner, gleiches Protokoll und gleicher Epochen-Zähler, eigener Prozess.
    pub fn gpu_twin(&self) -> Self {
        self.twin(Kind::Gpu, 0)
    }

    /// Weiterer Miner (Kerne für einen anderen Empfänger oder Grafikkarte): gleiches Protokoll, gleicher
    /// Epochen-Zähler, eigener Prozess. `slot` wählt den Ordner, aus dem er läuft (siehe `slot`).
    pub fn twin(&self, kind: Kind, slot: usize) -> Self {
        Miner {
            kind,
            dir: self.dir.clone(),
            child: None,
            threads: 0,
            version: None,
            running_version: None,
            last_started: None,
            last_update: None,
            log: self.log.clone(),
            rate: Arc::new(Mutex::new(None)),
            sols: Arc::new(Mutex::new(None)),
            tally: self.tally.clone(),
            clients: self.clients.clone(),
            label: if kind == Kind::Gpu { "GPU".into() } else { "CPU".into() },
            slot,
            english: self.english.clone(),
        }
    }

    /// Anhang für Zeilen dieses Miners im gemeinsamen Protokoll: ` | CPU·SOL` (leer ohne Kürzel). Am Ende, damit
    /// Datum und Uhrzeit vorne bündig bleiben.
    fn tag(&self) -> String {
        if self.label.is_empty() { String::new() } else { format!(" | {}", self.label) }
    }

    /// Sprache der eigenen Meldungen (gilt für alle Miner, die sich das Protokoll teilen)
    pub fn set_english(&self, en: bool) {
        self.english.store(en, Ordering::Relaxed);
    }

    pub fn english(&self) -> bool {
        self.english.load(Ordering::Relaxed)
    }

    /// Text in der Sprache der App
    pub fn tr(&self, de: String, en: String) -> String {
        if self.english() { en } else { de }
    }

    /// Lösungen dieses PCs in der laufenden Epoche.
    pub fn tally(&self) -> EpochTally {
        self.tally.lock().unwrap().clone()
    }

    /// Zugriff auf den Epochen-Zähler (Rechenzeit gutschreiben, Epoche vom Netzwerk übernehmen, speichern).
    pub fn with_tally<R>(&self, f: impl FnOnce(&mut EpochTally) -> R) -> R {
        f(&mut self.tally.lock().unwrap())
    }

    pub fn is_running(&mut self) -> bool {
        match &mut self.child {
            Some(c) => match c.try_wait() {
                Ok(None) => true,
                _ => {
                    let pid = c.id();
                    self.child = None;
                    self.forget_client(pid);
                    false
                }
            },
            None => false,
        }
    }

    fn forget_client(&self, pid: Option<u32>) {
        if let Some(pid) = pid {
            self.clients.lock().unwrap().retain(|p| *p != pid);
        }
    }

    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().and_then(|c| c.id())
    }

    /// Ordner mit den installierten qli-Versionen. Jedes Programm, das von hier läuft, gehört zum Miner.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Beendet alle Prozesse aus dem Miner-Ordner, die nicht zu einem anderen laufenden Client gehören (der andere Teil:
    /// Kerne bzw. Grafikkarte). Nur aufrufen, wenn der eigene Client nicht (mehr) läuft.
    ///
    /// Der qli-Client startet eigene Rechenprozesse (z. B. `qli-worker-AVX2`, auch verschachtelt). Beendet man nur den
    /// Client, laufen sie weiter, ebenso nach einem Absturz der App. Solche Waisen rechnen ins Leere und nehmen dem neuen
    /// Miner die Kerne weg. Ergebnis: Anzahl beendeter Prozesse.
    fn kill_strays(&self) -> usize {
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, UpdateKind};
        let mut sys = sysinfo::System::new();
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet));
        let procs = miner_processes(&sys, &self.dir);
        let keep = self.clients.lock().unwrap().clone();
        procs
            .keys()
            .filter(|pid| !keep.contains(&tree_root(&procs, **pid)))
            .filter_map(|pid| sys.process(sysinfo::Pid::from_u32(*pid)))
            .filter(|p| p.kill())
            .count()
    }

    /// Letzte gemeldete Leistung in "it/s", falls der Client sie ausgibt.
    pub fn rate(&self) -> Option<f64> {
        *self.rate.lock().unwrap()
    }

    /// Lösungszähler des Clients seit seinem letzten Start: `[a, b, abgelehnt]` aus „SOLS: a/b (R:abgelehnt)“ bzw. „SHARES: …“.
    pub fn sols(&self) -> Option<[u32; 3]> {
        *self.sols.lock().unwrap()
    }

    pub fn log_tail(&self, n: usize) -> Vec<String> {
        let log = self.log.lock().unwrap();
        log.lines.iter().rev().take(n).rev().cloned().collect()
    }

    /// Neue Zeilen nach Nummer `since` (für die laufende Anzeige auf der Startseite).
    pub fn log_since(&self, since: u64) -> (u64, Vec<String>) {
        self.log.lock().unwrap().since(since)
    }

    /// Neue Epoche: neue Protokolldatei beginnen. Die Zeilen der vorigen Epoche bleiben als `miner.log.1` für
    /// Rückfragen; alles davor wird nicht mehr gebraucht und fällt weg. Zusammen mit der Größengrenze bleiben es
    /// höchstens zwei Dateien.
    pub fn new_log_for_epoch(&self, old: u32, new: u32) {
        let mut log = self.log.lock().unwrap();
        log.rotate();
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let text = if self.english() {
            format!("Epoch {new} begins: new log file (epoch {old} is in miner.log.1)")
        } else {
            format!("Epoche {new} beginnt: neue Protokolldatei (Epoche {old} steht in miner.log.1)")
        };
        log.push(format!("{ts} [Qubic@home] {text}"));
    }

    /// Eigene Meldung ins Protokoll, z. B. warum der Miner angehalten oder neu gestartet wurde.
    pub fn note(&self, text: &str) {
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let tag = self.tag();
        self.log.lock().unwrap().push(format!("{ts} [Qubic@home] {text}{tag}"));
    }

    fn exe_name() -> &'static str {
        if cfg!(windows) { "qli-Client.exe" } else { "qli-Client" }
    }

    fn installed_exe(&self, version: &str) -> Option<PathBuf> {
        let dir = self.dir.join(version);
        find_file(&dir, Self::exe_name())
    }

    /// Programmdatei einer schon installierten Version (z. B. der laufenden, wenn die neue nicht ladbar ist).
    pub fn exe_for(&self, version: &str) -> Option<PathBuf> {
        self.installed_exe(version)
    }

    /// Läuft noch eine ältere Version als die installierte? Dann (alt, neu).
    pub fn outdated(&self) -> Option<(String, String)> {
        match (&self.running_version, &self.version) {
            (Some(run), Some(inst)) if run != inst => Some((run.clone(), inst.clone())),
            _ => None,
        }
    }

    /// Löscht alle Versionsordner außer den genannten (die aktuelle und die vorige als Rückfall).
    /// Nur Ordner, die wie eine Version heißen (z. B. 3.14.1.0); alles andere bleibt unangetastet.
    pub fn remove_old_versions(&self, keep: &[&str]) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return };
        let is_version = |n: &str| !n.is_empty() && n.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if e.path().is_dir() && is_version(&name) && !keep.contains(&name.as_str()) && std::fs::remove_dir_all(e.path()).is_ok() {
                self.note(&self.tr(format!("Alte Version des qli-Clients entfernt: {name}"), format!("Removed old qli client version: {name}")));
            }
        }
    }

    /// Stellt sicher, dass die erlaubte Version installiert ist. Lädt sie sonst herunter und prüft die SHA-256.
    pub async fn ensure_installed(&mut self, http: &reqwest::Client, manifest: &MinerManifest, platform: &str) -> Result<PathBuf, String> {
        if let Some(exe) = self.installed_exe(&manifest.version) {
            self.version = Some(manifest.version.clone());
            return Ok(exe);
        }
        let file = manifest.files.get(platform).ok_or(format!("Kein Miner für {platform} im Verzeichnis"))?;
        if !file.url.starts_with("https://") {
            return Err("Miner-Adresse muss https sein".into());
        }
        let bytes = http.get(&file.url).send().await.map_err(|e| e.to_string())?
            .error_for_status().map_err(|e| e.to_string())?
            .bytes().await.map_err(|e| e.to_string())?;
        let hash = hex::encode(Sha256::digest(&bytes));
        if !hash.eq_ignore_ascii_case(&file.sha256) {
            return Err(format!("Prüfsumme stimmt nicht (erwartet {}, erhalten {hash}). Datei wird nicht verwendet.", file.sha256));
        }
        let target = self.dir.join(&manifest.version);
        let tmp = self.dir.join(format!("{}.tmp", manifest.version));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        extract(&bytes, &file.url, &tmp)?;
        let _ = std::fs::remove_dir_all(&target);
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
        let exe = find_file(&target, Self::exe_name()).ok_or("qli-Client nicht im Archiv gefunden")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
        }
        self.version = Some(manifest.version.clone());
        Ok(exe)
    }

    /// Startet den Client mit niedriger Priorität und ohne eigenes Fenster.
    ///
    /// Mit `token` (persönliches Token für qubic.li) rechnet er für dieses Konto statt für `address`. Das Token geht
    /// als Umgebungsvariable an den Client, nicht als Startparameter: Startparameter sieht jedes Programm auf dem
    /// Rechner in der Prozessliste. `threads` gilt nur für die Kerne, `gpu_version` nur für die Grafikkarte.
    pub fn start(&mut self, exe: &Path, address: &str, token: Option<&str>, alias: &str, threads: u32, gpu_version: Option<&str>) -> Result<(), String> {
        if self.is_running() {
            return Ok(());
        }
        // Andere Version als beim letzten Start: Aktualisierung merken und alte Ordner aufräumen
        // (erst hier, wenn der alte Prozess sicher beendet ist; unter Windows wären die Dateien sonst gesperrt).
        if let (Some(prev), Some(cur)) = (self.last_started.clone(), self.version.clone()) {
            if prev != cur {
                self.last_update = Some(MinerUpdate { from: prev.clone(), to: cur.clone(), at: chrono::Utc::now().timestamp() });
                self.remove_old_versions(&[&cur, &prev]);
            }
        }
        let part = match self.kind {
            Kind::Cpu => Part::Cpu(threads),
            Kind::Gpu => Part::Gpu(gpu_version),
        };
        let args = client_args(if token.is_some() { None } else { Some(address) }, alias, part);
        let exe = slot_exe(exe, self.slot)?;
        let exe = exe.as_path();
        let workdir = exe.parent().ok_or("Ungültiger Pfad")?;
        // Reste eines früheren Laufs (z. B. nach Absturz oder Neustart der App) zuerst beenden
        let strays = self.kill_strays();
        if strays > 0 {
            self.note(&self.tr(format!("{strays} verwaiste Miner-Prozesse beendet"), format!("Stopped {strays} orphaned miner processes")));
        }

        #[cfg(windows)]
        let mut cmd = {
            const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let mut c = Command::new(exe);
            c.args(&args).creation_flags(BELOW_NORMAL_PRIORITY_CLASS | CREATE_NO_WINDOW);
            c
        };
        #[cfg(not(windows))]
        let mut cmd = {
            let mut c = Command::new("nice");
            c.arg("-n").arg("19").arg(exe).args(&args);
            c
        };

        if let Some(t) = token {
            cmd.env("ClientSettings__AccessToken", t);
        }
        let mut child = cmd
            .current_dir(workdir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("Miner konnte nicht starten: {e}"))?;

        // Neuer Lauf: Der Zählerstand des Clients beginnt wieder bei null.
        let run = Arc::new(Mutex::new(RunCounter::default()));
        let data_dir = self.dir.parent().map(Path::to_path_buf).unwrap_or_else(|| self.dir.clone());
        // Lösungen nur aus stdout zählen: Eine verspätete Zeile aus stderr sähe sonst wie ein Neustart des Zählers aus.
        let streams = [
            (true, child.stdout.take().map(|s| Box::new(s) as Box<dyn tokio::io::AsyncRead + Unpin + Send>)),
            (false, child.stderr.take().map(|s| Box::new(s) as Box<dyn tokio::io::AsyncRead + Unpin + Send>)),
        ];
        for (counts, stream) in streams.into_iter().filter_map(|(c, s)| s.map(|s| (c, s))) {
            let log = self.log.clone();
            let rate = self.rate.clone();
            let sols = self.sols.clone();
            let tally = self.tally.clone();
            let run = run.clone();
            let data_dir = data_dir.clone();
            let tag = self.tag();
            tokio::spawn(async move {
                let mut lines = BufReader::new(stream).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let clean = strip_ansi(&line);
                    if let Some(v) = parse_rate(&clean) {
                        *rate.lock().unwrap() = Some(v);
                    }
                    if let Some(v) = parse_sols(&clean) {
                        *sols.lock().unwrap() = Some(v);
                        if counts {
                            // Lösungen sind selten: bei jeder Änderung gleich speichern (außerhalb der Sperre)
                            let changed = {
                                let mut t = tally.lock().unwrap();
                                run.lock().unwrap().observe(&mut t, parse_epoch(&clean), v).then(|| t.clone())
                            };
                            if let Some(t) = changed {
                                t.save(&data_dir);
                            }
                        }
                    }
                    // Leere Zeilen (z. B. im Startbild des Clients) ohne Kürzel
                    let tagged = if clean.trim().is_empty() { clean } else { format!("{clean}{tag}") };
                    log.lock().unwrap().push(tagged);
                }
            });
        }
        if let Some(pid) = child.id() {
            self.clients.lock().unwrap().push(pid);
        }
        self.child = Some(child);
        self.threads = if self.kind == Kind::Cpu { threads } else { 0 };
        self.running_version = self.version.clone();
        self.last_started = self.version.clone();
        Ok(())
    }

    pub async fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let pid = c.id();
            let _ = c.kill().await;
            let _ = c.wait().await;
            self.forget_client(pid);
        }
        // Die Rechenprozesse des Clients enden nicht mit ihm: einzeln beenden (die des anderen Teils bleiben)
        self.kill_strays();
        self.threads = 0;
        self.running_version = None;
        *self.rate.lock().unwrap() = None;
        *self.sols.lock().unwrap() = None;
    }
}

/// Was ein Client rechnet: Kerne (mit Anzahl) oder Grafikkarte (mit Trainer-Art, siehe `hardware::gpu_version`).
#[derive(Clone, Copy, Debug)]
pub enum Part<'a> {
    Cpu(u32),
    Gpu(Option<&'a str>),
}

/// Startparameter des qli-Clients. Jede Einstellung aus seiner `appsettings.json` lässt sich so übergeben.
///
/// Kerne und Grafikkarte rechnen in getrennten Clients; jeder schaltet den anderen Teil ausdrücklich aus. Ohne Angabe
/// nähme der Client die Grafikkarte von sich aus (`gpu` ist bei qli ab Werk `true`), und eine GPU sollte nie unbemerkt
/// unter Last laufen. Welche Karte (Nvidia/CUDA oder AMD) passt, sagt ihm `GpuVersion` ("CUDA"/"AMD"): Seine eigene
/// Erkennung findet die Karte nicht immer und meldet dann „GPU: Disabled“. Ohne erkannte Karte bleibt es bei seiner
/// Erkennung. Der Client der Grafikkarte meldet sich mit dem Namen `alias-gpu` beim Pool, damit beide Clients dort
/// getrennt erscheinen.
///
/// Ohne `address` (persönliches Token für qubic.li) bleibt die Qubic-Adresse weg: Dann zahlt qubic.li an die Adresse
/// im Konto. Was qli bei Token und Adresse zugleich tut, ist nicht dokumentiert; deshalb nie beides.
pub fn client_args(address: Option<&str>, alias: &str, part: Part) -> Vec<String> {
    let mut args: Vec<String> = address.map(|a| format!("--ClientSettings:QubicAddress={a}")).into_iter().collect();
    match part {
        Part::Cpu(threads) => args.extend([
            format!("--ClientSettings:Alias={alias}"),
            format!("--ClientSettings:Trainer:CpuThreads={threads}"),
            "--ClientSettings:Trainer:Cpu=true".to_string(),
            "--ClientSettings:Trainer:Gpu=false".to_string(),
        ]),
        Part::Gpu(version) => {
            args.extend([
                format!("--ClientSettings:Alias={alias}-gpu"),
                "--ClientSettings:Trainer:Cpu=false".to_string(),
                "--ClientSettings:Trainer:Gpu=true".to_string(),
            ]);
            if let Some(v) = version {
                args.push(format!("--ClientSettings:Trainer:GpuVersion={v}"));
            }
        }
    }
    args.extend([
        "--ClientSettings:Pps=true".to_string(),
        // Updates steuern wir über das signierte Miner-Verzeichnis, nicht der Client selbst.
        "--ClientSettings:AutoUpdate=false".to_string(),
    ]);
    args
}

/// Prozesse aus dem Miner-Ordner: PID → (Eltern-PID, Name ohne `.exe`).
pub fn miner_processes(sys: &sysinfo::System, dir: &Path) -> HashMap<u32, (Option<u32>, String)> {
    sys.processes()
        .iter()
        .filter(|(_, p)| p.exe().is_some_and(|e| is_under(e, dir)))
        .map(|(pid, p)| {
            let name = p.name().to_string_lossy();
            (pid.as_u32(), (p.parent().map(|x| x.as_u32()), name.trim_end_matches(".exe").to_string()))
        })
        .collect()
}

/// Oberster Vorfahr von `pid`, der noch aus dem Miner-Ordner läuft: bei einem Rechenprozess sein qli-Client, bei einem
/// Client er selbst. Ist der Client schon beendet (Waise), endet die Kette beim Rechenprozess.
pub fn tree_root(procs: &HashMap<u32, (Option<u32>, String)>, pid: u32) -> u32 {
    let mut cur = pid;
    // Begrenzt, falls Windows eine PID wiederverwendet hat und sich ein Kreis ergibt
    for _ in 0..32 {
        match procs.get(&cur).and_then(|(parent, _)| *parent) {
            Some(p) if procs.contains_key(&p) && p != cur => cur = p,
            _ => break,
        }
    }
    cur
}

/// Liegt `path` im Ordner `dir`? Unter Windows ohne Rücksicht auf Groß-/Kleinschreibung und `\\?\`-Präfix.
pub fn is_under(path: &Path, dir: &Path) -> bool {
    let norm = |p: &Path| {
        let s = p.to_string_lossy();
        let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
        let s = if cfg!(windows) { s.replace('/', "\\").to_lowercase() } else { s.to_string() };
        s.trim_end_matches(std::path::MAIN_SEPARATOR).to_string()
    };
    let (p, d) = (norm(path), norm(dir));
    p.len() > d.len() && p.starts_with(&d) && p[d.len()..].starts_with(std::path::MAIN_SEPARATOR)
}

/// Programmdatei für den Miner auf Platz `slot`. Platz 0 nimmt die installierte Datei; jeder weitere bekommt einen
/// eigenen Unterordner `slotN` neben ihr mit denselben Dateien (fest verlinkt, sonst kopiert). Der qli-Client legt
/// seinen Rechenprozess (`qli-worker-…`) und eine Sperrdatei zur Laufzeit in seinem Ordner an; zwei Clients im selben
/// Ordner würden sich diese Dateien gegenseitig überschreiben. Was der Client selbst anlegt, wird nicht übernommen.
fn slot_exe(exe: &Path, slot: usize) -> Result<PathBuf, String> {
    if slot == 0 {
        return Ok(exe.to_path_buf());
    }
    let src = exe.parent().ok_or("Ungültiger Pfad")?;
    let dst = src.join(format!("slot{slot}"));
    std::fs::create_dir_all(&dst).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if !p.is_file() || name.starts_with("qli-worker") || name.starts_with("workerConfig") {
            continue;
        }
        let target = dst.join(&name);
        if !target.exists() && std::fs::hard_link(&p, &target).is_err() {
            std::fs::copy(&p, &target).map_err(|e| format!("{name}: {e}"))?;
        }
    }
    Ok(dst.join(exe.file_name().ok_or("Ungültiger Pfad")?))
}

fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            // Kopien für weitere Miner (`slotN`) zählen nicht als Installation
            if p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("slot")) {
                continue;
            }
            if let Some(f) = find_file(&p, name) {
                return Some(f);
            }
        } else if p.file_name().is_some_and(|n| n == name) {
            return Some(p);
        }
    }
    None
}

/// Entpackt .zip oder .tar.gz und lässt keine Pfade außerhalb des Zielordners zu.
fn extract(bytes: &[u8], url: &str, target: &Path) -> Result<(), String> {
    if url.ends_with(".zip") {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
        for i in 0..zip.len() {
            let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
            let Some(rel) = f.enclosed_name() else { return Err("Unsicherer Pfad im Archiv".into()) };
            let out = target.join(rel);
            if f.is_dir() {
                std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            } else {
                if let Some(p) = out.parent() {
                    std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                let mut w = std::fs::File::create(&out).map_err(|e| e.to_string())?;
                std::io::copy(&mut f, &mut w).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    } else if url.ends_with(".tar.gz") || url.ends_with(".tgz") {
        let mut ar = tar::Archive::new(flate2::read::GzDecoder::new(bytes));
        for entry in ar.entries().map_err(|e| e.to_string())? {
            let mut entry = entry.map_err(|e| e.to_string())?;
            // unpack_in weist Pfade mit ".." oder absolute Pfade zurück
            entry.unpack_in(target).map_err(|e| e.to_string())?;
        }
        Ok(())
    } else {
        Err("Unbekanntes Archivformat".into())
    }
}

/// Leistung aus einer Zeile des qli-Clients lesen (Farbcodes schon entfernt).
/// Beispiel: `E:244 | SOLS: 3/3 (R:0) | 1234 it/s | 1180 avg it/s`. Es zählt der Momentanwert, nicht der
/// Durchschnitt („avg it/s“): Der Pool verteilt Arbeit in Schüben, dazwischen rechnet der PC nicht. Der Durchschnitt
/// seit dem Start bliebe dann über null und täuschte Leistung vor. Kürzel wie 1.2k werden verstanden.
fn parse_rate(line: &str) -> Option<f64> {
    static NOW: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    // Eine Zahl direkt vor „it/s“; „1180 avg it/s“ passt nicht, weil „avg“ dazwischen steht
    let now = NOW.get_or_init(|| Regex::new(r"(?i)(\d+(?:[.,]\d+)?)\s*([km])?\s*it/s").unwrap());
    let c = now.captures(line)?;
    let num = c[1].replace(',', ".").parse::<f64>().ok()?;
    let factor = match c.get(2).map(|m| m.as_str().to_ascii_lowercase()) {
        Some(ref k) if k == "k" => 1_000.0,
        Some(ref m) if m == "m" => 1_000_000.0,
        _ => 1.0,
    };
    Some(num * factor)
}

/// Lösungszähler aus einer Zeile wie `E:244 | SOLS: 3/4 (R:1) | …`. Neuere Clients schreiben `SHARES:` statt `SOLS:`;
/// beides wird erkannt. Die Klammer mit abgelehnten fehlt manchmal.
fn parse_sols(line: &str) -> Option<[u32; 3]> {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(?i)\b(?:SOLS|SHARES):\s*(\d+)\s*/\s*(\d+)(?:\s*\(R:\s*(\d+)\))?").unwrap());
    let c = re.captures(line)?;
    let n = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<u32>().ok());
    Some([n(1)?, n(2)?, n(3).unwrap_or(0)])
}

/// Epoche aus einer Zeile wie `E:244 | SOLS: 3/4 (R:1) | …` (fehlt sie, None).
fn parse_epoch(line: &str) -> Option<u32> {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(?:^|[\s|])E:\s*(\d{1,6})\b").unwrap());
    re.captures(line)?.get(1)?.as_str().parse().ok()
}

fn strip_ansi(s: &str) -> String {
    let re = Regex::new(r"\x1b\[[0-9;]*[A-Za-z]").unwrap();
    re.replace_all(s, "").chars().take(300).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn each_further_miner_gets_its_own_folder() {
        let dir = std::env::temp_dir().join(format!("ah-slot-{}", rand::random::<u32>()));
        let v = dir.join("3.14.1.0");
        std::fs::create_dir_all(&v).unwrap();
        let exe = v.join(Miner::exe_name());
        std::fs::write(&exe, b"exe").unwrap();
        std::fs::write(v.join("appsettings.json"), b"{}").unwrap();
        // Legt der Client zur Laufzeit an: nicht übernehmen
        std::fs::write(v.join("qli-worker-AVX2.exe"), b"w").unwrap();
        std::fs::write(v.join("workerConfig-CPU.lock"), b"l").unwrap();
        assert_eq!(slot_exe(&exe, 0).unwrap(), exe);
        let e2 = slot_exe(&exe, 2).unwrap();
        assert_eq!(e2, v.join("slot2").join(Miner::exe_name()));
        assert_eq!(std::fs::read(&e2).unwrap(), b"exe");
        assert!(v.join("slot2").join("appsettings.json").exists());
        assert!(!v.join("slot2").join("qli-worker-AVX2.exe").exists() && !v.join("slot2").join("workerConfig-CPU.lock").exists());
        // zweiter Aufruf: nichts kaputt, Installation wird nicht in der Kopie gesucht
        assert!(slot_exe(&exe, 2).is_ok());
        assert_eq!(find_file(&v, Miner::exe_name()), Some(exe));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tag_goes_to_the_end_of_the_line() {
        let dir = std::env::temp_dir().join(format!("ah-tag-{}", rand::random::<u32>()));
        let hub = Miner::new(&dir);
        let mut cpu = hub.twin(Kind::Cpu, 1);
        cpu.label = "CPU·SOL".into();
        hub.note("Neue Version");
        cpu.note("Miner gestartet");
        let lines = hub.log_tail(2);
        assert!(lines[0].ends_with("[Qubic@home] Neue Version"), "{lines:?}");
        assert!(lines[1].ends_with("[Qubic@home] Miner gestartet | CPU·SOL"), "{lines:?}");
        hub.set_english(true);
        assert!(cpu.english(), "Sprache gilt für alle Miner");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tar_extract_works() {
        let dir = std::env::temp_dir().join(format!("ah-tar-{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        // gültiges Archiv mit einer Datei
        let mut buf = Vec::new();
        {
            let enc = flate2::write::GzEncoder::new(&mut buf, flate2::Compression::fast());
            let mut b = tar::Builder::new(enc);
            let data = b"#!/bin/sh\n";
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(0o755);
            h.set_cksum();
            b.append_data(&mut h, "qli/qli-Client", &data[..]).unwrap();
            b.into_inner().unwrap().finish().unwrap();
        }
        extract(&buf, "x.tar.gz", &dir).unwrap();
        assert!(find_file(&dir, "qli-Client").is_some());
    }

    #[test]
    fn zip_extract_works() {
        let dir = std::env::temp_dir().join(format!("ah-zip-{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            z.start_file("qli-Client.exe", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"MZ").unwrap();
            z.finish().unwrap();
        }
        extract(buf.get_ref(), "x.zip", &dir).unwrap();
        assert!(find_file(&dir, "qli-Client.exe").is_some());
    }

    #[test]
    fn each_client_switches_the_other_part_off() {
        let cpu = client_args(Some("A"), "pc", Part::Cpu(4));
        assert!(cpu.contains(&"--ClientSettings:Trainer:Gpu=false".to_string()), "sonst nimmt qli die GPU von sich aus");
        assert!(cpu.contains(&"--ClientSettings:Trainer:Cpu=true".to_string()));
        assert!(cpu.contains(&"--ClientSettings:Trainer:CpuThreads=4".to_string()));
        assert!(cpu.contains(&"--ClientSettings:Alias=pc".to_string()));
        assert!(!cpu.iter().any(|a| a.contains("GpuVersion")), "ohne GPU keine Trainer-Version");
        let gpu = client_args(Some("A"), "pc", Part::Gpu(Some("CUDA")));
        assert!(gpu.contains(&"--ClientSettings:Trainer:Gpu=true".to_string()));
        assert!(gpu.contains(&"--ClientSettings:Trainer:Cpu=false".to_string()), "Kerne rechnen im anderen Client");
        assert!(!gpu.iter().any(|a| a.contains("CpuThreads")));
        assert!(gpu.contains(&"--ClientSettings:Trainer:GpuVersion=CUDA".to_string()), "sonst meldet qli „GPU: Disabled“");
        assert!(gpu.contains(&"--ClientSettings:Alias=pc-gpu".to_string()), "beim Pool getrennt sichtbar");
        let auto = client_args(Some("A"), "pc", Part::Gpu(None));
        assert!(!auto.iter().any(|a| a.contains("GpuVersion")), "keine erkannte Karte: qli erkennt selbst");
    }

    #[test]
    fn processes_belong_to_their_client() {
        // App 1 → Client 10 (Kerne) → Rechenprozess 11 → 12; App 1 → Client 20 (Grafikkarte) → 21; Waise 31 (Eltern weg)
        let p = |parent: u32, name: &str| (Some(parent), name.to_string());
        let procs: HashMap<u32, (Option<u32>, String)> = [
            (10, p(1, "qli-Client")), (11, p(10, "qli-worker-AVX2")), (12, p(11, "qli-worker-AVX2")),
            (20, p(1, "qli-Client")), (21, p(20, "qli-worker-CUDA")), (31, p(30, "qli-worker-AVX2")),
        ].into_iter().collect();
        assert_eq!(tree_root(&procs, 12), 10);
        assert_eq!(tree_root(&procs, 10), 10);
        assert_eq!(tree_root(&procs, 21), 20);
        assert_eq!(tree_root(&procs, 31), 31, "Waise gehört zu keinem laufenden Client");
        // Kreis durch wiederverwendete PIDs: bricht ab
        let looped: HashMap<u32, (Option<u32>, String)> = [(1, p(2, "a")), (2, p(1, "b"))].into_iter().collect();
        let _ = tree_root(&looped, 1);
    }

    #[test]
    fn address_or_account_never_both() {
        let addr = client_args(Some("A"), "pc", Part::Cpu(4));
        assert!(addr.contains(&"--ClientSettings:QubicAddress=A".to_string()));
        let account = client_args(None, "pc", Part::Gpu(None));
        assert!(!account.iter().any(|a| a.contains("QubicAddress")), "mit Token zahlt qubic.li an die Adresse im Konto");
        assert!(!account.iter().any(|a| a.contains("AccessToken")), "Token nie als Startparameter (Prozessliste)");
    }

    #[test]
    fn rate_from_qli_line() {
        // Momentanwert zählt, nicht der Durchschnitt seit dem Start
        assert_eq!(parse_rate("E:244 | SOLS: 3/3 (R:0) | 1234 it/s | 1180 avg it/s"), Some(1234.0));
        // Pool schickt gerade keine Arbeit: 0, auch wenn der Durchschnitt noch höher ist
        assert_eq!(parse_rate("E:244 | SHARES: 0/0 (R:0) | 0 it/s | 2122 avg it/s"), Some(0.0));
        // nur Momentanwert
        assert_eq!(parse_rate("[CPU] 512 it/s"), Some(512.0));
        // Kürzel
        assert_eq!(parse_rate("| 2.5k it/s | 2.4k avg it/s"), Some(2500.0));
        // Farbcodes zwischen Zahl und Einheit stören nicht mehr, weil vorher entfernt
        assert_eq!(parse_rate(&strip_ansi("\x1b[32m1234\x1b[0m it/s")), Some(1234.0));
        assert_eq!(parse_rate("Trainer started"), None);
    }

    #[test]
    fn sols_from_qli_line() {
        assert_eq!(parse_sols("E:244 | SOLS: 3/4 (R:1) | 1234 it/s"), Some([3, 4, 1]));
        assert_eq!(parse_sols("SOLS: 7/7"), Some([7, 7, 0]));
        // neuere Clients schreiben SHARES statt SOLS
        assert_eq!(parse_sols("2026-12-22 09:20:40.849 [INFO]  E:244 | SHARES: 2/3 (R:1) | 0 it/s | 0 avg it/s"), Some([2, 3, 1]));
        assert_eq!(parse_sols("SHARES: 0/0"), Some([0, 0, 0]));
        assert_eq!(parse_sols("Trainer started"), None);
    }

    #[test]
    fn miner_folder_membership() {
        let dir = Path::new(if cfg!(windows) { r"C:\Users\x\AppData\Local\Qubic@home\miner" } else { "/var/lib/qubic-at-home/miner" });
        let inside = dir.join("3.14.1.0").join("qli-worker-AVX2.exe");
        assert!(is_under(&inside, dir));
        assert!(!is_under(dir, dir), "der Ordner selbst ist kein Programm darin");
        assert!(!is_under(&dir.with_file_name("miner2").join("qli-Client.exe"), dir), "Nachbarordner mit gleichem Anfang");
        if cfg!(windows) {
            assert!(is_under(Path::new(r"\\?\c:\users\X\appdata\local\qubic@home\MINER\3.14.1.0\qli-Client.exe"), dir));
        }
    }

    #[test]
    fn epoch_from_qli_line() {
        assert_eq!(parse_epoch("E:244 | SOLS: 3/4 (R:1) | 1234 it/s"), Some(244));
        assert_eq!(parse_epoch("2026-12-21 10:00:00 INFO  E:245 | SOLS: 1/1"), Some(245));
        assert_eq!(parse_epoch("SOLS: 7/7"), None);
        assert_eq!(parse_epoch("2026-12-22 09:20:40.849 [INFO]  E:244 | SHARES: 0/0 (R:0) | 0 it/s"), Some(244));
        assert_eq!(parse_epoch("ERROR: E:x"), None);
    }

    #[test]
    fn log_numbers_and_file() {
        let dir = std::env::temp_dir().join(format!("ah-log-{}", rand::random::<u32>()));
        let mut log = Log::new(log_path(&dir));
        assert_eq!(log.since(0), (0, vec![]));
        for i in 1..=(LOG_LINES as u32 + 5) {
            log.push(format!("Zeile {i}"));
        }
        let (seq, lines) = log.since(0);
        assert_eq!(seq, LOG_LINES as u64 + 5);
        assert_eq!(lines.len(), LOG_LINES, "nur was noch im Speicher ist");
        let (_, newest) = log.since(seq - 2);
        assert_eq!(newest, vec![format!("Zeile {}", LOG_LINES + 4), format!("Zeile {}", LOG_LINES + 5)]);
        assert!(log.since(seq).1.is_empty());
        let text = std::fs::read_to_string(log_path(&dir)).unwrap();
        assert_eq!(text.lines().count(), LOG_LINES + 5, "die Datei behält alles");
    }

    #[test]
    fn old_versions_removed_and_update_detected() {
        let dir = std::env::temp_dir().join(format!("ah-mv-{}", rand::random::<u32>()));
        let mut m = Miner::new(&dir);
        for v in ["3.13.6.0", "3.14.0.0", "3.14.1.0", "3.15.0.0.tmp", "cache"] {
            std::fs::create_dir_all(dir.join("miner").join(v)).unwrap();
        }
        m.remove_old_versions(&["3.14.1.0", "3.14.0.0"]);
        assert!(!dir.join("miner/3.13.6.0").exists());
        assert!(dir.join("miner/3.15.0.0.tmp").exists() && dir.join("miner/cache").exists(), "nur Versionsordner löschen");
        assert!(dir.join("miner/3.14.0.0").exists() && dir.join("miner/3.14.1.0").exists());
        // Laufende Version älter als installierte: Neustart steht an
        m.running_version = Some("3.14.0.0".into());
        m.version = Some("3.14.1.0".into());
        assert_eq!(m.outdated(), Some(("3.14.0.0".into(), "3.14.1.0".into())));
        m.running_version = Some("3.14.1.0".into());
        assert_eq!(m.outdated(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ansi_removed() {
        assert_eq!(strip_ansi("\x1b[32m123 it/s\x1b[0m"), "123 it/s");
    }
}
