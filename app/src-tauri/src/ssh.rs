//! Installation des Qubic@home-Dienstes auf einem gemieteten Linux-Server per SSH.
//!
//! Ablauf: verbinden → Hostschlüssel prüfen (den der Nutzer vorher bestätigt hat) → anmelden → Hardware prüfen
//! → Programm und Installationsskript hochladen → Skript als root ausführen → Verbindung trennen.
//! SSH-Passwort, Schlüssel-Passphrase und sudo-Passwort werden nie gespeichert; sie leben nur während dieses Ablaufs.
//! Über den SSH-Kanal (geprüfter Hostschlüssel) erhält die App den Zertifikats-Fingerabdruck des Dienstes.

use russh::client::{self, Handle};
use russh::keys::{HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh::ChannelMsg;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Das Installationsskript liegt neben dem Dienst und wird in die App eingebaut.
const INSTALL_SH: &str = include_str!("../../agent/install.sh");

const PROBE_SH: &str = r#"echo "arch=$(uname -m)"
echo "avx2=$(grep -cw avx2 /proc/cpuinfo 2>/dev/null)"
echo "mem_kb=$(awk '/MemTotal/ {print $2}' /proc/meminfo 2>/dev/null)"
echo "cores=$(nproc 2>/dev/null)"
echo "os=$(. /etc/os-release 2>/dev/null && echo "$PRETTY_NAME")"
echo "uid=$(id -u)"
echo "systemd=$(command -v systemctl >/dev/null 2>&1 && echo yes || echo no)"
echo "client_ip=${SSH_CLIENT%% *}"
echo "sudo_nopass=$(sudo -n true 2>/dev/null && echo yes || echo no)"
echo "installed=$(test -x /opt/qubic-at-home/qubic-at-home-agent && echo yes || echo no)"
"#;

#[derive(Deserialize, Clone)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Auth {
    Password { password: String },
    Key { path: String, passphrase: Option<String> },
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub arch: String,
    pub avx2: bool,
    pub ram_gb: f64,
    pub cores: u32,
    pub os: String,
    pub root: bool,
    pub systemd: bool,
    pub client_ip: String,
    pub sudo_nopass: bool,
    pub installed: bool,
}

pub struct Request {
    pub host: String,
    pub ssh_port: u16,
    pub user: String,
    pub auth: Auth,
    pub sudo_password: Option<String>,
    /// Vom Nutzer bestätigter Hostschlüssel (SHA256:…)
    pub host_key: String,
    /// "all" (Port für alle öffnen), "ip" (nur für die IP dieses PCs) oder "none"
    pub firewall: String,
    pub port: u16,
    pub owner_key: String,
    pub owner_name: String,
    pub agent_binary: Vec<u8>,
}

pub struct Installed {
    pub fingerprint: String,
    pub firewall: String,
    pub probe: Probe,
}

struct Checker {
    expected: Option<String>,
    seen: Arc<Mutex<Option<String>>>,
}

impl client::Handler for Checker {
    type Error = russh::Error;

    async fn check_server_key(&mut self, key: &PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        let fp = key.public_key().fingerprint(HashAlg::Sha256).to_string();
        *self.seen.lock().unwrap() = Some(fp.clone());
        Ok(self.expected.as_deref() == Some(fp.as_str()))
    }
}

/// Erlaubt Rechnernamen, IPv4 und IPv6, nichts sonst.
pub fn valid_host(host: &str) -> bool {
    !host.is_empty() && host.len() <= 253 && host.bytes().all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b)) && !host.starts_with('-')
}

fn valid_user(user: &str) -> bool {
    !user.is_empty() && user.len() <= 32 && user.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) && !user.starts_with('-')
}

/// Text in einfache Anführungszeichen für die Shell setzen
fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn config() -> Arc<client::Config> {
    Arc::new(client::Config { inactivity_timeout: Some(Duration::from_secs(120)), ..Default::default() })
}

async fn connect(host: &str, port: u16, expected: Option<String>) -> (Result<Handle<Checker>, String>, Option<String>) {
    let seen = Arc::new(Mutex::new(None));
    let handler = Checker { expected, seen: seen.clone() };
    let r = tokio::time::timeout(Duration::from_secs(15), client::connect(config(), (host, port), handler)).await;
    let fp = seen.lock().unwrap().clone();
    let r = match r {
        Err(_) => Err("ssh_timeout".to_string()),
        Ok(Err(russh::Error::UnknownKey)) => Err("host_key_changed".to_string()),
        Ok(Err(e)) => Err(format!("ssh_unreachable:{e}")),
        Ok(Ok(h)) => Ok(h),
    };
    (r, fp)
}

