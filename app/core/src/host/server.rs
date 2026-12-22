//! HTTPS-Schnittstelle für die steuernde App. Jede Anfrage muss von einem eingetragenen Besitzer signiert sein,
//! außer `/v1/pair` (Kopplung per Code, siehe `pairing.rs`).
//!
//! | Methode | Pfad          | Zweck                                                     |
//! | ------- | ------------- | --------------------------------------------------------- |
//! | GET     | /v1/status    | Zustand, Hardware, Einstellungen, Version                  |
//! | POST    | /v1/enabled   | Rechnen ein/aus: `{ "enabled": bool }`                    |
//! | PUT     | /v1/settings  | Einstellungen ändern (gleiche Regeln wie in der App)      |
//! | POST    | /v1/setup     | Für wen rechnen: `{ mode, address, projectId, supportDev, serverUrl }` |
//! | GET     | /v1/log       | Letzte Zeilen des Miners                                  |
//! | POST    | /v1/unpair    | Den eigenen Schlüssel austragen                           |
//! | POST    | /v1/pair      | Mit Code koppeln: `{ name, proof }`, signiert mit dem neuen Schlüssel |

use super::config::AgentConfig;
use crate::engine::Core;
use crate::pairing::{self, PairError, Pending};
use crate::remote::{self, AuthError, ReplayGuard, API_VERSION};
use crate::settings::{Mode, Settings};
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::{Bytes, Incoming};
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio_rustls::TlsAcceptor;

const MAX_BODY: usize = 64 * 1024;
const MAX_CONNECTIONS: usize = 32;
/// Nach so vielen Fehlversuchen einer IP in 10 Minuten wird sie 10 Minuten gesperrt
const MAX_FAILURES: u32 = 20;
const FAILURE_WINDOW: Duration = Duration::from_secs(600);

pub struct Shared {
    pub core: Arc<Core>,
    /// Fingerabdruck des eigenen Zertifikats (für die Kopplung per Code)
    fingerprint: String,
    /// Nur Verbindungen aus dem eigenen Netzwerk annehmen (Computer-App; der Server-Dienst steht im Internet)
    lan_only: bool,
    /// Angezeigter Kopplungscode, auf den gewartet wird
    pub pairing: Mutex<Option<Pending>>,
    replay: Mutex<ReplayGuard>,
    failures: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

impl Shared {
    pub fn new(core: Arc<Core>, fingerprint: String, lan_only: bool) -> Arc<Shared> {
        Arc::new(Shared {
            core,
            fingerprint,
            lan_only,
            pairing: Mutex::new(None),
            replay: Mutex::new(ReplayGuard::default()),
            failures: Mutex::new(HashMap::new()),
        })
    }

    /// Neuen Kopplungscode erzeugen (ein älterer verfällt). Ergebnis: der Code ohne Bindestriche.
    pub fn start_pairing(&self) -> String {
        let code = pairing::new_code();
        *self.pairing.lock().unwrap() = Some(Pending::new(code.clone()));
        code
    }

    pub fn stop_pairing(&self) {
        *self.pairing.lock().unwrap() = None;
    }

    /// Wartet gerade ein gültiger Code? Ergebnis: Restsekunden.
    pub fn pairing_left(&self) -> Option<u64> {
        self.pairing.lock().unwrap().as_ref().filter(|p| p.active()).map(Pending::seconds_left)
    }

    fn blocked(&self, ip: IpAddr) -> bool {
        let mut f = self.failures.lock().unwrap();
        f.retain(|_, (_, since)| since.elapsed() < FAILURE_WINDOW);
        f.get(&ip).is_some_and(|(n, _)| *n >= MAX_FAILURES)
    }

