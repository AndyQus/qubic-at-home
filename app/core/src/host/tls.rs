//! Eigenes TLS-Zertifikat des Dienstes. Wird beim ersten Start erzeugt und bleibt gleich.
//! Die App vertraut ihm nicht über eine Zertifizierungsstelle, sondern über den Fingerabdruck,
//! den sie bei der Installation per SSH oder bei der Kopplung per Code (beides geprüfte Wege) erhalten hat.

use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::Arc;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio_rustls::rustls::{self, ServerConfig};
use tokio_rustls::TlsAcceptor;

pub struct Identity {
    pub cert: Vec<u8>,
    pub key: Vec<u8>,
}

/// Lädt Zertifikat und Schlüssel aus dem Datenordner oder erzeugt sie.
pub fn load_or_create(dir: &Path) -> Result<Identity, String> {
    let (cp, kp) = (dir.join("tls-cert.der"), dir.join("tls-key.der"));
    if let (Ok(cert), Ok(key)) = (std::fs::read(&cp), std::fs::read(&kp)) {
        if !cert.is_empty() && !key.is_empty() {
            return Ok(Identity { cert, key });
        }
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let ck = rcgen::generate_simple_self_signed(vec!["qubic-at-home".to_string()]).map_err(|e| e.to_string())?;
    let id = Identity { cert: ck.cert.der().to_vec(), key: ck.key_pair.serialize_der() };
    write_private(&kp, &id.key)?;
    std::fs::write(&cp, &id.cert).map_err(|e| e.to_string())?;
    Ok(id)
}

fn write_private(path: &Path, data: &[u8]) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// SHA-256 des Zertifikats, kleingeschrieben als Hex (64 Zeichen)
pub fn fingerprint(cert: &[u8]) -> String {
    hex::encode(Sha256::digest(cert))
}

pub fn acceptor(id: &Identity) -> Result<TlsAcceptor, String> {
    // ring statt aws-lc-rs: baut ohne C-Werkzeuge (cmake, nasm), auch statisch für Linux (musl).
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(vec![CertificateDer::from(id.cert.clone())], PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(id.key.clone())))
        .map_err(|e| e.to_string())?;
    Ok(TlsAcceptor::from(Arc::new(config)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificate_stays_the_same() {
        let dir = std::env::temp_dir().join(format!("ah-tls-{}", std::process::id()));
        let a = load_or_create(&dir).unwrap();
        let b = load_or_create(&dir).unwrap();
        assert_eq!(fingerprint(&a.cert), fingerprint(&b.cert));
        assert_eq!(fingerprint(&a.cert).len(), 64);
        assert!(acceptor(&a).is_ok());
    }
}
