//! Qubic@home-Dienst für Linux-Server ohne Bildschirm.
//!
//! Läuft als systemd-Dienst (`qubic-at-home-agent run`) mit demselben Programmkern wie die App und rechnet
//! selbstständig weiter, auch wenn der PC mit der App aus ist. Die App steuert ihn über HTTPS
//! (siehe `qubic_at_home_core::host`). Auf dem Server selbst gibt es die Konsole `qubic-at-home <befehl>`.

use qubic_at_home_core::engine::{self, Core};
use qubic_at_home_core::host::config::AgentConfig;
use qubic_at_home_core::host::{server, tls};
use qubic_at_home_core::settings::{self, Mode, Settings};
use serde_json::json;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

const HELP: &str = "Qubic@home-Dienst

Benutzung: qubic-at-home <befehl>

  status                     Zeigt, ob und wofür gerade gerechnet wird
  start | stop               Rechnen ein- bzw. ausschalten
  setup --address <ID>       Für die eigene Qubic-Adresse rechnen (niemals den Seed eingeben)
  setup --project <ID>       Für ein Projekt aus der geprüften Liste rechnen
        [--no-dev]           ohne Entwickler-Kern
  threads <N>                Anzahl Kerne, die rechnen dürfen
  dev <N>                    Kerne für den Entwickler (0 = keiner; ab Werk 1 ab 6 freigegebenen Kernen)
  gpu on | off               Grafikkarte mitrechnen lassen (Nvidia über CUDA, AMD je nach Epoche)
  owners                     Zeigt, welche PCs diesen Server steuern dürfen
  unpair --all               Alle PCs austragen (danach ist keine Fernsteuerung mehr möglich)
  remote enable [--port N]   Fernsteuerung einschalten (Standard-Port 7451)
  remote disable             Fernsteuerung ausschalten (nur noch Konsole)
  fingerprint                Fingerabdruck des TLS-Zertifikats (zum Vergleich in der App)
  version                    Programmversion
  run                        Dienst starten (macht systemd)

Für die Kopplung mit der App: pair-owner <schlüssel> [name] (ruft die Installation aus der App auf).";

fn main() {
    // Ohne Angabe den Datenordner des Dienstes verwenden, falls vorhanden
    if std::env::var_os("AH_DATA_DIR").is_none() && std::path::Path::new("/var/lib/qubic-at-home").is_dir() {
        std::env::set_var("AH_DATA_DIR", "/var/lib/qubic-at-home");
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match cli(&args) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("Fehler: {e}");
            1
        }
    };
    std::process::exit(code);
}

fn arg_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(String::as_str)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("Laufzeit")
}

