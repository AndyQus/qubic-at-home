//! Liste „Meine Rechner“: Rechner, die diese App fernsteuert. Zwei Arten:
//! - `ssh`: gemieteter Linux-Server, per SSH eingerichtet
//! - `lan`: PC im eigenen Netzwerk mit der Qubic@home-App, per Code gekoppelt
//!
//! Gespeichert in `servers.json` im App-Ordner. Enthält keine Passwörter, nur Adresse, Port und die
//! Fingerabdrücke, an denen die App den richtigen Rechner erkennt.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: String,
    /// `ssh` (gemieteter Server) oder `lan` (PC im eigenen Netzwerk). Fehlt das Feld: dann `ssh`.
    #[serde(default = "kind_ssh")]
    pub kind: String,
    pub name: String,
    pub host: String,
    /// Port des Qubic@home-Dienstes
    pub port: u16,
    /// SHA-256 des TLS-Zertifikats des Dienstes (Hex)
    pub fingerprint: String,
    /// Nur bei `ssh`; bei `lan` 0 bzw. leer
    pub ssh_port: u16,
    pub ssh_user: String,
    /// SSH-Hostschlüssel (SHA256:…), für spätere Updates per SSH
    pub host_key: String,
    /// Unix-Sekunden
    pub added: i64,
    /// Bekommt dieser Rechner beim Speichern „Für wen“ von diesem PC (Empfänger, Aufteilung, Entwickler-Anteil)?
    /// Fehlt in Listen älterer Versionen; `migrate` übernimmt dann den früheren Haken für alle Server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_pc: Option<bool>,
}

pub const KIND_SSH: &str = "ssh";
pub const KIND_LAN: &str = "lan";

fn kind_ssh() -> String {
    KIND_SSH.into()
}

impl Server {
    pub fn follows_pc(&self) -> bool {
        self.follow_pc.unwrap_or(false)
    }
}

/// Ältere Listen kannten nur einen Haken für alle Server (`sync_servers`). Rechner ohne eigenen Wert bekommen ihn.
/// Ergebnis: ob sich etwas geändert hat (dann speichern).
pub fn migrate(list: &mut [Server], sync_all: bool) -> bool {
    let mut changed = false;
    for s in list.iter_mut().filter(|s| s.follow_pc.is_none()) {
        s.follow_pc = Some(sync_all);
        changed = true;
    }
    changed
}

pub fn load(dir: &Path) -> Vec<Server> {
    std::fs::read_to_string(dir.join("servers.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save(dir: &Path, list: &[Server]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join("servers.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(list)?)?;
    std::fs::rename(tmp, dir.join("servers.json"))
}

/// Anzeigename: nur druckbare Zeichen, höchstens 40
pub fn clean_name(name: &str, fallback: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control()).take(40).collect();
    let n = n.trim();
    if n.is_empty() { fallback.to_string() } else { n.to_string() }
}

/// Name dieses PCs für die Liste der Besitzer auf dem Server
pub fn pc_name() -> String {
    let raw = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .or_else(|_| std::fs::read_to_string("/etc/hostname"))
        .unwrap_or_else(|_| "PC".into());
    let n: String = raw.trim().chars().filter(|c| c.is_ascii_alphanumeric() || "-_.".contains(*c)).take(40).collect();
    if n.is_empty() { "PC".into() } else { n }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load() {
        let dir = std::env::temp_dir().join(format!("ah-servers-{}", std::process::id()));
        let s = Server { id: "a1".into(), kind: KIND_LAN.into(), name: "Miner 1".into(), host: "203.0.113.7".into(), port: 7451, fingerprint: "ab".repeat(32), ssh_port: 22, ssh_user: "root".into(), host_key: "SHA256:x".into(), added: 1, follow_pc: Some(true) };
        save(&dir, &[s.clone()]).unwrap();
        assert_eq!(load(&dir), vec![s]);
        assert_eq!(clean_name("  ", "203.0.113.7"), "203.0.113.7");
        assert!(!pc_name().is_empty());
    }

    #[test]
    fn old_lists_take_the_former_checkbox() {
        let old = r#"[{"id":"a1","name":"M","host":"h","port":7451,"fingerprint":"f","sshPort":22,"sshUser":"root","hostKey":"k","added":1}]"#;
        let mut list: Vec<Server> = serde_json::from_str(old).unwrap();
        assert_eq!(list[0].follow_pc, None);
        assert_eq!(list[0].kind, KIND_SSH, "alte Einträge sind gemietete Server");
        assert!(!list[0].follows_pc());
        assert!(migrate(&mut list, true));
        assert!(list[0].follows_pc());
        // ein eigener Wert bleibt, auch wenn der alte Haken anders war
        list[0].follow_pc = Some(false);
        assert!(!migrate(&mut list, true));
        assert!(!list[0].follows_pc());
        assert!(serde_json::to_string(&list).unwrap().contains("\"followPc\":false"));
    }
}
