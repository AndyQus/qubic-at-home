//! Beobachtet den PC: Wie lange ist er unbenutzt? Läuft er auf Akku? Wie stark rechnen andere Programme?

/// Sekunden seit der letzten Eingabe (Maus/Tastatur). `None`, wenn das System es nicht verrät.
pub fn idle_seconds() -> Option<u64> {
    platform::idle_seconds()
}

/// Läuft gerade ein Programm im Vollbild (Spiel, Video im Vollbild)? Windows meldet das selbst, auch für Spiele, die nur
/// mit Controller bedient werden (die zählen nicht als Eingabe für `idle_seconds`). `None`: nicht feststellbar
/// (andere Systeme, Dienst ohne Bildschirm).
pub fn fullscreen_app() -> Option<bool> {
    platform::fullscreen_app()
}

/// `Some(true)`, wenn das Gerät gerade auf Akku läuft.
pub fn on_battery() -> Option<bool> {
    let manager = starship_battery::Manager::new().ok()?;
    let mut any = false;
    for b in manager.batteries().ok()?.flatten() {
        any = true;
        if b.state() == starship_battery::State::Discharging {
            return Some(true);
        }
    }
    any.then_some(false)
}

/// Hält den Rechner wach, solange der Miner rechnet.
///
/// Windows zählt für den Energiesparmodus nur Eingaben als Aktivität, nicht die CPU-Last. Ohne diese Meldung
/// schläft der PC nach der eingestellten Zeit ein, obwohl gerechnet wird. Gemeldet wird nur „System wird benötigt“:
/// Der Bildschirm darf ausgehen, „Energie sparen“ von Hand wirkt weiterhin. Sichtbar mit `powercfg /requests`.
/// Endet das Programm, gibt Windows die Meldung von selbst frei. Auf anderen Systemen ohne Wirkung.
pub struct KeepAwake(awake::Request);

impl KeepAwake {
    pub fn new() -> Self {
        KeepAwake(awake::Request::default())
    }

    /// Meldung setzen oder zurücknehmen. Fehler (selten) nur als Text, der Miner rechnet trotzdem weiter.
    pub fn set(&mut self, on: bool) -> Result<(), String> {
        self.0.set(on)
    }

    pub fn is_on(&self) -> bool {
        self.0.active
    }
}

impl Default for KeepAwake {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(windows)]
mod awake {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Power::{PowerClearRequest, PowerCreateRequest, PowerRequestSystemRequired, PowerSetRequest};
    use windows_sys::Win32::System::Threading::{POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0};

    /// Handle als Zahl gespeichert, damit die Steuerung (async, Send) es über `await` hinweg halten darf.
    #[derive(Default)]
    pub struct Request {
        handle: usize,
        pub active: bool,
    }

    impl Request {
        pub fn set(&mut self, on: bool) -> Result<(), String> {
            if on == self.active {
                return Ok(());
            }
            if self.handle == 0 {
                let mut text: Vec<u16> = "Qubic@home: Mining läuft".encode_utf16().chain(Some(0)).collect();
                let context = REASON_CONTEXT {
                    Version: 0, // POWER_REQUEST_CONTEXT_VERSION
                    Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
                    Reason: REASON_CONTEXT_0 { SimpleReasonString: text.as_mut_ptr() },
                };
                // SAFETY: context und Text leben bis nach dem Aufruf; Windows kopiert den Text.
                let h = unsafe { PowerCreateRequest(&context) };
                if h.is_null() || h == INVALID_HANDLE_VALUE {
                    return Err(format!("Energiesparmodus kann nicht verhindert werden: {}", std::io::Error::last_os_error()));
                }
                self.handle = h as usize;
            }
            let h = self.handle as windows_sys::Win32::Foundation::HANDLE;
            // SAFETY: gültiges Handle aus PowerCreateRequest.
            let ok = unsafe { if on { PowerSetRequest(h, PowerRequestSystemRequired) } else { PowerClearRequest(h, PowerRequestSystemRequired) } };
            if ok == 0 {
                return Err(format!("Energiesparmodus-Einstellung nicht übernommen: {}", std::io::Error::last_os_error()));
            }
            self.active = on;
            Ok(())
        }
    }

