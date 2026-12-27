//! Stromverbrauch von Prozessor und Grafikkarte in Watt, für das Panel „Kerne“.
//!
//! Gemessen wird nur, was die Chips selbst melden, mit allen laufenden Programmen. Mainboard, Lüfter, Bildschirm und
//! Verluste im Netzteil fehlen; der Verbrauch an der Steckdose ist höher. Ohne Messwert bleibt die Anzeige weg.
//! - Prozessor: Windows-Leistungsindikator „Energy Meter“ (ohne Adminrechte), Linux `/sys/class/powercap` (die Zähler
//!   darf dort meist nur root lesen).
//! - Grafikkarte: nur Nvidia, über `nvidia-smi` aus dem Grafiktreiber.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Abstand der Messungen der Grafikkarte: Jede startet kurz ein Programm.
const GPU_INTERVAL: Duration = Duration::from_secs(10);
/// Nach einem Fehler (Programm fehlt, Karte misst nicht) erst dann wieder versuchen.
const GPU_RETRY: Duration = Duration::from_secs(300);
/// Länger darf `nvidia-smi` nicht brauchen.
const GPU_TIMEOUT: Duration = Duration::from_secs(5);

pub struct PowerMeter {
    cpu: cpu::Meter,
    gpu: Arc<Mutex<GpuReading>>,
    gpu_busy: Arc<AtomicBool>,
}

#[derive(Default)]
struct GpuReading {
    watts: Option<f64>,
    /// Bis dahin nicht erneut messen
    next: Option<Instant>,
}

impl PowerMeter {
    pub fn new() -> Self {
        PowerMeter { cpu: cpu::Meter::new(), gpu: Arc::default(), gpu_busy: Arc::default() }
    }

    /// Mittlerer Verbrauch des Prozessors seit dem vorigen Aufruf; der erste Aufruf liefert noch nichts.
    pub fn cpu_watts(&mut self) -> Option<f64> {
        self.cpu.watts().filter(|w| plausible(*w))
    }

    /// Letzter Messwert der Nvidia-Karten zusammen. `active`: Die Grafikkarte rechnet gerade für die App. Sonst wird sie
    /// nicht gefragt, denn die Abfrage selbst würde eine schlafende Karte im Notebook wecken. Wartet nie auf die Messung.
    pub fn gpu_watts(&mut self, active: bool) -> Option<f64> {
        let mut g = self.gpu.lock().unwrap();
        if !active {
            *g = GpuReading::default();
            return None;
        }
        let due = g.next.map_or(true, |t| Instant::now() >= t);
        if due && !self.gpu_busy.swap(true, Ordering::SeqCst) {
            let (gpu, busy) = (self.gpu.clone(), self.gpu_busy.clone());
            tokio::spawn(async move {
                let watts = nvidia_smi().await;
                let next = Instant::now() + if watts.is_some() { GPU_INTERVAL } else { GPU_RETRY };
                *gpu.lock().unwrap() = GpuReading { watts, next: Some(next) };
                busy.store(false, Ordering::SeqCst);
            });
        }
        g.watts
    }
}

impl Default for PowerMeter {
    fn default() -> Self {
        Self::new()
    }
}

/// Manche Rechner (z. B. virtuelle) haben den Zähler, er bleibt aber bei 0.
fn plausible(watts: f64) -> bool {
    watts.is_finite() && watts > 0.0 && watts < 5000.0
}

async fn nvidia_smi() -> Option<f64> {
    // Unter Windows legt der Treiber das Programm in den Systemordner: fester Pfad statt Suche
    #[cfg(windows)]
    let mut cmd = {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let root = std::env::var_os("SystemRoot")?;
        let mut c = tokio::process::Command::new(std::path::Path::new(&root).join("System32").join("nvidia-smi.exe"));
        c.creation_flags(CREATE_NO_WINDOW);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = tokio::process::Command::new("nvidia-smi");
    cmd.args(["--query-gpu=power.draw", "--format=csv,noheader,nounits"]).stdin(std::process::Stdio::null()).kill_on_drop(true);
    let out = tokio::time::timeout(GPU_TIMEOUT, cmd.output()).await.ok()?.ok()?;
    out.status.success().then(|| parse_nvidia_smi(&String::from_utf8_lossy(&out.stdout))).flatten()
}

/// Eine Zeile je Karte, z. B. `163.42`; Karten ohne Messung melden `[N/A]`. Summe aller Karten.
fn parse_nvidia_smi(text: &str) -> Option<f64> {
    let v: Vec<f64> = text.lines().filter_map(|l| l.trim().parse().ok()).filter(|w| plausible(*w)).collect();
    (!v.is_empty()).then(|| v.iter().sum())
}

/// Zähler des ganzen Prozessors, z. B. `RAPL_Package0_PKG`. Die übrigen (`_PP0` Kerne, `_PP1` Grafikeinheit) sind darin
/// schon enthalten, `_DRAM` ist der Arbeitsspeicher.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_package(instance: &str) -> bool {
    instance.to_ascii_uppercase().ends_with("_PKG")
}

