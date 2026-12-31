//! Einstellungen der App. Gespeichert als JSON im Datenordner der App.
//! Sinnvolle Voreinstellungen: Wer nichts ändert, rechnet nur im Leerlauf mit der Hälfte der Kerne.

use crate::split::{self, from_legacy, legacy_shares, valid_alloc, CoreShare, Share};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Für mich: Auszahlung an die eigene Qubic-Adresse
    #[serde(rename = "self")]
    SelfPayout,
    /// Für ein Projekt aus der signierten Liste
    Project,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum When {
    /// Nur, wenn der PC nicht benutzt wird
    Idle,
    /// Immer
    Always,
    /// Nach Zeitplan
    Schedule,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub onboarded: bool,
    /// Hauptschalter: aus = nichts rechnet (Symbol neben der Uhr, Konsole `stop`, „Meine Rechner“)
    pub enabled: bool,
    /// Kerne pausiert (Knopf auf der Startseite); die Grafikkarte rechnet davon unabhängig weiter
    pub cpu_paused: bool,
    /// Grafikkarte pausiert (Knopf auf der Startseite); die Kerne rechnen davon unabhängig weiter
    pub gpu_paused: bool,
    pub language: String,
    pub country: String,
    pub server_url: String,
    pub rpc_url: String,
    pub mode: Mode,
    pub address: Option<String>,
    pub project_id: Option<String>,
    /// Weitere Empfänger mit fester Kernzahl (höchstens 2). Der beim Einrichten gewählte Empfänger bekommt die
    /// übrigen Kerne. Siehe `split.rs`.
    pub alloc: Vec<CoreShare>,
    /// Kerne für den Entwickler (0 = keiner). Ab 6 freigegebenen Kernen ab Werk 1.
    pub dev_cores: u32,
    /// Der Nutzer hat die Kerne des Entwicklers selbst eingestellt (auch 0 = bewusst aus): Dann ändert die App sie
    /// nie von sich aus und fragt auch nicht nach.
    pub dev_manual: bool,
    /// Der Entwickler-Kern fiel automatisch weg (unter 6 freigegebene Kerne): Gibt der Nutzer wieder 6 oder mehr
    /// frei, fragt die App, ob der Entwickler wieder 1 Kern bekommen soll.
    pub dev_ask: bool,
    /// Für wen die Grafikkarte rechnet ("self" oder Projekt-ID; None = der beim Einrichten gewählte Empfänger)
    pub gpu_target: Option<String>,
    /// Veraltet (bis 0.1.x): Aufteilung in Prozent der Rechenzeit. Wird beim Laden in `alloc` übernommen und für
    /// ältere App-Versionen auf anderen Rechnern weiter mitgeschrieben.
    pub shares: Vec<Share>,
    /// Veraltet (bis 0.1.x): Entwickler unterstützen ja/nein. Heute `dev_cores`; wird für ältere Versionen
    /// mitgeschrieben (an = mindestens ein Entwickler-Kern).
    pub support_dev: bool,
    /// Veraltet: früherer Haken „Auf alle meine Server übertragen“. Heute wählt man das je Rechner unter „Meine Rechner“
    /// (`follow_pc` in `servers.json`); die App liest den Wert nur noch einmal, um ältere Listen zu übernehmen.
    pub sync_servers: bool,
    pub threads: u32,
    /// Veraltet: frühere „Zwei Stufen“ (wenige Kerne, solange jemand am PC arbeitet). Wird nicht mehr ausgewertet und
    /// beim Laden auf `false` gesetzt; bleibt im Dateiformat, damit ältere App-Versionen (z. B. auf einem Rechner bei
    /// „Meine Rechner“) die Datei weiter lesen.
    pub two_stage: bool,
    /// Veraltet, siehe `two_stage`
    pub threads_in_use: u32,
    pub when: When,
    /// Minuten ohne Maus/Tastatur, bis der PC als frei gilt (alle Kerne bzw. Start im Modus „Leerlauf“).
    /// Lang gewählt, weil jeder Wechsel der Kernzahl den qli-Client neu startet und Anlaufzeit kostet.
    pub idle_minutes: u32,
    pub schedule_from: String,
    pub schedule_to: String,
    pub pause_on_battery: bool,
    pub pause_on_load: bool,
    pub load_threshold: u32,
    /// Energiesparmodus verhindern, solange der Miner rechnet (Windows zählt CPU-Last nicht als Aktivität)
    pub keep_awake: bool,
    /// Grafikkarte mitrechnen lassen (qli: Nvidia über CUDA, AMD je nach Epoche). Ab Werk aus: Eine GPU unter Volllast
    /// braucht viel Strom, wird warm und laut.
    pub gpu: bool,
    /// Grafikkarte nur, wenn der PC frei ist (`idle_minutes` ohne Eingabe), damit Spiele und Videos nicht ruckeln.
    /// Gilt nur zusammen mit `gpu`; auf Servern ohne Bildschirm aus (dort gibt es keinen Leerlauf).
    pub gpu_idle_only: bool,
    /// Grafikkarte ruhen lassen, solange ein Programm im Vollbild läuft (Spiel, Video). Erkennt auch Spiele mit
    /// Controller, die für „ohne Eingabe“ nicht zählen. Auf Servern aus.
    pub gpu_pause_fullscreen: bool,
    /// Wartezeit in Minuten, bevor die Grafikkarte (wieder) anfängt: so lange ohne Eingabe (mit `gpu_idle_only`)
    /// bzw. ohne Vollbild-Programm (mit `gpu_pause_fullscreen`). Verhindert häufiges Ein- und Ausschalten.
    pub gpu_wait_minutes: u32,
    pub autostart: bool,
    /// Beim automatischen Start mit dem Computer das Fenster gleich zeigen (sonst nur das Symbol neben der Uhr).
    /// Ab Werk an. Nur für die Computer-App; der Server-Dienst hat kein Fenster.
    pub show_on_autostart: bool,
    /// Stand des Dateiformats; fehlt das Feld (ältere Datei), ist es 0. Siehe `migrate`.
    #[serde(default)]
    pub settings_version: u32,
}