/// Erster Kontakt: Hostschlüssel des Servers lesen, ohne sich anzumelden. Der Nutzer bestätigt ihn,
/// bevor ein Passwort gesendet wird (Schutz vor einem untergeschobenen Server).
pub async fn host_key(host: &str, port: u16) -> Result<String, String> {
    if !valid_host(host) {
        return Err("bad_host".into());
    }
    let (r, fp) = connect(host, port, None).await;
    match (r, fp) {
        (_, Some(fp)) => Ok(fp),
        (Err(e), None) => Err(e),
        (Ok(_), None) => Err("ssh_unreachable".into()),
    }
}

/// Führt einen Befehl aus. `stdin` wird gesendet und danach geschlossen. `on_line` bekommt jede Ausgabezeile sofort.
async fn exec(h: &Handle<Checker>, cmd: &str, stdin: Option<&[u8]>, mut on_line: impl FnMut(&str)) -> Result<(u32, String, String), String> {
    let mut ch = h.channel_open_session().await.map_err(|e| format!("ssh_channel:{e}"))?;
    ch.exec(true, cmd).await.map_err(|e| format!("ssh_exec:{e}"))?;
    if let Some(data) = stdin {
        ch.data(data).await.map_err(|e| format!("ssh_upload:{e}"))?;
    }
    ch.eof().await.map_err(|e| format!("ssh_exec:{e}"))?;
    let (mut out, mut err, mut code) = (Vec::new(), Vec::new(), None);
    let mut line = Vec::new();
    while let Some(msg) = ch.wait().await {
        match msg {
            ChannelMsg::Data { data } => {
                out.extend_from_slice(&data);
                for b in data.iter() {
                    if *b == b'\n' {
                        on_line(String::from_utf8_lossy(&line).trim());
                        line.clear();
                    } else {
                        line.push(*b);
                    }
                }
            }
            ChannelMsg::ExtendedData { data, .. } => err.extend_from_slice(&data),
            ChannelMsg::ExitStatus { exit_status } => code = Some(exit_status),
            _ => {}
        }
    }
    Ok((code.unwrap_or(255), String::from_utf8_lossy(&out).into_owned(), String::from_utf8_lossy(&err).into_owned()))
}

fn parse_probe(text: &str) -> Probe {
    let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).unwrap_or("").trim().to_string();
    let mem_kb: f64 = get("mem_kb").parse().unwrap_or(0.0);
    Probe {
        arch: get("arch"),
        avx2: get("avx2").parse::<u32>().unwrap_or(0) > 0,
        ram_gb: (mem_kb / 1_048_576.0 * 10.0).round() / 10.0,
        cores: get("cores").parse().unwrap_or(0),
        os: get("os"),
        root: get("uid") == "0",
        systemd: get("systemd") == "yes",
        client_ip: get("client_ip"),
        sudo_nopass: get("sudo_nopass") == "yes",
        installed: get("installed") == "yes",
    }
}

fn expand_home(path: &str) -> std::path::PathBuf {
    match path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        Some(rest) => dirs::home_dir().unwrap_or_default().join(rest),
        None => std::path::PathBuf::from(path),
    }
}

async fn authenticate(h: &mut Handle<Checker>, user: &str, auth: &Auth) -> Result<(), String> {
    let ok = match auth {
        Auth::Password { password } => h.authenticate_password(user, password.as_str()).await.map_err(|e| format!("ssh_auth:{e}"))?.success(),
        Auth::Key { path, passphrase } => {
            let pass = passphrase.as_deref().filter(|p| !p.is_empty());
            let key = russh::keys::load_secret_key(expand_home(path), pass).map_err(|e| {
                let t = e.to_string();
                if t.contains("ecrypt") || t.contains("assphrase") { "key_passphrase".to_string() } else { format!("key_file:{t}") }
            })?;
            let hash = h.best_supported_rsa_hash().await.ok().flatten().flatten();
            h.authenticate_publickey(user, PrivateKeyWithHashAlg::new(Arc::new(key), hash)).await.map_err(|e| format!("ssh_auth:{e}"))?.success()
        }
    };
    if ok { Ok(()) } else { Err("auth_failed".into()) }
}

