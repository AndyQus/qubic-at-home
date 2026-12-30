//! Qubic@home – Computer-App (Windows, Linux).
//! Aufbau: Befehle für die Oberfläche, Symbol neben der Uhr. Der Motor (Miner steuern, Auszahlungen) liegt im
//! gemeinsamen Programmkern `qubic_at_home_core`, den auch der Server-Dienst benutzt. Dazu kommt „Meine Rechner“:
//! gemietete Server (Installation per SSH, `ssh.rs`) und PCs im eigenen Netzwerk (Kopplung per Code), beide
//! ferngesteuert über HTTPS. Umgekehrt kann sich dieser PC selbst von einem anderen PC steuern lassen (`host_*`).

mod servers;
mod ssh;

use qubic_at_home_core::engine::{self, Core};
use qubic_at_home_core::host::config::AgentConfig;
use qubic_at_home_core::host::{self, server as host_server, tls};
use qubic_at_home_core::keys::DeviceKey;
use qubic_at_home_core::payouts::Payout;
use qubic_at_home_core::remote::{self, RemoteClient, API_VERSION, DEFAULT_PORT};
use qubic_at_home_core::settings::{self, Mode, Settings};
use serde::Deserialize;
use serde_json::{json, Value};
use servers::Server;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::path::BaseDirectory;
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

pub struct AppState {
    core: Arc<Core>,
    /// Gemietete Server, die diese App steuert
    servers: Mutex<Vec<Server>>,
    /// Eigener Schlüssel für die Fernsteuerung (unabhängig vom Geräteschlüssel beim Qubic@home-Server,
    /// der sich beim Moduswechsel ändert)
    remote_key: DeviceKey,
    clients: Mutex<HashMap<String, Arc<RemoteClient>>>,
    /// Schnittstelle, über die andere PCs im eigenen Netzwerk diesen PC steuern (nur wenn eingeschaltet)
    host: tokio::sync::Mutex<Option<Host>>,
    /// Letzter Fehler beim Start der Schnittstelle (z. B. Port belegt)
    host_error: Mutex<Option<String>>,
}

/// Laufende Schnittstelle für andere PCs
struct Host {
    shared: Arc<host_server::Shared>,
    task: tauri::async_runtime::JoinHandle<()>,
    port: u16,
}

type Res<T> = Result<T, String>;

impl AppState {
    fn server(&self, id: &str) -> Res<Server> {
        self.servers.lock().unwrap().iter().find(|s| s.id == id).cloned().ok_or_else(|| "unknown_server".into())
    }

    fn client(&self, s: &Server) -> Res<Arc<RemoteClient>> {
        let mut c = self.clients.lock().unwrap();
        if let Some(cl) = c.get(&s.id) {
            return Ok(cl.clone());
        }
        let cl = Arc::new(RemoteClient::new(&s.host, s.port, &s.fingerprint)?);
        c.insert(s.id.clone(), cl.clone());
        Ok(cl)
    }

    async fn remote(&self, id: &str, method: &str, path: &str, body: Option<&Value>) -> Res<Value> {
        let s = self.server(id)?;
        let cl = self.client(&s)?;
        cl.call(&self.remote_key, method, path, body).await
    }

    fn save_servers(&self, list: Vec<Server>) -> Res<()> {
        servers::save(&self.core.dir, &list).map_err(|e| e.to_string())?;
        *self.servers.lock().unwrap() = list;
        Ok(())
    }
}

// ---------- Befehle für die Oberfläche: dieser PC ----------

/// Projektseite mit Quelltext, Anleitungen und Neuigkeiten
const PROJECT_URL: &str = "https://github.com/AndyQus/qubic-at-home";

/// Version der App und Adresse der Projektseite (für „Über diese App“ in den Einstellungen)
#[tauri::command]
fn app_info() -> Value {
    json!({ "version": env!("CARGO_PKG_VERSION"), "projectUrl": PROJECT_URL })
}

/// Öffnet die Projektseite im Standardbrowser. Die Adresse ist fest vorgegeben, die Oberfläche kann keine
/// beliebigen Adressen oder Programme öffnen.
#[tauri::command]
fn open_project_page() -> Res<()> {
    open_in_browser(PROJECT_URL)
}

/// Seite von qubic.li, auf der man sich registriert oder anmeldet (Hinweis unter „Konto bei qubic.li“)
const QUBIC_LI_URL: &str = "https://platform.qubic.li";

/// Öffnet platform.qubic.li im Standardbrowser (feste Adresse, wie oben).
#[tauri::command]
fn open_qubic_li_page() -> Res<()> {
    open_in_browser(QUBIC_LI_URL)
}

/// Rechner von qubic.li: was eine Rechenleistung in it/s ungefähr einbringt (Einstellungen › Info, beim qli-Client)
const QUBIC_LI_EARNINGS_URL: &str = "https://platform.qubic.li/earnings";

/// Öffnet den Ertragsrechner von qubic.li im Standardbrowser (feste Adresse, wie oben).
#[tauri::command]
fn open_qubic_li_earnings() -> Res<()> {
    open_in_browser(QUBIC_LI_EARNINGS_URL)
}

/// Projekt, auf dem die Neuronen-Animation beruht (Nennung auf der Seite „Neuronen“)
const CREDIT_URL: &str = "https://github.com/computor-tools/ann-visualizer";

/// Öffnet das Projekt „ann-visualizer“ von Christos Dukakis im Standardbrowser (feste Adresse, wie oben).
#[tauri::command]
fn open_credit_page() -> Res<()> {
    open_in_browser(CREDIT_URL)
}

