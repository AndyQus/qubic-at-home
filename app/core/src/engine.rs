//! Der Motor: Zustand, Einrichtung, Steuer-Takt für den Miner und Auszahlungs-Takt.
//! Wird von der App (mit Fenster) und vom Server-Dienst (ohne Bildschirm) gleich benutzt.

use crate::api::{self, Api, Device};
use crate::controller::{decide, decide_gpu, BatteryGate, Inputs, LoadGate, PartStatus, Status};
use crate::hardware::{self, Hardware};
use crate::keys::DeviceKey;
use crate::miner::{Kind, Miner};
use crate::monitor;
use crate::payouts::{Ledger, Payout};
use crate::power::PowerMeter;
use crate::settings::{self, looks_like_seed, Mode, Settings};
use crate::split;
use crate::tally::DayTally;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

pub type Res<T> = Result<T, String>;

pub struct Core {
    pub dir: PathBuf,
    pub settings: Mutex<Settings>,
    /// Änderungszeit von settings.json beim letzten eigenen Lesen/Schreiben (für Änderungen über die Konsole)
    settings_mtime: Mutex<Option<SystemTime>>,
    pub device: Mutex<Option<Device>>,
    pub key: Mutex<DeviceKey>,
    pub api: Api,
    /// Gemeinsames Protokoll, Epochen-Zähler und Miner-Ordner. Dieser Miner selbst startet nie; gerechnet wird in
    /// `cpu_miners` (je Empfänger einer) und `gpu_miner`, die sich Protokoll und Zähler mit ihm teilen.
    pub miner: tokio::sync::Mutex<Miner>,
    /// Miner für die Kerne, ein Platz je Empfänger (siehe `split.rs`). Ein Empfänger behält seinen Platz, solange er
    /// Kerne bekommt; so startet sein Miner nicht neu, wenn sich bei anderen etwas ändert.
    pub cpu_miners: tokio::sync::Mutex<Vec<Miner>>,
    /// Miner für die Grafikkarte: eigener qli-Client, damit ihr Ein- und Ausschalten die Kerne nicht neu startet
    pub gpu_miner: tokio::sync::Mutex<Miner>,
    pub status: Mutex<Status>,
    pub ledger: Mutex<Ledger>,
    pub hardware: Hardware,
    /// Geprüfte Projektliste (signiert), für die Adressen der Aufteilung
    pub projects: Mutex<Vec<Value>>,
    /// Miner-Verzeichnis beim nächsten Takt sofort neu holen („Jetzt prüfen“ in der App oder per Fernsteuerung)
    pub miner_check: AtomicBool,
    /// Persönliches Token für qubic.li (freiwillig, siehe `qli_token`). Nur für den Miner, der für mich rechnet.
    qli_token: Mutex<Option<String>>,
}

fn mtime(dir: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(dir.join("settings.json")).and_then(|m| m.modified()).ok()
}

