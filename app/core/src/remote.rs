//! Protokoll zwischen App und ferngesteuertem Rechner (gemieteter Server oder PC im eigenen Netzwerk).
//!
//! - Verbindung: HTTPS mit selbst erzeugtem Zertifikat des Rechners. Die App kennt dessen SHA-256-Fingerabdruck
//!   aus der Installation per SSH bzw. der Kopplung per Code und verbindet sich nur, wenn er stimmt (Certificate Pinning).
//! - Jede Anfrage ist mit dem Fernsteuer-Schlüssel der App signiert (Ed25519). Der Rechner nimmt nur Schlüssel an,
//!   die bei der Installation oder Kopplung als Besitzer eingetragen wurden.
//! - Schutz gegen Wiederholung: Zeitstempel (± 5 Minuten) und eine Einmal-Nummer (Nonce), die sich der Dienst merkt.

use crate::keys::{verify_payload, DeviceKey};
use std::collections::HashMap;

/// Standard-Port des Dienstes
pub const DEFAULT_PORT: u16 = 7451;
/// Version der Schnittstelle. Steigt nur bei inkompatiblen Änderungen; die App zeigt dann „Update nötig“.
pub const API_VERSION: u32 = 1;
/// Erlaubte Abweichung der Uhrzeit zwischen PC und Server
pub const MAX_SKEW_SECS: i64 = 300;
/// Höchstens so viele Einmal-Nummern im Gedächtnis (10 Minuten)
const MAX_NONCES: usize = 10_000;

pub const H_KEY: &str = "x-ah-key";
pub const H_TS: &str = "x-ah-ts";
pub const H_NONCE: &str = "x-ah-nonce";
pub const H_SIG: &str = "x-ah-sig";

/// Text, über den signiert wird. `path` ist immer Pfad samt Abfrage (`/v1/x?y=1`), genau wie ihn der Dienst
/// aus der Anfrage liest; beide Seiten müssen denselben Text verwenden.
/// Der Präfix verhindert, dass eine Signatur für den Qubic@home-Server
/// hier gültig wäre (oder umgekehrt).
pub fn message(method: &str, path: &str, ts: i64, nonce: &str, body: &str) -> String {
    format!("AH-REMOTE-1\n{method}\n{path}\n{ts}\n{nonce}\n{body}")
}

/// Kopfzeilen für eine signierte Anfrage: (Name, Wert)
pub fn sign_headers(key: &DeviceKey, method: &str, path: &str, body: &str) -> Vec<(&'static str, String)> {
    let ts = chrono::Utc::now().timestamp();
    let nonce = hex::encode(rand::random::<[u8; 16]>());
    let sig = key.sign_b64(message(method, path, ts, &nonce, body).as_bytes());
    vec![(H_KEY, key.public_x()), (H_TS, ts.to_string()), (H_NONCE, nonce), (H_SIG, sig)]
}

#[derive(Debug, PartialEq, Eq)]
pub enum AuthError {
    Missing,
    UnknownKey,
    Clock,
    Replay,
    BadSignature,
}

/// Merkt sich gesehene Einmal-Nummern, solange ihr Zeitstempel gültig sein könnte.
#[derive(Default)]
pub struct ReplayGuard {
    seen: HashMap<String, i64>,
}

impl ReplayGuard {
    /// Prüft eine Anfrage vollständig. `owners` = erlaubte öffentliche Schlüssel.
    #[allow(clippy::too_many_arguments)]
    pub fn check(&mut self, owners: &[String], method: &str, path: &str, body: &str, key: Option<&str>, ts: Option<&str>, nonce: Option<&str>, sig: Option<&str>, now: i64) -> Result<String, AuthError> {
        let (Some(key), Some(ts), Some(nonce), Some(sig)) = (key, ts, nonce, sig) else { return Err(AuthError::Missing) };
        if !owners.iter().any(|o| o == key) {
            return Err(AuthError::UnknownKey);
        }
        let ts: i64 = ts.parse().map_err(|_| AuthError::Missing)?;
        if (ts - now).abs() > MAX_SKEW_SECS {
            return Err(AuthError::Clock);
        }
        if nonce.len() < 16 || nonce.len() > 64 || !nonce.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(AuthError::Missing);
        }
        if !verify_payload(key, &message(method, path, ts, nonce, body), sig) {
            return Err(AuthError::BadSignature);
        }
        // Erst nach gültiger Signatur merken, damit Fremde die Liste nicht füllen können
        self.seen.retain(|_, t| (now - *t).abs() <= MAX_SKEW_SECS * 2);
        let id = format!("{key}:{nonce}");
        if self.seen.contains_key(&id) {
            return Err(AuthError::Replay);
        }
        // Obergrenze, falls ein gekoppelter Schlüssel missbraucht wird (normal: wenige Anfragen pro Minute)
        if self.seen.len() >= MAX_NONCES {
            return Err(AuthError::Replay);
        }
        self.seen.insert(id, ts);
        Ok(key.to_string())
    }
}