/// Neuestes veröffentlichtes Release der App (GitHub-API, ohne Entwürfe und Vorabversionen)
const LATEST_RELEASE_API: &str = "https://api.github.com/repos/AndyQus/qubic-at-home/releases/latest";
/// Seite des neuesten Releases mit den Installationsdateien
const LATEST_RELEASE_URL: &str = "https://github.com/AndyQus/qubic-at-home/releases/latest";

/// Versionsnummer wie „v0.1.7“ oder „0.1.7-beta“ in Zahlen zerlegen (Zusätze hinter - oder + zählen nicht)
fn parse_version(v: &str) -> Option<Vec<u64>> {
    let core = v.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next()?;
    core.split('.').map(|p| p.parse().ok()).collect()
}

/// Ist `latest` neuer als `current`? Fehlende Stellen zählen als 0 (0.2 = 0.2.0).
fn is_newer(latest: &str, current: &str) -> bool {
    let (Some(mut a), Some(mut b)) = (parse_version(latest), parse_version(current)) else { return false };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}

/// Gibt es eine neuere Version der App? Fragt das neueste Release bei GitHub ab. Installiert nichts:
/// Die Oberfläche zeigt nur einen Hinweis, herunterladen und installieren macht man selbst.
/// Ergebnis: `{ current, latest, newer }`; Fehler, wenn GitHub nicht erreichbar ist oder es noch kein Release gibt.
#[tauri::command]
async fn app_update(state: State<'_, AppState>) -> Res<Value> {
    let current = env!("CARGO_PKG_VERSION");
    let res = state.core.api.http().get(LATEST_RELEASE_API).header("Accept", "application/vnd.github+json").send().await.map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("github_{}", res.status().as_u16()));
    }
    let v: Value = res.json().await.map_err(|e| e.to_string())?;
    let tag = v["tag_name"].as_str().ok_or("no_release")?;
    let latest = tag.trim_start_matches(['v', 'V']);
    Ok(json!({ "current": current, "latest": latest, "newer": is_newer(latest, current) }))
}

/// Öffnet die Seite des neuesten Releases im Standardbrowser (feste Adresse).
#[tauri::command]
fn open_release_page() -> Res<()> {
    open_in_browser(LATEST_RELEASE_URL)
}

/// Bereiche der Server-Webseite, die direkt geöffnet werden können (Sprungmarke in der Adresse)
const SERVER_TABS: [&str; 4] = ["rangliste", "teams", "weltkarte", "projekte"];

/// Öffnet die Webseite des eingestellten Servers im Standardbrowser, auf Wunsch gleich in einem Bereich.
/// Die Adresse kommt aus den Einstellungen, die Oberfläche wählt nur einen Bereich aus einer festen Liste.
#[tauri::command]
fn open_server_page(state: State<'_, AppState>, tab: Option<String>) -> Res<()> {
    let base = state.core.settings().server_url;
    let base = base.trim().trim_end_matches('/');
    let valid = (base.starts_with("https://") || base.starts_with("http://"))
        && !base.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '`' | '^' | '|'));
    if !valid {
        return Err("Die Serveradresse ist keine gültige Webadresse".into());
    }
    let url = match tab.as_deref() {
        Some(t) if SERVER_TABS.contains(&t) => format!("{base}/#{t}"),
        Some(_) => return Err("Unbekannter Bereich".into()),
        None => format!("{base}/"),
    };
    open_in_browser(&url)
}

fn open_in_browser(url: &str) -> Res<()> {
    #[cfg(target_os = "windows")]
    let mut cmd = std::process::Command::new("explorer");
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut cmd = std::process::Command::new("xdg-open");
    // explorer meldet auch bei Erfolg einen Fehlercode, daher zählt nur, ob der Start geklappt hat
    cmd.arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_state(state: State<'_, AppState>) -> Value {
    state.core.snapshot()
}

#[tauri::command]
fn save_settings(app: AppHandle, state: State<'_, AppState>, settings: Settings) -> Res<Settings> {
    let s = state.core.update_settings(settings)?;
    apply_autostart(&app, s.autostart);
    Ok(s)
}

fn apply_autostart(app: &AppHandle, on: bool) {
    use tauri_plugin_autostart::ManagerExt;
    let m = app.autolaunch();
    let _ = if on { m.enable() } else { m.disable() };
}

/// Erste Einrichtung oder Wechsel des Modus: Gerät beim Server anmelden.
#[tauri::command]
async fn setup(app: AppHandle, state: State<'_, AppState>, mode: Mode, address: Option<String>, project_id: Option<String>, support_dev: Option<bool>) -> Res<Value> {
    let v = state.core.setup(mode, address, project_id, support_dev).await?;
    apply_autostart(&app, state.core.settings().autostart);
    Ok(v)
}

/// Persönliches Token für qubic.li: Zustand (nie das Token selbst), hinterlegen oder entfernen (`token` leer/fehlt).
#[tauri::command]
fn qli_token_status(state: State<'_, AppState>) -> Value {
    state.core.qli_token_status()
}

#[tauri::command]
fn qli_token_set(state: State<'_, AppState>, token: Option<String>) -> Res<Value> {
    state.core.set_qli_token(token)
}

#[tauri::command]
async fn projects(state: State<'_, AppState>) -> Res<Value> {
    let base = state.core.settings().server_url;
    state.core.api.get_verified(&base, "/v1/projects").await
}

#[tauri::command]
async fn server_get(state: State<'_, AppState>, path: String) -> Res<Value> {
    // Nur lesende, öffentliche Pfade
    const ALLOWED: [&str; 9] = ["/v1/network", "/v1/price", "/v1/leaderboard", "/v1/leaderboard?by=team", "/v1/teams", "/v1/map", "/v1/task", "/v1/miner/status", "/health"];
    if !ALLOWED.contains(&path.as_str()) {
        return Err("Pfad nicht erlaubt".into());
    }
    let base = state.core.settings().server_url;
    state.core.api.get(&base, &path).await
}

#[tauri::command]
async fn profile(state: State<'_, AppState>) -> Res<Value> {
    state.core.signed("GET", "/v1/me", None).await
}

#[tauri::command]
async fn update_profile(state: State<'_, AppState>, body: Value) -> Res<Value> {
    state.core.signed("PUT", "/v1/me", Some(&body)).await
}

#[tauri::command]
async fn transfer_code(state: State<'_, AppState>) -> Res<Value> {
    state.core.signed("POST", "/v1/me/transfer-code", Some(&json!({}))).await
}

#[tauri::command]
async fn claim(state: State<'_, AppState>, code: String) -> Res<Value> {
    state.core.signed("POST", "/v1/me/claim", Some(&json!({ "code": code }))).await
}

#[tauri::command]
fn set_enabled(state: State<'_, AppState>, enabled: bool) -> Res<bool> {
    state.core.set_enabled(enabled)
}

/// Pause-Knöpfe der Startseite: `part` "cpu" (Kerne) oder "gpu" (Grafikkarte)
#[tauri::command]
fn set_paused(state: State<'_, AppState>, part: String, paused: bool) -> Res<Settings> {
    state.core.set_paused(&part, paused)
}

#[tauri::command]
fn payout_list(state: State<'_, AppState>) -> Vec<Payout> {
    state.core.ledger.lock().unwrap().entries.iter().rev().cloned().collect()
}

#[tauri::command]
fn export_csv(state: State<'_, AppState>) -> Res<String> {
    let csv = state.core.ledger.lock().unwrap().to_csv();
    let dir = dirs::document_dir().unwrap_or_else(|| state.core.dir.clone()).join("Qubic@home");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("auszahlungen-{}.csv", chrono::Local::now().format("%Y-%m-%d")));
    std::fs::write(&file, csv).map_err(|e| e.to_string())?;
    Ok(file.display().to_string())
}