#[cfg(windows)]
mod cpu {
    use windows_sys::Win32::System::Performance::{
        PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW, PDH_FMT_COUNTERVALUE_ITEM_W,
        PDH_FMT_DOUBLE,
    };

    const PDH_MORE_DATA: u32 = 0x8000_07D2;

    /// Handles als Zahl gespeichert, damit die Steuerung (async, Send) sie über `await` hinweg halten darf.
    /// 0: Diesen Zähler gibt es auf dem Rechner nicht.
    pub struct Meter {
        query: usize,
        counter: usize,
    }

    impl Meter {
        pub fn new() -> Self {
            let none = Meter { query: 0, counter: 0 };
            // Englischer Name: gilt auf jedem Windows, egal in welcher Sprache
            let path: Vec<u16> = r"\Energy Meter(*)\Power".encode_utf16().chain(Some(0)).collect();
            // SAFETY: Null ist für beide Handles ein gültiger Anfangswert; Windows schreibt sie nur bei Erfolg.
            let (mut query, mut counter) = unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
            // SAFETY: Zeiger auf lokale Variablen bzw. den mit 0 beendeten Pfad.
            unsafe {
                if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
                    return none;
                }
                if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 {
                    PdhCloseQuery(query);
                    return none;
                }
                PdhCollectQueryData(query);
            }
            Meter { query: query as usize, counter: counter as usize }
        }

        pub fn watts(&mut self) -> Option<f64> {
            if self.query == 0 {
                return None;
            }
            // SAFETY: Handles aus `new`. Der Puffer ist mindestens so groß wie angegeben und für die Einträge
            // ausgerichtet; Namen und Einträge liegen darin und werden nur gelesen, solange er lebt.
            unsafe {
                if PdhCollectQueryData(self.query as _) != 0 {
                    return None;
                }
                let (mut bytes, mut count) = (0u32, 0u32);
                if PdhGetFormattedCounterArrayW(self.counter as _, PDH_FMT_DOUBLE, &mut bytes, &mut count, std::ptr::null_mut()) != PDH_MORE_DATA {
                    return None;
                }
                let mut buf = vec![0u64; (bytes as usize).div_ceil(8)];
                let items = buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
                if PdhGetFormattedCounterArrayW(self.counter as _, PDH_FMT_DOUBLE, &mut bytes, &mut count, items) != 0 {
                    return None;
                }
                let mut sum = None;
                for item in std::slice::from_raw_parts(items, count as usize) {
                    let len = (0..).take_while(|i| *item.szName.add(*i) != 0).count();
                    let name = String::from_utf16_lossy(std::slice::from_raw_parts(item.szName, len));
                    // Status 0 und 1: gültiger (neuer) Wert. Einheit: Milliwatt
                    if super::is_package(&name) && item.FmtValue.CStatus <= 1 {
                        sum = Some(sum.unwrap_or(0.0) + item.FmtValue.Anonymous.doubleValue / 1000.0);
                    }
                }
                sum
            }
        }
    }

    impl Drop for Meter {
        fn drop(&mut self) {
            if self.query != 0 {
                // SAFETY: gültiges Handle aus `new`, wird nur hier geschlossen (der Zähler mit ihm).
                unsafe { PdhCloseQuery(self.query as _) };
            }
        }
    }
}

#[cfg(not(windows))]
mod cpu {
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    /// Zähler je Prozessor: Energie in Mikrojoule, läuft bei `max` über
    struct Package {
        file: PathBuf,
        max: u64,
        last: Option<(u64, Instant)>,
    }

    pub struct Meter(Vec<Package>);

    fn number(p: &Path) -> Option<u64> {
        std::fs::read_to_string(p).ok()?.trim().parse().ok()
    }

    impl Meter {
        pub fn new() -> Self {
            Self::from_dir(Path::new("/sys/class/powercap"))
        }