/// Aktueller Stand von `settings_version`
const SETTINGS_VERSION: u32 = 4;
/// Frühere Voreinstellung für `idle_minutes` (bis Version 1)
const OLD_IDLE_MINUTES: u32 = 3;

/// Öffentlicher Server. Beim Bauen mit `AH_SERVER_URL` überschreibbar (z. B. `http://localhost:8080` zum Entwickeln);
/// eine leere Variable gilt als nicht gesetzt.
pub const DEFAULT_SERVER_URL: &str = "https://qubic-at-home.qubic.tools";

fn default_server_url() -> String {
    match option_env!("AH_SERVER_URL") {
        Some(u) if !u.trim().is_empty() => u.trim().to_string(),
        _ => DEFAULT_SERVER_URL.to_string(),
    }
}

impl Default for Settings {
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(2);
        Settings {
            onboarded: false,
            enabled: true,
            cpu_paused: false,
            gpu_paused: false,
            language: "de".into(),
            country: "DE".into(),
            server_url: default_server_url(),
            rpc_url: "https://rpc.qubic.org".into(),
            mode: Mode::SelfPayout,
            address: None,
            project_id: None,
            alloc: Vec::new(),
            // Ab 6 freigegebenen Kernen 1 Kern für den Entwickler (gesetzt in `sanitize`/`dev_rule`)
            dev_cores: if (cores / 2).max(1) >= split::DEV_AUTO_MIN_THREADS { 1 } else { 0 },
            dev_manual: false,
            dev_ask: (cores / 2).max(1) < split::DEV_AUTO_MIN_THREADS,
            gpu_target: None,
            shares: Vec::new(),
            support_dev: true,
            sync_servers: false,
            threads: (cores / 2).max(1),
            two_stage: false,
            threads_in_use: 2.min(cores),
            // Ab Werk „Immer“ mit der eingestellten Kernzahl; „Nur, wenn ich den PC nicht benutze“ wählt man selbst
            when: When::Always,
            idle_minutes: 30,
            schedule_from: "22:00".into(),
            schedule_to: "07:00".into(),
            // Ab Werk aus: Die Kernzahl begrenzt die Last bereits; wer pausieren will, setzt den Haken selbst
            pause_on_battery: false,
            pause_on_load: false,
            load_threshold: 85,
            keep_awake: true,
            gpu: false,
            gpu_idle_only: true,
            gpu_pause_fullscreen: true,
            gpu_wait_minutes: 10,
            autostart: true,
            show_on_autostart: true,
            settings_version: SETTINGS_VERSION,
        }
    }
}