fn cli(args: &[String]) -> Result<(), String> {
    let dir = settings::data_dir();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    match cmd {
        "run" => runtime().block_on(run(dir)),
        "status" => {
            print_status(&dir);
            Ok(())
        }
        "start" | "stop" => {
            let mut s = Settings::load_or(&dir, Settings::server_profile);
            s.enabled = cmd == "start";
            // „start“ heißt: alles rechnet wieder wie eingestellt (auch nach einer Pause einzelner Teile)
            if s.enabled {
                s.cpu_paused = false;
                s.gpu_paused = false;
            }
            s.save(&dir).map_err(|e| e.to_string())?;
            println!("{}", if s.enabled { "Rechnen eingeschaltet." } else { "Rechnen ausgeschaltet." });
            Ok(())
        }
        "threads" => {
            let n: u32 = args.get(1).and_then(|v| v.parse().ok()).ok_or("Bitte eine Zahl angeben, z. B. threads 8")?;
            let mut s = Settings::load_or(&dir, Settings::server_profile);
            s.threads = n;
            s.sanitize();
            s.save(&dir).map_err(|e| e.to_string())?;
            println!("Kerne: {}", s.threads);
            if s.dev_question() {
                println!("Hinweis: Ab 6 Kernen rechnet normalerweise 1 Kern für den Entwickler. Wieder einschalten: qubic-at-home dev 1");
            }
            Ok(())
        }
        "dev" => {
            let n: u32 = args.get(1).and_then(|v| v.parse().ok()).ok_or("Bitte eine Zahl angeben, z. B. dev 1 (0 = keiner)")?;
            let mut s = Settings::load_or(&dir, Settings::server_profile);
            // Selbst eingestellt: gilt auch unter 6 Kernen, die App ändert es nicht mehr von sich aus
            s.dev_cores = n;
            s.dev_manual = true;
            s.sanitize();
            s.save(&dir).map_err(|e| e.to_string())?;
            println!("Kerne für den Entwickler: {} von {}", s.dev_cores, s.threads);
            Ok(())
        }
        "gpu" => {
            let on = match args.get(1).map(String::as_str) {
                Some("on") => true,
                Some("off") => false,
                _ => return Err("Bitte gpu on oder gpu off angeben".into()),
            };
            let mut s = Settings::load_or(&dir, Settings::server_profile);
            s.gpu = on;
            // Ohne Bildschirm gibt es keinen Leerlauf: Die Grafikkarte rechnet, solange der Miner läuft
            s.gpu_idle_only = false;
            s.gpu_pause_fullscreen = false;
            s.save(&dir).map_err(|e| e.to_string())?;
            let found: Vec<String> = qubic_at_home_core::hardware::detect().gpus.into_iter().filter(|g| g.vendor != "other").map(|g| g.name).collect();
            println!("Grafikkarte: {}", if on { "an" } else { "aus" });
            if on {
                println!("Erkannt: {}", if found.is_empty() { "keine Nvidia- oder AMD-Karte (dann rechnet nur die CPU)".to_string() } else { found.join(", ") });
            }
            Ok(())
        }
        "setup" => {
            let core = Core::load(dir, Settings::server_profile);
            let dev = !args.iter().any(|a| a == "--no-dev");
            let (mode, address, project) = if let Some(a) = arg_value(args, "--address") {
                // Seed-Prüfung vor der Umwandlung in Großbuchstaben, sonst würde ein Seed nur als „ungültig“ gemeldet
                if settings::looks_like_seed(a) {
                    return Err("Das ist ein Seed! Niemals den Seed eingeben, nur die öffentliche Adresse.".into());
                }
                (Mode::SelfPayout, Some(a.trim().to_uppercase()), None)
            } else if let Some(p) = arg_value(args, "--project") {
                (Mode::Project, None, Some(p.to_string()))
            } else {
                return Err("setup braucht --address <ID> oder --project <ID>".into());
            };
            let d = runtime().block_on(core.setup(mode, address, project, Some(dev))).map_err(|e| match e.as_str() {
                "seed" => "Das ist ein Seed! Niemals den Seed eingeben, nur die öffentliche Adresse.".to_string(),
                "bad_address" => "Ungültige Qubic-Adresse (60 Großbuchstaben).".to_string(),
                _ => e,
            })?;
            println!("Eingerichtet. Name beim Pool: {}", d["alias"].as_str().unwrap_or("?"));
            Ok(())
        }
        "owners" => {
            let cfg = AgentConfig::load(&dir);
            if cfg.owners.is_empty() {
                println!("Kein PC eingetragen.");
            }
            for o in cfg.owners {
                let when = chrono::DateTime::from_timestamp(o.added, 0).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default();
                println!("{}  {}  (seit {when})", &o.key[..8.min(o.key.len())], o.name);
            }
            Ok(())
        }
        "pair-owner" => {
            let key = args.get(1).ok_or("Schlüssel fehlt")?;
            let name = args.get(2).map(String::as_str).unwrap_or("PC");
            let mut cfg = AgentConfig::load(&dir);
            cfg.add_owner(key, name, chrono::Utc::now().timestamp())?;
            cfg.save(&dir).map_err(|e| e.to_string())?;
            println!("PC eingetragen.");
            Ok(())
        }
        "unpair" => {
            if !args.iter().any(|a| a == "--all") {
                return Err("Bitte `unpair --all` verwenden".into());
            }
            let mut cfg = AgentConfig::load(&dir);
            cfg.owners.clear();
            cfg.save(&dir).map_err(|e| e.to_string())?;
            println!("Alle PCs ausgetragen.");
            Ok(())
        }
        "remote" => {
            let mut cfg = AgentConfig::load(&dir);
            match args.get(1).map(String::as_str) {
                Some("enable") => {
                    cfg.remote = true;
                    if let Some(p) = arg_value(args, "--port") {
                        cfg.port = p.parse().ok().filter(|p| *p >= 1024).ok_or("Port muss eine Zahl ab 1024 sein")?;
                    }
                }
                Some("disable") => cfg.remote = false,
                _ => return Err("remote enable [--port N] oder remote disable".into()),
            }
            cfg.save(&dir).map_err(|e| e.to_string())?;
            println!("Fernsteuerung {} (Port {}). Wirkt nach `systemctl restart qubic-at-home`.", if cfg.remote { "an" } else { "aus" }, cfg.port);
            Ok(())
        }
        "fingerprint" => {
            let id = tls::load_or_create(&dir)?;
            println!("{}", tls::fingerprint(&id.cert));
            Ok(())
        }
        "version" | "--version" => {
            println!("qubic-at-home-agent {} (Schnittstelle {})", env!("CARGO_PKG_VERSION"), qubic_at_home_core::remote::API_VERSION);
            Ok(())
        }
        "help" | "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        other => Err(format!("Unbekannter Befehl: {other}\n\n{HELP}")),
    }
}