    impl Drop for Request {
        fn drop(&mut self) {
            if self.handle != 0 {
                let h = self.handle as windows_sys::Win32::Foundation::HANDLE;
                // SAFETY: gültiges Handle, wird hier einmalig geschlossen (gibt eine aktive Meldung mit frei).
                unsafe {
                    if self.active {
                        PowerClearRequest(h, PowerRequestSystemRequired);
                    }
                    CloseHandle(h);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod awake {
    /// Linux/macOS: (noch) ohne Wirkung; merkt sich nur den Zustand.
    #[derive(Default)]
    pub struct Request {
        pub active: bool,
    }

    impl Request {
        pub fn set(&mut self, on: bool) -> Result<(), String> {
            self.active = on;
            Ok(())
        }
    }
}

/// CPU-Last aller anderen Programme in Prozent (0–100), ohne den Miner selbst.
pub struct LoadMeter {
    sys: sysinfo::System,
}

impl LoadMeter {
    pub fn new() -> Self {
        LoadMeter { sys: sysinfo::System::new() }
    }

    /// Zum Miner zählt jedes Programm aus dem Miner-Ordner `miner_dir`: der qli-Client und alle seine
    /// Rechenprozesse (`qli-worker-…`), egal auf welcher Ebene sie gestartet wurden.
    pub fn other_load(&mut self, miner_dir: &std::path::Path) -> f32 {
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, UpdateKind};
        self.sys.refresh_cpu_usage();
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cpu().with_exe(UpdateKind::OnlyIfNotSet),
        );
        let cpus = self.sys.cpus().len().max(1) as f32;
        let total = self.sys.global_cpu_usage();
        let miner: f32 = self
            .sys
            .processes()
            .values()
            .filter(|p| p.exe().is_some_and(|e| crate::miner::is_under(e, miner_dir)))
            .map(|p| p.cpu_usage() / cpus)
            .sum();
        (total - miner).clamp(0.0, 100.0)
    }

    /// Rechenprozesse (`qli-worker-…`), die der qli-Client mit der PID `client` gestartet hat (auch über mehrere
    /// Ebenen), Stand der letzten Messung von `other_load`: (PID, Name ohne `.exe`), nach PID sortiert. Laufen zwei
    /// Clients (Kerne und Grafikkarte), gehört so jeder Rechenprozess zum richtigen.
    pub fn workers(&self, miner_dir: &std::path::Path, client: Option<u32>) -> Vec<(u32, String)> {
        let Some(client) = client else { return Vec::new() };
        let procs = crate::miner::miner_processes(&self.sys, miner_dir);
        let mut list: Vec<(u32, String)> = procs
            .iter()
            .filter(|(pid, _)| crate::miner::tree_root(&procs, **pid) == client)
            .filter_map(|(pid, (_, name))| name.starts_with("qli-worker").then(|| (*pid, name.clone())))
            .collect();
        list.sort();
        list
    }
}

/// Was die Rechenprozesse gerade tun, aus Sicht der App. Nur Wechsel kommen ins Protokoll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WorkState {
    /// Der Pool hat Arbeit geschickt (Momentanwert über 0)
    Working,
    /// Rechenprozesse laufen, der Pool schickt gerade nichts (0 it/s)
    WaitingForPool,
    /// Der Client läuft, aber kein Rechenprozess (er startet sie normalerweise selbst neu)
    NoWorker,
}

/// Zustand aus Momentanleistung und Zahl der Rechenprozesse. Ohne Leistungszeile (gerade gestartet) None.
pub fn work_state(rate: Option<f64>, workers: usize) -> Option<WorkState> {
    match rate? {
        r if r > 0.0 => Some(WorkState::Working),
        _ if workers == 0 => Some(WorkState::NoWorker),
        _ => Some(WorkState::WaitingForPool),
    }
}

#[cfg(test)]
mod work_tests {
    use super::*;

    #[test]
    fn work_state_from_rate_and_workers() {
        assert_eq!(work_state(None, 2), None, "noch keine Leistungszeile");
        assert_eq!(work_state(Some(2611.0), 1), Some(WorkState::Working));
        assert_eq!(work_state(Some(0.0), 2), Some(WorkState::WaitingForPool));
        assert_eq!(work_state(Some(0.0), 0), Some(WorkState::NoWorker));
    }
}

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    pub fn fullscreen_app() -> Option<bool> {
        use windows_sys::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN};
        let mut state = 0;
        // SAFETY: schreibt nur den Zustand in die übergebene Variable.
        let hr = unsafe { SHQueryUserNotificationState(&mut state) };
        (hr >= 0).then(|| state == QUNS_BUSY || state == QUNS_RUNNING_D3D_FULL_SCREEN)
    }

    pub fn idle_seconds() -> Option<u64> {
        let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SAFETY: Struktur ist korrekt initialisiert; die Funktion schreibt nur dwTime.
        let ok = unsafe { GetLastInputInfo(&mut info) };
        if ok == 0 {
            return None;
        }
        let now = unsafe { GetTickCount() };
        Some((now.wrapping_sub(info.dwTime) / 1000) as u64)
    }
}

#[cfg(not(windows))]
mod platform {
    use std::process::Command;

    /// Linux/macOS: keine verlässliche Erkennung
    pub fn fullscreen_app() -> Option<bool> {
        None
    }

    /// Linux: GNOME (auch Wayland), KDE/andere über org.freedesktop.ScreenSaver, sonst xprintidle.
    pub fn idle_seconds() -> Option<u64> {
        gnome().or_else(freedesktop).or_else(xprintidle)
    }

    fn run(cmd: &str, args: &[&str]) -> Option<String> {
        let out = Command::new(cmd).args(args).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn last_number(s: &str) -> Option<u64> {
        s.split(|c: char| !c.is_ascii_digit()).filter(|t| !t.is_empty()).last()?.parse().ok()
    }

    fn gnome() -> Option<u64> {
        let s = run("gdbus", &["call", "--session", "--dest", "org.gnome.Mutter.IdleMonitor", "--object-path",
            "/org/gnome/Mutter/IdleMonitor/Core", "--method", "org.gnome.Mutter.IdleMonitor.GetIdletime"])?;
        last_number(&s).map(|ms| ms / 1000)
    }

    fn freedesktop() -> Option<u64> {
        let s = run("gdbus", &["call", "--session", "--dest", "org.freedesktop.ScreenSaver", "--object-path",
            "/org/freedesktop/ScreenSaver", "--method", "org.freedesktop.ScreenSaver.GetSessionIdleTime"])?;
        last_number(&s).map(|v| if v > 100_000 { v / 1000 } else { v })
    }

    fn xprintidle() -> Option<u64> {
        run("xprintidle", &[]).and_then(|s| s.trim().parse::<u64>().ok()).map(|ms| ms / 1000)
    }
}