impl Core {
    /// Lädt alles aus dem Datenordner. `defaults` gilt, wenn es noch keine Einstellungen gibt.
    pub fn load(dir: PathBuf, defaults: impl FnOnce() -> Settings) -> Core {
        let _ = std::fs::create_dir_all(&dir);
        let mut s = Settings::load_or(&dir, defaults);
        s.sanitize();
        let device: Option<Device> = std::fs::read_to_string(dir.join("device.json")).ok().and_then(|t| serde_json::from_str(&t).ok());
        let key = DeviceKey::load_or_create(&dir).expect("Geräteschlüssel");
        let miner = Miner::new(&dir);
        let gpu_miner = miner.gpu_twin();
        let cpu_miners = (0..split::MAX_CPU_SLOTS).map(|i| miner.twin(Kind::Cpu, i)).collect();
        Core {
            settings_mtime: Mutex::new(mtime(&dir)),
            settings: Mutex::new(s),
            device: Mutex::new(device),
            key: Mutex::new(key),
            api: Api::new(),
            miner: tokio::sync::Mutex::new(miner),
            cpu_miners: tokio::sync::Mutex::new(cpu_miners),
            gpu_miner: tokio::sync::Mutex::new(gpu_miner),
            status: Mutex::new(Status { reason: "status.starting".into(), ..Default::default() }),
            ledger: Mutex::new(Ledger::load(&dir)),
            hardware: hardware::detect(),
            projects: Mutex::new(Vec::new()),
            miner_check: AtomicBool::new(false),
            qli_token: Mutex::new(crate::qli_token::load(&dir)),
            dir,
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn device(&self) -> Option<Device> {
        self.device.lock().unwrap().clone()
    }

    pub fn save_device(&self, d: Option<Device>) {
        let path = self.dir.join("device.json");
        match &d {
            Some(dev) => {
                let _ = std::fs::write(&path, serde_json::to_vec_pretty(dev).unwrap_or_default());
            }
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
        *self.device.lock().unwrap() = d;
    }

    /// Speichert und übernimmt Einstellungen (ohne Prüfung, siehe `update_settings`).
    pub fn store_settings(&self, s: Settings) -> Res<()> {
        s.save(&self.dir).map_err(|e| e.to_string())?;
        *self.settings_mtime.lock().unwrap() = mtime(&self.dir);
        *self.settings.lock().unwrap() = s;
        Ok(())
    }

    /// Liest settings.json (und die Geräte-Anmeldung) neu, wenn sie jemand anderes geändert hat,
    /// z. B. `qubic-at-home stop` oder `qubic-at-home setup …` in der Konsole.
    pub fn reload_settings_if_changed(&self) {
        let now = mtime(&self.dir);
        let mut last = self.settings_mtime.lock().unwrap();
        if now.is_some() && now != *last {
            *last = now;
            let mut s = Settings::load(&self.dir);
            s.sanitize();
            *self.settings.lock().unwrap() = s;
            *self.device.lock().unwrap() = std::fs::read_to_string(self.dir.join("device.json")).ok().and_then(|t| serde_json::from_str(&t).ok());
            if let Ok(k) = DeviceKey::load_or_create(&self.dir) {
                *self.key.lock().unwrap() = k;
            }
        }
    }

    /// Ist ein persönliches Token für qubic.li hinterlegt und wann läuft es ab? Gibt das Token selbst nie heraus.
    pub fn qli_token_status(&self) -> Value {
        crate::qli_token::status(self.qli_token.lock().unwrap().as_deref(), chrono::Utc::now().timestamp())
    }

    /// Token hinterlegen (geprüft) oder mit `None` bzw. leerem Text entfernen. Fehler: siehe `qli_token::parse`.
    /// Der Miner übernimmt die Änderung beim nächsten Takt (Neustart, falls er gerade für mich rechnet).
    pub fn set_qli_token(&self, token: Option<String>) -> Res<Value> {
        let token = token.map(|t| crate::qli_token::clean(&t)).filter(|t| !t.is_empty());
        if let Some(t) = &token {
            crate::qli_token::parse(t, chrono::Utc::now().timestamp()).map_err(str::to_string)?;
        }
        crate::qli_token::save(&self.dir, token.as_deref()).map_err(|e| e.to_string())?;
        *self.qli_token.lock().unwrap() = token;
        Ok(self.qli_token_status())
    }

    /// Token für den nächsten Start: nur gültig und nur, wenn für mich gerechnet wird.
    fn token_for(&self, target_key: &str) -> Option<String> {
        if target_key != "self" {
            return None;
        }
        let t = self.qli_token.lock().unwrap().clone()?;
        crate::qli_token::parse(&t, chrono::Utc::now().timestamp()).ok().map(|_| t)
    }

    /// Alle Miner (Kerne und Grafikkarte) anhalten, z. B. beim Beenden der App.
    pub async fn stop_miners(&self) {
        // Gleiche Reihenfolge wie im Steuer-Takt (erst Kerne, dann Grafikkarte)
        for m in self.cpu_miners.lock().await.iter_mut() {
            m.stop().await;
        }
        self.gpu_miner.lock().await.stop().await;
    }

    /// Miner-Verzeichnis sofort neu holen; eine neue Version wird dann gleich installiert.
    pub fn request_miner_check(&self) {
        self.miner_check.store(true, Ordering::SeqCst);
    }

    /// Hauptschalter. Einschalten hebt auch die Pausen von Kernen und Grafikkarte auf: „Weiter“ heißt, alles rechnet
    /// wieder wie eingestellt.
    pub fn set_enabled(&self, enabled: bool) -> Res<bool> {
        let mut s = self.settings();
        s.enabled = enabled;
        if enabled {
            s.cpu_paused = false;
            s.gpu_paused = false;
        }
        self.store_settings(s)?;
        Ok(enabled)
    }

    /// Pause-Knöpfe der Startseite: `part` ist "cpu" (Kerne) oder "gpu" (Grafikkarte). Der andere Teil rechnet weiter.
    pub fn set_paused(&self, part: &str, paused: bool) -> Res<Settings> {
        let mut s = self.settings();
        match part {
            "cpu" => s.cpu_paused = paused,
            "gpu" => s.gpu_paused = paused,
            _ => return Err("Unbekannter Teil".into()),
        }
        // War alles angehalten (Hauptschalter), soll „Weiter“ an einem Knopf diesen Teil wirklich starten
        if !paused && !s.enabled {
            s.enabled = true;
            match part {
                "cpu" => s.gpu_paused = true,
                _ => s.cpu_paused = true,
            }
        }
        self.store_settings(s.clone())?;
        Ok(s)
    }

    /// Einstellungen aus der Oberfläche übernehmen. Modus und Adresse ändern sich nur über `setup`.
    /// Ausnahme: Wer für ein Projekt rechnet und noch keine eigene Adresse hat, darf eine hinterlegen,
    /// um einen Teil für sich zu rechnen. Fehler: "seed", "bad_address", "bad_split".
    pub fn update_settings(&self, mut settings: Settings) -> Res<Settings> {
        let current = self.settings();
        let new_address = settings.address.as_deref().map(str::trim).filter(|a| !a.is_empty()).map(str::to_string);
        if let Some(a) = &new_address {
            if looks_like_seed(a) {
                return Err("seed".into());
            }
        }
        settings.mode = current.mode;
        settings.project_id = current.project_id.clone();
        settings.onboarded = current.onboarded;
        settings.address = match (&current.address, new_address) {
            (Some(a), _) => Some(a.clone()),
            (None, Some(a)) if settings::is_qubic_id(&a) => Some(a),
            (None, Some(_)) => return Err("bad_address".into()),
            (None, None) => None,
        };
        // Weitere Empfänger müssen gültig sein (höchstens 2, keiner doppelt, je mindestens 1 Kern). Passen sie mit dem
        // Entwickler-Kern nicht in die freigegebenen Kerne (z. B. übertragen auf einen Rechner mit weniger Kernen),
        // kürzt `sanitize` sie von hinten; das ist kein Fehler. Den Entwickler-Kern passt die Regel an.
        if !split::valid_alloc(&settings.alloc, settings.primary().as_deref(), settings.address.is_some()) {
            return Err("bad_split".into());
        }
        settings.sanitize();
        self.store_settings(settings.clone())?;
        Ok(settings)
    }

    /// Erste Einrichtung oder Wechsel des Modus: Gerät beim Qubic@home-Server anmelden.
    /// Fehler: "seed", "bad_address" oder Text vom Server.
    pub async fn setup(&self, mode: Mode, address: Option<String>, project_id: Option<String>, support_dev: Option<bool>) -> Res<Value> {
        let address = address.map(|a| a.trim().to_string()).filter(|a| !a.is_empty());
        if let Some(a) = &address {
            if looks_like_seed(a) {
                return Err("seed".into());
            }
        }
        if mode == Mode::SelfPayout && !address.as_deref().is_some_and(settings::is_qubic_id) {
            return Err("bad_address".into());
        }
        if mode == Mode::Project && project_id.as_deref().map_or(true, str::is_empty) {
            return Err("bad_project".into());
        }
        let s = self.settings();
        // Bei einem Wechsel bekommt das Gerät einen neuen Schlüssel (neues Gerät beim Server).
        if self.device().is_some() {
            let _ = std::fs::remove_file(self.dir.join("device.key"));
            *self.key.lock().unwrap() = DeviceKey::load_or_create(&self.dir).map_err(|e| e.to_string())?;
        }
        let public_x = self.key.lock().unwrap().public_x();
        let body = match mode {
            Mode::SelfPayout => json!({ "publicKey": public_x, "mode": "self", "address": address }),
            Mode::Project => json!({ "publicKey": public_x, "mode": "project", "projectId": project_id }),
        };
        let v = self.api.post_plain(&s.server_url, "/v1/devices/register", &body).await?;
        let device: Device = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
        self.save_device(Some(device));

        let mut s = self.settings();
        s.mode = mode;
        s.address = if mode == Mode::SelfPayout { address } else { None };
        s.project_id = if mode == Mode::Project { project_id } else { None };
        s.alloc.clear();
        s.gpu_target = None;
        if let Some(d) = support_dev {
            set_support_dev(&mut s, d);
        }
        s.onboarded = true;
        s.sanitize();
        self.store_settings(s)?;
        Ok(v)
    }

    pub async fn signed(&self, method: &str, path: &str, body: Option<&Value>) -> Res<Value> {
        let d = self.device().ok_or("Noch nicht eingerichtet")?;
        let base = self.settings().server_url;
        let key = DeviceKey::load_or_create(&self.dir).map_err(|e| e.to_string())?;
        self.api.signed(&base, method, path, body, &key, &d.device_id).await
    }

    /// Zustand für Oberfläche bzw. Fernsteuerung
    pub fn snapshot(&self) -> Value {
        let ledger = self.ledger.lock().unwrap();
        let year = chrono::Utc::now().format("%Y").to_string().parse::<i32>().unwrap_or(2026);
        json!({
            "settings": self.settings(),
            "device": self.device(),
            "status": self.status.lock().unwrap().clone(),
            "hardware": self.hardware,
            "signingKey": api::SIGNING_PUBKEY.is_some(),
            "version": env!("CARGO_PKG_VERSION"),
            "payouts": { "count": ledger.entries.len(), "yearEur": ledger.year_total_eur(year), "year": year },
            "devQuestion": self.settings().dev_question(),
        })
    }

    /// Adresse eines Empfängers: "self", "developer" oder Projekt-ID. None, wenn unbekannt (Projekt nicht in der
    /// geprüften Liste, keine eigene Adresse).
    fn address_of(&self, s: &Settings, key: &str) -> Option<String> {
        if key == "self" {
            return s.address.clone();
        }
        let projects = self.projects.lock().unwrap();
        let hit = if key == split::DEV_KEY { projects.iter().find(|p| p["developer"] == true) } else { projects.iter().find(|p| p["id"] == key) };
        hit.and_then(|p| p["address"].as_str()).filter(|a| a.len() == 60).map(str::to_string)
    }

    /// Name und festes Kürzel (`short`) eines Projekts aus der geprüften Liste (für das Kürzel im Protokoll)
    fn project_name(&self, id: &str) -> (String, Option<String>) {
        let projects = self.projects.lock().unwrap();
        let p = projects.iter().find(|p| p["id"] == id);
        let name = p.and_then(|p| p["name"].as_str()).unwrap_or(id).to_string();
        (name, p.and_then(|p| p["short"].as_str()).map(str::to_string))
    }

    /// Kürzel im Protokoll für einen Empfänger: ICH/YOU, ENT/DEV oder das Kürzel des Projekts aus der Liste
    /// (fehlt es, bis zu fünf Zeichen des Projektnamens)
    fn short_names(&self, s: &Settings, en: bool) -> Vec<(String, String)> {
        let mut keys: Vec<String> = s.primary().into_iter().collect();
        keys.extend(s.alloc.iter().map(|a| a.target.clone()));
        let mut out: Vec<(String, String)> = Vec::new();
        for k in keys {
            let short = match k.as_str() {
                "self" => (if en { "YOU" } else { "ICH" }).to_string(),
                _ => {
                    let (name, fixed) = self.project_name(&k);
                    split::project_short(fixed.as_deref(), &name, &out.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>())
                }
            };
            out.push((k, short));
        }
        out.push((split::DEV_KEY.to_string(), (if en { "DEV" } else { "ENT" }).to_string()));
        out
    }
}

/// Haken „Entwickler unterstützen“ (Einrichtung, Konsole, ältere Fernsteuerung) in Kerne übersetzen: an = Regel ab
/// Werk (ab 6 Kernen 1 Kern), aus = bewusst 0.
pub fn set_support_dev(s: &mut Settings, on: bool) {
    if on {
        s.dev_manual = false;
        s.dev_ask = s.threads < split::DEV_AUTO_MIN_THREADS;
        s.dev_cores = if s.dev_ask { 0 } else { s.dev_cores.max(1) };
    } else {
        s.dev_cores = 0;
        s.dev_manual = true;
        s.dev_ask = false;
    }
}

/// Wie oft das Miner-Verzeichnis geholt wird: mittwochs ab 08:00 UTC alle 10 Minuten (Epochenwechsel um 12:00 UTC;
/// Pflicht-Versionen von qli kommen meist kurz davor oder einige Stunden danach), sonst stündlich.
pub fn manifest_interval(now: chrono::DateTime<chrono::Utc>) -> Duration {
    use chrono::{Datelike, Timelike};
    if now.weekday() != chrono::Weekday::Wed || now.hour() < 8 {
        return Duration::from_secs(3600);
    }
    // Rund um den Epochenwechsel (12:00 UTC) alle 2 Minuten: neue qli-Versionen kommen oft genau dann
    let min = now.hour() * 60 + now.minute();
    Duration::from_secs(if (11 * 60 + 50..13 * 60).contains(&min) { 120 } else { 600 })
}

/// So viele Messungen (je 5 Sekunden) hintereinander muss ein neuer Arbeitszustand anhalten, bevor er gilt.
/// Beim Start meldet der Client schon 0 it/s, bevor seine Rechenprozesse laufen: das soll nicht als Fehler erscheinen.
const WORK_STATE_TICKS: u8 = 3;

/// Bei den Kernen gilt „wartet“ erst nach einer Minute Ruhe der CPU: Zwischen zwei Aufträgen steht sie kurz still
/// (gemessen rund 10 Sekunden), und nach dem Start dauert es ein paar Sekunden, bis der erste Auftrag da ist.
const CPU_REST_TICKS: u8 = 12;

/// So viele Messungen (je 5 Sekunden, zusammen 30 Minuten) ohne Arbeit vom Pool, bis die App einen Hinweis gibt.
/// Kurze Pausen sind bei qubic.li normal. Auch lange liegen nach bisheriger Erfahrung am Pool und nicht am Rechner oder
/// am Token; der Hinweis rät deshalb nur zum Weiterlaufen.
const IDLE_WARN_TICKS: u32 = 360;

/// Dauer eines Takts der Steuerung in Sekunden (eine Messung)
const TICK_SECONDS: u64 = 5;

/// Messungen (je 5 Sekunden), bis die Verbindung zum Verteiler von qubic.li als fehlend bzw. wieder stehend gilt. Ist
/// der Verteiler voll, verbindet sich der Rechenprozess alle 30 Sekunden kurz neu und wird abgewiesen: Eine einzelne
/// Messung mit Verbindung zählt deshalb nicht.
const LINK_LOST_TICKS: u8 = 8;
const LINK_BACK_TICKS: u8 = 2;

/// Beobachtet die Rechenprozesse des qli-Clients und meldet Wechsel fürs Protokoll. Der Client gibt deren eigene
/// Ausgabe nicht weiter; so sieht man trotzdem, ob ein Rechenprozess läuft, endet oder auf Arbeit vom Pool wartet.
#[derive(Default)]
struct WorkWatch {
    /// PID des Clients, zu dem die gemerkten Rechenprozesse gehören
    client: Option<u32>,
    workers: Vec<(u32, String)>,
    /// Geltender Zustand (nach `WORK_STATE_TICKS` Bestätigungen, „wartet“ bei den Kernen nach `CPU_REST_TICKS`)
    state: Option<monitor::WorkState>,
    /// Bei der letzten Messung wurde gerechnet (zählt als Rechenzeit, ohne Bestätigung abzuwarten)
    computing: bool,
    candidate: Option<monitor::WorkState>,
    seen: u8,
    /// Messungen ohne Arbeit vom Pool seit der letzten Arbeit. Übersteht Neustarts des Clients: Die App startet ihn
    /// öfter neu (Last, Aufteilung), und jeder Neustart allein ändert nichts daran, dass der Pool nichts schickt.
    idle_ticks: u32,
    /// Der wartende Rechenprozess hat keine Verbindung zum Verteiler (voll oder nicht erreichbar)
    no_gateway: bool,
    /// Aufeinanderfolgende Messungen, die gegen `no_gateway` sprechen
    link_ticks: u8,
}

impl WorkWatch {
    /// Verbindung des Rechenprozesses zum Verteiler (`monitor::has_remote_connection`), nach `update` aufrufen. Zählt
    /// nur, solange er auf Arbeit wartet. Ergebnis: Protokollzeile bei einem Wechsel.
    fn update_link(&mut self, connected: Option<bool>, en: bool) -> Option<String> {
        let Some(connected) = connected.filter(|_| self.state == Some(monitor::WorkState::WaitingForPool)) else {
            self.no_gateway = false;
            self.link_ticks = 0;
            return None;
        };
        if connected != self.no_gateway {
            self.link_ticks = 0;
            return None;
        }
        self.link_ticks += 1;
        if self.link_ticks < if connected { LINK_BACK_TICKS } else { LINK_LOST_TICKS } {
            return None;
        }
        self.no_gateway = !connected;
        self.link_ticks = 0;
        Some(if connected {
            tr(en, "Verbindung zum Verteiler von qubic.li steht wieder, warte auf Aufgaben".into(), "Connected to the qubic.li gateway again, waiting for tasks".into())
        } else {
            tr(
                en,
                "Keine Verbindung zum Verteiler von qubic.li: Er ist voll oder nicht erreichbar. Der Miner versucht es von selbst weiter".into(),
                "No connection to the qubic.li gateway: it is full or unreachable. The miner keeps trying by itself".into(),
            )
        })
    }

    /// Sekunden ohne Arbeit vom Pool, solange der Miner darauf wartet
    fn waiting_seconds(&self) -> Option<u64> {
        (self.state == Some(monitor::WorkState::WaitingForPool)).then(|| u64::from(self.idle_ticks) * TICK_SECONDS)
    }

    /// Neuer Messwert. `client` ist die PID des laufenden Clients (None: Miner läuft nicht). `busy`: Nutzen seine
    /// Rechenprozesse die CPU (nur Kerne, bei der Grafikkarte None, siehe `monitor::work_state`)? Ergebnis:
    /// Protokollzeilen (auf Englisch, wenn `en`).
    fn update(&mut self, client: Option<u32>, workers: &[(u32, String)], rate: Option<f64>, busy: Option<bool>, en: bool) -> Vec<String> {
        let mut lines = Vec::new();
        if client != self.client {
            // Miner (neu) gestartet oder angehalten: Das steht schon im Protokoll, hier von vorn beginnen
            // (nur die Zeit ohne Arbeit vom Pool zählt weiter)
            *self = WorkWatch { client, idle_ticks: self.idle_ticks, ..Default::default() };
            if client.is_none() {
                return lines;
            }
        }
        if client.is_none() {
            return lines;
        }
        for (pid, name) in workers.iter().filter(|w| !self.workers.contains(w)) {
            lines.push(tr(en, format!("Rechenprozess gestartet: {name} (PID {pid})"), format!("Worker process started: {name} (PID {pid})")));
        }
        for (pid, name) in self.workers.iter().filter(|w| !workers.contains(w)) {
            lines.push(tr(en, format!("Rechenprozess beendet: {name} (PID {pid})"), format!("Worker process ended: {name} (PID {pid})")));
        }
        self.workers = workers.to_vec();
        let now = monitor::work_state(rate, workers.len(), busy);
        self.computing = now == Some(monitor::WorkState::Working);
        match now {
            Some(monitor::WorkState::Working) => self.idle_ticks = 0,
            Some(monitor::WorkState::WaitingForPool) => {
                self.idle_ticks = self.idle_ticks.saturating_add(1);
                if self.idle_ticks == IDLE_WARN_TICKS {
                    lines.push(tr(
                        en,
                        "Seit 30 Minuten keine Arbeit vom Pool. Das liegt meist an qubic.li, nicht an diesem Rechner. Einfach laufen lassen: Sobald Arbeit kommt, rechnet der Miner von selbst weiter".into(),
                        "No work from the pool for 30 minutes. This is usually due to qubic.li, not this computer. Just leave it running: the miner resumes by itself as soon as work arrives".into(),
                    ));
                }
            }
            _ => {}
        }
        if now != self.candidate {
            self.candidate = now;
            self.seen = 0;
        }
        self.seen = self.seen.saturating_add(1);
        let needed = if busy.is_some() && now == Some(monitor::WorkState::WaitingForPool) { CPU_REST_TICKS } else { WORK_STATE_TICKS };
        if self.seen >= needed && now.is_some() && now != self.state {
            self.state = now;
            let n = workers.len();
            let r = rate.unwrap_or(0.0);
            lines.push(match now {
                Some(monitor::WorkState::Working) if busy.is_some() && r > 0.0 => tr(en, format!("Miner rechnet: {r:.0} it/s"), format!("Miner is computing: {r:.0} it/s")),
                Some(monitor::WorkState::Working) if busy.is_some() => tr(
                    en,
                    "Miner rechnet. Der erste Messwert kommt meist nach 20 bis 25 Minuten, bis dahin meldet der qli-Client 0 it/s".into(),
                    "Miner is computing. The first reading usually appears after 20 to 25 minutes; until then the qli client reports 0 it/s".into(),
                ),
                Some(monitor::WorkState::WaitingForPool) if busy.is_some() => tr(
                    en,
                    format!("Keine Arbeit vom Pool: {n} Rechenprozess(e) laufen und warten auf Aufgaben (CPU ruht). Normal: qubic.li verteilt Arbeit in Schüben"),
                    format!("No work from the pool: {n} worker process(es) running and waiting for tasks (CPU at rest). Normal: qubic.li hands out work in bursts"),
                ),
                Some(monitor::WorkState::Working) => tr(en, format!("Pool schickt Arbeit: {r:.0} it/s, {n} Rechenprozess(e)"), format!("Pool sends work: {r:.0} it/s, {n} worker process(es)")),
                Some(monitor::WorkState::WaitingForPool) => tr(
                    en,
                    format!("Keine Arbeit vom Pool: {n} Rechenprozess(e) laufen und warten auf Aufgaben (0 it/s). Normal: qubic.li verteilt Arbeit in Schüben"),
                    format!("No work from the pool: {n} worker process(es) running and waiting for tasks (0 it/s). Normal: qubic.li hands out work in bursts"),
                ),
                _ => tr(
                    en,
                    "Kein Rechenprozess läuft (0 it/s). Der qli-Client startet ihn normalerweise selbst neu".into(),
                    "No worker process running (0 it/s). The qli client usually restarts it itself".into(),
                ),
            });
        }
        lines
    }

    /// Wartet der Miner schon so lange auf Arbeit vom Pool, dass es kein normaler Schub mehr ist?
    fn long_idle(&self) -> bool {
        self.state == Some(monitor::WorkState::WaitingForPool) && self.idle_ticks >= IDLE_WARN_TICKS
    }

    /// Zustand für die Anzeige: "working", "waiting", "waiting_long", "no_gateway", "no_worker" (None: gerade gestartet)
    fn state_name(&self) -> Option<String> {
        if self.no_gateway {
            return Some("no_gateway".to_string());
        }
        if self.long_idle() {
            return Some("waiting_long".to_string());
        }
        state_name(self.state)
    }
}

/// Text auf Deutsch oder Englisch (eigene Meldungen im Protokoll folgen der Sprache der App)
fn tr(en: bool, de: String, en_text: String) -> String {
    if en { en_text } else { de }
}

/// So lange muss eine neue Kernzahl unverändert bleiben, bevor laufende Miner damit neu starten.
const SETTLE_SECONDS: u64 = 20;

/// Bündelt Änderungen der Kernzahl: Jede startet den Miner neu, und er steht danach beim Pool wieder hinten an. Wer
/// mehrmals hintereinander speichert, bekommt so nur einen Neustart. Anhalten, Starten und ein anderer Empfänger
/// gelten immer sofort.
#[derive(Default)]
struct Settle {
    applied: Vec<(String, u32)>,
    pending: Option<(Vec<(String, u32)>, u64)>,
}

impl Settle {
    /// Gewünschte Aufteilung, `elapsed` Sekunden nach der vorigen Messung. `running`: Kerne rechnen gerade.
    /// Ergebnis: geltende Aufteilung und ob gerade eine neue Wartezeit begonnen hat.
    fn update(&mut self, wanted: Vec<(String, u32)>, running: bool, elapsed: u64) -> (Vec<(String, u32)>, bool) {
        let same_recipients = wanted.len() == self.applied.len() && wanted.iter().all(|(k, _)| self.applied.iter().any(|(a, _)| a == k));
        if !running || !same_recipients || wanted == self.applied {
            self.pending = None;
            self.applied = wanted;
            return (self.applied.clone(), false);
        }
        let waited = match &self.pending {
            Some((p, s)) if *p == wanted => Some(s + elapsed),
            _ => None,
        };
        if waited.is_some_and(|s| s >= SETTLE_SECONDS) {
            self.pending = None;
            self.applied = wanted;
            return (self.applied.clone(), false);
        }
        self.pending = Some((wanted, waited.unwrap_or(0)));
        (self.applied.clone(), waited.is_none())
    }
}

/// Zustand eines Miners zwischen den Takten der Steuerung.
struct Lane {
    /// Nach einem Fehler erst ab dann wieder versuchen
    backoff_until: std::time::Instant,
    /// Letzter Fehler (gilt bis `backoff_until`)
    error: Option<String>,
    /// Empfänger (und ggf. Konto), mit dem der Miner gerade läuft
    mining_for: Option<String>,
    /// Neue Version ließ sich nicht laden: bis dahin rechnet die bisherige weiter, dann neuer Versuch
    install_retry: std::time::Instant,
    update_error: Option<String>,
    /// Beobachtung der Rechenprozesse (nur fürs Protokoll und die Anzeige, greift nicht ein)
    watch: WorkWatch,
}

impl Lane {
    fn new() -> Self {
        let now = std::time::Instant::now();
        Lane { backoff_until: now, error: None, mining_for: None, install_retry: now, update_error: None, watch: WorkWatch::default() }
    }

    /// Fehler für die Anzeige: frischer Fehler (bis zum nächsten Versuch), sonst ein Update-Problem
    fn shown_error(&self) -> Option<String> {
        self.error.clone().filter(|_| std::time::Instant::now() < self.backoff_until).or_else(|| self.update_error.clone())
    }
}

/// Für wen ein Miner in diesem Takt rechnet
struct Plan {
    /// Name fürs Protokoll (leer, wenn ich selbst der Empfänger bin)
    name: String,
    address: String,
    token: Option<String>,
    /// Adresse, mit Token auch der Fingerabdruck des Kontos: ändert sie sich, startet der Miner neu
    identity: String,
    alias: String,
}

/// Bringt einen Miner in den gewünschten Zustand: anhalten, (neu) starten oder weiterlaufen lassen.
/// `threads` gilt nur für die Kerne. `reason` steht im Protokoll, wenn angehalten wird.
async fn drive(core: &Core, miner: &mut Miner, lane: &mut Lane, want: bool, threads: u32, reason: &str, manifest: Option<&api::MinerManifest>, manifest_error: Option<&String>, plan: Option<&Plan>) {
    let en = miner.english();
    if !want {
        if miner.is_running() {
            let r = reason.trim_start_matches("status.");
            miner.note(&tr(en, format!("Miner angehalten (Grund: {r})"), format!("Miner stopped (reason: {r})")));
            miner.stop().await;
        }
        lane.mining_for = None;
        return;
    }
    if std::time::Instant::now() < lane.backoff_until {
        return;
    }
    let result: Result<(), String> = async {
        let m = manifest.ok_or_else(|| manifest_error.cloned().unwrap_or_else(|| "Miner-Verzeichnis noch nicht geladen".into()))?;
        let platform = core.hardware.platform.clone().ok_or("Plattform nicht unterstützt")?;
        // Neue Version installieren. Klappt das nicht (Download, Prüfsumme), rechnet die laufende weiter.
        let pending = miner.version.as_deref() != Some(m.version.as_str());
        let installed = if miner.is_running() && pending && std::time::Instant::now() < lane.install_retry {
            None
        } else {
            match miner.ensure_installed(core.api.http(), m, &platform).await {
                Ok(exe) => {
                    lane.update_error = None;
                    Some(exe)
                }
                Err(e) if miner.is_running() => {
                    let v = &m.version;
                    miner.note(&tr(
                        en,
                        format!("qli-Client {v} konnte nicht installiert werden, die bisherige Version rechnet weiter: {e}"),
                        format!("qli client {v} could not be installed, the previous version keeps running: {e}"),
                    ));
                    lane.update_error = Some(format!("qli-Client {v}: {e}"));
                    lane.install_retry = std::time::Instant::now() + Duration::from_secs(600);
                    None
                }
                Err(e) => return Err(e),
            }
        };
        let exe = match installed {
            Some(exe) => exe,
            None => miner.running_version.clone().and_then(|v| miner.exe_for(&v)).ok_or("qli-Client nicht gefunden")?,
        };
        // Neue Version installiert, aber noch die alte läuft: sofort neu starten. Ein Wechsel mitten in der
        // Epoche ist unbedenklich (qli veröffentlicht selbst Pflicht-Versionen mitten in einer Epoche).
        if let Some((old, new)) = miner.outdated() {
            if miner.is_running() {
                miner.note(&tr(en, format!("Neustart: qli-Client {old} → {new} (neue Version)"), format!("Restart: qli client {old} → {new} (new version)")));
                miner.stop().await;
            }
        }
        let plan = plan.ok_or("Nicht eingerichtet")?;
        let threads_changed = miner.kind == Kind::Cpu && miner.threads != threads;
        if miner.is_running() && (threads_changed || lane.mining_for.as_deref() != Some(plan.identity.as_str())) {
            // Jeder Neustart kostet Anlaufzeit; der Grund steht im Protokoll, damit man ihn nachvollziehen kann.
            let note = if lane.mining_for.as_deref() != Some(plan.identity.as_str()) {
                if lane.mining_for.as_deref().map(|m| m.split('|').next()) == Some(Some(plan.address.as_str())) {
                    tr(en, "Neustart: Konto bei qubic.li geändert".into(), "Restart: qubic.li account changed".into())
                } else {
                    tr(en, "Neustart: anderer Empfänger".into(), "Restart: different recipient".into())
                }
            } else {
                let (a, r) = (miner.threads, reason.trim_start_matches("status."));
                tr(en, format!("Neustart: {a} → {threads} Kerne (Grund: {r})"), format!("Restart: {a} → {threads} cores (reason: {r})"))
            };
            miner.note(&note);
            miner.stop().await;
        }
        if !miner.is_running() {
            let gpu_version = crate::hardware::gpu_version(&core.hardware.gpus);
            miner.start(&exe, &plan.address, plan.token.as_deref(), &plan.alias, threads, gpu_version)?;
            let account = match (&plan.token, en) {
                (None, _) => "",
                (Some(_), false) => " (Konto bei qubic.li)",
                (Some(_), true) => " (qubic.li account)",
            };
            let to = match (plan.name.is_empty(), en) {
                (true, _) => String::new(),
                (false, false) => format!(", Empfänger: {}", plan.name),
                (false, true) => format!(", recipient: {}", plan.name),
            };
            let what = match (miner.kind, en) {
                (Kind::Cpu, false) => format!("mit {threads} {}", if threads == 1 { "Kern" } else { "Kernen" }),
                (Kind::Cpu, true) => format!("with {threads} {}", if threads == 1 { "core" } else { "cores" }),
                (Kind::Gpu, false) => format!("für die Grafikkarte ({})", gpu_version.unwrap_or("Erkennung durch qli")),
                (Kind::Gpu, true) => format!("for the graphics card ({})", gpu_version.unwrap_or("detected by qli")),
            };
            miner.note(&tr(en, format!("Miner gestartet {what}{to}{account}"), format!("Miner started {what}{to}{account}")));
            lane.mining_for = Some(plan.identity.clone());
        }
        Ok(())
    }
    .await;
    if let Err(e) = result {
        miner.note(&tr(en, format!("Fehler: {e}"), format!("Error: {e}")));
        lane.error = Some(e);
        lane.backoff_until = std::time::Instant::now() + Duration::from_secs(60);
        if miner.is_running() {
            miner.stop().await;
        }
        lane.mining_for = None;
    }
}

/// Zustand fürs Protokoll und die Anzeige: „wartet auf Arbeit vom Pool“ bzw. „kein Rechenprozess“ statt nur „läuft“.
/// Bei mehreren Minern gilt: Rechnet einer, rechnet der Teil; sonst wartet er, wenn einer wartet. `long_idle`: Einer
/// wartet schon so lange, dass es kein normaler Schub mehr ist (siehe `IDLE_WARN_TICKS`). `no_gateway`: Kein wartender
/// Miner hat eine Verbindung zum Verteiler.
fn work_reason(reason: &str, states: &[Option<monitor::WorkState>], long_idle: bool, no_gateway: bool) -> String {
    use monitor::WorkState::*;
    if reason != "status.running" || states.contains(&Some(Working)) {
        return reason.to_string();
    }
    if states.contains(&Some(WaitingForPool)) {
        match (no_gateway, long_idle) {
            (true, _) => "status.no_gateway",
            (_, true) => "status.waiting_pool_long",
            _ => "status.waiting_pool",
        }
        .to_string()
    } else if states.contains(&Some(NoWorker)) {
        "status.no_worker".to_string()
    } else {
        reason.to_string()
    }
}

/// Zustand eines einzelnen Miners für die Anzeige: "working", "waiting", "no_worker" (None: gerade gestartet)
fn state_name(state: Option<monitor::WorkState>) -> Option<String> {
    state.map(|s| match s {
        monitor::WorkState::Working => "working",
        monitor::WorkState::WaitingForPool => "waiting",
        monitor::WorkState::NoWorker => "no_worker",
    }.to_string())
}

/// Summe zweier optionaler Werte; None nur, wenn beide fehlen
fn sum_opt(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(0.0) + b.unwrap_or(0.0)),
    }
}

/// Verteilt die Empfänger auf die festen Plätze der CPU-Miner. Ein Empfänger behält seinen Platz, solange er Kerne
/// bekommt; der gewählte Empfänger nimmt bevorzugt Platz 0 (gleicher Name beim Pool wie vor dem Umbau).
fn assign_slots(slots: &mut [Option<String>], parts: &[(String, u32)], primary: &str) {
    for s in slots.iter_mut() {
        if s.as_ref().is_some_and(|k| !parts.iter().any(|(p, _)| p == k)) {
            *s = None;
        }
    }
    for (k, _) in parts {
        if slots.iter().any(|s| s.as_deref() == Some(k.as_str())) {
            continue;
        }
        let free = if k == primary && slots[0].is_none() { Some(0) } else { slots.iter().position(|s| s.is_none()) };
        if let Some(i) = free {
            slots[i] = Some(k.clone());
        }
    }
}

/// Verbindung der Rechenprozesse zum Verteiler von qubic.li (None ohne Rechenprozess oder wenn nicht feststellbar)
fn link(workers: &[(u32, String)]) -> Option<bool> {
    if workers.is_empty() {
        return None;
    }
    monitor::has_remote_connection(&workers.iter().map(|(pid, _)| *pid).collect::<Vec<_>>())
}

/// Steuer-Takt: alle 5 Sekunden entscheiden, ob und wie gerechnet wird. `on_status` bekommt jeden neuen Zustand.
/// Für die Kerne läuft je Empfänger ein qli-Client mit seiner Kernzahl, für die Grafikkarte ein eigener; alle starten
/// und halten unabhängig voneinander an.
pub async fn control_loop(core: std::sync::Arc<Core>, on_status: impl Fn(&Status) + Send + 'static) {
    let mut load = monitor::LoadMeter::new();
    let mut power = PowerMeter::new();
    let has_nvidia = core.hardware.gpus.iter().any(|g| g.vendor == "nvidia");
    let mut load_gate = LoadGate::default();
    let mut battery_gate = BatteryGate::default();
    let mut settle = Settle::default();
    // Haben die Kerne im vorigen Takt gerechnet?
    let mut cpu_was_running = false;
    let mut today = DayTally::load(&core.dir);
    let mut manifest: Option<(api::MinerManifest, std::time::Instant)> = None;
    let mut manifest_error: Option<String> = None;
    let mut manifest_retry = std::time::Instant::now();
    let mut cpu_lanes: Vec<Lane> = (0..split::MAX_CPU_SLOTS).map(|_| Lane::new()).collect();
    let mut slot_keys: Vec<Option<String>> = vec![None; split::MAX_CPU_SLOTS];
    let mut gpu_lane = Lane::new();
    let mut last_tick = std::time::Instant::now();
    let mut tally_saved = std::time::Instant::now();
    // Epoche des Netzwerks (vom Qubic@home-Server), falls der Miner sie nicht selbst nennt
    let mut network_checked: Option<std::time::Instant> = None;
    // Rechner wach halten, solange gerechnet wird (Windows zählt CPU-Last nicht als Aktivität)
    let mut awake = monitor::KeepAwake::new();
    let mut awake_error_noted = false;
    // Epoche, für die die Protokolldatei gerade geschrieben wird (neue Epoche → neue Datei)
    let mut log_epoch: Option<u32> = None;
    // Zuletzt ein Programm im Vollbild gesehen (für die Wartezeit der Grafikkarte danach)
    let mut fullscreen_seen: Option<std::time::Instant> = None;
    loop {
        tokio::time::sleep(Duration::from_secs(TICK_SECONDS)).await;
        let elapsed = last_tick.elapsed().as_secs().min(30);
        last_tick = std::time::Instant::now();
        core.reload_settings_if_changed();
        let s = core.settings();
        let en = s.language == "en";
        let device = core.device();
        let idle = monitor::idle_seconds();
        let battery = monitor::on_battery();
        if s.gpu && monitor::fullscreen_app() == Some(true) {
            fullscreen_seen = Some(std::time::Instant::now());
        }
        let miner_dir = {
            let hub = core.miner.lock().await;
            hub.set_english(en);
            hub.dir().to_path_buf()
        };
        let other = load.other_load(&miner_dir);
        let high_load = load_gate.update(other > s.load_threshold as f32, elapsed);
        let now = chrono::Local::now();
        let minutes = now.format("%H").to_string().parse::<u32>().unwrap_or(0) * 60 + now.format("%M").to_string().parse::<u32>().unwrap_or(0);
        let inputs = Inputs {
            onboarded: s.onboarded && device.is_some(),
            hardware_ok: core.hardware.supported,
            minutes_now: minutes,
            idle_seconds: idle,
            on_battery: battery_gate.update(battery, elapsed),
            high_load,
            fullscreen_seconds: fullscreen_seen.map(|t| t.elapsed().as_secs()),
        };
        let (threads, reason) = decide(&s, &inputs);
        let (gpu_on, gpu_reason) = decide_gpu(&s, &inputs);

        let mut network_epoch = None;
        if network_checked.map_or(true, |t| t.elapsed() > Duration::from_secs(600)) {
            network_checked = Some(std::time::Instant::now());
            network_epoch = core.api.get(&s.server_url, "/v1/network").await.ok().and_then(|v| v["epoch"].as_u64()).map(|e| e as u32);
        }

        // Miner-Verzeichnis (signiert) auffrischen, auch in Pausen, damit die App eine neue Version anzeigen kann.
        // Schlägt das fehl, gilt die zuletzt geprüfte Liste weiter.
        // Erst nach der Einrichtung einlösen, sonst ginge „Jetzt prüfen“ vorher verloren
        let check_now = inputs.onboarded && core.miner_check.swap(false, Ordering::SeqCst);
        let due = manifest.as_ref().map_or(true, |(_, t)| t.elapsed() >= manifest_interval(chrono::Utc::now()));
        if inputs.onboarded && (check_now || (due && std::time::Instant::now() >= manifest_retry)) {
            match core.api.miner_manifest(&s.server_url).await {
                Ok(m) => {
                    if manifest.as_ref().is_some_and(|(old, _)| old.version != m.version) {
                        let v = &m.version;
                        let (pflicht, mandatory) = if m.mandatory { (" (Pflicht-Update)", " (mandatory update)") } else { ("", "") };
                        let text = match (m.auto, en) {
                            (false, false) => format!("Neue Version des qli-Clients freigegeben: {v}{pflicht}"),
                            (false, true) => format!("New qli client version approved: {v}{mandatory}"),
                            (true, false) => format!("Neue Version des qli-Clients bei qli erschienen: {v}{pflicht}, wird automatisch installiert"),
                            (true, true) => format!("New qli client version released by qli: {v}{mandatory}, installing automatically"),
                        };
                        core.miner.lock().await.note(&text);
                        for lane in cpu_lanes.iter_mut().chain(std::iter::once(&mut gpu_lane)) {
                            lane.update_error = None;
                            lane.install_retry = std::time::Instant::now();
                        }
                    }
                    if check_now {
                        for lane in cpu_lanes.iter_mut().chain(std::iter::once(&mut gpu_lane)) {
                            lane.install_retry = std::time::Instant::now();
                        }
                    }
                    manifest = Some((m, std::time::Instant::now()));
                    manifest_error = None;
                    // Projektliste zusammen mit dem Miner-Verzeichnis auffrischen (beide signiert)
                    if let Ok(Value::Array(list)) = core.api.get_verified(&s.server_url, "/v1/projects").await {
                        *core.projects.lock().unwrap() = list;
                    }
                }
                Err(e) => {
                    manifest_error = Some(e);
                    manifest_retry = std::time::Instant::now() + Duration::from_secs(60);
                }
            }
        }

        // Für wen jetzt? Kerne je Empfänger (Entwickler, weitere Empfänger, Rest an den gewählten Empfänger).
        let primary = s.primary().unwrap_or_default();
        let mut parts = if threads > 0 && device.is_some() { split::allocate(threads, &primary, &s.alloc, s.dev_cores) } else { Vec::new() };
        // Empfänger ohne bekannte Adresse (Projekt nicht mehr in der Liste): ihre Kerne rechnen für den gewählten
        let mut orphaned = 0;
        parts.retain(|(k, c)| {
            let keep = *k == primary || core.address_of(&s, k).is_some();
            if !keep {
                orphaned += c;
            }
            keep
        });
        if orphaned > 0 {
            match parts.iter_mut().find(|(k, _)| *k == primary) {
                Some(p) => p.1 += orphaned,
                None => parts.insert(0, (primary.clone(), orphaned)),
            }
        }
        let (parts, held) = settle.update(parts, cpu_was_running, elapsed);
        if held {
            core.miner.lock().await.note(&tr(
                en,
                format!("Neue Kernzahl gilt in {SETTLE_SECONDS} Sekunden (fasst weitere Änderungen zusammen)"),
                format!("New number of cores applies in {SETTLE_SECONDS} seconds (combines further changes)"),
            ));
        }
        assign_slots(&mut slot_keys, &parts, &primary);
        let shorts = core.short_names(&s, en);
        let short = |k: &str| shorts.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_else(|| "???".into());
        let make_plan = |d: &Device, key: &str, alias: String| {
            let address = core.address_of(&s, key).unwrap_or_else(|| d.payout_address.clone());
            // Eigene Kerne mit persönlichem Token: für das Konto bei qubic.li statt für die Adresse
            let token = core.token_for(key);
            let identity = match &token {
                Some(t) => format!("{address}|konto:{:x}", crate::qli_token::fingerprint(t)),
                None => address.clone(),
            };
            let name = match key {
                "self" => String::new(),
                split::DEV_KEY => (if en { "developer" } else { "Entwickler" }).to_string(),
                id => core.project_name(id).0,
            };
            Plan { name, address, token, identity, alias }
        };
        // Die Grafikkarte rechnet fest für einen gewählten Empfänger
        let gpu_key = s.gpu_recipient().filter(|k| *k == primary || core.address_of(&s, k).is_some()).unwrap_or_else(|| primary.clone());

        let mut cpus = core.cpu_miners.lock().await;
        let mut gpu = core.gpu_miner.lock().await;
        let m = manifest.as_ref().map(|(m, _)| m);
        for (i, miner) in cpus.iter_mut().enumerate() {
            let part = slot_keys[i].as_ref().and_then(|k| parts.iter().find(|(p, _)| p == k));
            let alias = |d: &Device| if i == 0 { d.alias.clone() } else { format!("{}-{}", d.alias, i + 1) };
            let plan = part.and_then(|(k, _)| device.as_ref().map(|d| make_plan(d, k, alias(d))));
            if let Some((k, _)) = part {
                miner.label = format!("CPU·{}", short(k));
            }
            // Wird ein Platz frei, obwohl die Kerne rechnen, hat sich die Aufteilung geändert
            let why = if threads > 0 { "status.split" } else { reason };
            drive(&core, miner, &mut cpu_lanes[i], part.is_some(), part.map_or(0, |p| p.1), why, m, manifest_error.as_ref(), plan.as_ref()).await;
        }
        gpu.label = format!("GPU·{}", short(&gpu_key));
        let gpu_plan = if gpu_on { device.as_ref().map(|d| make_plan(d, &gpu_key, d.alias.clone())) } else { None };
        drive(&core, &mut gpu, &mut gpu_lane, gpu_on, 0, gpu_reason, m, manifest_error.as_ref(), gpu_plan.as_ref()).await;

        let hub = &cpus[0];
        if let Some(e) = network_epoch {
            hub.with_tally(|t| t.switch(e));
        }
        let epoch = hub.tally().epoch;
        if let (Some(old), Some(new)) = (log_epoch, epoch) {
            if new > old {
                hub.new_log_for_epoch(old, new);
            }
        }
        log_epoch = epoch.or(log_epoch);

        // Rechenprozesse beobachten und Zustand je Miner sammeln
        let mut parts_status = Vec::new();
        let mut cpu_states = Vec::new();
        let mut cpu_long_idle = false;
        // Länge der Wartezeit; ohne Verteiler nur, wenn keinem wartenden Miner eine Verbindung bleibt
        let (mut cpu_waiting, mut cpu_no_gateway): (Option<u64>, Option<bool>) = (None, None);
        let (mut cpu_threads, mut cpu_rate, mut sols): (u32, Option<f64>, Option<[u32; 3]>) = (0, None, None);
        let add_sols = |sum: Option<[u32; 3]>, x: Option<[u32; 3]>| match (sum, x) {
            (a, None) => a,
            (None, b) => b,
            (Some(a), Some(b)) => Some([a[0] + b[0], a[1] + b[1], a[2] + b[2]]),
        };
        for (i, miner) in cpus.iter_mut().enumerate() {
            let run = miner.is_running();
            let pid = if run { miner.pid() } else { None };
            let workers = load.workers(&miner_dir, pid);
            for line in cpu_lanes[i].watch.update(pid, &workers, miner.rate(), Some(load.busy(&workers)), en) {
                miner.note(&line);
            }
            if let Some(line) = cpu_lanes[i].watch.update_link(link(&workers), en) {
                miner.note(&line);
            }
            if run {
                let rate = monitor::shown_cpu_rate(miner.rate(), cpu_lanes[i].watch.state);
                cpu_threads += miner.threads;
                cpu_rate = sum_opt(cpu_rate, rate);
                sols = add_sols(sols, miner.sols());
                cpu_states.push(cpu_lanes[i].watch.state);
                cpu_long_idle |= cpu_lanes[i].watch.long_idle();
                let waiting = cpu_lanes[i].watch.waiting_seconds();
                if waiting.is_some() {
                    cpu_waiting = cpu_waiting.max(waiting);
                    cpu_no_gateway = Some(cpu_no_gateway.unwrap_or(true) && cpu_lanes[i].watch.no_gateway);
                }
                parts_status.push(PartStatus {
                    target: slot_keys[i].clone().unwrap_or_default(),
                    gpu: false,
                    threads: miner.threads,
                    rate,
                    state: cpu_lanes[i].watch.state_name(),
                    waiting_seconds: waiting,
                });
            }
        }
        let gpu_run = gpu.is_running();
        let gpu_pid = if gpu_run { gpu.pid() } else { None };
        let gpu_workers = load.workers(&miner_dir, gpu_pid);
        for line in gpu_lane.watch.update(gpu_pid, &gpu_workers, gpu.rate(), None, en) {
            gpu.note(&line);
        }
        if let Some(line) = gpu_lane.watch.update_link(link(&gpu_workers), en) {
            gpu.note(&line);
        }
        let gpu_rate = if gpu_run { gpu.rate() } else { None };
        if gpu_run {
            sols = add_sols(sols, gpu.sols());
            parts_status.push(PartStatus { target: gpu_key.clone(), gpu: true, threads: 0, rate: gpu_rate, state: gpu_lane.watch.state_name(), waiting_seconds: gpu_lane.watch.waiting_seconds() });
        }
        let cpu_run = cpu_threads > 0;
        let any = cpu_run || gpu_run;
        cpu_was_running = cpu_run;
        // Rechenzeit ist nur, was wirklich gerechnet wurde; Warten auf Arbeit vom Pool zählt nicht
        let working = cpu_lanes.iter().chain(std::iter::once(&gpu_lane)).any(|l| l.watch.computing);
        if working {
            cpus[0].with_tally(|t| t.add_seconds(elapsed));
        }
        today.add(&now.format("%Y-%m-%d").to_string(), any, working, elapsed);
        match awake.set(s.keep_awake && any) {
            Ok(()) => awake_error_noted = false,
            // Nur einmal ins Protokoll, nicht alle 5 Sekunden
            Err(e) if !awake_error_noted => {
                cpus[0].note(&e);
                awake_error_noted = true;
            }
            Err(_) => {}
        }
        if tally_saved.elapsed() > Duration::from_secs(60) {
            cpus[0].tally().save(&core.dir);
            today.save(&core.dir);
            tally_saved = std::time::Instant::now();
        }
        let running_cpu = cpus.iter().find(|c| c.running_version.is_some());
        let miner_version = running_cpu
            .and_then(|c| c.running_version.clone())
            .or_else(|| gpu.running_version.clone())
            .or_else(|| cpus.iter().find_map(|c| c.version.clone()))
            .or_else(|| gpu.version.clone());
        let cpu_reason = work_reason(reason, &cpu_states, cpu_long_idle, cpu_no_gateway == Some(true));
        let status = Status {
            // Rechnet einer der Miner für die Kerne, wartet der Teil nicht
            waiting_seconds: cpu_waiting.filter(|_| cpu_reason != "status.running"),
            today: today.clone(),
            target: parts_status.first().map(|p| p.target.clone()),
            running: any,
            threads: cpu_threads,
            gpu: gpu_run,
            reason: cpu_reason,
            gpu_reason: s.gpu.then(|| work_reason(gpu_reason, &[gpu_lane.watch.state], gpu_lane.watch.long_idle(), gpu_lane.watch.no_gateway)),
            rate: sum_opt(cpu_rate, gpu_rate),
            cpu_rate,
            gpu_rate,
            sols,
            epoch_tally: cpus[0].tally(),
            miner_version,
            miner_target: manifest.as_ref().map(|(m, _)| m.version.clone()),
            miner_mandatory: manifest.as_ref().is_some_and(|(m, _)| m.mandatory),
            miner_updated: cpus.iter().find_map(|c| c.last_update.clone()).or_else(|| gpu.last_update.clone()),
            error: cpu_lanes
                .iter()
                .find_map(|l| l.shown_error())
                .or_else(|| gpu_lane.shown_error().map(|e| tr(en, format!("Grafikkarte: {e}"), format!("Graphics card: {e}")))),
            idle_seconds: idle,
            on_battery: battery,
            other_load: other,
            parts: parts_status,
            cpu_watts: power.cpu_watts(),
            gpu_watts: power.gpu_watts(gpu_run && has_nvidia),
        };
        drop(gpu);
        drop(cpus);
        *core.status.lock().unwrap() = status.clone();
        on_status(&status);
    }
}

/// Meldung für den Server: Leistung von Kernen und Grafikkarte zusammen in it/s (0, solange nichts rechnet oder noch
/// kein Messwert da ist) und ob ein Miner rechnet. So zählt der PC auf der Webseite schon vor dem ersten Messwert mit.
/// `projects`: alle gewählten Projekte (auch pausiert), je mit ihrem Anteil. Der Anteil für mich selbst und für den
/// Entwickler wird nicht aufgeschlüsselt.
fn rate_report(st: &Status, s: &Settings) -> Value {
    let round = |r: Option<f64>| (r.filter(|r| st.running && r.is_finite() && *r >= 0.0).unwrap_or(0.0) * 10.0).round() / 10.0;
    let working = |p: &PartStatus| st.running && p.state.as_deref() == Some("working");
    let projects: Vec<Value> = s
        .supported_projects()
        .iter()
        .map(|id| {
            let parts = || st.parts.iter().filter(|p| p.target == *id);
            let its = parts().filter_map(|p| p.rate).filter(|r| r.is_finite() && *r >= 0.0).sum();
            json!({ "id": id, "its": round(Some(its)), "computing": parts().any(working) })
        })
        .collect();
    json!({ "its": round(st.rate), "computing": st.parts.iter().any(working), "projects": projects })
}

/// Leistungs-Takt: meldet dem Qubic@home-Server jede Minute die aktuelle Leistung dieses Geräts und die unterstützten
/// Projekte, für die Summen auf der Webseite. Sonst wird nichts übertragen. Ältere Server kennen den Pfad nicht; Fehler bleiben ohne Folgen.
pub async fn rate_loop(core: std::sync::Arc<Core>) {
    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
        if core.device().is_some() {
            let settings = core.settings();
            let body = rate_report(&core.status.lock().unwrap(), &settings);
            let _ = core.signed("PUT", "/v1/me/rate", Some(&body)).await;
        }
    }
}

