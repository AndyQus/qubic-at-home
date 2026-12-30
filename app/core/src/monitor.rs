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

/// Hat einer der Rechenprozesse `pids` eine stehende Verbindung ins Internet? Sie holen ihre Aufgaben über so eine
/// Verbindung beim Verteiler (Gateway) von qubic.li. Fehlt sie dauerhaft, ist der Verteiler voll oder nicht erreichbar.
/// Der Port wird bewusst nicht geprüft, damit eine Änderung bei qubic.li keine falsche Meldung auslöst.
/// `None`: nicht feststellbar.
pub fn has_remote_connection(pids: &[u32]) -> Option<bool> {
    platform::has_remote_connection(pids)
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

    /// Nutzen die Rechenprozesse `workers` die CPU? Stand der letzten Messung von `other_load`, alle zusammen.
    pub fn busy(&self, workers: &[(u32, String)]) -> bool {
        let usage = |pid: u32| self.sys.process(sysinfo::Pid::from_u32(pid)).map_or(0.0, |p| p.cpu_usage());
        workers.iter().map(|(pid, _)| usage(*pid)).sum::<f32>() >= BUSY_PERCENT
    }
}

/// Ab dieser CPU-Nutzung (Prozent eines Kerns, alle Rechenprozesse eines Miners zusammen) gilt: Er rechnet. Wartende
/// Rechenprozesse liegen bei 0, rechnende bei fast 100 je freigegebenem Kern (gemessen mit qli 3.14.1.0). Bewusst
/// niedrig, denn der Miner läuft mit niedriger Priorität und bekommt neben anderen Programmen oft nur wenig.
const BUSY_PERCENT: f32 = 10.0;

/// Was die Rechenprozesse gerade tun, aus Sicht der App. Nur Wechsel kommen ins Protokoll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WorkState {
    /// Der Miner rechnet (Kerne: die Rechenprozesse nutzen die CPU; Grafikkarte: Momentanwert über 0)
    Working,
    /// Rechenprozesse laufen, haben aber gerade nichts zu tun
    WaitingForPool,
    /// Der Client läuft, aber kein Rechenprozess (er startet sie normalerweise selbst neu)
    NoWorker,
}

/// Zustand aus CPU-Nutzung, Momentanleistung und Zahl der Rechenprozesse. Ohne Leistungszeile (gerade gestartet) None,
/// außer es wird schon gerechnet.
///
/// Kerne (`busy` bekannt): Es zählt nur, ob die Rechenprozesse die CPU nutzen. Die it/s taugen dafür nicht: Der Client
/// meldet nach dem Start 0, bis der erste Auftrag fertig ist (meist 20 bis 25 Minuten), und danach den letzten Wert
/// weiter, auch wenn der nächste Auftrag noch fehlt.
/// Grafikkarte (`busy` None): Dort kommen Werte sofort, also entscheidet die Momentanleistung.
pub fn work_state(rate: Option<f64>, workers: usize, busy: Option<bool>) -> Option<WorkState> {
    if busy == Some(true) {
        return Some(WorkState::Working);
    }
    match rate? {
        r if busy.is_none() && r > 0.0 => Some(WorkState::Working),
        _ if workers == 0 => Some(WorkState::NoWorker),
        _ => Some(WorkState::WaitingForPool),
    }
}

/// Leistung der Kerne für die Anzeige. 0 it/s heißt nur beim Warten wirklich „nichts“; rechnet der Miner (oder startet
/// er gerade), gibt es noch keinen Messwert: None, die Oberfläche zeigt „–“.
pub fn shown_cpu_rate(rate: Option<f64>, state: Option<WorkState>) -> Option<f64> {
    rate.filter(|r| *r > 0.0 || matches!(state, Some(WorkState::WaitingForPool | WorkState::NoWorker)))
}

#[cfg(test)]
mod work_tests {
    use super::*;