impl Settings {
    /// Voreinstellungen für einen Server ohne Bildschirm (Profil „Dauerbetrieb“): immer rechnen,
    /// alle Kerne außer einem, keine Leerlauf-, Akku- oder Lasterkennung.
    pub fn server_profile() -> Settings {
        let cores = std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(2);
        let threads = cores.saturating_sub(1).max(1);
        Settings {
            threads,
            dev_cores: if threads >= split::DEV_AUTO_MIN_THREADS { 1 } else { 0 },
            dev_ask: threads < split::DEV_AUTO_MIN_THREADS,
            two_stage: false,
            when: When::Always,
            pause_on_battery: false,
            pause_on_load: false,
            gpu_idle_only: false,
            gpu_pause_fullscreen: false,
            autostart: true,
            ..Default::default()
        }
    }

    pub fn load(dir: &Path) -> Settings {
        Self::load_or(dir, Settings::default)
    }

    /// Lädt die Einstellungen; fehlt die Datei, gelten die übergebenen Voreinstellungen.
    pub fn load_or(dir: &Path, default: impl FnOnce() -> Settings) -> Settings {
        std::fs::read_to_string(dir.join("settings.json"))
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .map(Settings::migrate)
            .unwrap_or_else(default)
    }

    /// Hebt Einstellungen älterer Versionen auf den aktuellen Stand. Eigene Werte bleiben erhalten.
    pub fn migrate(mut self) -> Settings {
        if self.settings_version < 2 && self.idle_minutes == OLD_IDLE_MINUTES {
            // Nach 3 Minuten wechselte die Kernzahl zu oft; wer den Wert nie geändert hat, bekommt die neue Voreinstellung
            self.idle_minutes = Settings::default().idle_minutes;
        }
        // „Zwei Stufen“ gibt es nicht mehr (Version 3): der Kern-Regler gilt immer, sobald gerechnet wird
        self.two_stage = false;
        if self.settings_version < 4 {
            // Version 4: Kerne statt Prozent der Rechenzeit, Entwickler-Kern statt einer von 24 Stunden
            if self.support_dev {
                self.dev_manual = false;
                self.dev_cores = if self.threads >= split::DEV_AUTO_MIN_THREADS { 1 } else { 0 };
                self.dev_ask = self.threads < split::DEV_AUTO_MIN_THREADS;
            } else {
                // Wer den Entwickler-Anteil abgeschaltet hatte, wollte das so
                self.dev_cores = 0;
                self.dev_manual = true;
                self.dev_ask = false;
            }
            self.alloc = from_legacy(&self.shares, self.primary().as_deref(), self.threads, self.dev_cores);
        }
        self.settings_version = SETTINGS_VERSION;
        self
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let tmp = dir.join("settings.json.tmp");
        // Gespeichert wird immer im aktuellen Stand: Was jetzt drinsteht, hat jemand so gewollt
        let current = Settings { settings_version: SETTINGS_VERSION, ..self.clone() };
        std::fs::write(&tmp, serde_json::to_vec_pretty(&current)?)?;
        std::fs::rename(tmp, dir.join("settings.json"))
    }

    /// Prüft und begrenzt Werte, damit kaputte Eingaben nichts anrichten.
    pub fn sanitize(&mut self) {
        self.sanitize_for(std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(2));
    }

    /// Wie `sanitize`, für einen Rechner mit `cores` Kernen (Tests laufen auf Rechnern mit verschiedener Kernzahl).
    fn sanitize_for(&mut self, cores: u32) {
        self.threads = self.threads.clamp(1, cores);
        self.threads_in_use = self.threads_in_use.clamp(1, self.threads);
        self.idle_minutes = self.idle_minutes.clamp(1, 120);
        self.gpu_wait_minutes = self.gpu_wait_minutes.clamp(1, 120);
        self.load_threshold = self.load_threshold.clamp(30, 100);
        if !matches!(self.language.as_str(), "de" | "en") {
            self.language = "en".into();
        }
        self.country = self.country.to_uppercase().chars().filter(|c| c.is_ascii_alphabetic()).take(2).collect();
        if let Some(a) = &self.address {
            if !is_qubic_id(a) {
                self.address = None;
            }
        }
        let primary = self.primary();
        if !valid_alloc(&self.alloc, primary.as_deref(), self.address.is_some()) {
            self.alloc.clear();
        }
        self.dev_rule();
        split::fit_alloc(&mut self.alloc, self.dev_cores, self.threads);
        if let Some(g) = &self.gpu_target {
            if Some(g) == primary.as_ref() || !self.alloc.iter().any(|a| &a.target == g) {
                self.gpu_target = None;
            }
        }
        // Für ältere App-Versionen auf anderen Rechnern (lesen nur Prozent und den Haken)
        self.shares = primary.as_deref().map(|p| legacy_shares(p, &self.alloc, self.threads, self.dev_cores)).unwrap_or_default();
        self.support_dev = self.dev_cores > 0;
    }

