//! Einstellungen der Fernsteuerung (nicht des Miners): Wo hört der Rechner, und wer darf ihn steuern?
//! Gespeichert als `agent.json` im Datenordner. Enthält nur öffentliche Schlüssel, keine Passwörter.

use crate::remote::DEFAULT_PORT;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Owner {
    /// Öffentlicher Fernsteuer-Schlüssel der App (base64url, Ed25519)
    pub key: String,
    /// Name des PCs, von dem aus gekoppelt wurde (nur zur Anzeige)
    pub name: String,
    /// Unix-Sekunden
    pub added: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AgentConfig {
    /// Fernzugriff eingeschaltet? Aus = nur am Server selbst erreichbar (127.0.0.1).
    pub remote: bool,
    pub port: u16,
    pub owners: Vec<Owner>,
}

impl Default for AgentConfig {
    fn default() -> Self {
        AgentConfig { remote: false, port: DEFAULT_PORT, owners: Vec::new() }
    }
}

impl AgentConfig {
    pub fn load(dir: &Path) -> AgentConfig {
        std::fs::read_to_string(dir.join("agent.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let tmp = dir.join("agent.json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, dir.join("agent.json"))
    }

    pub fn owner_keys(&self) -> Vec<String> {
        self.owners.iter().map(|o| o.key.clone()).collect()
    }

    /// Fügt einen Besitzer hinzu (oder aktualisiert den Namen). Prüft das Schlüsselformat.
    pub fn add_owner(&mut self, key: &str, name: &str, now: i64) -> Result<(), String> {
        if !valid_key(key) {
            return Err("Ungültiger Schlüssel (erwartet: 43 Zeichen base64url)".into());
        }
        let name: String = name.chars().filter(|c| c.is_alphanumeric() || " .-_".contains(*c)).take(40).collect();
        match self.owners.iter_mut().find(|o| o.key == key) {
            Some(o) => o.name = name,
            None => self.owners.push(Owner { key: key.into(), name, added: now }),
        }
        Ok(())
    }

    pub fn remove_owner(&mut self, key: &str) -> bool {
        let before = self.owners.len();
        self.owners.retain(|o| o.key != key);
        self.owners.len() != before
    }
}

/// Ed25519-Schlüssel als base64url ohne Auffüllung: genau 43 Zeichen
pub fn valid_key(key: &str) -> bool {
    key.len() == 43 && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owners_are_checked_and_saved() {
        let dir = std::env::temp_dir().join(format!("ah-agent-cfg-{}", std::process::id()));
        let mut c = AgentConfig::default();
        assert!(c.add_owner("kurz", "PC", 1).is_err());
        let k = "A".repeat(43);
        c.add_owner(&k, "Mein PC; rm -rf /", 1).unwrap();
        assert_eq!(c.owners[0].name, "Mein PC rm -rf ", "Sonderzeichen fallen weg");
        c.add_owner(&k, "Neu", 2).unwrap();
        assert_eq!(c.owners.len(), 1, "kein doppelter Eintrag");
        c.save(&dir).unwrap();
        let again = AgentConfig::load(&dir);
        assert_eq!(again.owner_keys(), vec![k.clone()]);
        assert!(c.remove_owner(&k));
        assert!(c.owners.is_empty());
    }
}
