//! Persönliches Zugangs-Token für qubic.li (freiwillig).
//!
//! Ohne Token rechnet der qli-Client „ohne Konto“: Er meldet sich mit dem allgemeinen Token aus seiner
//! `appsettings.json` an, und die Erträge gehen an die übergebene Qubic-Adresse. Mit Token rechnet er für das
//! eigene Konto bei qubic.li: Die Rechner erscheinen dann im Dashboard von platform.qubic.li, und qubic.li zahlt
//! an die Adresse aus, die dort im Konto hinterlegt ist.
//!
//! Das Token gilt nur für den Miner, der für mich rechnet (Empfänger „self“). Miner für Projekte und für den
//! Entwickler laufen weiter über deren Adresse, sonst landeten sie auf dem eigenen Konto.
//!
//! Gespeichert wird es in einer eigenen Datei im Datenordner, nicht in `settings.json`: Die Einstellungen gehen an
//! die Oberfläche, an „Meine Rechner“ und zurück; das Token soll den Rechner nicht verlassen. Der Inhalt ist
//! ein JWT von qubic.li; geprüft wird nur die Form (Aussteller, Ablaufdatum), die Signatur kann nur qubic.li prüfen.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::{json, Value};
use std::path::Path;

const FILE: &str = "qli-token.txt";
const ISSUER: &str = "https://qubic.li/";

/// Was sich aus dem Token ablesen lässt (ohne das Token selbst)
#[derive(Debug, Clone, PartialEq)]
pub struct TokenInfo {
    /// Ablauf (Unix-Sekunden)
    pub expires: i64,
}

/// Prüft die Form eines Tokens. Fehler: "token_format", "token_issuer", "token_expired".
pub fn parse(token: &str, now: i64) -> Result<TokenInfo, &'static str> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty()) || token.len() > 4096 {
        return Err("token_format");
    }
    let payload = URL_SAFE_NO_PAD.decode(parts[1].trim_end_matches('=')).map_err(|_| "token_format")?;
    let claims: Value = serde_json::from_slice(&payload).map_err(|_| "token_format")?;
    if claims["iss"].as_str() != Some(ISSUER) {
        return Err("token_issuer");
    }
    let expires = claims["exp"].as_i64().ok_or("token_format")?;
    if expires <= now {
        return Err("token_expired");
    }
    Ok(TokenInfo { expires })
}

/// Leerzeichen und Zeilenumbrüche entfernen (beim Kopieren aus der Webseite häufig), ebenso Anführungszeichen.
pub fn clean(token: &str) -> String {
    token.chars().filter(|c| !c.is_whitespace() && *c != '"' && *c != '\'').collect()
}

pub fn load(dir: &Path) -> Option<String> {
    let t = std::fs::read_to_string(dir.join(FILE)).ok()?;
    let t = t.trim().to_string();
    (!t.is_empty()).then_some(t)
}

/// Speichert das Token oder löscht die Datei (`None`).
pub fn save(dir: &Path, token: Option<&str>) -> std::io::Result<()> {
    let path = dir.join(FILE);
    match token {
        None => match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
        Some(t) => {
            std::fs::create_dir_all(dir)?;
            std::fs::write(&path, t)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
            }
            Ok(())
        }
    }
}

/// Zustand für die Oberfläche: hinterlegt, Ablaufdatum, abgelaufen. Nie das Token selbst.
pub fn status(token: Option<&str>, now: i64) -> Value {
    match token {
        None => json!({ "set": false }),
        Some(t) => match parse(t, now) {
            Ok(i) => json!({ "set": true, "expires": i.expires, "error": null }),
            Err(e) => json!({ "set": true, "expires": null, "error": e }),
        },
    }
}

/// Kurzer Fingerabdruck, um einen Wechsel des Tokens zu erkennen, ohne es irgendwo abzulegen.
/// Nur innerhalb eines Laufs der App verglichen (`mining_for` beginnt bei jedem Start leer); dass `DefaultHasher`
/// sich zwischen Rust-Versionen ändern darf, spielt deshalb keine Rolle.
pub fn fingerprint(token: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    token.hash(&mut h);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(claims: Value) -> String {
        format!("eyJhbGciOiJSUzI1NiJ9.{}.c2lnbmF0dXJl", URL_SAFE_NO_PAD.encode(claims.to_string()))
    }

    #[test]
    fn accepts_valid_and_rejects_bad_tokens() {
        let ok = token(json!({ "Id": "x", "iss": ISSUER, "exp": 2000 }));
        assert_eq!(parse(&ok, 1000), Ok(TokenInfo { expires: 2000 }));
        assert_eq!(parse(&ok, 2000), Err("token_expired"));
        assert_eq!(parse(&token(json!({ "iss": "https://example.org/", "exp": 2000 })), 1000), Err("token_issuer"));
        assert_eq!(parse(&token(json!({ "iss": ISSUER })), 1000), Err("token_format"));
        assert_eq!(parse("abc", 0), Err("token_format"));
        assert_eq!(parse("a..c", 0), Err("token_format"));
        assert_eq!(parse("a.!!!.c", 0), Err("token_format"));
    }

    #[test]
    fn clean_removes_whitespace_and_quotes() {
        assert_eq!(clean(" \"ab.c\nd.e\" "), "ab.cd.e");
    }

    #[test]
    fn status_never_contains_the_token() {
        let t = token(json!({ "iss": ISSUER, "exp": 2000 }));
        let s = status(Some(&t), 1000);
        assert_eq!(s["set"], true);
        assert_eq!(s["expires"], 2000);
        assert!(!s.to_string().contains(&t[..20]));
        assert_eq!(status(None, 0)["set"], false);
        assert_eq!(status(Some("kaputt"), 0)["error"], "token_format");
    }

    #[test]
    fn save_load_and_remove() {
        let dir = std::env::temp_dir().join(format!("ah-token-{}", rand::random::<u32>()));
        assert_eq!(load(&dir), None);
        save(&dir, Some("a.b.c")).unwrap();
        assert_eq!(load(&dir).as_deref(), Some("a.b.c"));
        save(&dir, None).unwrap();
        assert_eq!(load(&dir), None);
        save(&dir, None).unwrap(); // zweimal löschen ist kein Fehler
    }
}
