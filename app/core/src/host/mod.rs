//! Fernsteuerbarer Rechner: HTTPS-Schnittstelle, über die eine andere App diesen Rechner steuert.
//! Benutzt vom Linux-Dienst (`app/agent`, gemietete Server) und von der Computer-App selbst, wenn sie
//! „Von einem anderen PC steuern lassen“ eingeschaltet hat (Rechner im eigenen Netzwerk).

pub mod config;
pub mod server;
pub mod tls;

use std::net::{IpAddr, UdpSocket};

/// Name dieses Rechners (Windows: COMPUTERNAME, Linux: /etc/hostname)
pub fn hostname() -> String {
    std::env::var("COMPUTERNAME")
        .ok()
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// IPv4-Adresse dieses Rechners im eigenen Netzwerk (die, über die er ins Internet geht).
/// Es wird nichts gesendet: Ein UDP-„connect“ wählt nur die Route aus.
pub fn lan_address() -> Option<String> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?; // Dokumentationsadresse, wird nie erreicht
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then(|| ip.to_string())
}

/// Liegt die Adresse im eigenen Netzwerk? (privat, link-lokal oder dieser Rechner)
pub fn is_local(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.is_private() || v4.is_link_local() || v4.is_loopback(),
        IpAddr::V6(v6) => {
            let first = v6.segments()[0];
            v6.is_loopback() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_addresses() {
        for ip in ["192.168.1.20", "10.0.0.5", "172.16.3.4", "169.254.1.1", "127.0.0.1", "::1", "fd00::5", "fe80::1", "::ffff:192.168.0.9"] {
            assert!(is_local(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "100.64.0.1", "172.32.0.1", "2001:db8::1", "::ffff:8.8.8.8"] {
            assert!(!is_local(ip.parse().unwrap()), "{ip}");
        }
    }
}
