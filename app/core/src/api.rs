//! Verbindung zum Qubic@home-Server und zur Qubic-RPC.

use crate::keys::{verify_payload, DeviceKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

/// Öffentlicher Schlüssel, mit dem Projektliste und Miner-Verzeichnis signiert sind.
/// Wird beim Bauen gesetzt (app/signing-pubkey.txt oder Umgebungsvariable AH_SIGNING_PUBKEY). Ohne ihn lädt die App keinen Miner.
pub const SIGNING_PUBKEY: Option<&str> = option_env!("AH_SIGNING_PUBKEY");

pub struct Api {
    http: reqwest::Client,
    last_ts: AtomicI64,
    /// Signierte Anfragen nacheinander senden: Der Server nimmt nur steigende Zeitstempel an, überholte lehnt er ab.
    signing: tokio::sync::Mutex<()>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Device {
    #[serde(rename = "deviceId")]
    pub device_id: String,
    pub alias: String,
    #[serde(rename = "payoutAddress")]
    pub payout_address: String,
    #[serde(rename = "isOwner", default)]
    pub is_owner: bool,
}

#[derive(Deserialize, Clone, Debug)]
pub struct MinerFile {
    pub url: String,
    pub sha256: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct MinerManifest {
    pub version: String,
    /// qli kennzeichnet die Version als Pflicht (z. B. neuer Algorithmus zur neuen Epoche)
    #[serde(default)]
    pub mandatory: bool,
    pub files: std::collections::HashMap<String, MinerFile>,
    /// Nicht signiert, sondern direkt aus einem Release von qubic-li/client übernommen (siehe `from_github`)
    #[serde(skip)]
    pub auto: bool,
}

/// Einzige erlaubte Herkunft automatisch übernommener qli-Clients
const QLI_RELEASES: &str = "https://github.com/qubic-li/client/releases/download/";

/// Zerlegt „3.14.1.0“ in Zahlen. Nur Ziffern und Punkte, 2 bis 4 Stellen.
fn version_parts(v: &str) -> Option<Vec<u64>> {
    let parts: Vec<u64> = v.split('.').map(|p| if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) { p.parse().ok() } else { None }).collect::<Option<_>>()?;
    (2..=4).contains(&parts.len()).then_some(parts)
}

/// Ist `a` neuer als `b`? Fehlende Stellen zählen als 0 (3.14.1 = 3.14.1.0).
pub fn version_newer(a: &str, b: &str) -> bool {
    let (Some(mut a), Some(mut b)) = (version_parts(a), version_parts(b)) else { return false };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}

impl MinerManifest {
    /// Neue Version, die der Server direkt von GitHub weitergibt (`latest`, ohne Signatur). Gilt nur, wenn jede
    /// Datei genau aus dem Release dieser Version von qubic-li/client stammt und eine Prüfsumme hat. So kann auch
    /// ein manipulierter Server nur auf echte qli-Releases verweisen, nie auf eine fremde Datei.
    pub fn from_github(v: &Value) -> Option<MinerManifest> {
        let mut m: MinerManifest = serde_json::from_value(v.clone()).ok()?;
        version_parts(&m.version)?;
        let prefix = format!("{QLI_RELEASES}v{}/", m.version);
        let ok = !m.files.is_empty()
            && m.files.values().all(|f| {
                let name = f.url.strip_prefix(&prefix).unwrap_or("");
                !name.is_empty() && !name.starts_with('.') && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                    && f.sha256.len() == 64 && f.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            });
        m.auto = true;
        ok.then_some(m)
    }

    /// Welche Version gilt: die signierte oder, falls neuer, die direkt von GitHub übernommene.
    pub fn choose(signed: Result<MinerManifest, String>, latest: Option<MinerManifest>) -> Result<MinerManifest, String> {
        match (signed, latest) {
            (Ok(s), Some(l)) if version_newer(&l.version, &s.version) => Ok(l),
            (Ok(s), _) => Ok(s),
            (Err(_), Some(l)) => Ok(l),
            (Err(e), None) => Err(e),
        }
    }
}

impl Api {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent(concat!("Qubic@home/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("HTTP-Client");
        Api { http, last_ts: AtomicI64::new(0), signing: tokio::sync::Mutex::new(()) }
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    pub async fn get(&self, base: &str, path: &str) -> Result<Value, String> {
        let url = format!("{}{}", base.trim_end_matches('/'), path);
        let res = self.http.get(&url).send().await.map_err(|e| format!("Server nicht erreichbar: {e}"))?;
        let status = res.status();
        let v: Value = res.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(v["error"].as_str().unwrap_or("Fehler").to_string());
        }
        Ok(v)
    }

    pub async fn post_plain(&self, base: &str, path: &str, body: &Value) -> Result<Value, String> {
        let url = format!("{}{}", base.trim_end_matches('/'), path);
        let res = self.http.post(&url).json(body).send().await.map_err(|e| format!("Server nicht erreichbar: {e}"))?;
        let status = res.status();
        let v: Value = res.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(v["error"].as_str().unwrap_or("Fehler").to_string());
        }
        Ok(v)
    }

    /// Signierte Anfrage: METHODE\nPFAD\nZEITSTEMPEL\nTEXT, Zeitstempel immer steigend.
    pub async fn signed(&self, base: &str, method: &str, path: &str, body: Option<&Value>, key: &DeviceKey, device_id: &str) -> Result<Value, String> {
        let _turn = self.signing.lock().await;
        let raw = body.map(|b| b.to_string()).unwrap_or_default();
        let now = chrono::Utc::now().timestamp();
        let ts = self.last_ts.fetch_max(now, Ordering::SeqCst).max(now - 1) + 1;
        self.last_ts.store(ts, Ordering::SeqCst);
        let msg = format!("{method}\n{path}\n{ts}\n{raw}");
        let url = format!("{}{}", base.trim_end_matches('/'), path);
        let req = match method {
            "GET" => self.http.get(&url),
            "PUT" => self.http.put(&url),
            _ => self.http.post(&url),
        };
        let req = req
            .header("x-device-id", device_id)
            .header("x-timestamp", ts.to_string())
            .header("x-signature", key.sign_b64(msg.as_bytes()))
            .header("content-type", "application/json");
        let req = if method == "GET" { req } else { req.body(raw) };
        let res = req.send().await.map_err(|e| format!("Server nicht erreichbar: {e}"))?;
        let status = res.status();
        let v: Value = res.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(v["error"].as_str().unwrap_or("Fehler").to_string());
        }
        Ok(v)
    }

    /// Holt einen signierten Inhalt und prüft die Signatur mit dem eingebauten Schlüssel.
    pub async fn get_verified(&self, base: &str, path: &str) -> Result<Value, String> {
        SIGNING_PUBKEY.ok_or("Diese App-Version hat keinen Prüfschlüssel (im Server-Ordner `npm run setup` ausführen und neu bauen)")?;
        Self::verified(&self.get(base, path).await?)
    }

    /// Prüft die Signatur einer Antwort `{ payload, signature }` und gibt den Inhalt zurück.
    fn verified(v: &Value) -> Result<Value, String> {
        let pk = SIGNING_PUBKEY.ok_or("Diese App-Version hat keinen Prüfschlüssel (im Server-Ordner `npm run setup` ausführen und neu bauen)")?;
        if let Some(reason) = v["unavailable"].as_str() {
            return Err(reason.to_string());
        }
        let payload = v["payload"].as_str().ok_or("Antwort ohne signierten Inhalt")?;
        let sig = v["signature"].as_str().ok_or("Antwort ohne Signatur")?;
        if !verify_payload(pk, payload, sig) {
            return Err("Signatur ungültig – Inhalt wird nicht verwendet".into());
        }
        serde_json::from_str(payload).map_err(|e| e.to_string())
    }

    /// Miner-Verzeichnis: signierte Version, oder eine neuere direkt aus den qli-Releases (siehe `from_github`).
    pub async fn miner_manifest(&self, base: &str) -> Result<MinerManifest, String> {
        let v = self.get(base, "/v1/miner").await?;
        let signed = Self::verified(&v).and_then(|p| serde_json::from_value(p).map_err(|e| e.to_string()));
        MinerManifest::choose(signed, MinerManifest::from_github(&v["latest"]))
    }

    /// Summe aller jemals eingegangenen Beträge einer Adresse (aus der Qubic-RPC).
    pub async fn incoming_amount(&self, rpc: &str, address: &str) -> Result<(u128, u64), String> {
        let v = self.get(rpc, &format!("/v1/balances/{address}")).await?;
        let b = &v["balance"];
        let amount = b["incomingAmount"].as_str().and_then(|s| s.parse::<u128>().ok()).ok_or("incomingAmount fehlt")?;
        let tick = b["latestIncomingTransferTick"].as_u64().unwrap_or(0);
        Ok((amount, tick))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latest(version: &str, url: &str) -> Value {
        serde_json::json!({ "version": version, "mandatory": true, "files": { "linux-x64": { "url": url, "sha256": "c".repeat(64) } } })
    }

    #[test]
    fn github_version_only_from_qli_releases() {
        let ok = "https://github.com/qubic-li/client/releases/download/v3.16.0.0/qli-Client-3.16.0.0-Linux-x64.tar.gz";
        let m = MinerManifest::from_github(&latest("3.16.0.0", ok)).unwrap();
        assert!(m.auto && m.mandatory);
        // fremdes Repository, andere Version im Pfad, Pfad-Tricks, Abfrage, http: abgelehnt
        for url in [
            "https://github.com/evil/client/releases/download/v3.16.0.0/qli-Client-3.16.0.0-Linux-x64.tar.gz",
            "https://github.com/qubic-li/client/releases/download/v3.15.0.0/qli-Client-3.16.0.0-Linux-x64.tar.gz",
            "https://github.com/qubic-li/client/releases/download/v3.16.0.0/../../../../evil/x.tar.gz",
            "https://github.com/qubic-li/client/releases/download/v3.16.0.0/..",
            "https://github.com/qubic-li/client/releases/download/v3.16.0.0/x.tar.gz?u=https://evil",
            "https://github.com.evil.org/qubic-li/client/releases/download/v3.16.0.0/x.tar.gz",
            "http://github.com/qubic-li/client/releases/download/v3.16.0.0/x.tar.gz",
        ] {
            assert!(MinerManifest::from_github(&latest("3.16.0.0", url)).is_none(), "{url}");
        }
        assert!(MinerManifest::from_github(&latest("3.16.0.0/../1", ok)).is_none());
        let mut bad_sha = latest("3.16.0.0", ok);
        bad_sha["files"]["linux-x64"]["sha256"] = "zz".into();
        assert!(MinerManifest::from_github(&bad_sha).is_none());
        assert!(MinerManifest::from_github(&Value::Null).is_none());
        assert!(MinerManifest::from_github(&serde_json::json!({ "version": "3.16.0.0", "files": {} })).is_none());
    }

    #[test]
    fn newer_github_version_wins_never_an_older_one() {
        let signed = |v: &str| MinerManifest { version: v.into(), mandatory: false, files: Default::default(), auto: false };
        let gh = |v: &str| MinerManifest::from_github(&latest(v, &format!("https://github.com/qubic-li/client/releases/download/v{v}/q-Linux-x64.tar.gz")));
        assert_eq!(MinerManifest::choose(Ok(signed("3.15.0.0")), gh("3.16.0.0")).unwrap().version, "3.16.0.0");
        assert!(!MinerManifest::choose(Ok(signed("3.16.0")), gh("3.16.0.0")).unwrap().auto);
        assert_eq!(MinerManifest::choose(Ok(signed("3.17.0.0")), gh("3.16.0.0")).unwrap().version, "3.17.0.0");
        assert_eq!(MinerManifest::choose(Err("x".into()), gh("3.16.0.0")).unwrap().version, "3.16.0.0");
        assert!(MinerManifest::choose(Err("x".into()), None).is_err());
        assert!(version_newer("3.10.0", "3.9.2") && !version_newer("3.9", "3.9.0.0") && !version_newer("x", "1.0"));
    }

    /// Zusammenspiel mit dem echten Server. Läuft nur, wenn AH_IT_SERVER gesetzt ist:
    /// AH_IT_SERVER=http://localhost:8080 cargo test -- --ignored
    #[tokio::test]
    #[ignore]
    async fn register_and_signed_requests_against_server() {
        let base = std::env::var("AH_IT_SERVER").expect("AH_IT_SERVER");
        let dir = std::env::temp_dir().join(format!("ah-it-{}", rand::random::<u32>()));
        let key = DeviceKey::load_or_create(&dir).unwrap();
        let api = Api::new();
        let addr = "Q".repeat(60);
        let v = api.post_plain(&base, "/v1/devices/register", &serde_json::json!({ "publicKey": key.public_x(), "mode": "self", "address": addr })).await.unwrap();
        let d: Device = serde_json::from_value(v).unwrap();
        assert_eq!(d.payout_address, addr);
        let me = api.signed(&base, "PUT", "/v1/me", Some(&serde_json::json!({ "team": "Team Test" })), &key, &d.device_id).await.unwrap();
        assert_eq!(me["team"], "Team Test");
        let me2 = api.signed(&base, "GET", "/v1/me", None, &key, &d.device_id).await.unwrap();
        assert_eq!(me2["team"], "Team Test");
        let rate = api.signed(&base, "PUT", "/v1/me/rate", Some(&serde_json::json!({ "its": 21.5, "computing": true, "projects": [{ "id": "core-dev", "its": 9.5, "computing": true }] })), &key, &d.device_id).await.unwrap();
        assert_eq!(rate["ok"], true);
        // Gleichzeitige Anfragen dürfen sich nicht überholen (sonst „Anfrage wurde schon verwendet“)
        let idle = serde_json::json!({ "its": 4.0, "computing": false, "projects": [{ "id": "core-dev", "its": 1.5, "computing": false }] });
        let (a, b) = tokio::join!(
            api.signed(&base, "GET", "/v1/me", None, &key, &d.device_id),
            api.signed(&base, "PUT", "/v1/me/rate", Some(&idle), &key, &d.device_id)
        );
        assert!(a.is_ok() && b.is_ok());
        let code = api.signed(&base, "POST", "/v1/me/transfer-code", Some(&serde_json::json!({})), &key, &d.device_id).await.unwrap();
        assert!(code["code"].as_str().unwrap().contains('-'));
        // Seed wird abgelehnt
        let other = DeviceKey::load_or_create(&dir.join("b")).unwrap();
        let err = api.post_plain(&base, "/v1/devices/register", &serde_json::json!({ "publicKey": other.public_x(), "mode": "self", "address": "a".repeat(55) })).await.unwrap_err();
        assert!(err.contains("Seed"));
    }
}