        /// Ganze Prozessoren heißen `package-0`, …; ihre Teile (`core`, `uncore`, `dram`) sind darin enthalten.
        pub fn from_dir(dir: &Path) -> Self {
            let list = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
            Meter(
                list.filter(|p| std::fs::read_to_string(p.join("name")).is_ok_and(|n| n.starts_with("package-")))
                    // Dieselben Zähler gibt es manchmal doppelt (`intel-rapl-mmio`)
                    .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("intel-rapl:")))
                    .filter_map(|p| Some(Package { max: number(&p.join("max_energy_range_uj"))?, file: p.join("energy_uj"), last: None }))
                    .collect(),
            )
        }

        pub fn watts(&mut self) -> Option<f64> {
            let mut sum = None;
            for p in &mut self.0 {
                let now = number(&p.file).map(|e| (e, Instant::now()));
                if let (Some((e0, t0)), Some((e1, t1))) = (p.last, now) {
                    let secs = t1.duration_since(t0).as_secs_f64();
                    if secs > 0.0 {
                        sum = Some(sum.unwrap_or(0.0) + super::used(e0, e1, p.max) as f64 / 1e6 / secs);
                    }
                }
                p.last = now;
            }
            sum
        }
    }

    #[test]
    fn reads_packages_only() {
        let dir = std::env::temp_dir().join(format!("qah-power-{}", std::process::id()));
        for (d, name) in [("intel-rapl:0", "package-0"), ("intel-rapl:0:0", "core"), ("intel-rapl:1", "psys"), ("intel-rapl-mmio:0", "package-0")] {
            let d = dir.join(d);
            std::fs::create_dir_all(&d).unwrap();
            for (f, v) in [("name", name), ("energy_uj", "1000000"), ("max_energy_range_uj", "262143328850")] {
                std::fs::write(d.join(f), format!("{v}\n")).unwrap();
            }
        }
        let mut m = Meter::from_dir(&dir);
        assert_eq!(m.0.len(), 1);
        assert_eq!(m.watts(), None, "erste Messung: noch kein Verbrauch");
        std::fs::write(dir.join("intel-rapl:0/energy_uj"), "9000000\n").unwrap();
        m.0[0].last = m.0[0].last.map(|(e, t)| (e, t - std::time::Duration::from_secs(4)));
        let w = m.watts().unwrap();
        assert!((1.9..=2.0).contains(&w), "8 J in gut 4 s: {w}");
        std::fs::remove_file(dir.join("intel-rapl:0/energy_uj")).unwrap();
        assert_eq!(m.watts(), None, "nicht lesbar (nur root)");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Verbrauchte Energie zwischen zwei Zählerständen, auch über den Überlauf hinweg
#[cfg_attr(windows, allow(dead_code))]
fn used(before: u64, after: u64, max: u64) -> u64 {
    if after >= before { after - before } else { max.saturating_sub(before) + after }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvidia_smi_output() {
        assert_eq!(parse_nvidia_smi("163.42\r\n"), Some(163.42));
        assert_eq!(parse_nvidia_smi("100.50\n[N/A]\n49.50\n"), Some(150.0), "mehrere Karten zusammen");
        assert_eq!(parse_nvidia_smi("[Not Supported]\n"), None);
        assert_eq!(parse_nvidia_smi(""), None);
    }

    #[test]
    fn only_whole_processors_count() {
        assert!(is_package("RAPL_Package0_PKG"));
        for other in ["RAPL_Package0_PP0", "RAPL_Package0_PP1", "RAPL_Package0_DRAM", "_Total"] {
            assert!(!is_package(other), "{other}");
        }
    }

    #[test]
    fn counter_overflow_and_plausible_values() {
        assert_eq!(used(10, 25, 100), 15);
        assert_eq!(used(90, 5, 100), 15);
        assert!(plausible(4.3) && !plausible(0.0) && !plausible(f64::NAN) && !plausible(1e9));
    }

    /// Die echte Abfrage des Systems: Es gibt einen glaubwürdigen Wert oder keinen (virtuelle Rechner), nie einen Absturz.
    #[test]
    fn system_query_works() {
        let mut m = PowerMeter::new();
        for _ in 0..3 {
            std::thread::sleep(Duration::from_millis(400));
            let w = m.cpu_watts();
            println!("Prozessor: {w:?} W");
            assert!(w.map_or(true, plausible));
        }
    }

    #[tokio::test]
    async fn resting_graphics_card_is_not_asked() {
        let mut m = PowerMeter::new();
        m.gpu.lock().unwrap().watts = Some(120.0);
        assert_eq!(m.gpu_watts(false), None);
        assert!(!m.gpu_busy.load(Ordering::SeqCst));
        assert_eq!(m.gpu_watts(true), None, "alter Wert ist weg");
    }
}
