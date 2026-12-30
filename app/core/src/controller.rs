//! Entscheidet alle paar Sekunden: Soll gerade gerechnet werden, und mit wie vielen Kernen?
//! Die Regeln stehen bewusst an einer Stelle, damit man sie leicht nachvollziehen kann.

use crate::settings::{in_window, parse_hhmm, Settings, When};
use serde::Serialize;

/// Ein laufender Miner für die Anzeige: für wen, Kerne oder Grafikkarte, Leistung und was er gerade tut.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct PartStatus {
    /// "self", Projekt-ID oder "developer"
    pub target: String,
    /// Grafikkarte (sonst Kerne)
    pub gpu: bool,
    /// Kerne dieses Miners (Grafikkarte: 0)
    pub threads: u32,
    /// Leistung; None, solange der Client noch keinen Messwert hat (Kerne: bis der erste Auftrag fertig ist)
    pub rate: Option<f64>,
    /// "working" (rechnet), "waiting"/"waiting_long" (wartet auf Arbeit), "no_gateway" (keine Verbindung
    /// zum Verteiler von qubic.li), "no_worker"; None: gerade gestartet
    pub state: Option<String>,
    /// Sekunden ohne Arbeit vom Pool (auch über Neustarts des Miners hinweg); None, solange er rechnet oder startet
    pub waiting_seconds: Option<u64>,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Status {
    /// Irgendein Teil rechnet (Kerne oder Grafikkarte)
    pub running: bool,
    /// Kerne, mit denen gerade gerechnet wird (0: Kerne ruhen)
    pub threads: u32,
    /// Die Grafikkarte rechnet (eigener Miner-Prozess; ob der Client eine passende Karte findet, entscheidet er selbst)
    pub gpu: bool,
    /// Grund für den Zustand der Kerne (Schlüssel für die Übersetzung); rechnen nur die Grafikkarte: `status.gpu_only`
    pub reason: String,
    /// Grund für den Zustand der Grafikkarte (Schlüssel für die Übersetzung); None, wenn sie nicht mitrechnen soll
    pub gpu_reason: Option<String>,
    /// Leistung gesamt (Kerne + Grafikkarte)
    pub rate: Option<f64>,
    /// Leistung der Kerne; None auch, solange sie rechnen, aber noch kein Messwert da ist
    pub cpu_rate: Option<f64>,
    /// Leistung der Grafikkarte
    pub gpu_rate: Option<f64>,
    /// Laufende (sonst installierte) Version des qli-Clients
    pub miner_version: Option<String>,
    /// Version, die das signierte Miner-Verzeichnis gerade erlaubt. Weicht sie ab, wird aktualisiert.
    pub miner_target: Option<String>,
    /// Die erlaubte Version ist laut qli ein Pflicht-Update
    pub miner_mandatory: bool,
    /// Letzte Aktualisierung des qli-Clients (für den Hinweis auf der Startseite)
    pub miner_updated: Option<crate::miner::MinerUpdate>,
    pub error: Option<String>,
    pub idle_seconds: Option<u64>,
    pub on_battery: Option<bool>,
    pub other_load: f32,
    /// Für wen der erste laufende Miner rechnet: "self", eine Projekt-ID oder "developer" (Einzelheiten in `parts`)
    pub target: Option<String>,
    /// Alle laufenden Miner (je Empfänger einer für die Kerne, dazu die Grafikkarte)
    pub parts: Vec<PartStatus>,
    /// Lösungszähler der laufenden Miner seit ihrem letzten Start (Kerne und Grafikkarte zusammen): [a, b, abgelehnt]
    /// aus „SOLS: a/b (R:abgelehnt)“ bzw. „SHARES: …“
    pub sols: Option<[u32; 3]>,
    /// Lösungen dieses PCs in der laufenden Epoche (über Neustarts hinweg gezählt)
    pub epoch_tally: crate::tally::EpochTally,
    /// So lange warten die Kerne schon auf Arbeit vom Pool (Sekunden); None, wenn sie rechnen oder ruhen
    pub waiting_seconds: Option<u64>,
    /// Heute: Laufzeit des Miners und davon wirklich gerechnete Zeit
    pub today: crate::tally::DayTally,
    /// Verbrauch des Prozessors in Watt, mit allen Programmen (`power.rs`); None ohne Messwert
    pub cpu_watts: Option<f64>,
    /// Verbrauch der Nvidia-Karten in Watt; None ohne Messwert und solange die Grafikkarte nicht mitrechnet
    pub gpu_watts: Option<f64>,
}