    fn fail(&self, ip: IpAddr) {
        let mut f = self.failures.lock().unwrap();
        let e = f.entry(ip).or_insert((0, Instant::now()));
        e.0 += 1;
    }
}

/// Port belegen. Fehler: "port_in_use|<Port>" oder Text des Systems.
pub async fn bind(addr: SocketAddr) -> Result<tokio::net::TcpListener, String> {
    tokio::net::TcpListener::bind(addr).await.map_err(|e| {
        if e.kind() == std::io::ErrorKind::AddrInUse { format!("port_in_use|{}", addr.port()) } else { format!("Port {addr} nicht verfügbar: {e}") }
    })
}

/// Nimmt Verbindungen an, bis der Prozess endet.
pub async fn serve(shared: Arc<Shared>, addr: SocketAddr, acceptor: TlsAcceptor) -> Result<(), String> {
    let listener = bind(addr).await?;
    serve_on(shared, listener, acceptor).await;
    Ok(())
}

/// Nimmt Verbindungen auf einem belegten Port an. Endet nie; zum Beenden die Aufgabe abbrechen.
pub async fn serve_on(shared: Arc<Shared>, listener: tokio::net::TcpListener, acceptor: TlsAcceptor) {
    let slots = Arc::new(tokio::sync::Semaphore::new(MAX_CONNECTIONS));
    loop {
        let (tcp, peer) = match listener.accept().await {
            Ok(x) => x,
            Err(_) => {
                tokio::time::sleep(Duration::from_millis(100)).await; // z. B. keine Dateien mehr frei: nicht im Kreis drehen
                continue;
            }
        };
        if shared.lan_only && !super::is_local(peer.ip()) {
            continue; // Computer-App: nur aus dem eigenen Netzwerk
        }
        let Ok(permit) = slots.clone().try_acquire_owned() else { continue }; // zu viele Verbindungen: sofort schließen
        let acceptor = acceptor.clone();
        let shared = shared.clone();
        tokio::spawn(async move {
            let _permit = permit;
            let Ok(Ok(tls)) = tokio::time::timeout(Duration::from_secs(10), acceptor.accept(tcp)).await else { return };
            let service = hyper::service::service_fn(move |req| {
                let shared = shared.clone();
                async move { Ok::<_, std::convert::Infallible>(handle(shared, peer.ip(), req).await) }
            });
            let conn = hyper::server::conn::http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(Duration::from_secs(10))
                .serve_connection(TokioIo::new(tls), service);
            let _ = tokio::time::timeout(Duration::from_secs(120), conn).await;
        });
    }
}

fn reply(status: StatusCode, body: Value) -> Response<Full<Bytes>> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .header("cache-control", "no-store")
        .body(Full::new(Bytes::from(body.to_string())))
        .unwrap()
}

fn err(status: StatusCode, msg: &str) -> Response<Full<Bytes>> {
    reply(status, json!({ "error": msg }))
}