    /// Regel für den Entwickler-Kern: Unter 6 freigegebenen Kernen fällt ein automatisch gesetzter Kern weg, und die
    /// App merkt sich, beim nächsten Mal mit 6 oder mehr nachzufragen. Selbst eingestellte Werte bleiben immer.
    /// Mehr Kerne als freigegeben bekommt der Entwickler nie.
    pub fn dev_rule(&mut self) {
        if !self.dev_manual && self.threads < split::DEV_AUTO_MIN_THREADS {
            self.dev_cores = 0;
            self.dev_ask = true;
        }
        if self.dev_manual {
            self.dev_ask = false;
        }
        self.dev_cores = self.dev_cores.min(self.threads);
    }

    /// Soll die App fragen, ob der Entwickler wieder 1 Kern bekommt? (6 oder mehr Kerne frei, Kern fiel automatisch weg)
    pub fn dev_question(&self) -> bool {
        self.dev_ask && !self.dev_manual && self.dev_cores == 0 && self.threads >= split::DEV_AUTO_MIN_THREADS
    }

    /// Für wen die Grafikkarte rechnet
    pub fn gpu_recipient(&self) -> Option<String> {
        self.gpu_target.clone().or_else(|| self.primary())
    }

    /// Alle Projekte, denen dieser PC Kerne oder die (eingeschaltete) Grafikkarte gibt, ohne mich selbst und den
    /// Entwickler. Der gewählte Empfänger steht vorn, keins ist doppelt.
    pub fn supported_projects(&self) -> Vec<String> {
        let gpu = if self.gpu { self.gpu_recipient() } else { None };
        let mut out: Vec<String> = Vec::new();
        for id in self.primary().into_iter().chain(self.alloc.iter().map(|a| a.target.clone())).chain(gpu) {
            if id != "self" && id != split::DEV_KEY && !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }

    /// Der beim Einrichten gewählte Empfänger ("self" oder Projekt-ID)
    pub fn primary(&self) -> Option<String> {
        match self.mode {
            Mode::SelfPayout => self.address.as_ref().map(|_| "self".to_string()),
            Mode::Project => self.project_id.clone(),
        }
    }
}

/// Weitere Empfänger, sortiert, damit die Reihenfolge beim Vergleich keine Rolle spielt. Dazu, für wen die
/// Grafikkarte rechnet.
fn effective_alloc(s: &Settings) -> (Vec<CoreShare>, Option<String>) {
    let mut v = s.alloc.clone();
    v.sort_by(|a, b| a.target.cmp(&b.target));
    (v, s.gpu_recipient())
}

fn uses_own_address(s: &Settings) -> bool {
    s.mode == Mode::SelfPayout || s.alloc.iter().any(|x| x.target == "self")
}

/// Worin ein Server bei „Für wen“ von diesem PC abweicht. Mögliche Einträge:
/// `not_setup` (Server nicht eingerichtet), `recipient` (anderer Empfänger oder andere eigene Adresse),
/// `split` (andere Kerne für weitere Empfänger oder andere Grafikkarte), `developer` (andere Kerne für den Entwickler), `server` (anderer Qubic@home-Server).
/// Ist dieser PC selbst nicht eingerichtet, gibt es nichts zu vergleichen.
pub fn recipient_diff(local: &Settings, remote: &Settings) -> Vec<&'static str> {
    if !local.onboarded {
        return Vec::new();
    }
    if !remote.onboarded {
        return vec!["not_setup"];
    }
    let mut d = Vec::new();
    if local.mode != remote.mode || local.primary() != remote.primary() || (uses_own_address(local) && local.address != remote.address) {
        d.push("recipient");
    }
    if effective_alloc(local) != effective_alloc(remote) {
        d.push("split");
    }
    if local.dev_cores != remote.dev_cores {
        d.push("developer");
    }
    if local.server_url.trim_end_matches('/') != remote.server_url.trim_end_matches('/') {
        d.push("server");
    }
    d
}