/// Miner-Verzeichnis sofort neu holen; eine neue qli-Version wird dann gleich installiert.
#[tauri::command]
fn miner_check_now(state: State<'_, AppState>) {
    state.core.request_miner_check();
}

#[tauri::command]
async fn miner_log(state: State<'_, AppState>) -> Res<Vec<String>> {
    Ok(state.core.miner.lock().await.log_tail(40))
}

/// Neue Zeilen des Miner-Protokolls nach Nummer `since` (die Startseite zeigt sie nacheinander an).
#[tauri::command]
async fn miner_feed(state: State<'_, AppState>, since: u64) -> Res<Value> {
    let (seq, lines) = state.core.miner.lock().await.log_since(since);
    Ok(json!({ "seq": seq, "lines": lines }))
}

/// Öffnet ein Konsolenfenster, das die Protokolldatei des Miners live mitlaufen lässt. Ein Fenster an den laufenden
/// Miner selbst anzuhängen geht nicht: Er läuft ohne eigenes Fenster, seine Ausgabe liest die App.
/// Fehler "no_terminal|<Pfad>", wenn unter Linux kein bekanntes Terminal gefunden wird.
#[tauri::command]
fn open_console(state: State<'_, AppState>) -> Res<()> {
    let path = qubic_at_home_core::miner::log_path(&state.core.dir);
    if !path.exists() {
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(&path);
    }
    let p = path.display().to_string();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        let script = format!(
            "$Host.UI.RawUI.WindowTitle = 'Qubic@home - Miner'; Get-Content -LiteralPath '{}' -Encoding UTF8 -Tail 50 -Wait",
            p.replace('\'', "''")
        );
        std::process::Command::new("powershell.exe")
            .args(["-NoLogo", "-NoProfile", "-NoExit", "-Command", &script])
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        // Pfad als eigenes Argument übergeben, nie in den Befehlstext einsetzen
        let script = "printf '\\033]0;Qubic@home - Miner\\007'; tail -n 50 -F \"$1\"";
        let tail = ["sh", "-c", script, "sh", p.as_str()];
        let terminals: [(&str, &[&str]); 6] = [
            ("x-terminal-emulator", &["-e"]),
            ("gnome-terminal", &["--"]),
            ("konsole", &["-e"]),
            ("xfce4-terminal", &["-x"]),
            ("mate-terminal", &["-x"]),
            ("xterm", &["-e"]),
        ];
        for (term, pre) in terminals {
            if std::process::Command::new(term).args(pre).args(tail).spawn().is_ok() {
                return Ok(());
            }
        }
        Err(format!("no_terminal|{p}"))
    }
}

// ---------- Befehle für die Oberfläche: Meine Rechner (gemietete Server) ----------

#[tauri::command]
fn servers_list(state: State<'_, AppState>) -> Vec<Server> {
    state.servers.lock().unwrap().clone()
}

/// Zustand eines Servers. Fehler: "unreachable", "fingerprint_mismatch", "not_paired", "clock", "update_needed".
#[tauri::command]
async fn server_status(state: State<'_, AppState>, id: String) -> Res<Value> {
    let mut v = state.remote(&id, "GET", "/v1/status", None).await?;
    if v["apiVersion"].as_u64() != Some(u64::from(API_VERSION)) {
        return Err("update_needed".into());
    }
    // Worin der Server bei „Für wen“ von diesem PC abweicht (leer = gleich)
    let differs = serde_json::from_value::<Settings>(v["settings"].clone()).map(|remote| settings::recipient_diff(&state.core.settings(), &remote)).unwrap_or_default();
    v["differs"] = json!(differs);
    Ok(v)
}