// ---------- Client (App-Seite) ----------

/// Prüft das Server-Zertifikat nur über den bekannten SHA-256-Fingerabdruck. Die Signatur des TLS-Handshakes
/// wird normal geprüft, damit niemand ein abgefangenes Zertifikat ohne den passenden Schlüssel nutzen kann.
#[derive(Debug)]
struct PinnedVerifier {
    fingerprint: String,
    provider: std::sync::Arc<rustls::crypto::CryptoProvider>,
}

impl rustls::client::danger::ServerCertVerifier for PinnedVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        use sha2::Digest;
        let got = hex::encode(sha2::Sha256::digest(end_entity.as_ref()));
        if got.eq_ignore_ascii_case(&self.fingerprint) {
            Ok(rustls::client::danger::ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General(format!("fingerprint_mismatch:{got}")))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

/// Nimmt jedes Zertifikat an und merkt sich seinen Fingerabdruck. Nur für die Kopplung per Code: Ob es das
/// richtige ist, zeigt erst der Gegenbeweis des Rechners (siehe `pairing.rs`).
#[derive(Debug)]
struct CaptureVerifier {
    seen: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    provider: std::sync::Arc<rustls::crypto::CryptoProvider>,
}

impl rustls::client::danger::ServerCertVerifier for CaptureVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        use sha2::Digest;
        *self.seen.lock().unwrap() = Some(hex::encode(sha2::Sha256::digest(end_entity.as_ref())));
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

/// Fingerabdruck des Zertifikats, mit dem sich ein Rechner meldet (noch ohne ihm zu vertrauen). Fehler: "unreachable".
pub async fn peek_fingerprint(host: &str, port: u16) -> Result<String, String> {
    #[allow(deprecated)]
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
    let config = rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .dangerous()
        .with_custom_certificate_verifier(std::sync::Arc::new(CaptureVerifier { seen: seen.clone(), provider }))
        .with_no_client_auth();
    let connector = tokio_rustls::TlsConnector::from(std::sync::Arc::new(config));
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let timeout = std::time::Duration::from_secs(8);
    let tcp = tokio::time::timeout(timeout, tokio::net::TcpStream::connect((host, port))).await.map_err(|_| "unreachable")?.map_err(|_| "unreachable")?;
    let name = rustls::pki_types::ServerName::try_from("qubic-at-home").map_err(|e| e.to_string())?;
    tokio::time::timeout(timeout, connector.connect(name, tcp)).await.map_err(|_| "unreachable")?.map_err(|_| "unreachable")?;
    let fp = seen.lock().unwrap().clone();
    fp.ok_or_else(|| "unreachable".into())
}

/// Ergebnis einer Kopplung per Code
#[derive(Debug, Clone)]
pub struct Paired {
    /// Fingerabdruck, den die App ab jetzt fest erwartet
    pub fingerprint: String,
    /// Rechnername, wie ihn der Rechner selbst nennt
    pub hostname: String,
}

/// Koppelt diese App mit einem Rechner, der gerade einen Code anzeigt. `name` = Name dieses PCs (zur Anzeige dort).
/// Fehler: "bad_code_format", "unreachable", "no_pairing", "bad_code", "bad_reply", "clock" oder Text des Rechners.
pub async fn pair(key: &DeviceKey, host: &str, port: u16, code: &str, name: &str) -> Result<Paired, String> {
    crate::pairing::normalize(code).ok_or("bad_code_format")?;
    let fingerprint = peek_fingerprint(host, port).await?;
    pair_with(key, host, port, code, name, fingerprint).await
}

/// Wie `pair`, mit schon gelesenem Fingerabdruck (aus `peek_fingerprint`). Ein anderes Zertifikat beim
/// Verbinden scheitert am festen Fingerabdruck, ein falsches am Beweis.
pub async fn pair_with(key: &DeviceKey, host: &str, port: u16, code: &str, name: &str, fingerprint: String) -> Result<Paired, String> {
    let code = crate::pairing::normalize(code).ok_or("bad_code_format")?;
    let client = RemoteClient::new(host, port, &fingerprint)?;
    let me = key.public_x();
    let body = serde_json::json!({ "name": name, "proof": crate::pairing::proof(&code, crate::pairing::REQUEST, &me, &fingerprint) });
    let v = client.call(key, "POST", "/v1/pair", Some(&body)).await.map_err(|e| if e == "not_paired" { "no_pairing".to_string() } else { e })?;
    let ok = v["proof"].as_str().is_some_and(|p| crate::pairing::verify(&code, crate::pairing::REPLY, &me, &fingerprint, p));
    if !ok {
        return Err("bad_reply".into());
    }
    Ok(Paired { fingerprint, hostname: v["hostname"].as_str().unwrap_or_default().to_string() })
}

/// Verbindung zu einem Server-Dienst: festes Zertifikat, signierte Anfragen.
pub struct RemoteClient {
    http: reqwest::Client,
    base: String,
}

impl RemoteClient {
    pub fn new(host: &str, port: u16, fingerprint: &str) -> Result<RemoteClient, String> {
        // ring statt aws-lc-rs: baut ohne C-Werkzeuge (cmake, nasm), auch statisch für Linux (musl).
        #[allow(deprecated)]
        let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
        let verifier = PinnedVerifier { fingerprint: fingerprint.to_string(), provider: provider.clone() };
        let tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .dangerous()
            .with_custom_certificate_verifier(std::sync::Arc::new(verifier))
            .with_no_client_auth();
        let http = reqwest::Client::builder()
            .use_preconfigured_tls(tls)
            .timeout(std::time::Duration::from_secs(20))
            .connect_timeout(std::time::Duration::from_secs(8))
            .user_agent(concat!("Qubic@home/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| e.to_string())?;
        let host = if host.contains(':') && !host.starts_with('[') { format!("[{host}]") } else { host.to_string() };
        Ok(RemoteClient { http, base: format!("https://{host}:{port}") })
    }

    /// Signierte Anfrage. Fehler sind kurze Schlüssel, wo die Oberfläche sie erklären kann:
    /// "unreachable", "fingerprint_mismatch", "not_paired", "clock" – sonst der Text des Dienstes.
    pub async fn call(&self, key: &DeviceKey, method: &str, path: &str, body: Option<&serde_json::Value>) -> Result<serde_json::Value, String> {
        let raw = body.map(|b| b.to_string()).unwrap_or_default();
        let url = format!("{}{}", self.base, path);
        let mut req = match method {
            "GET" => self.http.get(&url),
            "PUT" => self.http.put(&url),
            _ => self.http.post(&url),
        };
        for (n, v) in sign_headers(key, method, path, &raw) {
            req = req.header(n, v);
        }
        if method != "GET" {
            req = req.header("content-type", "application/json").body(raw);
        }
        let res = req.send().await.map_err(|e| {
            let text = format!("{e:?}");
            if text.contains("fingerprint_mismatch") { "fingerprint_mismatch".to_string() } else { "unreachable".to_string() }
        })?;
        let status = res.status();
        let v: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(v["error"].as_str().unwrap_or("Fehler").to_string());
        }
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> DeviceKey {
        let dir = std::env::temp_dir().join(format!("ah-remote-{}", rand::random::<u32>()));
        DeviceKey::load_or_create_named(&dir, "remote.key").unwrap()
    }

    fn h<'a>(hs: &'a [(&'static str, String)], name: &str) -> Option<&'a str> {
        hs.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_str())
    }

    #[test]
    fn signed_request_is_accepted_once() {
        let k = key();
        let owners = vec![k.public_x()];
        let hs = sign_headers(&k, "PUT", "/v1/settings", "{\"a\":1}");
        let now = chrono::Utc::now().timestamp();
        let mut g = ReplayGuard::default();
        let check = |g: &mut ReplayGuard, body: &str, path: &str| g.check(&owners, "PUT", path, body, h(&hs, H_KEY), h(&hs, H_TS), h(&hs, H_NONCE), h(&hs, H_SIG), now);
        assert_eq!(check(&mut g, "{\"a\":2}", "/v1/settings"), Err(AuthError::BadSignature), "geänderter Inhalt");
        assert_eq!(check(&mut g, "{\"a\":1}", "/v1/setup"), Err(AuthError::BadSignature), "anderer Pfad");
        assert!(check(&mut g, "{\"a\":1}", "/v1/settings").is_ok());
        assert_eq!(check(&mut g, "{\"a\":1}", "/v1/settings"), Err(AuthError::Replay), "Wiederholung");
    }

    #[test]
    fn unknown_key_and_clock_are_rejected() {
        let k = key();
        let other = key();
        let hs = sign_headers(&k, "GET", "/v1/status", "");
        let now = chrono::Utc::now().timestamp();
        let mut g = ReplayGuard::default();
        let r = g.check(&[other.public_x()], "GET", "/v1/status", "", h(&hs, H_KEY), h(&hs, H_TS), h(&hs, H_NONCE), h(&hs, H_SIG), now);
        assert_eq!(r, Err(AuthError::UnknownKey));
        let r = g.check(&[k.public_x()], "GET", "/v1/status", "", h(&hs, H_KEY), h(&hs, H_TS), h(&hs, H_NONCE), h(&hs, H_SIG), now + 3600);
        assert_eq!(r, Err(AuthError::Clock));
        let r = g.check(&[k.public_x()], "GET", "/v1/status", "", None, None, None, None, now);
        assert_eq!(r, Err(AuthError::Missing));
    }
}