/// Muss der Server beim Qubic@home-Server neu angemeldet werden, damit er wie dieser PC rechnet?
/// Eine Neuanmeldung gibt ihm einen neuen Geräteschlüssel; sie passiert deshalb nur, wenn es nicht anders geht.
/// Aufteilung und Entwickler-Anteil lassen sich ohne Neuanmeldung ändern, eine fehlende eigene Adresse auch.
pub fn needs_registration(local: &Settings, remote: &Settings) -> bool {
    !remote.onboarded
        || local.mode != remote.mode
        || local.primary() != remote.primary()
        || local.server_url.trim_end_matches('/') != remote.server_url.trim_end_matches('/')
        || (local.address.is_some() && remote.address.is_some() && local.address != remote.address)
}

pub fn is_qubic_id(s: &str) -> bool {
    s.len() == 60 && s.bytes().all(|b| b.is_ascii_uppercase())
}

/// Ein Seed besteht aus 55 Kleinbuchstaben. So etwas nehmen wir nie an.
pub fn looks_like_seed(s: &str) -> bool {
    let t = s.trim();
    t.len() == 55 && t.bytes().all(|b| b.is_ascii_lowercase())
}

/// Datenordner. `AH_DATA_DIR` hat Vorrang (so nutzt der Server-Dienst `/var/lib/qubic-at-home`).
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("AH_DATA_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("Qubic@home")
}