/// So lange müssen andere Programme durchgehend viel rechnen, bis der Miner anhält …
const LOAD_PAUSE_SECONDS: u64 = 180;
/// … und so lange muss danach Ruhe sein, bis er weiterrechnet.
const LOAD_RESUME_SECONDS: u64 = 60;
/// So lange darf das Stromkabel ab sein, bevor der Miner anhält.
const BATTERY_GRACE_SECONDS: u64 = 120;

/// Pause bei fremder Last mit Anlauf und Nachlauf. Jede Pause beendet den qli-Client, und nach dem Neustart steht er
/// beim Pool wieder hinten an (Minuten). Kurze Lastspitzen sollen das nicht auslösen; der Miner läuft ohnehin mit
/// niedriger Priorität und macht anderen Programmen Platz.
#[derive(Default)]
pub struct LoadGate {
    paused: bool,
    /// So lange sprechen die Messungen schon durchgehend für den anderen Zustand
    seconds: u64,
}

impl LoadGate {
    /// Neue Messung (`over`: fremde Last über der Schwelle), `elapsed` Sekunden nach der vorigen. Ergebnis: pausieren?
    pub fn update(&mut self, over: bool, elapsed: u64) -> bool {
        if over == self.paused {
            self.seconds = 0;
        } else {
            self.seconds += elapsed;
            if self.seconds >= if self.paused { LOAD_RESUME_SECONDS } else { LOAD_PAUSE_SECONDS } {
                self.paused = over;
                self.seconds = 0;
            }
        }
        self.paused
    }
}

/// Akkubetrieb mit Schonfrist: Kurzes Umstecken hält den Miner nicht an. Wer die App im Akkubetrieb startet, bekommt
/// keine Frist (der Miner läuft dann noch nicht).
#[derive(Default)]
pub struct BatteryGate {
    grace: u64,
}

impl BatteryGate {
    /// Neue Messung, `elapsed` Sekunden nach der vorigen. Ergebnis: gilt als Akkubetrieb (None: unbekannt)?
    pub fn update(&mut self, on_battery: Option<bool>, elapsed: u64) -> Option<bool> {
        if on_battery != Some(true) {
            self.grace = BATTERY_GRACE_SECONDS;
            return on_battery;
        }
        self.grace = self.grace.saturating_sub(elapsed);
        Some(self.grace == 0)
    }
}

pub struct Inputs {
    pub onboarded: bool,
    pub hardware_ok: bool,
    pub minutes_now: u32,
    pub idle_seconds: Option<u64>,
    /// Akkubetrieb, nach Ablauf der Schonfrist (`BatteryGate`)
    pub on_battery: Option<bool>,
    /// Andere Programme lasten die CPU dauerhaft stärker aus als erlaubt (`LoadGate`)
    pub high_load: bool,
    /// Sekunden, seit zuletzt ein Programm im Vollbild lief (0: läuft gerade). None: seit dem Start nicht gesehen.
    pub fullscreen_seconds: Option<u64>,
}

/// Was Kerne und Grafikkarte gleichermaßen anhält: Einrichtung, Hauptschalter, Zeitplan, Akku, fremde Last.
fn blocked(s: &Settings, i: &Inputs) -> Option<&'static str> {
    if !i.onboarded {
        return Some("status.setup");
    }
    if !i.hardware_ok {
        return Some("status.unsupported");
    }
    if !s.enabled {
        return Some("status.paused_user");
    }
    None
}

/// Zeitplan, Akku und fremde Last (gelten für beide Teile, nach dem jeweiligen Pause-Knopf geprüft).
fn conditions(s: &Settings, i: &Inputs) -> Option<&'static str> {
    if s.when == When::Schedule {
        let (Some(f), Some(t)) = (parse_hhmm(&s.schedule_from), parse_hhmm(&s.schedule_to)) else {
            return Some("status.bad_schedule");
        };
        if !in_window(i.minutes_now, f, t) {
            return Some("status.outside_schedule");
        }
    }
    if s.pause_on_battery && i.on_battery == Some(true) {
        return Some("status.on_battery");
    }
    if s.pause_on_load && i.high_load {
        return Some("status.high_load");
    }
    None
}