    #[test]
    fn work_state_from_rate_and_workers() {
        // Grafikkarte: nach der Momentanleistung
        assert_eq!(work_state(None, 2, None), None, "noch keine Leistungszeile");
        assert_eq!(work_state(Some(2611.0), 1, None), Some(WorkState::Working));
        assert_eq!(work_state(Some(0.0), 2, None), Some(WorkState::WaitingForPool));
        assert_eq!(work_state(Some(0.0), 0, None), Some(WorkState::NoWorker));
    }

    #[test]
    fn cpu_work_state_follows_the_cpu_not_the_rate() {
        assert_eq!(work_state(Some(0.0), 2, Some(true)), Some(WorkState::Working), "erster Auftrag, noch kein Messwert");
        assert_eq!(work_state(None, 2, Some(true)), Some(WorkState::Working));
        assert_eq!(work_state(Some(3.0), 2, Some(true)), Some(WorkState::Working));
        assert_eq!(work_state(Some(3.0), 1, Some(false)), Some(WorkState::WaitingForPool), "alter Messwert, CPU ruht");
        assert_eq!(work_state(Some(0.0), 1, Some(false)), Some(WorkState::WaitingForPool));
        assert_eq!(work_state(Some(3.0), 0, Some(false)), Some(WorkState::NoWorker));
        assert_eq!(work_state(None, 1, Some(false)), None, "gerade gestartet");
    }

    #[test]
    fn zero_is_shown_only_while_waiting() {
        assert_eq!(shown_cpu_rate(Some(0.0), Some(WorkState::Working)), None);
        assert_eq!(shown_cpu_rate(Some(0.0), None), None, "gerade gestartet");
        assert_eq!(shown_cpu_rate(Some(3.0), Some(WorkState::Working)), Some(3.0));
        assert_eq!(shown_cpu_rate(Some(0.0), Some(WorkState::WaitingForPool)), Some(0.0));
        assert_eq!(shown_cpu_rate(None, Some(WorkState::Working)), None);
    }

    /// Echte Messung: Der eigene Testprozess rechnet auf einem Kern, ein unbekannter Prozess nicht.
    #[test]
    fn busy_measures_the_cpu_use_of_the_processes() {
        let mut load = LoadMeter::new();
        let dir = std::env::temp_dir().join("ah-kein-miner-ordner");
        load.other_load(&dir);
        let end = std::time::Instant::now() + std::time::Duration::from_millis(600);
        let mut x = 0u64;
        while std::time::Instant::now() < end {
            x = std::hint::black_box(x.wrapping_mul(31).wrapping_add(7));
        }
        load.other_load(&dir);
        assert!(load.busy(&[(std::process::id(), "test".into())]));
        assert!(!load.busy(&[(u32::MAX - 1, "weg".into())]));
        assert!(!load.busy(&[]));
    }
}

/// Wertet die Verbindungstabellen von Windows aus (`MIB_TCPTABLE_OWNER_PID` und `MIB_TCP6TABLE_OWNER_PID` als
/// 32-Bit-Wörter: erst die Anzahl, dann Zeilen zu 6 bzw. 14 Wörtern).
#[cfg(any(windows, test))]
mod tcp_table {
    const ESTABLISHED: u32 = 5;

    fn rows(table: &[u32], words: usize) -> impl Iterator<Item = &[u32]> {
        let n = table.first().copied().unwrap_or(0) as usize;
        table.get(1..).unwrap_or_default().chunks_exact(words).take(n)
    }

    /// IPv4-Adresse im Speicher in Netzwerk-Reihenfolge: Das erste Byte ist die erste Zahl
    fn loopback4(addr: u32) -> bool {
        addr.to_ne_bytes()[0] == 127
    }

    /// Zeile: Zustand, Adresse, Port, Gegenstelle, Port, PID
    pub fn linked4(table: &[u32], pids: &[u32]) -> bool {
        rows(table, 6).any(|r| r[0] == ESTABLISHED && !loopback4(r[3]) && pids.contains(&r[5]))
    }