/// Der Dienst: Miner steuern, Zustand in status.json schreiben, Schnittstelle für die App bereitstellen.
async fn run(dir: std::path::PathBuf) -> Result<(), String> {
    let core = Arc::new(Core::load(dir.clone(), Settings::server_profile));
    // Einstellungen einmal schreiben, damit die Konsole und der Dienst dieselbe Datei benutzen
    core.store_settings(core.settings())?;
    let cfg = AgentConfig::load(&dir);
    let id = tls::load_or_create(&dir)?;
    let acceptor = tls::acceptor(&id)?;
    let fingerprint = tls::fingerprint(&id.cert);
    let ip = if cfg.remote { IpAddr::V4(Ipv4Addr::UNSPECIFIED) } else { IpAddr::V4(Ipv4Addr::LOCALHOST) };
    let addr = SocketAddr::new(ip, cfg.port);
    println!("Qubic@home-Dienst {} startet. Schnittstelle: https://{addr} (Fingerabdruck {fingerprint})", env!("CARGO_PKG_VERSION"));

    let status_dir = dir.clone();
    let control = tokio::spawn(engine::control_loop(core.clone(), move |st| {
        let v = json!({ "at": chrono::Utc::now().timestamp(), "status": st });
        let tmp = status_dir.join("status.json.tmp");
        if std::fs::write(&tmp, v.to_string()).is_ok() {
            let _ = std::fs::rename(&tmp, status_dir.join("status.json"));
        }
    }));
    tokio::spawn(engine::rate_loop(core.clone()));
    let api = tokio::spawn(server::serve(server::Shared::new(core.clone(), fingerprint, false), addr, acceptor));
    tokio::select! {
        r = api => match r {
            Ok(Err(e)) => return Err(e),
            _ => return Err("Schnittstelle beendet".into()),
        },
        _ = control => return Err("Steuer-Takt beendet".into()),
        _ = shutdown_signal() => {}
    }
    core.stop_miners().await;
    println!("Beendet.");
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("Signal");
        tokio::select! {
            _ = term.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}

fn print_status(dir: &std::path::Path) {
    let s = Settings::load_or(dir, Settings::server_profile);
    let status: serde_json::Value = std::fs::read_to_string(dir.join("status.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let st = &status["status"];
    let age = status["at"].as_i64().map(|t| chrono::Utc::now().timestamp() - t);
    let alive = age.is_some_and(|a| a < 30);
    println!("Dienst:      {}", if alive { "läuft" } else { "läuft nicht (systemctl status qubic-at-home)" });
    println!("Rechnen:     {}", if s.enabled { "eingeschaltet" } else { "ausgeschaltet" });
    if alive {
        let reason = st["reason"].as_str().unwrap_or("");
        let running = st["running"].as_bool().unwrap_or(false);
        // Die Kerne rechnen, aber der erste Auftrag ist noch nicht fertig: Bis dahin hat der qli-Client keinen Messwert
        let first_job = reason == "status.running"
            && st["cpu_rate"].is_null()
            && st["parts"].as_array().is_some_and(|l| l.iter().any(|p| p["gpu"] != true && p["state"] == "working"));
        let text = match (reason, running) {
            ("status.running", false) => "will rechnen, Miner läuft noch nicht (siehe Fehler)",
            _ if first_job => "rechnet, erster Messwert meist nach 20 bis 25 Minuten",
            _ => reason_text(reason),
        };
        println!("Zustand:     {text}");
        println!("Kerne:       {} (eingestellt: {})", st["threads"].as_u64().unwrap_or(0), s.threads);
        if s.gpu {
            let why = st["gpu_reason"].as_str().map(reason_text).unwrap_or("eingeschaltet, ruht gerade");
            println!("Grafikkarte: {}", if st["gpu"].as_bool().unwrap_or(false) { "rechnet mit".to_string() } else { format!("ruht ({why})") });
        }
        if let Some(r) = st["rate"].as_f64() {
            println!("Leistung:    {r:.0} it/s");
        }
        // Je Empfänger ein Miner: für wen, mit wie vielen Kernen (oder Grafikkarte), was er gerade tut
        for p in st["parts"].as_array().into_iter().flatten() {
            let who = match p["target"].as_str().unwrap_or("?") {
                "self" => "ich".to_string(),
                "developer" => "Entwickler".to_string(),
                id => format!("Projekt {id}"),
            };
            let what = if p["gpu"] == true { "Grafikkarte".to_string() } else { format!("{} Kerne", p["threads"].as_u64().unwrap_or(0)) };
            let state = match p["state"].as_str() {
                Some("working") => "rechnet",
                Some("waiting") => "in der Warteschlange bei qubic.li",
                Some("waiting_long") => "seit über 30 Min. keine Arbeit vom Pool",
                Some("no_gateway") => "kein Platz beim Verteiler von qubic.li (voll oder nicht erreichbar)",
                Some("no_worker") => "kein Rechenprozess",
                _ => "startet",
            };
            let rate = p["rate"].as_f64().map(|r| format!(", {r:.0} it/s")).unwrap_or_default();
            let since = p["waiting_seconds"].as_u64().filter(|s| *s >= 60).map(|s| format!(", ohne Arbeit seit {}", duration(s))).unwrap_or_default();
            println!("Rechnet für: {who} – {what}, {state}{since}{rate}");
        }
        if let Some(run) = st["today"]["running_seconds"].as_u64().filter(|s| *s >= 60) {
            println!("Heute:       {} gerechnet von {} Laufzeit", duration(st["today"]["working_seconds"].as_u64().unwrap_or(0)), duration(run));
        }
        if let Some(v) = st["miner_version"].as_str() {
            let target = st["miner_target"].as_str().filter(|t| *t != v);
            match target {
                Some(t) => println!("qli-Client:  {v} (neue Version {t} wird installiert)"),
                None => println!("qli-Client:  {v}"),
            }
        }
        if let Some(e) = st["error"].as_str() {
            println!("Fehler:      {e}");
        }
    }
    let who = match s.mode {
        Mode::SelfPayout => s.address.as_deref().map(|a| format!("eigene Adresse {}…{}", &a[..6], &a[a.len() - 4..])),
        Mode::Project => s.project_id.as_deref().map(|p| format!("Projekt {p}")),
    };
    println!("Empfänger:   {}", who.unwrap_or_else(|| "noch nicht eingerichtet (qubic-at-home setup …)".into()));
    for a in &s.alloc {
        println!("             + {} mit {} Kern(en)", if a.target == "self" { "eigene Adresse".to_string() } else { format!("Projekt {}", a.target) }, a.cores);
    }
    println!("Entwickler:  {} Kern(e)", s.dev_cores);
    let cfg = AgentConfig::load(dir);
    println!("Fernsteuerung: {} (Port {}, {} PC(s) eingetragen)", if cfg.remote { "an" } else { "aus" }, cfg.port, cfg.owners.len());
}

/// Dauer als „3 Std 10 Min“ bzw. „12 Min“
fn duration(seconds: u64) -> String {
    let (h, m) = (seconds / 3600, seconds % 3600 / 60);
    if h > 0 { format!("{h} Std {m} Min") } else { format!("{m} Min") }
}

fn reason_text(key: &str) -> &str {
    match key {
        "status.running" => "rechnet",
        "status.waiting_pool" => "läuft, in der Warteschlange bei qubic.li",
        "status.no_gateway" => "läuft, kein Platz beim Verteiler von qubic.li (voll oder nicht erreichbar)",
        "status.waiting_pool_long" => "läuft, seit über 30 Min. keine Arbeit vom Pool: Einstellungen im qubic.li-Konto prüfen (z. B. Modus des Tokens)",
        "status.split" => "Aufteilung geändert",
        "status.no_worker" => "läuft, aber kein Rechenprozess (siehe Log)",
        "status.paused_user" => "pausiert",
        "status.paused_cpu" => "Kerne pausiert",
        "status.paused_gpu" => "Grafikkarte pausiert",
        "status.gpu_off" => "Grafikkarte aus",
        "status.gpu_fullscreen" => "Programm im Vollbild",
        "status.gpu_after_fullscreen" => "wartet nach Vollbild-Programm",
        "status.gpu_waiting_idle" => "wartet, bis der PC frei ist",
        "status.setup" => "noch nicht eingerichtet",
        "status.unsupported" => "Prozessor wird nicht unterstützt (AVX2 fehlt)",
        "status.outside_schedule" => "außerhalb des Zeitplans",
        "status.high_load" => "Pause: andere Programme brauchen den Server",
        "status.starting" => "startet",
        other => other,
    }
}