/// Installiert oder aktualisiert den Dienst. `progress` bekommt Schritte wie "connect", "check", "upload", "start".
pub async fn install(req: Request, progress: impl Fn(&str, Option<&Probe>)) -> Result<Installed, String> {
    if !valid_host(&req.host) {
        return Err("bad_host".into());
    }
    if !valid_user(&req.user) {
        return Err("bad_user".into());
    }
    progress("connect", None);
    let (r, _) = connect(&req.host, req.ssh_port, Some(req.host_key.clone())).await;
    let mut h = r?;
    authenticate(&mut h, &req.user, &req.auth).await?;

    progress("check", None);
    let (_, out, _) = exec(&h, "sh -s", Some(PROBE_SH.as_bytes()), |_| {}).await?;
    let probe = parse_probe(&out);
    progress("checked", Some(&probe));
    if probe.arch != "x86_64" {
        return Err(format!("arch:{}", probe.arch));
    }
    if !probe.avx2 {
        return Err("no_avx2".into());
    }
    if !probe.systemd {
        return Err("no_systemd".into());
    }
    // sudo: ohne Passwort, mit eigenem sudo-Passwort oder mit dem SSH-Passwort
    let sudo_pw = req.sudo_password.clone().filter(|p| !p.is_empty()).or(match &req.auth {
        Auth::Password { password } => Some(password.clone()),
        Auth::Key { .. } => None,
    });
    if !probe.root && !probe.sudo_nopass && sudo_pw.is_none() {
        return Err("need_sudo_password".into());
    }
    let firewall = match req.firewall.as_str() {
        "all" => "all".to_string(),
        "ip" => match probe.client_ip.parse::<std::net::IpAddr>() {
            Ok(ip) => format!("ip:{ip}"),
            Err(_) => return Err("no_client_ip".into()),
        },
        _ => "none".to_string(),
    };

    progress("upload", None);
    let dir = "$HOME/.qubic-at-home-install";
    for (name, data) in [("qubic-at-home-agent", req.agent_binary.as_slice()), ("install.sh", INSTALL_SH.as_bytes())] {
        let cmd = format!("sh -c 'umask 077; mkdir -p \"{dir}\" && cat > \"{dir}/{name}\"'");
        let (code, _, err) = exec(&h, &cmd, Some(data), |_| {}).await?;
        if code != 0 {
            return Err(format!("upload_failed:{}", err.trim()));
        }
    }

    let args = [req.port.to_string(), req.owner_key.clone(), req.owner_name.clone(), firewall]
        .iter()
        .map(|a| sh_quote(a))
        .collect::<Vec<_>>()
        .join(" ");
    let (sudo, stdin) = if probe.root {
        ("", None)
    } else if probe.sudo_nopass {
        ("sudo -n ", None)
    } else {
        ("sudo -S -p \"\" ", sudo_pw.map(|p| format!("{p}\n")))
    };
    let cmd = format!("sh -c 'cd \"{dir}\" && exec {sudo}sh ./install.sh \"$@\"' sh {args}");
    let mut fingerprint = None;
    let mut fw_result = String::from("none");
    let mut error = None;
    let result = exec(&h, &cmd, stdin.as_deref().map(str::as_bytes), |line| {
        if let Some(step) = line.strip_prefix("AH_STEP=") {
            progress(step, None);
        } else if let Some(fp) = line.strip_prefix("AH_FINGERPRINT=") {
            fingerprint = Some(fp.to_string());
        } else if let Some(fw) = line.strip_prefix("AH_FIREWALL=") {
            fw_result = fw.to_string();
        } else if let Some(e) = line.strip_prefix("AH_ERROR=") {
            error = Some(e.to_string());
        }
    })
    .await;
    // Hochgeladene Dateien immer entfernen
    let _ = exec(&h, &format!("sh -c 'rm -rf \"{dir}\"'"), None, |_| {}).await;
    let _ = h.disconnect(russh::Disconnect::ByApplication, "", "").await;

    let (code, out, err) = result?;
    if let Some(e) = error {
        return Err(if e == "service_failed" { format!("service_failed:{}", out.lines().rev().take(8).collect::<Vec<_>>().join(" | ")) } else { e });
    }
    if code != 0 {
        let e = err.to_lowercase();
        return Err(if e.contains("sudo") || e.contains("password") || e.contains("passwort") { "sudo_failed".into() } else { format!("install_failed:{}", err.trim()) });
    }
    let fingerprint = fingerprint.filter(|f| f.len() == 64 && f.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("install_failed:kein Fingerabdruck")?;
    Ok(Installed { fingerprint, firewall: fw_result, probe })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_users_and_quoting() {
        assert!(valid_host("203.0.113.7"));
        assert!(valid_host("2001:db8::1"));
        assert!(valid_host("miner-1.example.org"));
        assert!(!valid_host("a;rm -rf /"));
        assert!(!valid_host("-oProxyCommand=x"));
        assert!(valid_user("root"));
        assert!(!valid_user("root; reboot"));
        assert_eq!(sh_quote("Mein PC"), "'Mein PC'");
        assert_eq!(sh_quote("a'b"), "'a'\\''b'");
    }

    #[test]
    fn probe_is_parsed() {
        let p = parse_probe("arch=x86_64\navx2=16\nmem_kb=32768000\ncores=16\nos=Ubuntu 24.04 LTS\nuid=1000\nsystemd=yes\nclient_ip=198.51.100.4\nsudo_nopass=no\ninstalled=no\n");
        assert!(p.avx2 && p.systemd && !p.root && !p.sudo_nopass);
        assert_eq!(p.cores, 16);
        assert_eq!(p.ram_gb, 31.3);
        assert_eq!(p.client_ip, "198.51.100.4");
        let none = parse_probe("arch=aarch64\navx2=0\n");
        assert!(!none.avx2);
    }

    /// Ganzer Ablauf gegen einen echten Linux-Server mit systemd und SSH (z. B. ein Test-Container).
    /// AH_IT_SSH_HOST=… AH_IT_SSH_USER=… AH_IT_SSH_PASSWORD=… AH_AGENT_BINARY=… cargo test install_on_real_server -- --ignored
    #[tokio::test]
    #[ignore]
    async fn install_on_real_server() {
        use qubic_at_home_core::keys::DeviceKey;
        use qubic_at_home_core::remote::RemoteClient;
        let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} fehlt"));
        let (host, user, password) = (env("AH_IT_SSH_HOST"), env("AH_IT_SSH_USER"), env("AH_IT_SSH_PASSWORD"));
        let binary = std::fs::read(env("AH_AGENT_BINARY")).unwrap();
        let dir = std::env::temp_dir().join(format!("ah-ssh-it-{}", std::process::id()));
        let key = DeviceKey::load_or_create_named(&dir, "remote.key").unwrap();
        let hk = host_key(&host, 22).await.unwrap();
        assert!(hk.starts_with("SHA256:"), "{hk}");
        let req = |host_key: &str, pw: &str| Request {
            host: host.clone(),
            ssh_port: 22,
            user: user.clone(),
            auth: Auth::Password { password: pw.into() },
            sudo_password: None,
            host_key: host_key.into(),
            firewall: "all".into(),
            port: 7451,
            owner_key: key.public_x(),
            owner_name: "Test PC".into(),
            agent_binary: binary.clone(),
        };
        // Falscher Hostschlüssel: kein Passwort wird gesendet
        assert_eq!(install(req("SHA256:falsch", &password), |_, _| {}).await.err().unwrap(), "host_key_changed");
        // Falsches Passwort
        assert_eq!(install(req(&hk, "falsch"), |_, _| {}).await.err().unwrap(), "auth_failed");
        // Richtig: Installation über sudo mit Passwort
        let steps = Mutex::new(Vec::new());
        let done = install(req(&hk, &password), |s, _| steps.lock().unwrap().push(s.to_string())).await.unwrap();
        println!("Schritte: {:?}, Firewall: {}", steps.lock().unwrap(), done.firewall);
        assert!(done.probe.avx2 && !done.probe.root);
        assert_eq!(steps.lock().unwrap().last().map(String::as_str), Some("start"));
        let cl = RemoteClient::new(&host, 7451, &done.fingerprint).unwrap();
        let mut st = Err(String::new());
        for _ in 0..10 {
            st = cl.call(&key, "GET", "/v1/status", None).await;
            if st.is_ok() { break; }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        let st = st.unwrap();
        assert_eq!(st["apiVersion"], 1);
        assert_eq!(st["settings"]["when"], "always");
        println!("Server: {} Kerne, {} GB, Zustand {}", st["hardware"]["cores"], st["hardware"]["ram_gb"], st["status"]["reason"]);
        // Für wen rechnen: Einrichtung aus der Ferne gegen einen echten Qubic@home-Server (optional)
        if let Ok(api) = std::env::var("AH_IT_API") {
            let seed = serde_json::json!({ "mode": "self", "address": "a".repeat(55), "serverUrl": api });
            assert_eq!(cl.call(&key, "POST", "/v1/setup", Some(&seed)).await.unwrap_err(), "seed");
            let body = serde_json::json!({ "mode": "self", "address": "C".repeat(60), "supportDev": true, "serverUrl": api });
            let d = cl.call(&key, "POST", "/v1/setup", Some(&body)).await.unwrap();
            assert!(d["alias"].as_str().is_some_and(|a| !a.is_empty()));
            tokio::time::sleep(Duration::from_secs(7)).await;
            let st = cl.call(&key, "GET", "/v1/status", None).await.unwrap();
            assert_ne!(st["status"]["reason"], "status.setup", "Dienst hat die Einrichtung übernommen");
            println!("Nach Einrichtung: {} / Fehler: {}", st["status"]["reason"], st["status"]["error"]);
        }
        // Zweite Installation (Update) behält Zertifikat und Kopplung
        let again = install(req(&hk, &password), |_, _| {}).await.unwrap();
        assert_eq!(again.fingerprint, done.fingerprint);
    }
}