/// Auszahlungs-Takt: alle 10 Minuten Eingänge auf der eigenen Adresse erfassen.
/// `on_payout` bekommt die Menge eines neuen Eingangs.
pub async fn payout_loop(core: std::sync::Arc<Core>, on_payout: impl Fn(u128) + Send + 'static) {
    loop {
        let s = core.settings();
        // Eingänge auf der eigenen Adresse erfassen (auch wenn nur ein Teil der Zeit für mich gerechnet wird)
        if let Some(addr) = s.address.clone() {
            if let Ok((total, tick)) = core.api.incoming_amount(&s.rpc_url, &addr).await {
                let new = core.ledger.lock().unwrap().observe(&addr, total);
                if let Some(amount) = new {
                    let at = chrono::Utc::now().timestamp();
                    let price = core.api.get(&s.server_url, "/v1/price").await.ok().filter(|v| v["usd"].is_number());
                    let entry = Payout {
                        at,
                        amount,
                        tick,
                        usd_per_qubic: price.as_ref().and_then(|v| v["usd"].as_f64()),
                        eur_per_qubic: price.as_ref().and_then(|v| v["eur"].as_f64()),
                        price_source: price.as_ref().map(|v| format!("{}; {}", v["sources"]["usd"].as_str().unwrap_or("?"), v["sources"]["eur"].as_str().unwrap_or("?"))),
                        price_missing: price.is_none(),
                    };
                    core.ledger.lock().unwrap().entries.push(entry);
                    on_payout(amount);
                }
                let _ = core.ledger.lock().unwrap().save(&core.dir);
            }
            // Fehlende Kurse nachtragen (z. B. wenn der Server kurz nicht erreichbar war)
            let missing: Vec<(usize, i64)> = core.ledger.lock().unwrap().entries.iter().enumerate().filter(|(_, e)| e.price_missing).map(|(i, e)| (i, e.at)).collect();
            for (i, at) in missing {
                if let Ok(v) = core.api.get(&s.server_url, &format!("/v1/price/at?t={at}")).await {
                    if let Some(usd) = v["usd"].as_f64() {
                        let mut l = core.ledger.lock().unwrap();
                        let e = &mut l.entries[i];
                        e.usd_per_qubic = Some(usd);
                        e.eur_per_qubic = v["eur"].as_f64();
                        e.price_source = Some(format!("{} (nachgetragen)", v["sources"]["usd"].as_str().unwrap_or("?")));
                        e.price_missing = false;
                        let _ = l.save(&core.dir);
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(600)).await;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cpu_counts_as_computing_before_the_first_rate() {
        let w = [(10, "qli-worker-AVX2".to_string()), (11, "qli-worker-AVX2".to_string())];
        let mut ww = WorkWatch::default();
        // Erster Auftrag: 0 it/s, aber die CPU arbeitet
        for _ in 0..WORK_STATE_TICKS - 1 {
            ww.update(Some(1), &w, Some(0.0), Some(true), false);
            assert!(ww.computing, "zählt sofort als Rechenzeit");
        }
        let l = ww.update(Some(1), &w, Some(0.0), Some(true), false);
        assert!(l.len() == 1 && l[0].starts_with("Miner rechnet. Der erste Messwert"), "{l:?}");
        for _ in 0..IDLE_WARN_TICKS + 5 {
            assert!(ww.update(Some(1), &w, Some(0.0), Some(true), false).is_empty(), "kein Hinweis, solange gerechnet wird");
        }
        assert_eq!((ww.state_name().as_deref(), ww.waiting_seconds()), (Some("working"), None));
        // Kurze Lücke zwischen zwei Aufträgen: Anzeige bleibt, Rechenzeit zählt nicht
        for _ in 0..CPU_REST_TICKS - 1 {
            assert!(ww.update(Some(1), &w, Some(3.0), Some(false), false).is_empty());
            assert!(!ww.computing);
        }
        assert_eq!(ww.state_name().as_deref(), Some("working"));
        assert!(ww.update(Some(1), &w, Some(3.0), Some(true), false).is_empty());
        assert_eq!(ww.idle_ticks, 0);
        // Eine Minute Ruhe: wartet, auch wenn der Client den alten Messwert weiter meldet
        let mut l = Vec::new();
        for _ in 0..CPU_REST_TICKS {
            l = ww.update(Some(1), &w, Some(3.0), Some(false), false);
        }
        assert!(l[0].starts_with("Keine Arbeit vom Pool: 2 Rechenprozess(e)"), "{l:?}");
        assert_eq!((ww.state_name().as_deref(), ww.waiting_seconds()), (Some("waiting"), Some(60)));
        for _ in 0..WORK_STATE_TICKS {
            l = ww.update(Some(1), &w, Some(3.0), Some(true), true);
        }
        assert_eq!(l, vec!["Miner is computing: 3 it/s".to_string()]);
        // Miner angehalten: keine Rechenzeit mehr
        ww.update(None, &[], None, Some(false), false);
        assert!(!ww.computing);
    }

    #[test]
    fn work_watch_reports_only_changes() {
        let w = |pid: u32| (pid, "qli-worker-AVX2".to_string());
        let mut ww = WorkWatch::default();
        // Start: 0 it/s, noch kein Rechenprozess, das ist kein Fehler
        assert!(ww.update(Some(1), &[], Some(0.0), None, false).is_empty());
        let l = ww.update(Some(1), &[w(10)], Some(0.0), None, false);
        assert_eq!(l, vec!["Rechenprozess gestartet: qli-worker-AVX2 (PID 10)".to_string()]);
        assert!(ww.update(Some(1), &[w(10)], Some(0.0), None, false).is_empty());
        let l = ww.update(Some(1), &[w(10)], Some(0.0), None, false);
        assert!(l[0].starts_with("Keine Arbeit vom Pool: 1 Rechenprozess"), "{l:?}");
        assert_eq!(ww.state, Some(monitor::WorkState::WaitingForPool));
        // bleibt es so, kommt nichts weiter ins Protokoll
        assert!(ww.update(Some(1), &[w(10)], Some(0.0), None, false).is_empty());
        // Arbeit kommt (erst nach drei Messungen gültig)
        assert!(ww.update(Some(1), &[w(10)], Some(2611.0), None, false).is_empty());
        assert!(ww.update(Some(1), &[w(10)], Some(2611.0), None, false).is_empty());
        assert_eq!(ww.update(Some(1), &[w(10)], Some(2611.0), None, false), vec!["Pool schickt Arbeit: 2611 it/s, 1 Rechenprozess(e)".to_string()]);
        // Rechenprozess endet und wird vom Client neu gestartet
        let l = ww.update(Some(1), &[w(11)], Some(2611.0), None, false);
        assert_eq!(l.len(), 2);
        assert!(l[1].starts_with("Rechenprozess beendet: qli-worker-AVX2 (PID 10)"));
        // Miner angehalten: still zurücksetzen
        assert!(ww.update(None, &[], None, None, false).is_empty());
        assert_eq!(ww.state, None);
    }

    #[test]
    fn work_watch_warns_after_long_idle_across_restarts() {
        let w = |pid: u32| (pid, "qli-worker-AVX2".to_string());
        let warned = |l: &[String]| l.iter().any(|x| x.starts_with("Seit 30 Minuten keine Arbeit vom Pool"));
        let mut ww = WorkWatch::default();
        let mut hits = 0;
        // Erste Hälfte mit Client 1, dann Neustart durch die App (kurz angehalten), zweite Hälfte mit Client 2
        for _ in 0..IDLE_WARN_TICKS / 2 {
            hits += warned(&ww.update(Some(1), &[w(10)], Some(0.0), None, false)) as u32;
        }
        assert!(ww.update(None, &[], None, None, false).is_empty());
        for _ in 0..IDLE_WARN_TICKS / 2 - 5 {
            hits += warned(&ww.update(Some(2), &[w(20)], Some(0.0), None, false)) as u32;
        }
        assert_eq!(ww.idle_ticks, IDLE_WARN_TICKS - 5, "Messung ohne Client zählt nicht, Neustart setzt nicht zurück");
        assert!(!ww.long_idle());
        for _ in 0..10 {
            hits += warned(&ww.update(Some(2), &[w(20)], Some(0.0), None, false)) as u32;
        }
        assert_eq!(hits, 1, "Hinweis genau einmal");
        assert!(ww.long_idle());
        assert_eq!(ww.state_name().as_deref(), Some("waiting_long"));
        // Arbeit kommt: Zähler zurück, Anzeige wieder normal
        for _ in 0..WORK_STATE_TICKS {
            ww.update(Some(2), &[w(20)], Some(100.0), None, false);
        }
        assert_eq!(ww.idle_ticks, 0);
        assert_eq!(ww.state_name().as_deref(), Some("working"));
    }

    #[test]
    fn link_to_the_gateway_needs_confirmation() {
        let w = [(10, "qli-worker-AVX2".to_string())];
        let mut ww = WorkWatch::default();
        assert_eq!(ww.update_link(Some(false), false), None, "vor der ersten Messung ohne Folgen");
        for _ in 0..WORK_STATE_TICKS {
            ww.update(Some(1), &w, Some(0.0), None, false);
        }
        assert_eq!(ww.waiting_seconds(), Some(u64::from(WORK_STATE_TICKS) * TICK_SECONDS));
        for _ in 0..LINK_LOST_TICKS - 1 {
            assert_eq!(ww.update_link(Some(false), false), None);
        }
        assert!(ww.update_link(Some(false), false).unwrap().starts_with("Keine Verbindung zum Verteiler"));
        assert_eq!(ww.state_name().as_deref(), Some("no_gateway"));
        // Voller Verteiler: alle 30 Sekunden kurz verbunden und abgewiesen, das hebt den Zustand nicht auf
        for _ in 0..4 {
            assert_eq!(ww.update_link(Some(true), false), None);
            assert_eq!(ww.update_link(Some(false), false), None);
        }
        assert!(ww.no_gateway);
        assert_eq!(ww.update_link(Some(true), true), None);
        assert_eq!(ww.update_link(Some(true), true).as_deref(), Some("Connected to the qubic.li gateway again, waiting for tasks"));
        assert_eq!(ww.state_name().as_deref(), Some("waiting"));
        // Rechnet der Miner, spielt die Verbindung keine Rolle
        for _ in 0..WORK_STATE_TICKS {
            ww.update(Some(1), &w, Some(9.0), None, false);
        }
        for _ in 0..LINK_LOST_TICKS {
            assert_eq!(ww.update_link(Some(false), false), None);
        }
        assert_eq!((ww.no_gateway, ww.waiting_seconds()), (false, None));
    }

    #[test]
    fn core_changes_are_combined() {
        let p = |v: &[(&str, u32)]| v.iter().map(|(k, c)| (k.to_string(), *c)).collect::<Vec<_>>();
        let mut s = Settle::default();
        assert_eq!(s.update(p(&[("self", 5)]), false, 5), (p(&[("self", 5)]), false), "Start sofort");
        // 5 → 3 → 1 kurz nacheinander: die laufenden 5 bleiben, bis die letzte Änderung 20 Sekunden gilt
        assert_eq!(s.update(p(&[("self", 3)]), true, 5), (p(&[("self", 5)]), true));
        assert_eq!(s.update(p(&[("self", 3)]), true, 5), (p(&[("self", 5)]), false));
        assert_eq!(s.update(p(&[("self", 1)]), true, 5), (p(&[("self", 5)]), true));
        for _ in 0..3 {
            assert_eq!(s.update(p(&[("self", 1)]), true, 5).0, p(&[("self", 5)]));
        }
        assert_eq!(s.update(p(&[("self", 1)]), true, 5), (p(&[("self", 1)]), false));
        // Zurückgenommene Änderung: nichts passiert
        assert!(s.update(p(&[("self", 2)]), true, 5).1);
        assert_eq!(s.update(p(&[("self", 1)]), true, 5), (p(&[("self", 1)]), false));
        // Anderer oder weiterer Empfänger und Anhalten: sofort
        assert_eq!(s.update(p(&[("a", 1)]), true, 5).0, p(&[("a", 1)]));
        assert_eq!(s.update(p(&[("a", 1), ("b", 1)]), true, 5).0, p(&[("a", 1), ("b", 1)]));
        assert_eq!(s.update(vec![], true, 5).0, vec![]);
        // Kerne ruhen (z. B. pausiert): neue Kernzahl gilt sofort
        assert_eq!(s.update(p(&[("a", 4)]), false, 5), (p(&[("a", 4)]), false));
    }

    #[test]
    fn manifest_interval_shorter_around_epoch_change() {
        use chrono::TimeZone;
        let at = |s: &str| chrono::Utc.from_utc_datetime(&chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap());
        assert_eq!(super::manifest_interval(at("2026-11-18 07:59")), Duration::from_secs(3600)); // Mittwoch früh
        assert_eq!(super::manifest_interval(at("2026-11-18 10:08")), Duration::from_secs(600)); // vor dem Wechsel
        assert_eq!(super::manifest_interval(at("2026-11-18 11:50")), Duration::from_secs(120)); // um den Wechsel
        assert_eq!(super::manifest_interval(at("2026-11-18 12:59")), Duration::from_secs(120));
        assert_eq!(super::manifest_interval(at("2026-11-18 13:00")), Duration::from_secs(600));
        assert_eq!(super::manifest_interval(at("2026-11-18 23:59")), Duration::from_secs(600));
        assert_eq!(super::manifest_interval(at("2026-11-19 10:00")), Duration::from_secs(3600)); // Donnerstag
    }

    use super::*;

    #[test]
    fn pause_buttons_and_main_switch() {
        let dir = std::env::temp_dir().join(format!("ah-pause-{}", rand::random::<u32>()));
        let core = Core::load(dir.clone(), Settings::default);
        let s = core.set_paused("gpu", true).unwrap();
        assert!(s.gpu_paused && !s.cpu_paused && s.enabled);
        assert!(core.set_paused("x", true).is_err());
        // Hauptschalter aus, dann „Weiter“ nur für die Kerne: Kerne rechnen, Grafikkarte bleibt pausiert
        core.set_enabled(false).unwrap();
        let s = core.set_paused("cpu", false).unwrap();
        assert!(s.enabled && !s.cpu_paused && s.gpu_paused);
        // Hauptschalter ein hebt alle Pausen auf
        core.set_paused("cpu", true).unwrap();
        core.set_enabled(true).unwrap();
        let s = core.settings();
        assert!(!s.cpu_paused && !s.gpu_paused);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recipients_keep_their_miner() {
        let mut slots: Vec<Option<String>> = vec![None; 4];
        let p = |v: &[(&str, u32)]| v.iter().map(|(k, c)| (k.to_string(), *c)).collect::<Vec<_>>();
        assign_slots(&mut slots, &p(&[("self", 7), ("a", 2), ("developer", 1)]), "self");
        assert_eq!(slots, vec![Some("self".into()), Some("a".into()), Some("developer".into()), None]);
        // Projekt b kommt dazu: die anderen behalten ihren Platz (kein Neustart)
        assign_slots(&mut slots, &p(&[("self", 5), ("a", 2), ("b", 2), ("developer", 1)]), "self");
        assert_eq!(slots, vec![Some("self".into()), Some("a".into()), Some("developer".into()), Some("b".into())]);
        // a fällt weg: Platz wird frei, b und der Entwickler bleiben
        assign_slots(&mut slots, &p(&[("self", 7), ("b", 2), ("developer", 1)]), "self");
        assert_eq!(slots, vec![Some("self".into()), None, Some("developer".into()), Some("b".into())]);
        // Kerne ruhen: alle Plätze frei
        assign_slots(&mut slots, &[], "self");
        assert!(slots.iter().all(Option::is_none));
    }

    #[test]
    fn support_dev_checkbox_maps_to_cores() {
        let mut s = Settings { threads: 8, ..Default::default() };
        set_support_dev(&mut s, true);
        assert_eq!((s.dev_cores, s.dev_manual), (1, false));
        set_support_dev(&mut s, false);
        assert_eq!((s.dev_cores, s.dev_manual), (0, true));
        let mut small = Settings { threads: 4, ..Default::default() };
        set_support_dev(&mut small, true);
        assert_eq!(small.dev_cores, 0, "unter 6 Kernen ab Werk keiner");
        assert!(small.dev_ask);
    }

    #[test]
    fn work_reason_over_several_miners() {
        use monitor::WorkState::*;
        assert_eq!(work_reason("status.running", &[Some(WaitingForPool), Some(Working)], true, true), "status.running");
        assert_eq!(work_reason("status.running", &[Some(WaitingForPool), None], false, false), "status.waiting_pool");
        assert_eq!(work_reason("status.running", &[Some(WaitingForPool), None], true, false), "status.waiting_pool_long");
        assert_eq!(work_reason("status.running", &[Some(WaitingForPool)], true, true), "status.no_gateway");
        assert_eq!(work_reason("status.high_load", &[], true, true), "status.high_load");
    }

    #[test]
    fn rates_add_up() {
        assert_eq!(sum_opt(None, None), None);
        assert_eq!(sum_opt(Some(10.0), None), Some(10.0));
        assert_eq!(sum_opt(Some(10.0), Some(5.0)), Some(15.0));
    }

    #[test]
    fn rate_report_is_zero_unless_computing() {
        let s = Settings::default();
        let rate_report = |st: &Status| super::rate_report(st, &s);
        let st = |running, rate| Status { running, rate, ..Default::default() };
        assert_eq!(rate_report(&st(true, Some(21.46)))["its"], 21.5);
        assert_eq!(rate_report(&st(true, None))["its"], 0.0);
        assert_eq!(rate_report(&st(false, Some(21.0)))["its"], 0.0, "angehalten");
        assert_eq!(rate_report(&st(true, Some(f64::NAN)))["its"], 0.0);
        // Rechnet: nach dem Zustand der Miner, auch ohne Messwert
        let with = |running, rate, states: &[&str]| Status {
            parts: states.iter().map(|s| PartStatus { state: Some(s.to_string()), ..Default::default() }).collect(),
            ..st(running, rate)
        };
        assert_eq!(rate_report(&with(true, None, &["waiting", "working"])), json!({ "its": 0.0, "computing": true, "projects": [] }));
        assert_eq!(rate_report(&with(true, Some(3.0), &["waiting"])), json!({ "its": 3.0, "computing": false, "projects": [] }), "alter Messwert, CPU ruht");
        assert_eq!(rate_report(&with(false, None, &["working"]))["computing"], false);
        assert_eq!(rate_report(&st(true, None))["computing"], false, "gerade gestartet");
    }

    #[test]
    fn rate_report_lists_every_supported_project() {
        let part = |target: &str, gpu, rate, state: &str| PartStatus { target: target.into(), gpu, rate, state: Some(state.into()), ..Default::default() };
        let share = |target: &str| split::CoreShare { target: target.into(), cores: 1 };
        let mut s = Settings { mode: Mode::SelfPayout, address: Some("A".repeat(60)), alloc: vec![share("p1"), share("p2")], ..Default::default() };
        let mut st = Status {
            running: true,
            rate: Some(60.0),
            parts: vec![part("self", false, Some(20.0), "working"), part("p1", false, Some(10.04), "working"), part("p2", false, None, "waiting"), part("developer", false, Some(5.0), "working"), part("p1", true, Some(25.0), "waiting")],
            ..Default::default()
        };
        // Kerne und Grafikkarte zusammen; ich selbst und der Entwickler stehen nicht einzeln darin
        assert_eq!(
            rate_report(&st, &s)["projects"],
            json!([{ "id": "p1", "its": 35.0, "computing": true }, { "id": "p2", "its": 0.0, "computing": false }])
        );
        // Angehalten: die Projekte bleiben gewählt, leisten aber nichts
        st.running = false;
        assert_eq!(rate_report(&st, &s)["projects"][0], json!({ "id": "p1", "its": 0.0, "computing": false }));
        // Grafikkarte nur, wenn sie eingeschaltet ist; keins doppelt
        s.alloc.pop();
        s.gpu_target = Some("p3".into());
        assert_eq!(s.supported_projects(), ["p1"]);
        s.gpu = true;
        assert_eq!(s.supported_projects(), ["p1", "p3"]);
        s.gpu_target = Some("p1".into());
        assert_eq!(s.supported_projects(), ["p1"]);
        // Für ein Projekt und zum Teil für mich
        let s = Settings { mode: Mode::Project, project_id: Some("p1".into()), address: Some("A".repeat(60)), alloc: vec![share("self")], ..Default::default() };
        assert_eq!(s.supported_projects(), ["p1"]);
    }

    #[test]
    fn changes_from_the_console_are_picked_up() {
        let dir = std::env::temp_dir().join(format!("ah-engine-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let core = Core::load(dir.clone(), Settings::server_profile);
        core.store_settings(core.settings()).unwrap();
        assert!(core.settings().enabled && core.device().is_none());
        // Zweiter Prozess (Konsole) schreibt Einstellungen und Anmeldung
        std::thread::sleep(Duration::from_millis(20));
        let mut s = Settings::load(&dir);
        s.enabled = false;
        s.save(&dir).unwrap();
        let d = Device { device_id: "d1".into(), alias: "a".into(), payout_address: "B".repeat(60), is_owner: true };
        std::fs::write(dir.join("device.json"), serde_json::to_vec(&d).unwrap()).unwrap();
        // Ältere Dateisysteme speichern die Zeit grob: notfalls Zeitstempel künstlich verschieben
        if mtime(&dir) == *core.settings_mtime.lock().unwrap() {
            *core.settings_mtime.lock().unwrap() = None;
        }
        core.reload_settings_if_changed();
        assert!(!core.settings().enabled);
        assert_eq!(core.device().map(|d| d.device_id), Some("d1".into()));
    }
}