async fn handle(shared: Arc<Shared>, ip: IpAddr, req: Request<Incoming>) -> Response<Full<Bytes>> {
    if shared.blocked(ip) {
        return err(StatusCode::TOO_MANY_REQUESTS, "Zu viele Fehlversuche, bitte später erneut versuchen");
    }
    let method = req.method().clone();
    let path = req.uri().path_and_query().map(|p| p.as_str().to_string()).unwrap_or_else(|| "/".into());
    let header = |n: &str| req.headers().get(n).and_then(|v| v.to_str().ok()).map(str::to_string);
    let (key, ts, nonce, sig) = (header(remote::H_KEY), header(remote::H_TS), header(remote::H_NONCE), header(remote::H_SIG));
    let body = match Limited::new(req.into_body(), MAX_BODY).collect().await {
        Ok(b) => b.to_bytes(),
        Err(_) => return err(StatusCode::PAYLOAD_TOO_LARGE, "Anfrage zu groß"),
    };
    let Ok(body_text) = std::str::from_utf8(&body) else { return err(StatusCode::BAD_REQUEST, "Ungültiger Text") };
    let now = chrono::Utc::now().timestamp();

    // Kopplung per Code: Der Absender ist noch kein Besitzer, muss aber den Schlüssel besitzen, den er eintragen lässt
    if method == Method::POST && path == "/v1/pair" {
        return pair(&shared, ip, &path, body_text, key, ts, nonce, sig, now);
    }

    let cfg = AgentConfig::load(&shared.core.dir); // jedes Mal neu: `qubic-at-home unpair --all` wirkt sofort
    let auth = shared.replay.lock().unwrap().check(&cfg.owner_keys(), method.as_str(), &path, body_text, key.as_deref(), ts.as_deref(), nonce.as_deref(), sig.as_deref(), now);
    let caller = match auth {
        Ok(k) => k,
        Err(e) => {
            shared.fail(ip);
            let msg = match e {
                AuthError::Clock => "clock",
                AuthError::UnknownKey => "not_paired",
                _ => "unauthorized",
            };
            return err(StatusCode::UNAUTHORIZED, msg);
        }
    };
    let json_body = || serde_json::from_str::<Value>(if body_text.is_empty() { "{}" } else { body_text });
    let core = &shared.core;

    match (method, path.as_str()) {
        (Method::GET, "/v1/status") => {
            let mut v = core.snapshot();
            v["apiVersion"] = json!(API_VERSION);
            v["hostname"] = json!(super::hostname());
            v["os"] = json!(std::env::consts::OS);
            reply(StatusCode::OK, v)
        }
        (Method::POST, "/v1/enabled") => match json_body().ok().and_then(|v| v["enabled"].as_bool()) {
            Some(on) => match core.set_enabled(on) {
                Ok(on) => reply(StatusCode::OK, json!({ "enabled": on })),
                Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e),
            },
            None => err(StatusCode::BAD_REQUEST, "enabled fehlt"),
        },
        (Method::PUT, "/v1/settings") => match serde_json::from_str::<Settings>(body_text) {
            Ok(s) => match core.update_settings(s) {
                Ok(s) => reply(StatusCode::OK, json!(s)),
                Err(e) => err(StatusCode::BAD_REQUEST, &e),
            },
            Err(e) => err(StatusCode::BAD_REQUEST, &format!("Ungültige Einstellungen: {e}")),
        },
        (Method::POST, "/v1/setup") => {
            let Ok(v) = json_body() else { return err(StatusCode::BAD_REQUEST, "Ungültiges JSON") };
            let mode: Mode = match serde_json::from_value(v["mode"].clone()) {
                Ok(m) => m,
                Err(_) => return err(StatusCode::BAD_REQUEST, "mode fehlt"),
            };
            if let Some(url) = v["serverUrl"].as_str() {
                if !(url.starts_with("https://") || url.starts_with("http://")) || url.len() > 200 {
                    return err(StatusCode::BAD_REQUEST, "serverUrl ungültig");
                }
                let mut s = core.settings();
                s.server_url = url.trim_end_matches('/').to_string();
                if let Err(e) = core.store_settings(s) {
                    return err(StatusCode::INTERNAL_SERVER_ERROR, &e);
                }
            }
            let address = v["address"].as_str().map(str::to_string);
            let project = v["projectId"].as_str().map(str::to_string);
            match core.setup(mode, address, project, v["supportDev"].as_bool()).await {
                Ok(d) => reply(StatusCode::OK, d),
                Err(e) => err(StatusCode::BAD_REQUEST, &e),
            }
        }
        // Miner-Verzeichnis sofort neu holen (neue qli-Version gleich installieren).
        (Method::POST, "/v1/miner/check") => {
            core.request_miner_check();
            reply(StatusCode::OK, json!({ "requested": true }))
        }
        (Method::GET, "/v1/log") => reply(StatusCode::OK, json!(core.miner.lock().await.log_tail(100))),
        (Method::POST, "/v1/unpair") => {
            let mut cfg = AgentConfig::load(&core.dir);
            cfg.remove_owner(&caller);
            match cfg.save(&core.dir) {
                Ok(()) => reply(StatusCode::OK, json!({ "unpaired": true })),
                Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
            }
        }
        _ => err(StatusCode::NOT_FOUND, "Unbekannter Pfad"),
    }
}

