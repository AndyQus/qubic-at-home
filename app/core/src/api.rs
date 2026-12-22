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
}

impl Api {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent(concat!("Qubic@home/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("HTTP-Client");
        Api { http, last_ts: AtomicI64::new(0) }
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
        let pk = SIGNING_PUBKEY.ok_or("Diese App-Version hat keinen Prüfschlüssel (im Server-Ordner `npm run setup` ausführen und neu bauen)")?;
        let v = self.get(base, path).await?;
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

    pub async fn miner_manifest(&self, base: &str) -> Result<MinerManifest, String> {
        let v = self.get_verified(base, "/v1/miner").await?;
        serde_json::from_value(v).map_err(|e| e.to_string())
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
        let me = api.signed(&base, "PUT", "/v1/me", Some(&serde_json::json!({ "name": "Test Rust", "team": "Team Test" })), &key, &d.device_id).await.unwrap();
        assert_eq!(me["team"], "Team Test");
        let me2 = api.signed(&base, "GET", "/v1/me", None, &key, &d.device_id).await.unwrap();
        assert_eq!(me2["name"], "Test Rust");
        let code = api.signed(&base, "POST", "/v1/me/transfer-code", Some(&serde_json::json!({})), &key, &d.device_id).await.unwrap();
        assert!(code["code"].as_str().unwrap().contains('-'));
        // Seed wird abgelehnt
        let other = DeviceKey::load_or_create(&dir.join("b")).unwrap();
        let err = api.post_plain(&base, "/v1/devices/register", &serde_json::json!({ "publicKey": other.public_x(), "mode": "self", "address": "a".repeat(55) })).await.unwrap_err();
        assert!(err.contains("Seed"));
    }
}