/// Schritt 1 beim Hinzufügen: Hostschlüssel des Servers lesen, damit der Nutzer ihn bestätigen kann.
#[tauri::command]
async fn ssh_host_key(host: String, ssh_port: u16) -> Res<String> {
    ssh::host_key(host.trim(), ssh_port).await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddRequest {
    name: String,
    host: String,
    ssh_port: u16,
    user: String,
    auth: ssh::Auth,
    sudo_password: Option<String>,
    host_key: String,
    firewall: String,
    port: Option<u16>,
}

/// Pfad zum Server-Programm (Linux x64). Liegt der App bei; zum Entwickeln über AH_AGENT_BINARY.
fn agent_binary(app: &AppHandle) -> Res<Vec<u8>> {
    let path = match std::env::var_os("AH_AGENT_BINARY") {
        Some(p) => std::path::PathBuf::from(p),
        None => app.path().resolve("resources/agent/qubic-at-home-agent-linux-x64", BaseDirectory::Resource).map_err(|e| e.to_string())?,
    };
    std::fs::read(&path).map_err(|_| "no_agent_binary".to_string())
}

/// Schritt 2: Dienst per SSH installieren, koppeln und so einrichten wie diesen PC.
/// Fortschritt als Ereignis "server-install" mit { step, probe? }.
#[tauri::command]
async fn server_add(app: AppHandle, state: State<'_, AppState>, req: AddRequest) -> Res<Value> {
    let binary = agent_binary(&app)?;
    let host = req.host.trim().to_string();
    let port = req.port.filter(|p| *p >= 1024).unwrap_or(DEFAULT_PORT);
    let emit = |step: &str, probe: Option<&ssh::Probe>| {
        let _ = app.emit("server-install", json!({ "step": step, "probe": probe }));
    };
    let installed = ssh::install(
        ssh::Request {
            host: host.clone(),
            ssh_port: req.ssh_port,
            user: req.user.trim().to_string(),
            auth: req.auth,
            sudo_password: req.sudo_password,
            host_key: req.host_key.clone(),
            firewall: req.firewall,
            port,
            owner_key: state.remote_key.public_x(),
            owner_name: servers::pc_name(),
            agent_binary: binary,
        },
        emit,
    )
    .await?;

    // Eintragen (ein vorhandener Eintrag mit derselben Adresse wird ersetzt, z. B. nach Neuinstallation).
    // Ein neuer Rechner bekommt „Für wen“ von diesem PC; nach Neuinstallation bleibt die bisherige Wahl.
    let mut list = state.servers.lock().unwrap().clone();
    let previous = list.iter().find(|s| s.kind == servers::KIND_SSH && s.host == host);
    let follow_pc = previous.map_or(true, Server::follows_pc);
    let id = previous.map(|s| s.id.clone()).unwrap_or_else(|| hex::encode(rand::random::<[u8; 6]>()));
    list.retain(|s| s.id != id);
    let server = Server {
        id: id.clone(),
        kind: servers::KIND_SSH.into(),
        name: servers::clean_name(&req.name, &host),
        host,
        port,
        fingerprint: installed.fingerprint,
        ssh_port: req.ssh_port,
        ssh_user: req.user.trim().to_string(),
        host_key: req.host_key,
        added: chrono::Utc::now().timestamp(),
        follow_pc: Some(follow_pc),
    };
    list.push(server.clone());
    state.save_servers(list)?;
    state.clients.lock().unwrap().remove(&id);

    // Erreichbar? (Firewall des Anbieters kann den Port noch sperren)
    let _ = app.emit("server-install", json!({ "step": "verify" }));
    let mut reachable = Err("unreachable".to_string());
    for _ in 0..8 {
        reachable = state.remote(&id, "GET", "/v1/status", None).await;
        if reachable.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    let mut setup_error = None;
    if reachable.is_ok() {
        let _ = app.emit("server-install", json!({ "step": "setup" }));
        if let Err(e) = setup_like_this_pc(&state, &id).await {
            setup_error = Some(e);
        }
    }
    Ok(json!({
        "server": server,
        "reachable": reachable.is_ok(),
        "error": reachable.err(),
        "setupError": setup_error,
        "firewall": installed.firewall,
        "probe": installed.probe,
    }))
}

/// Richtet den Server so ein wie diesen PC: gleicher Empfänger, Aufteilung und Entwickler-Anteil.
/// Neu beim Qubic@home-Server angemeldet (neuer Geräteschlüssel) wird der Server nur, wenn sich der Empfänger
/// oder der Qubic@home-Server unterscheidet. Aufteilung und Entwickler-Anteil werden nur geändert, wenn sie abweichen.
/// Ergebnis: `{ "registered": bool, "changed": bool }`.
async fn setup_like_this_pc(state: &AppState, id: &str) -> Res<Value> {
    let s = state.core.settings();
    if !s.onboarded {
        return Err("pc_not_setup".into());
    }
    // Ältere App-Versionen auf dem Server schreiben noch Prozent: wie beim Laden in Kerne übersetzen
    let read = |v: &Value| serde_json::from_value::<Settings>(v["settings"].clone()).map(Settings::migrate).map_err(|e| e.to_string());
    let mut st = state.remote(id, "GET", "/v1/status", None).await?;
    let registered = settings::needs_registration(&s, &read(&st)?);
    if registered {
        let body = json!({
            "mode": s.mode,
            "address": s.address,
            "projectId": s.project_id,
            "supportDev": s.support_dev,
            "serverUrl": s.server_url,
        });
        state.remote(id, "POST", "/v1/setup", Some(&body)).await?;
        st = state.remote(id, "GET", "/v1/status", None).await?;
    }
    let remote = read(&st)?;
    let changed = !settings::recipient_diff(&s, &remote).is_empty();
    if changed {
        // Die eigenen Einstellungen des Servers (Kerne, Zeitplan …) bleiben, nur „Für wen“ kommt vom PC.
        let mut rs = st["settings"].clone();
        // Kerne je Empfänger, Entwickler-Kern und Grafikkarte; der Server kürzt die Projekte selbst, wenn er
        // weniger Kerne freigibt. Prozent und Haken für ältere Versionen auf dem Server.
        rs["alloc"] = json!(s.alloc);
        rs["dev_cores"] = json!(s.dev_cores);
        rs["dev_manual"] = json!(s.dev_manual);
        rs["dev_ask"] = json!(s.dev_ask);
        rs["gpu_target"] = json!(s.gpu_target);
        rs["shares"] = json!(s.shares);
        rs["support_dev"] = json!(s.support_dev);
        // Rechnet der PC für ein Projekt und zum Teil für sich, braucht der Server die eigene Adresse für „self“.
        if remote.address.is_none() && s.address.is_some() {
            rs["address"] = json!(s.address);
        }
        state.remote(id, "PUT", "/v1/settings", Some(&rs)).await?;
    }
    Ok(json!({ "registered": registered, "changed": registered || changed }))
}

/// Überträgt „Für wen“ dieses PCs auf alle Rechner der Liste mit Haken „Wie dieser PC“ (`follow_pc`).
/// Rechner ohne Haken bleiben, wie sie sind. Ein nicht erreichbarer Rechner hält die anderen nicht auf.
/// Ergebnis: `{ "ok": n, "fail": n, "errors": { id: Fehler } }`.
#[tauri::command]
async fn servers_sync(state: State<'_, AppState>) -> Res<Value> {
    let ids: Vec<String> = state.servers.lock().unwrap().iter().filter(|s| s.follows_pc()).map(|s| s.id.clone()).collect();
    let (mut ok, mut errors) = (0, serde_json::Map::new());
    for id in ids {
        match setup_like_this_pc(&state, &id).await {
            Ok(_) => ok += 1,
            Err(e) => {
                errors.insert(id, json!(e));
            }
        }
    }
    Ok(json!({ "ok": ok, "fail": errors.len(), "errors": errors }))
}

#[tauri::command]
async fn server_setup_like_pc(state: State<'_, AppState>, id: String) -> Res<Value> {
    setup_like_this_pc(&state, &id).await
}

#[tauri::command]
async fn server_setup(state: State<'_, AppState>, id: String, mode: Mode, address: Option<String>, project_id: Option<String>, support_dev: Option<bool>) -> Res<Value> {
    if address.as_deref().is_some_and(settings::looks_like_seed) {
        return Err("seed".into());
    }
    let body = json!({ "mode": mode, "address": address, "projectId": project_id, "supportDev": support_dev, "serverUrl": state.core.settings().server_url });
    state.remote(&id, "POST", "/v1/setup", Some(&body)).await
}

#[tauri::command]
async fn server_enabled(state: State<'_, AppState>, id: String, enabled: bool) -> Res<Value> {
    state.remote(&id, "POST", "/v1/enabled", Some(&json!({ "enabled": enabled }))).await
}

/// Einstellungen eines Servers speichern. Der Server prüft sie selbst (Kerne, Aufteilung, nie ein Seed).
#[tauri::command]
async fn server_settings(state: State<'_, AppState>, id: String, settings: Value) -> Res<Value> {
    if settings["address"].as_str().is_some_and(settings::looks_like_seed) {
        return Err("seed".into());
    }
    state.remote(&id, "PUT", "/v1/settings", Some(&settings)).await
}

/// Dasselbe auf einem Server. Ältere Dienste kennen den Befehl noch nicht: dann "agent_too_old".
#[tauri::command]
async fn server_miner_check(state: State<'_, AppState>, id: String) -> Res<Value> {
    state.remote(&id, "POST", "/v1/miner/check", Some(&json!({}))).await.map_err(|e| if e == "Unbekannter Pfad" { "agent_too_old".to_string() } else { e })
}

#[tauri::command]
async fn server_log(state: State<'_, AppState>, id: String) -> Res<Value> {
    state.remote(&id, "GET", "/v1/log", None).await
}

#[tauri::command]
fn server_rename(state: State<'_, AppState>, id: String, name: String) -> Res<Vec<Server>> {
    let mut list = state.servers.lock().unwrap().clone();
    let s = list.iter_mut().find(|s| s.id == id).ok_or("unknown_server")?;
    s.name = servers::clean_name(&name, &s.host);
    state.save_servers(list.clone())?;
    Ok(list)
}

/// Haken „Wie dieser PC“ eines Rechners setzen oder entfernen. Nur in der App gespeichert, der Rechner merkt davon nichts.
#[tauri::command]
fn server_follow_pc(state: State<'_, AppState>, id: String, follow: bool) -> Res<Vec<Server>> {
    let mut list = state.servers.lock().unwrap().clone();
    list.iter_mut().find(|s| s.id == id).ok_or("unknown_server")?.follow_pc = Some(follow);
    state.save_servers(list.clone())?;
    Ok(list)
}

/// Server aus der Liste entfernen. Versucht vorher, diesen PC auf dem Server auszutragen.
/// Der Dienst läuft weiter und rechnet weiter; abschalten geht vorher mit „Pause“ oder auf dem Server.
#[tauri::command]
async fn server_remove(state: State<'_, AppState>, id: String) -> Res<Value> {
    let unpaired = state.remote(&id, "POST", "/v1/unpair", Some(&json!({}))).await.is_ok();
    let list: Vec<Server> = state.servers.lock().unwrap().iter().filter(|s| s.id != id).cloned().collect();
    state.save_servers(list)?;
    state.clients.lock().unwrap().remove(&id);
    Ok(json!({ "unpaired": unpaired }))
}

// ---------- Meine Rechner: PC im eigenen Netzwerk per Code hinzufügen ----------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LanRequest {
    name: String,
    /// Rechnername oder IP-Adresse, optional mit `:Port`
    host: String,
    code: String,
}

/// „Rechnername:Port“ trennen. IPv6-Adressen (mehrere Doppelpunkte) bleiben ganz.
fn split_host_port(input: &str) -> (String, u16) {
    let input = input.trim();
    if let Some((h, p)) = input.rsplit_once(':') {
        if !h.contains(':') {
            if let Ok(port) = p.parse::<u16>() {
                return (h.to_string(), port);
            }
        }
    }
    (input.trim_start_matches('[').trim_end_matches(']').to_string(), DEFAULT_PORT)
}

/// Fingerabdruck der eigenen Schnittstelle, falls es sie schon gibt (um das Koppeln mit sich selbst zu erkennen)
fn own_fingerprint(dir: &std::path::Path) -> Option<String> {
    dir.join("tls-cert.der").exists().then(|| tls::load_or_create(dir).ok()).flatten().map(|id| tls::fingerprint(&id.cert))
}

/// Koppelt einen PC, der gerade einen Code anzeigt, und richtet ihn so ein wie diesen PC.
/// Ein vorhandener Eintrag desselben PCs (gleiches Zertifikat oder gleiche Adresse) wird ersetzt.
/// Fehler: "bad_host", "self_pair", dazu die von `remote::pair`.
#[tauri::command]
async fn lan_add(state: State<'_, AppState>, req: LanRequest) -> Res<Value> {
    let (host, port) = split_host_port(&req.host);
    if !ssh::valid_host(&host) {
        return Err("bad_host".into());
    }
    qubic_at_home_core::pairing::normalize(&req.code).ok_or("bad_code_format")?;
    let fingerprint = remote::peek_fingerprint(&host, port).await?;
    if own_fingerprint(&state.core.dir).is_some_and(|own| own == fingerprint) {
        return Err("self_pair".into());
    }
    let paired = remote::pair_with(&state.remote_key, &host, port, &req.code, &servers::pc_name(), fingerprint).await?;

    let mut list = state.servers.lock().unwrap().clone();
    let previous = list.iter().find(|s| s.fingerprint == paired.fingerprint || (s.kind == servers::KIND_LAN && s.host.eq_ignore_ascii_case(&host))).cloned();
    let follow_pc = previous.as_ref().map_or(true, Server::follows_pc);
    let id = previous.as_ref().map(|s| s.id.clone()).unwrap_or_else(|| hex::encode(rand::random::<[u8; 6]>()));
    let fallback = if paired.hostname.is_empty() { host.clone() } else { paired.hostname.clone() };
    let name = match (req.name.trim(), &previous) {
        ("", Some(p)) => p.name.clone(),
        (n, _) => servers::clean_name(n, &fallback),
    };
    list.retain(|s| s.id != id);
    let server = Server {
        id: id.clone(),
        kind: servers::KIND_LAN.into(),
        name,
        host,
        port,
        fingerprint: paired.fingerprint,
        ssh_port: 0,
        ssh_user: String::new(),
        host_key: String::new(),
        added: chrono::Utc::now().timestamp(),
        follow_pc: Some(follow_pc),
    };
    list.push(server.clone());
    state.save_servers(list)?;
    state.clients.lock().unwrap().remove(&id);
    let setup_error = if follow_pc { setup_like_this_pc(&state, &id).await.err() } else { None };
    Ok(json!({ "server": server, "setupError": setup_error }))
}

// ---------- Dieser PC: von einem anderen PC steuern lassen ----------

/// Schnittstelle starten (oder mit neuem Port neu starten). Nur Verbindungen aus dem eigenen Netzwerk.
/// Fehler: "port_in_use|<Port>" oder Text des Systems.
async fn start_host(state: &AppState) -> Res<()> {
    let cfg = AgentConfig::load(&state.core.dir);
    let mut h = state.host.lock().await;
    if h.as_ref().is_some_and(|x| x.port == cfg.port) {
        return Ok(());
    }
    if let Some(old) = h.take() {
        old.task.abort();
    }
    let started = async {
        let id = tls::load_or_create(&state.core.dir)?;
        let acceptor = tls::acceptor(&id)?;
        let listener = host_server::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), cfg.port)).await?;
        let shared = host_server::Shared::new(state.core.clone(), tls::fingerprint(&id.cert), true);
        let task = tauri::async_runtime::spawn(host_server::serve_on(shared.clone(), listener, acceptor));
        Ok::<_, String>(Host { shared, task, port: cfg.port })
    }
    .await;
    *state.host_error.lock().unwrap() = started.as_ref().err().cloned();
    *h = Some(started?);
    Ok(())
}