/// `POST /v1/pair`: Schlüssel als Besitzer eintragen, wenn der Beweis zum angezeigten Code passt.
/// Fehler: "no_pairing" (kein Code aktiv, abgelaufen oder verbraucht), "bad_code", "unauthorized".
#[allow(clippy::too_many_arguments)]
fn pair(shared: &Shared, ip: IpAddr, path: &str, body: &str, key: Option<String>, ts: Option<String>, nonce: Option<String>, sig: Option<String>, now: i64) -> Response<Full<Bytes>> {
    let Some(key) = key else { return err(StatusCode::UNAUTHORIZED, "unauthorized") };
    let signed = shared.replay.lock().unwrap().check(std::slice::from_ref(&key), "POST", path, body, Some(&key), ts.as_deref(), nonce.as_deref(), sig.as_deref(), now);
    if let Err(e) = signed {
        shared.fail(ip);
        return err(StatusCode::UNAUTHORIZED, if e == AuthError::Clock { "clock" } else { "unauthorized" });
    }
    let v: Value = serde_json::from_str(body).unwrap_or_default();
    let (Some(name), Some(proof)) = (v["name"].as_str(), v["proof"].as_str()) else { return err(StatusCode::BAD_REQUEST, "name und proof fehlen") };

    // Code prüfen und bei Erfolg sofort verbrauchen; Dateizugriffe erst danach, ohne gehaltene Sperre
    let answer = {
        let mut pending = shared.pairing.lock().unwrap();
        let Some(p) = pending.as_mut() else { return err(StatusCode::FORBIDDEN, "no_pairing") };
        match p.check(&key, &shared.fingerprint, proof) {
            Ok(a) => {
                *pending = None; // ein Code koppelt genau einen PC
                a
            }
            Err(PairError::NoPairing) => {
                *pending = None;
                return err(StatusCode::FORBIDDEN, "no_pairing");
            }
            Err(PairError::BadCode) => {
                drop(pending);
                shared.fail(ip);
                return err(StatusCode::FORBIDDEN, "bad_code");
            }
        }
    };
    let mut cfg = AgentConfig::load(&shared.core.dir);
    if let Err(e) = cfg.add_owner(&key, name, now) {
        return err(StatusCode::BAD_REQUEST, &e);
    }
    if let Err(e) = cfg.save(&shared.core.dir) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
    }
    reply(StatusCode::OK, json!({ "paired": true, "proof": answer, "hostname": super::hostname(), "apiVersion": API_VERSION }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::DeviceKey;
    use crate::remote::RemoteClient;

    /// Ganzer Weg wie in echt: TLS mit festem Zertifikat, signierte Anfragen, Besitzer-Prüfung.
    #[tokio::test]
    async fn app_controls_agent_over_pinned_tls() {
        let dir = std::env::temp_dir().join(format!("ah-agent-it-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let owner = DeviceKey::load_or_create_named(&dir.join("pc"), "remote.key").unwrap();
        let stranger = DeviceKey::load_or_create_named(&dir.join("fremd"), "remote.key").unwrap();
        let data = dir.join("server");
        let mut cfg = AgentConfig::default();
        cfg.add_owner(&owner.public_x(), "Test-PC", 1).unwrap();
        cfg.save(&data).unwrap();
        let core = Arc::new(Core::load(data.clone(), Settings::server_profile));
        let id = super::super::tls::load_or_create(&data).unwrap();
        let fp = super::super::tls::fingerprint(&id.cert);
        let port = { let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); l.local_addr().unwrap().port() };
        let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
        tokio::spawn(serve(Shared::new(core.clone(), fp.clone(), false), addr, super::super::tls::acceptor(&id).unwrap()));
        tokio::time::sleep(Duration::from_millis(200)).await;

        let client = RemoteClient::new("127.0.0.1", port, &fp).unwrap();
        let st = client.call(&owner, "GET", "/v1/status", None).await.unwrap();
        assert_eq!(st["apiVersion"], API_VERSION);
        assert_eq!(st["settings"]["when"], "always", "Server-Profil: immer rechnen");

        // falscher Fingerabdruck: keine Verbindung
        let wrong = RemoteClient::new("127.0.0.1", port, &"0".repeat(64)).unwrap();
        assert_eq!(wrong.call(&owner, "GET", "/v1/status", None).await.unwrap_err(), "fingerprint_mismatch");
        // fremder Schlüssel: abgelehnt
        assert_eq!(client.call(&stranger, "GET", "/v1/status", None).await.unwrap_err(), "not_paired");

        // Miner-Verzeichnis sofort neu holen lassen
        let r = client.call(&owner, "POST", "/v1/miner/check", Some(&json!({}))).await.unwrap();
        assert_eq!(r["requested"], true);
        assert!(core.miner_check.load(std::sync::atomic::Ordering::SeqCst));

        // ausschalten
        let r = client.call(&owner, "POST", "/v1/enabled", Some(&json!({ "enabled": false }))).await.unwrap();
        assert_eq!(r["enabled"], false);
        assert!(!core.settings().enabled);

        // Einstellungen: Kerne ändern, Seed wird abgelehnt
        let mut s = core.settings();
        s.threads = 1;
        s.schedule_from = "23:00".into();
        let r = client.call(&owner, "PUT", "/v1/settings", Some(&json!(s))).await.unwrap();
        assert_eq!(r["schedule_from"], "23:00");
        s.address = Some("a".repeat(55));
        assert_eq!(client.call(&owner, "PUT", "/v1/settings", Some(&json!(s))).await.unwrap_err(), "seed");
        let seed = json!({ "mode": "self", "address": "a".repeat(55) });
        assert_eq!(client.call(&owner, "POST", "/v1/setup", Some(&seed)).await.unwrap_err(), "seed");

        // austragen: danach kein Zugriff mehr
        client.call(&owner, "POST", "/v1/unpair", Some(&json!({}))).await.unwrap();
        assert_eq!(client.call(&owner, "GET", "/v1/status", None).await.unwrap_err(), "not_paired");
    }

    /// Kopplung per Code wie zwischen zwei PCs im Heimnetz: nur mit gültigem Code, nur einmal.
    #[tokio::test]
    async fn pc_pairs_with_code() {
        let dir = std::env::temp_dir().join(format!("ah-pair-it-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let pc = DeviceKey::load_or_create_named(&dir.join("pc"), "remote.key").unwrap();
        let other = DeviceKey::load_or_create_named(&dir.join("zweiter"), "remote.key").unwrap();
        let data = dir.join("rechner");
        let core = Arc::new(Core::load(data.clone(), Settings::default));
        let id = super::super::tls::load_or_create(&data).unwrap();
        let fp = super::super::tls::fingerprint(&id.cert);
        let listener = bind("127.0.0.1:0".parse().unwrap()).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let shared = Shared::new(core.clone(), fp.clone(), true);
        tokio::spawn(serve_on(shared.clone(), listener, super::super::tls::acceptor(&id).unwrap()));

        assert_eq!(remote::peek_fingerprint("127.0.0.1", port).await.unwrap(), fp);
        // ohne angezeigten Code: nichts
        assert_eq!(remote::pair(&pc, "127.0.0.1", port, "ABCD-EFGH-JKMN", "PC").await.unwrap_err(), "no_pairing");
        assert_eq!(remote::pair(&pc, "127.0.0.1", port, "zu kurz", "PC").await.unwrap_err(), "bad_code_format");

        let code = shared.start_pairing();
        assert!(shared.pairing_left().is_some_and(|s| s > 500));
        let wrong = if code.starts_with('0') { "1" } else { "0" }.to_string() + &code[1..];
        assert_eq!(remote::pair(&pc, "127.0.0.1", port, &wrong, "PC").await.unwrap_err(), "bad_code");
        let paired = remote::pair(&pc, "127.0.0.1", port, &pairing::format_code(&code).to_lowercase(), "Buero-PC").await.unwrap();
        assert_eq!(paired.fingerprint, fp);
        assert!(shared.pairing_left().is_none(), "Code ist verbraucht");
        let owners = AgentConfig::load(&data).owners;
        assert_eq!((owners.len(), owners[0].name.as_str()), (1, "Buero-PC"));

        // ab jetzt normale Fernsteuerung; derselbe Code koppelt keinen zweiten PC
        let client = RemoteClient::new("127.0.0.1", port, &paired.fingerprint).unwrap();
        let st = client.call(&pc, "GET", "/v1/status", None).await.unwrap();
        assert_eq!(st["settings"]["gpu_idle_only"], true, "PC behält sein eigenes Profil (Server: false)");
        assert_eq!(remote::pair(&other, "127.0.0.1", port, &code, "Fremd").await.unwrap_err(), "no_pairing");
        assert_eq!(client.call(&other, "GET", "/v1/status", None).await.unwrap_err(), "not_paired");
    }
}