/// Kerne: (Anzahl Kerne, Grund). 0 Kerne = Kerne ruhen.
pub fn decide(s: &Settings, i: &Inputs) -> (u32, &'static str) {
    if let Some(r) = blocked(s, i) {
        return (0, r);
    }
    if s.cpu_paused {
        return (0, "status.paused_cpu");
    }
    if let Some(r) = conditions(s, i) {
        return (0, r);
    }
    // „Nur, wenn ich den PC nicht benutze“: warten, bis die Minuten ohne Eingabe um sind. Sonst gilt immer die
    // eingestellte Kernzahl (die frühere zweite Stufe mit weniger Kernen während der Arbeit gibt es nicht mehr).
    if s.when == When::Idle && in_use(i, s.idle_minutes) {
        return (0, if i.idle_seconds.is_none() { "status.idle_unknown" } else { "status.waiting_idle" });
    }
    (s.threads, "status.running")
}

/// Wird der PC gerade benutzt (Eingabe in den letzten `minutes` Minuten)? Unbekannter Leerlauf zählt als
/// "wird benutzt" – lieber zu vorsichtig.
fn in_use(i: &Inputs, minutes: u32) -> bool {
    i.idle_seconds.map(|sec| sec < u64::from(minutes) * 60).unwrap_or(true)
}