async fn stop_host(state: &AppState) {
    if let Some(old) = state.host.lock().await.take() {
        old.task.abort();
    }
    *state.host_error.lock().unwrap() = None;
}

/// Zustand für die Oberfläche: eingeschaltet, läuft, Port, Fehler, Restzeit eines Codes, Name, Adresse, gekoppelte PCs.
async fn host_state(state: &AppState) -> Value {
    let cfg = AgentConfig::load(&state.core.dir);
    let h = state.host.lock().await;
    let owners: Vec<Value> = cfg.owners.iter().map(|o| json!({ "key": o.key, "name": o.name, "added": o.added })).collect();
    json!({
        "enabled": cfg.remote,
        "running": h.is_some(),
        "port": cfg.port,
        "error": state.host_error.lock().unwrap().clone(),
        "pairingLeft": h.as_ref().and_then(|x| x.shared.pairing_left()),
        "name": host::hostname(),
        "address": host::lan_address(),
        "owners": owners,
    })
}

#[tauri::command]
async fn host_status(state: State<'_, AppState>) -> Res<Value> {
    Ok(host_state(&state).await)
}

/// Fernsteuerung durch andere PCs ein- oder ausschalten. Eingeschaltet startet die App auch mit Windows,
/// damit der PC erreichbar bleibt (sofern Autostart in den Einstellungen nicht ausgeschaltet ist).
#[tauri::command]
async fn host_set_enabled(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> Res<Value> {
    let mut cfg = AgentConfig::load(&state.core.dir);
    cfg.remote = enabled;
    cfg.save(&state.core.dir).map_err(|e| e.to_string())?;
    if enabled {
        let _ = start_host(&state).await; // Fehler steht im Zustand
        apply_autostart(&app, state.core.settings().autostart);
    } else {
        stop_host(&state).await;
    }
    Ok(host_state(&state).await)
}

/// Kopplungscode anzeigen (schaltet die Fernsteuerung ein). Ergebnis: Zustand samt `code` (ABCD-EFGH-JKMN).
#[tauri::command]
async fn host_pair_start(app: AppHandle, state: State<'_, AppState>) -> Res<Value> {
    let mut cfg = AgentConfig::load(&state.core.dir);
    if !cfg.remote {
        cfg.remote = true;
        cfg.save(&state.core.dir).map_err(|e| e.to_string())?;
    }
    start_host(&state).await?;
    apply_autostart(&app, state.core.settings().autostart);
    let code = state.host.lock().await.as_ref().map(|h| h.shared.start_pairing()).ok_or("host_not_running")?;
    let mut v = host_state(&state).await;
    v["code"] = json!(qubic_at_home_core::pairing::format_code(&code));
    Ok(v)
}

#[tauri::command]
async fn host_pair_stop(state: State<'_, AppState>) -> Res<Value> {
    if let Some(h) = state.host.lock().await.as_ref() {
        h.shared.stop_pairing();
    }
    Ok(host_state(&state).await)
}

/// Einen gekoppelten PC austragen: Er kann diesen PC danach nicht mehr steuern.
#[tauri::command]
async fn host_remove_owner(state: State<'_, AppState>, key: String) -> Res<Value> {
    let mut cfg = AgentConfig::load(&state.core.dir);
    cfg.remove_owner(&key);
    cfg.save(&state.core.dir).map_err(|e| e.to_string())?;
    Ok(host_state(&state).await)
}

// ---------- Start ----------

/// Größte Startgröße des Fensters (logische Pixel, mit Rahmen): ungefähr ein 26-Zoll-Bildschirm (1920 × 1200).
/// Auf sehr breiten Bildschirmen (z. B. 49 Zoll, 32:9) füllt die App so nicht die ganze Breite.
const MAX_START_W: f64 = 1920.0;
const MAX_START_H: f64 = 1200.0;

/// Startgröße: so groß wie der nutzbare Bildschirm (ohne Taskleiste) mit rundum 10 Pixel Abstand, höchstens
/// `MAX_START_W` × `MAX_START_H`, mittig. Ergebnis: (Breite, Höhe, x, y) in physischen Pixeln, inklusive Rahmen.
fn start_rect(area: (i32, i32, u32, u32), scale: f64) -> (u32, u32, i32, i32) {
    let (ax, ay, aw, ah) = area;
    let margin = (10.0 * scale).round() as i64;
    let w = (aw as i64 - 2 * margin).min((MAX_START_W * scale).round() as i64).max(1);
    let h = (ah as i64 - 2 * margin).min((MAX_START_H * scale).round() as i64).max(1);
    let x = ax as i64 + (aw as i64 - w) / 2;
    let y = ay as i64 + (ah as i64 - h) / 2;
    (w as u32, h as u32, x as i32, y as i32)
}

/// Fenster beim Start an den Bildschirm anpassen (siehe `start_rect`).
/// set_size setzt die Innengröße, deshalb werden Titelleiste und Rahmen abgezogen.
fn fit_to_screen(w: &tauri::WebviewWindow) {
    let monitor = w.current_monitor().ok().flatten().or_else(|| w.primary_monitor().ok().flatten());
    // Ohne Angaben zum Bildschirm (z. B. unter Wayland möglich): maximieren statt bei der Startgröße bleiben
    let Some(monitor) = monitor else {
        let _ = w.maximize();
        return;
    };
    let area = monitor.work_area();
    let (frame_w, frame_h) = match (w.outer_size(), w.inner_size()) {
        (Ok(o), Ok(i)) => (o.width.saturating_sub(i.width), o.height.saturating_sub(i.height)),
        _ => (0, 0),
    };
    let (width, height, x, y) = start_rect((area.position.x, area.position.y, area.size.width, area.size.height), monitor.scale_factor());
    let _ = w.set_size(tauri::PhysicalSize::new(width.saturating_sub(frame_w).max(1), height.saturating_sub(frame_h).max(1)));
    let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Liste „Meine Rechner“ laden. Ältere Listen übernehmen dabei den früheren Haken „Auf alle meine Server übertragen“.
fn load_servers(dir: &std::path::Path, core: &Core) -> Vec<Server> {
    let mut list = servers::load(dir);
    if servers::migrate(&mut list, core.settings().sync_servers) {
        let _ = servers::save(dir, &list);
    }
    list
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let dir = settings::data_dir();
    let core = Arc::new(Core::load(dir.clone(), Settings::default));
    let state = AppState {
        servers: Mutex::new(load_servers(&dir, &core)),
        remote_key: DeviceKey::load_or_create_named(&dir, "remote.key").expect("Fernsteuer-Schlüssel"),
        clients: Mutex::new(HashMap::new()),
        host: tokio::sync::Mutex::new(None),
        host_error: Mutex::new(None),
        core: core.clone(),
    };
    // Autostart übergibt --minimized. Ob das Fenster dann trotzdem gleich erscheint, steht in den Einstellungen.
    let autostarted = std::env::args().any(|a| a == "--minimized");
    let start_hidden = autostarted && !core.settings().show_on_autostart;

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--minimized"])))
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_state, save_settings, setup, projects, server_get, profile, update_profile,
            transfer_code, claim, set_enabled, set_paused, payout_list, export_csv, miner_check_now, miner_log, miner_feed, open_console,
            servers_list, server_status, ssh_host_key, server_add, server_setup_like_pc, servers_sync, server_setup,
            server_enabled, server_settings, server_miner_check, server_log, server_rename, server_follow_pc, server_remove, app_info, app_update, open_release_page, open_project_page, open_qubic_li_page, open_qubic_li_earnings, open_credit_page, open_server_page,
            qli_token_status, qli_token_set, lan_add, host_status, host_set_enabled, host_pair_start, host_pair_stop, host_remove_owner
        ])
        .setup(move |app| {
            let open = MenuItem::with_id(app, "open", "Öffnen / Open", true, None::<&str>)?;
            let toggle = MenuItem::with_id(app, "toggle", "Pause / Weiter", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Beenden / Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &toggle, &quit])?;
            let tray = TrayIconBuilder::new().menu(&menu).tooltip("Qubic@home").on_menu_event(|app, e| match e.id.as_ref() {
                "open" => show_main(app),
                "toggle" => {
                    let core = &app.state::<AppState>().core;
                    let _ = core.set_enabled(!core.settings().enabled);
                }
                "quit" => {
                    let h = app.clone();
                    tauri::async_runtime::spawn(async move {
                        h.state::<AppState>().core.stop_miners().await;
                        h.exit(0);
                    });
                }
                _ => {}
            });
            // Linux: Minimieren, Maximieren und Schließen in der Titelleiste. GNOME blendet sonst
            // Minimieren und Maximieren aus, die Einstellung gilt nur für dieses Programm.
            #[cfg(target_os = "linux")]
            if let Some(settings) = gtk::Settings::default() {
                use gtk::prelude::ObjectExt;
                settings.set_property("gtk-decoration-layout", "menu:minimize,maximize,close");
            }
            // Fenster-Icon ausdrücklich setzen: Unter Linux zeigen manche Fenstermanager sonst ein Standardsymbol
            if let (Some(win), Some(icon)) = (app.get_webview_window("main"), app.default_window_icon()) {
                let _ = win.set_icon(icon.clone());
            }
            // Vereinfachtes Logo: Neben der Uhr ist das Symbol nur 16 bis 32 px groß
            tray.icon(tauri::include_image!("icons/32x32.png")).build(app)?;

            // Das Fenster ist anfangs unsichtbar (tauri.conf.json), damit es nicht sichtbar springt
            if let Some(w) = app.get_webview_window("main") {
                fit_to_screen(&w);
                if !start_hidden {
                    let _ = w.show();
                    let _ = w.set_focus(); // in den Vordergrund, auch beim Start mit dem Computer
                }
            }
            let h1 = app.handle().clone();
            let h2 = app.handle().clone();
            tauri::async_runtime::spawn(engine::control_loop(core.clone(), move |st| {
                let _ = h1.emit("status", st.clone());
            }));
            tauri::async_runtime::spawn(engine::rate_loop(core.clone()));
            tauri::async_runtime::spawn(engine::payout_loop(core.clone(), move |amount| {
                let _ = h2.emit("payout", amount.to_string());
            }));
            // Von einem anderen PC steuern lassen: Schnittstelle starten, falls eingeschaltet
            let remote_on = AgentConfig::load(&core.dir).remote;
            if remote_on {
                let h3 = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let _ = start_host(&h3.state::<AppState>()).await;
                });
            }
            // Autostart sicherstellen, auch wenn ein anderer PC diesen eingerichtet hat (dann lief `setup` hier nie)
            if core.settings().onboarded || remote_on {
                apply_autostart(app.handle(), core.settings().autostart);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Schließen = ins Symbol neben der Uhr; Beenden nur über das Menü dort.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("Fehler beim Starten von Qubic@home");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare() {
        assert!(is_newer("0.1.7", "0.1.6"));
        assert!(is_newer("v0.2", "0.1.9"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.1.6", "0.1.6"));
        assert!(!is_newer("v0.1.6", "0.1.6"));
        assert!(!is_newer("0.1.5", "0.1.6"));
        assert!(!is_newer("0.1.6-beta", "0.1.6"));
        assert!(!is_newer("kaputt", "0.1.6"));
    }

    #[test]
    fn big_screen_gets_26_inch_window() {
        // 49 Zoll (5120 × 1440, Taskleiste unten): höchstens 1920 breit, mittig
        let (w, h, x, y) = start_rect((0, 0, 5120, 1392), 1.0);
        assert_eq!((w, h), (1920, 1200));
        assert_eq!((x, y), (1600, 96));
        // Mit Skalierung 150 % zählen logische Pixel
        let (w, h, _, _) = start_rect((0, 0, 7680, 2100), 1.5);
        assert_eq!((w, h), (2880, 1800));
    }

    #[test]
    fn small_screen_keeps_margin() {
        // Laptop 1920 × 1040 nutzbar: wie bisher rundum 10 Pixel Abstand
        let (w, h, x, y) = start_rect((0, 0, 1920, 1040), 1.0);
        assert_eq!((w, h, x, y), (1900, 1020, 10, 10));
        // Zweiter Bildschirm links vom ersten
        let (_, _, x, _) = start_rect((-1920, 0, 1920, 1040), 1.0);
        assert_eq!(x, -1910);
    }
}