    /// Zeile: Adresse (4), Bereich, Port, Gegenstelle (4), Bereich, Port, Zustand, PID
    pub fn linked6(table: &[u32], pids: &[u32]) -> bool {
        rows(table, 14).any(|r| {
            let remote: Vec<u8> = r[6..10].iter().flat_map(|w| w.to_ne_bytes()).collect();
            let ip = std::net::Ipv6Addr::from(<[u8; 16]>::try_from(remote).unwrap_or_default());
            let local = ip.is_loopback() || ip.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback());
            r[12] == ESTABLISHED && !local && pids.contains(&r[13])
        })
    }
}

#[cfg(test)]
mod tcp_tests {
    use super::tcp_table::*;

    fn v4(a: [u8; 4]) -> u32 {
        u32::from_ne_bytes(a)
    }

    #[test]
    fn finds_established_remote_connection_of_the_worker() {
        let local = v4([192, 168, 1, 5]);
        let row = |state: u32, remote: [u8; 4], pid: u32| [state, local, 1, v4(remote), 2, pid];
        let table = |rows: &[[u32; 6]]| [&[rows.len() as u32][..], &rows.concat()].concat();
        assert!(linked4(&table(&[row(5, [127, 0, 0, 1], 7), row(5, [145, 239, 192, 166], 7)]), &[7]));
        assert!(!linked4(&table(&[row(5, [145, 239, 192, 166], 8)]), &[7]), "anderes Programm");
        assert!(!linked4(&table(&[row(5, [127, 0, 0, 1], 7)]), &[7]), "nur auf dem eigenen Rechner");
        assert!(!linked4(&table(&[row(3, [145, 239, 192, 166], 7)]), &[7]), "Aufbau (SynSent) zählt nicht");
        // Zeilen hinter der angegebenen Anzahl sind alter Pufferinhalt
        let mut stale = table(&[row(5, [145, 239, 192, 166], 7)]);
        stale[0] = 0;
        assert!(!linked4(&stale, &[7]));
        assert!(!linked4(&[], &[7]));
    }

    #[test]
    fn ipv6_connections_count_too() {
        let row = |ip: &str, pid: u32| {
            let mut r = [0u32; 14];
            let o = ip.parse::<std::net::Ipv6Addr>().unwrap().octets();
            for i in 0..4 {
                r[6 + i] = u32::from_ne_bytes([o[4 * i], o[4 * i + 1], o[4 * i + 2], o[4 * i + 3]]);
            }
            (r[12], r[13]) = (5, pid);
            [&[1u32][..], &r].concat()
        };
        assert!(linked6(&row("2001:db8::1", 7), &[7]));
        assert!(linked6(&row("::ffff:203.0.113.7", 7), &[7]));
        assert!(!linked6(&row("::1", 7), &[7]));
        assert!(!linked6(&row("::ffff:127.0.0.1", 7), &[7]));
        assert!(!linked6(&row("2001:db8::1", 8), &[7]));
    }

    /// Die echte Abfrage des Systems: Eine Verbindung nur auf dem eigenen Rechner zählt nicht.
    #[test]
    fn system_query_works() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let _c = std::net::TcpStream::connect(l.local_addr().unwrap()).unwrap();
        if cfg!(any(windows, target_os = "linux")) {
            assert_eq!(super::has_remote_connection(&[std::process::id()]), Some(false));
        }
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

