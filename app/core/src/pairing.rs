//! Kopplung per Code: Ein Rechner im eigenen Netzwerk (z. B. ein zweiter Windows-PC) wird ohne SSH eingebunden.
//!
//! Ablauf:
//! 1. Auf dem Rechner, der gesteuert werden soll, zeigt die App einen Einmal-Code (12 Zeichen, 10 Minuten gültig).
//! 2. Die steuernde App liest das TLS-Zertifikat des Rechners (Fingerabdruck) und sendet eine signierte Anfrage
//!    `POST /v1/pair` mit `proof = HMAC(Code, Schlüssel + Fingerabdruck)`. Der Code selbst geht nie über das Netz.
//! 3. Der Rechner prüft den Beweis mit seinem eigenen Fingerabdruck. Stimmt er, trägt er den Schlüssel als Besitzer
//!    ein und antwortet mit einem Gegenbeweis. Daran erkennt die App, dass sie mit dem richtigen Rechner spricht.
//!
//! Ein Angreifer dazwischen hätte ein anderes Zertifikat: Der Beweis passt dann nicht, und den Code kennt er nicht.
//! Nach 5 falschen Versuchen ist der Code verbraucht, nach einer erfolgreichen Kopplung ebenso.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::time::{Duration, Instant};

/// Zeichen des Codes (Crockford-Base32: ohne I, L, O, U, also nichts zum Verwechseln)
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// 12 Zeichen = 60 Bit
pub const CODE_LEN: usize = 12;
/// So lange gilt ein Code
pub const VALID: Duration = Duration::from_secs(600);
/// Nach so vielen falschen Versuchen ist der Code verbraucht
pub const MAX_TRIES: u32 = 5;

pub const REQUEST: &str = "AH-PAIR-1/request";
pub const REPLY: &str = "AH-PAIR-1/reply";

/// Neuer zufälliger Code (ohne Bindestriche)
pub fn new_code() -> String {
    (0..CODE_LEN).map(|_| ALPHABET[rand::random::<u8>() as usize % 32] as char).collect()
}

/// Zum Anzeigen: `ABCD-EFGH-JKMN`
pub fn format_code(code: &str) -> String {
    code.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("-")
}

/// Eingabe des Nutzers in die gespeicherte Form bringen: Großbuchstaben, ohne Leerzeichen und Bindestriche,
/// verwechselbare Zeichen ersetzt (O → 0, I/L → 1). `None`, wenn es kein gültiger Code ist.
pub fn normalize(input: &str) -> Option<String> {
    let code: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        })
        .collect();
    (code.len() == CODE_LEN && code.bytes().all(|b| ALPHABET.contains(&b))).then_some(code)
}

fn mac(code: &str, label: &str, key: &str, fingerprint: &str) -> Hmac<Sha256> {
    let mut m = Hmac::<Sha256>::new_from_slice(code.as_bytes()).expect("HMAC nimmt jede Schlüssellänge");
    m.update(format!("{label}\n{key}\n{}", fingerprint.to_ascii_lowercase()).as_bytes());
    m
}

/// Beweis, dass man den Code kennt, gebunden an Fernsteuer-Schlüssel und Zertifikat (Hex)
pub fn proof(code: &str, label: &str, key: &str, fingerprint: &str) -> String {
    hex::encode(mac(code, label, key, fingerprint).finalize().into_bytes())
}

/// Prüft einen Beweis in konstanter Zeit
pub fn verify(code: &str, label: &str, key: &str, fingerprint: &str, proof_hex: &str) -> bool {
    match hex::decode(proof_hex) {
        Ok(p) => mac(code, label, key, fingerprint).verify_slice(&p).is_ok(),
        Err(_) => false,
    }
}

/// Ein angezeigter Code, auf den der Rechner gerade wartet
pub struct Pending {
    code: String,
    until: Instant,
    tries: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PairError {
    /// Kein Code aktiv oder abgelaufen
    NoPairing,
    /// Beweis falsch (zählt als Fehlversuch)
    BadCode,
}

impl Pending {
    pub fn new(code: String) -> Pending {
        Pending { code, until: Instant::now() + VALID, tries: 0 }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn active(&self) -> bool {
        Instant::now() < self.until && self.tries < MAX_TRIES
    }

    /// Restzeit in Sekunden
    pub fn seconds_left(&self) -> u64 {
        self.until.saturating_duration_since(Instant::now()).as_secs()
    }

    /// Prüft den Beweis einer steuernden App. Bei Erfolg: Gegenbeweis für die Antwort.
    pub fn check(&mut self, key: &str, own_fingerprint: &str, proof_hex: &str) -> Result<String, PairError> {
        if !self.active() {
            return Err(PairError::NoPairing);
        }
        if !verify(&self.code, REQUEST, key, own_fingerprint, proof_hex) {
            self.tries += 1;
            return Err(PairError::BadCode);
        }
        Ok(proof(&self.code, REPLY, key, own_fingerprint))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_readable_and_forgiving() {
        let c = new_code();
        assert_eq!(c.len(), CODE_LEN);
        assert_eq!(normalize(&c), Some(c.clone()));
        let shown = format_code(&c);
        assert_eq!(shown.len(), 14);
        assert_eq!(normalize(&shown.to_lowercase()), Some(c));
        assert_eq!(normalize("abcd efgh jkmo"), Some("ABCDEFGHJKM0".into()), "O wird zu 0");
        assert_eq!(normalize("ilil-ilil-ilil"), Some("111111111111".into()));
        assert_eq!(normalize("ABCD-EFGH-JKU0"), None, "U gibt es nicht");
        assert_eq!(normalize("ABCD-EFGH"), None, "zu kurz");
    }

    #[test]
    fn proof_binds_code_key_and_certificate() {
        let code = "ABCDEFGHJKMN";
        let fp = "ab".repeat(32);
        let key = "K".repeat(43);
        let mut p = Pending::new(code.into());
        // falscher Code, falsches Zertifikat (Angreifer dazwischen), falscher Schlüssel
        assert_eq!(p.check(&key, &fp, &proof("ABCDEFGHJKMP", REQUEST, &key, &fp)), Err(PairError::BadCode));
        assert_eq!(p.check(&key, &fp, &proof(code, REQUEST, &key, &"cd".repeat(32))), Err(PairError::BadCode));
        assert_eq!(p.check(&key, &fp, &proof(code, REQUEST, &"X".repeat(43), &fp)), Err(PairError::BadCode));
        assert_eq!(p.check(&key, &fp, "kein-hex"), Err(PairError::BadCode));
        // richtig: Gegenbeweis passt zur Antwort, nicht zur Anfrage
        let reply = p.check(&key, &fp.to_uppercase(), &proof(code, REQUEST, &key, &fp)).unwrap();
        assert!(verify(code, REPLY, &key, &fp, &reply));
        assert!(!verify(code, REQUEST, &key, &fp, &reply));
        // der fünfte Fehlversuch verbraucht den Code, danach hilft auch der richtige nicht mehr
        assert_eq!(p.check(&key, &fp, "00"), Err(PairError::BadCode));
        assert_eq!(p.check(&key, &fp, &proof(code, REQUEST, &key, &fp)), Err(PairError::NoPairing));
    }
}