/// Grafikkarte: (rechnen?, Grund). Sie läuft in einem eigenen Miner-Prozess, unabhängig von den Kernen: Ein- und
/// Ausschalten startet die Kerne nicht neu. Damit sie nicht ständig wechselt, startet sie erst nach
/// `gpu_wait_minutes` ohne Eingabe (mit `gpu_idle_only`) bzw. ohne Vollbild-Programm (mit `gpu_pause_fullscreen`).
/// Der Modus „Nur, wenn ich den PC nicht benutze“ der Kerne gilt für sie nicht; dafür gibt es `gpu_idle_only`.
pub fn decide_gpu(s: &Settings, i: &Inputs) -> (bool, &'static str) {
    if !s.gpu {
        return (false, "status.gpu_off");
    }
    if let Some(r) = blocked(s, i) {
        return (false, r);
    }
    if s.gpu_paused {
        return (false, "status.paused_gpu");
    }
    if let Some(r) = conditions(s, i) {
        return (false, r);
    }
    let wait = u64::from(s.gpu_wait_minutes) * 60;
    if s.gpu_pause_fullscreen {
        match i.fullscreen_seconds {
            Some(0) => return (false, "status.gpu_fullscreen"),
            Some(sec) if sec < wait => return (false, "status.gpu_after_fullscreen"),
            _ => {}
        }
    }
    if s.gpu_idle_only && in_use(i, s.gpu_wait_minutes) {
        return (false, if i.idle_seconds.is_none() { "status.idle_unknown" } else { "status.gpu_waiting_idle" });
    }
    (true, "status.running")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> Inputs {
        Inputs { onboarded: true, hardware_ok: true, minutes_now: 12 * 60, idle_seconds: Some(3600), on_battery: Some(false), high_load: false, fullscreen_seconds: None }
    }

    #[test]
    fn always_uses_all_chosen_threads_even_while_working() {
        // Ab Werk „Immer“: die eingestellte Kernzahl gilt auch, während jemand am PC arbeitet
        let s = Settings { threads: 6, ..Default::default() };
        assert_eq!(decide(&s, &inputs()), (6, "status.running"));
        assert_eq!(decide(&s, &Inputs { idle_seconds: Some(5), ..inputs() }), (6, "status.running"));
    }

    #[test]
    fn old_two_stage_setting_is_ignored() {
        // Ältere settings.json können two_stage noch enthalten: es gibt keine zweite Stufe mehr
        let s = Settings { threads: 6, threads_in_use: 2, two_stage: true, ..Default::default() };
        assert_eq!(decide(&s, &Inputs { idle_seconds: Some(5), ..inputs() }), (6, "status.running"));
    }

    #[test]
    fn idle_mode_waits_for_idle_minutes() {
        // Ab Werk 30 Minuten: nach 10 Minuten ohne Eingabe wird noch gewartet, nach 30 laufen alle eingestellten Kerne
        let s = Settings { threads: 6, when: When::Idle, ..Default::default() };
        assert_eq!(decide(&s, &Inputs { idle_seconds: Some(10 * 60), ..inputs() }), (0, "status.waiting_idle"));
        assert_eq!(decide(&s, &Inputs { idle_seconds: Some(30 * 60), ..inputs() }), (6, "status.running"));
        assert_eq!(decide(&s, &Inputs { idle_seconds: None, ..inputs() }).1, "status.idle_unknown");
        let short = Settings { idle_minutes: 5, ..s };
        assert_eq!(decide(&short, &Inputs { idle_seconds: Some(10 * 60), ..inputs() }).0, 6, "eigener Wert gilt");
    }

    #[test]
    fn battery_load_schedule_and_pause() {
        let s = Settings { pause_on_battery: true, pause_on_load: true, ..Default::default() };
        assert_eq!(decide(&s, &Inputs { on_battery: Some(true), ..inputs() }).1, "status.on_battery");
        assert_eq!(decide(&s, &Inputs { high_load: true, ..inputs() }).1, "status.high_load");
        let night = Settings { when: When::Schedule, ..Default::default() };
        assert_eq!(decide(&night, &inputs()).1, "status.outside_schedule");
        assert!(decide(&night, &Inputs { minutes_now: 23 * 60, ..inputs() }).0 > 0);
        let off = Settings { enabled: false, ..Default::default() };
        assert_eq!(decide(&off, &inputs()).1, "status.paused_user");
        assert_eq!(decide(&s, &Inputs { hardware_ok: false, ..inputs() }).1, "status.unsupported");
    }

    /// Speist `secs` Sekunden lang alle 5 Sekunden dieselbe Messung ein; Ergebnis der letzten.
    fn load_for(g: &mut LoadGate, over: bool, secs: u64) -> bool {
        (0..secs / 5).map(|_| g.update(over, 5)).last().unwrap()
    }

    #[test]
    fn short_load_peaks_do_not_pause() {
        let mut g = LoadGate::default();
        // Gemessene Spitzen (rund 1 bis 2,5 Minuten) bleiben ohne Folgen, auch mehrere hintereinander
        for _ in 0..3 {
            assert!(!load_for(&mut g, true, 150));
            assert!(!load_for(&mut g, false, 5));
        }
        assert!(!load_for(&mut g, true, 175));
        assert!(g.update(true, 5), "nach 3 Minuten durchgehend");
    }

    #[test]
    fn load_pause_ends_only_after_a_calm_minute() {
        let mut g = LoadGate::default();
        assert!(load_for(&mut g, true, 180));
        assert!(load_for(&mut g, false, 55));
        assert!(load_for(&mut g, true, 5), "neue Last: Ruhezeit beginnt von vorn");
        assert!(load_for(&mut g, false, 55));
        assert!(!g.update(false, 5));
    }

    #[test]
    fn battery_has_a_grace_period() {
        let mut g = BatteryGate::default();
        assert_eq!(g.update(Some(true), 5), Some(true), "Start im Akkubetrieb: keine Frist");
        assert_eq!(g.update(Some(false), 5), Some(false));
        for _ in 0..23 {
            assert_eq!(g.update(Some(true), 5), Some(false));
        }
        assert_eq!(g.update(Some(true), 5), Some(true), "nach 2 Minuten");
        // Strom wieder da: sofort weiter, neue Frist
        assert_eq!(g.update(Some(false), 5), Some(false));
        assert_eq!(g.update(Some(true), 5), Some(false));
        assert_eq!(g.update(None, 5), None, "Rechner ohne Akku");
    }

    #[test]
    fn pause_buttons_are_independent() {
        let both = Settings { gpu: true, gpu_idle_only: false, ..Default::default() };
        let cpu_off = Settings { cpu_paused: true, ..both.clone() };
        assert_eq!(decide(&cpu_off, &inputs()), (0, "status.paused_cpu"));
        assert_eq!(decide_gpu(&cpu_off, &inputs()), (true, "status.running"), "Grafikkarte rechnet weiter");
        let gpu_off = Settings { gpu_paused: true, ..both.clone() };
        assert!(decide(&gpu_off, &inputs()).0 > 0, "Kerne rechnen weiter");
        assert_eq!(decide_gpu(&gpu_off, &inputs()), (false, "status.paused_gpu"));
        // Hauptschalter (Symbol neben der Uhr, Konsole) hält beides an
        let all_off = Settings { enabled: false, ..both };
        assert_eq!(decide(&all_off, &inputs()).1, "status.paused_user");
        assert_eq!(decide_gpu(&all_off, &inputs()).1, "status.paused_user");
    }

    #[test]
    fn gpu_only_when_chosen_and_pc_free() {
        let free = inputs();
        let busy = Inputs { idle_seconds: Some(5), ..inputs() };
        assert_eq!(decide_gpu(&Settings::default(), &free), (false, "status.gpu_off"), "ab Werk aus");
        let on = Settings { gpu: true, ..Default::default() };
        assert!(decide_gpu(&on, &free).0);
        assert_eq!(decide_gpu(&on, &busy), (false, "status.gpu_waiting_idle"), "PC wird benutzt: GPU ruht");
        assert!(!decide_gpu(&on, &Inputs { idle_seconds: None, ..inputs() }).0, "Leerlauf unbekannt: vorsichtig");
        // Eigene Wartezeit (ab Werk 10 Minuten), unabhängig von den Minuten der Kerne
        assert!(!decide_gpu(&on, &Inputs { idle_seconds: Some(9 * 60), ..inputs() }).0);
        assert!(decide_gpu(&on, &Inputs { idle_seconds: Some(10 * 60), ..inputs() }).0);
        let always = Settings { gpu: true, gpu_idle_only: false, gpu_pause_fullscreen: false, ..Default::default() };
        assert!(decide_gpu(&always, &busy).0);
        let srv = Settings { gpu: true, ..Settings::server_profile() };
        assert!(decide_gpu(&srv, &Inputs { idle_seconds: None, ..inputs() }).0, "Server ohne Leerlauf-Erkennung");
        // Kerne im Modus Leerlauf und noch wartend: Grafikkarte folgt ihren eigenen Regeln
        let idle_cores = Settings { gpu: true, gpu_idle_only: false, when: When::Idle, ..Default::default() };
        assert_eq!(decide(&idle_cores, &busy).0, 0);
        assert!(decide_gpu(&idle_cores, &busy).0);
    }

    #[test]
    fn gpu_rests_during_fullscreen_and_waits_afterwards() {
        // Spiel mit Controller: keine Eingabe laut Windows, aber Vollbild
        let s = Settings { gpu: true, ..Default::default() };
        let game = Inputs { fullscreen_seconds: Some(0), ..inputs() };
        assert_eq!(decide_gpu(&s, &game), (false, "status.gpu_fullscreen"));
        assert_eq!(decide_gpu(&s, &Inputs { fullscreen_seconds: Some(5 * 60), ..inputs() }), (false, "status.gpu_after_fullscreen"));
        assert!(decide_gpu(&s, &Inputs { fullscreen_seconds: Some(10 * 60), ..inputs() }).0, "Wartezeit vorbei");
        let ignore = Settings { gpu_pause_fullscreen: false, ..s };
        assert!(decide_gpu(&ignore, &game).0);
        // Kerne kümmert das Vollbild nicht
        assert!(decide(&Settings::default(), &game).0 > 0);
    }

    #[test]
    fn schedule_and_battery_apply_to_gpu_too() {
        let s = Settings { gpu: true, gpu_idle_only: false, pause_on_battery: true, ..Default::default() };
        assert_eq!(decide_gpu(&s, &Inputs { on_battery: Some(true), ..inputs() }).1, "status.on_battery");
        let night = Settings { when: When::Schedule, ..s };
        assert_eq!(decide_gpu(&night, &inputs()).1, "status.outside_schedule");
    }
}