    /// Verbindungstabelle des Systems für `af` (IPv4 oder IPv6) als 32-Bit-Wörter
    fn connections(af: u32) -> Option<Vec<u32>> {
        use windows_sys::Win32::NetworkManagement::IpHelper::{GetExtendedTcpTable, TCP_TABLE_OWNER_PID_CONNECTIONS};
        const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
        let mut buf = vec![0u32; 4096];
        // Wächst die Tabelle zwischen zwei Aufrufen, nennt Windows die neue Größe
        for _ in 0..4 {
            let mut size = (buf.len() * 4) as u32;
            // SAFETY: Puffer und Größe (in Bytes) passen zusammen; Windows schreibt höchstens `size` Bytes.
            let rc = unsafe { GetExtendedTcpTable(buf.as_mut_ptr().cast(), &mut size, 0, af, TCP_TABLE_OWNER_PID_CONNECTIONS, 0) };
            match rc {
                0 => return Some(buf),
                ERROR_INSUFFICIENT_BUFFER => buf = vec![0u32; size as usize / 4 + 1024],
                _ => return None,
            }
        }
        None
    }

    pub fn has_remote_connection(pids: &[u32]) -> Option<bool> {
        const AF_INET: u32 = 2;
        const AF_INET6: u32 = 23;
        if super::tcp_table::linked4(&connections(AF_INET)?, pids) {
            return Some(true);
        }
        // Ohne IPv6 im System bleibt es beim Ergebnis für IPv4
        Some(connections(AF_INET6).is_some_and(|t| super::tcp_table::linked6(&t, pids)))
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

    /// Linux: Sockets des Prozesses (`/proc/<pid>/fd`) mit den stehenden Verbindungen (`/proc/<pid>/net/tcp`) abgleichen.
    /// Andere Systeme haben kein `/proc`: None.
    pub fn has_remote_connection(pids: &[u32]) -> Option<bool> {
        let mut known = false;
        for pid in pids {
            let Ok(fds) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { continue };
            let sockets: Vec<String> = fds
                .flatten()
                .filter_map(|f| std::fs::read_link(f.path()).ok())
                .filter_map(|l| l.to_string_lossy().strip_prefix("socket:[").map(|s| s.trim_end_matches(']').to_string()))
                .collect();
            for file in ["tcp", "tcp6"] {
                let Ok(table) = std::fs::read_to_string(format!("/proc/{pid}/net/{file}")) else { continue };
                known = true;
                if table.lines().skip(1).any(|l| remote_inode(l).is_some_and(|i| sockets.iter().any(|s| s == i))) {
                    return Some(true);
                }
            }
        }
        known.then_some(false)
    }

    /// Inode einer stehenden Verbindung zu einem anderen Rechner aus einer Zeile von `/proc/net/tcp` oder `tcp6`.
    /// Adressen stehen dort hexadezimal in Wörtern der Maschine (127.0.0.1 = `0100007F` auf x86).
    fn remote_inode(line: &str) -> Option<&str> {
        let f: Vec<&str> = line.split_whitespace().collect();
        let addr = f.get(2)?.split(':').next()?;
        let local = match addr.len() {
            8 => addr.ends_with("7F"),
            _ => addr == "00000000000000000000000001000000" || (addr.starts_with("0000000000000000FFFF0000") && addr.ends_with("7F")),
        };
        (*f.get(3)? == "01" && !local).then(|| f.get(9).copied()).flatten()
    }

    #[test]
    fn proc_net_lines() {
        let line = |remote: &str, st: &str| format!("   0: 0501A8C0:C350 {remote}:1E35 {st} 00000000:00000000 00:00000000 00000000  1000        0 4711 1 0 20 4 30 10 -1");
        assert_eq!(remote_inode(&line("A6C0EF91", "01")), Some("4711"));
        assert_eq!(remote_inode(&line("A6C0EF91", "02")), None, "Aufbau zählt nicht");
        assert_eq!(remote_inode(&line("0100007F", "01")), None);
        assert_eq!(remote_inode(&line("0000000000000000FFFF0000A6C0EF91", "01")), Some("4711"));
        assert_eq!(remote_inode(&line("0000000000000000FFFF00000100007F", "01")), None);
        assert_eq!(remote_inode(&line("00000000000000000000000001000000", "01")), None);
        assert_eq!(remote_inode(""), None);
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