/// "HH:MM" -> Minuten seit Mitternacht
pub fn parse_hhmm(s: &str) -> Option<u32> {
    let (h, m) = s.split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// Liegt `now` im Zeitfenster? Fenster über Mitternacht (22:00–07:00) werden unterstützt.
pub fn in_window(now: u32, from: u32, to: u32) -> bool {
    if from <= to {
        now >= from && now < to
    } else {
        now >= from || now < to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_and_ids() {
        assert!(is_qubic_id(&"A".repeat(60)));
        assert!(!is_qubic_id(&"a".repeat(60)));
        assert!(looks_like_seed(&"a".repeat(55)));
        assert!(!looks_like_seed(&"A".repeat(60)));
    }

    #[test]
    fn schedule_window() {
        let (f, t) = (parse_hhmm("22:00").unwrap(), parse_hhmm("07:00").unwrap());
        assert!(in_window(23 * 60, f, t));
        assert!(in_window(60, f, t));
        assert!(!in_window(12 * 60, f, t));
        assert!(in_window(10 * 60, 9 * 60, 17 * 60));
        assert!(parse_hhmm("25:00").is_none());
    }

    #[test]
    fn keep_awake_is_on_for_older_settings_files() {
        // settings.json aus älteren Versionen kennt das Feld nicht: Standard „an“
        let s: Settings = serde_json::from_str(r#"{"onboarded": true, "threads": 2}"#).unwrap();
        assert!(s.keep_awake);
        assert!(Settings::server_profile().keep_awake);
    }

    #[test]
    fn gpu_is_off_unless_chosen() {
        // Ältere settings.json kennen die Felder nicht: Grafikkarte aus, und wenn an, dann nur im Leerlauf
        let s: Settings = serde_json::from_str(r#"{"onboarded": true}"#).unwrap();
        assert!(!s.gpu && s.gpu_idle_only && s.gpu_pause_fullscreen && !s.gpu_paused && !s.cpu_paused);
        assert_eq!(s.gpu_wait_minutes, 10);
        let srv = Settings::server_profile();
        assert!(!srv.gpu && !srv.gpu_idle_only && !srv.gpu_pause_fullscreen, "Server: kein Leerlauf, kein Bildschirm");
    }

    #[test]
    fn old_idle_default_becomes_30_minutes_but_own_values_stay() {
        let dir = std::env::temp_dir().join(format!("ah-set-{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        let load = |json: &str| {
            std::fs::write(dir.join("settings.json"), json).unwrap();
            Settings::load(&dir)
        };
        assert_eq!(Settings::default().idle_minutes, 30);
        assert_eq!(load(r#"{"onboarded": true, "idle_minutes": 3}"#).idle_minutes, 30, "alte Voreinstellung");
        assert_eq!(load(r#"{"onboarded": true, "idle_minutes": 10}"#).idle_minutes, 10, "eigener Wert bleibt");
        // Nach dem Speichern gilt der Wert als gewollt, auch 3 Minuten
        let s = Settings { idle_minutes: 3, ..Settings::default() };
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).idle_minutes, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn new_defaults_always_without_pauses_and_two_stage_is_gone() {
        let s = Settings::default();
        assert_eq!(s.when, When::Always);
        assert!(!s.pause_on_battery && !s.pause_on_load && !s.two_stage);
        assert_eq!(s.idle_minutes, 30);
        let dir = std::env::temp_dir().join(format!("ah-set-{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.json"), r#"{"onboarded": true, "two_stage": true, "when": "idle", "pause_on_battery": true}"#).unwrap();
        let old = Settings::load(&dir);
        assert!(!old.two_stage, "alte zweite Stufe fällt weg");
        assert_eq!(old.when, When::Idle, "eigene Wahl bleibt");
        assert!(old.pause_on_battery, "eigener Haken bleibt");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn server_profile_always_runs() {
        let s = Settings::server_profile();
        assert_eq!(s.when, When::Always);
        assert!(!s.two_stage && !s.pause_on_battery && !s.pause_on_load);
        assert!(s.threads >= 1);
    }

    #[test]
    fn older_file_shows_window_on_autostart() {
        // Ältere Dateien kennen das Feld nicht: dann gilt die Voreinstellung (Fenster zeigen)
        let s: Settings = serde_json::from_str(r#"{"autostart": true}"#).unwrap();
        assert!(s.show_on_autostart);
        let off: Settings = serde_json::from_str(r#"{"show_on_autostart": false}"#).unwrap();
        assert!(!off.show_on_autostart);
    }

    fn onboarded(mode: Mode, address: Option<&str>, project: Option<&str>) -> Settings {
        Settings {
            onboarded: true,
            mode,
            address: address.map(str::to_string),
            project_id: project.map(str::to_string),
            server_url: "https://example.org".into(),
            ..Default::default()
        }
    }

    fn cs(t: &str, c: u32) -> CoreShare {
        CoreShare { target: t.into(), cores: c }
    }

    #[test]
    fn same_recipients_do_not_differ() {
        let a = "A".repeat(60);
        let mut pc = onboarded(Mode::SelfPayout, Some(&a), None);
        let mut srv = pc.clone();
        srv.server_url = "https://example.org/".into();
        srv.threads = 99; // Kerne und Zeitplan gehören nicht zu „Für wen“
        assert!(recipient_diff(&pc, &srv).is_empty());
        // Reihenfolge der weiteren Empfänger egal; Grafikkarte ohne Wahl = gewählter Empfänger
        pc.alloc = vec![cs("p1", 2), cs("p2", 1)];
        srv.alloc = vec![cs("p2", 1), cs("p1", 2)];
        srv.gpu_target = Some("self".into());
        assert!(recipient_diff(&pc, &srv).is_empty());
        assert!(!needs_registration(&pc, &srv));
    }

    #[test]
    fn differences_are_named() {
        let a = "A".repeat(60);
        let pc = onboarded(Mode::SelfPayout, Some(&a), None);
        assert_eq!(recipient_diff(&pc, &Settings::default()), vec!["not_setup"]);
        assert!(recipient_diff(&Settings::default(), &Settings::default()).is_empty(), "PC nicht eingerichtet: kein Vergleich");

        let mut srv = onboarded(Mode::Project, None, Some("p1"));
        srv.dev_cores = pc.dev_cores + 1;
        assert_eq!(recipient_diff(&pc, &srv), vec!["recipient", "split", "developer"]);
        assert!(needs_registration(&pc, &srv));

        let mut srv = pc.clone();
        srv.alloc = vec![cs("p1", 2)];
        assert_eq!(recipient_diff(&pc, &srv), vec!["split"]);
        assert!(!needs_registration(&pc, &srv), "nur Aufteilung: keine Neuanmeldung");

        let mut srv = pc.clone();
        srv.alloc = vec![cs("p1", 2)];
        let mut pc2 = pc.clone();
        pc2.alloc = vec![cs("p1", 2)];
        pc2.gpu_target = Some("p1".into());
        assert_eq!(recipient_diff(&pc2, &srv), vec!["split"], "Grafikkarte für ein anderes Projekt");

        let mut srv = pc.clone();
        srv.address = Some("B".repeat(60));
        assert_eq!(recipient_diff(&pc, &srv), vec!["recipient"]);
        assert!(needs_registration(&pc, &srv));
    }

    #[test]
    fn missing_own_address_needs_no_registration() {
        // PC rechnet für ein Projekt und zum Teil für sich; der Server kennt die eigene Adresse noch nicht
        let a = "A".repeat(60);
        let mut pc = onboarded(Mode::Project, Some(&a), Some("p1"));
        pc.alloc = vec![cs("self", 2)];
        let srv = onboarded(Mode::Project, None, Some("p1"));
        assert_eq!(recipient_diff(&pc, &srv), vec!["recipient", "split"]);
        assert!(!needs_registration(&pc, &srv));
    }

    #[test]
    fn developer_core_rule() {
        let base = |threads, cores, manual| {
            let mut s = Settings { threads, dev_cores: cores, dev_manual: manual, dev_ask: false, ..onboarded(Mode::SelfPayout, Some(&"A".repeat(60)), None) };
            s.dev_rule();
            s
        };
        // automatisch gesetzt, unter 6 Kernen: fällt weg, später nachfragen
        let s = base(4, 1, false);
        assert_eq!(s.dev_cores, 0);
        assert!(s.dev_ask && !s.dev_question(), "bei 4 Kernen noch nicht fragen");
        let s = Settings { threads: 8, ..s };
        assert!(s.dev_question(), "wieder 8 Kerne: fragen");
        // selbst eingestellt: bleibt, auch unter 6; nie fragen
        let s = base(4, 2, true);
        assert_eq!(s.dev_cores, 2);
        assert!(!s.dev_question());
        let s = base(8, 0, true);
        assert!(!s.dev_question(), "bewusst aus: nicht fragen");
        // nie mehr als freigegeben
        assert_eq!(base(2, 5, true).dev_cores, 2);
    }

    #[test]
    fn old_percent_settings_become_cores() {
        let dir = std::env::temp_dir().join(format!("ah-set-{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = "A".repeat(60);
        let json = format!(r#"{{"onboarded": true, "settings_version": 3, "mode": "self", "address": "{a}", "threads": 10, "support_dev": true,
            "shares": [{{"target": "self", "percent": 70}}, {{"target": "p1", "percent": 30}}]}}"#);
        std::fs::write(dir.join("settings.json"), &json).unwrap();
        let mut s = Settings::load(&dir);
        s.sanitize_for(16);
        assert_eq!(s.dev_cores, 1);
        assert!(!s.dev_manual);
        assert_eq!(s.alloc, vec![cs("p1", 3)]);
        assert!(s.support_dev && s.shares.iter().map(|x| x.percent).sum::<u32>() == 100, "für ältere Versionen mitgeschrieben");
        // Entwickler-Anteil abgeschaltet: bleibt aus und gilt als bewusste Wahl
        std::fs::write(dir.join("settings.json"), json.replace(r#""support_dev": true"#, r#""support_dev": false"#)).unwrap();
        let s = Settings::load(&dir);
        assert_eq!((s.dev_cores, s.dev_manual), (0, true));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sanitize_fits_projects_into_cores_and_checks_gpu_target() {
        let a = "A".repeat(60);
        let mut s = Settings { threads: 4, dev_cores: 1, dev_manual: true, alloc: vec![cs("p1", 2), cs("p2", 2)], gpu_target: Some("p2".into()), ..onboarded(Mode::SelfPayout, Some(&a), None) };
        s.sanitize_for(16);
        assert_eq!(s.alloc, vec![cs("p1", 2), cs("p2", 1)], "von hinten gekürzt");
        assert_eq!(s.gpu_target, Some("p2".into()));
        s.gpu_target = Some("gone".into());
        s.sanitize_for(16);
        assert_eq!(s.gpu_target, None, "unbekannter Empfänger: gewählter Empfänger");
        s.alloc = vec![cs("self", 1)];
        s.sanitize_for(16);
        assert!(s.alloc.is_empty(), "self ist schon der gewählte Empfänger");
    }

    #[test]
    fn sanitize_drops_bad_address() {
        let mut s = Settings { address: Some("kaputt".into()), threads: 10_000, ..Default::default() };
        s.sanitize();
        assert!(s.address.is_none());
        assert!(s.threads >= 1);
    }
}
