//! Geräteschlüssel (Ed25519). Wird beim ersten Start erzeugt und verlässt den PC nie.
//! Er hat nichts mit der Qubic-Wallet zu tun: Er beweist dem Server nur, dass Anfragen
//! von diesem Gerät kommen (z. B. Team ändern).

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use std::path::Path;

pub struct DeviceKey {
    key: SigningKey,
}

impl DeviceKey {
    pub fn load_or_create(dir: &Path) -> std::io::Result<DeviceKey> {
        Self::load_or_create_named(dir, "device.key")
    }

    /// Wie `load_or_create`, aber mit eigenem Dateinamen (z. B. `remote.key` für die Fernsteuerung von Servern).
    pub fn load_or_create_named(dir: &Path, file: &str) -> std::io::Result<DeviceKey> {
        let path = dir.join(file);
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(bytes) = STANDARD.decode(text.trim()) {
                if let Ok(arr) = <[u8; 32]>::try_from(bytes.as_slice()) {
                    return Ok(DeviceKey { key: SigningKey::from_bytes(&arr) });
                }
            }
        }
        std::fs::create_dir_all(dir)?;
        let key = SigningKey::generate(&mut rand::rngs::OsRng); // sicherer Zufall des Systems
        std::fs::write(&path, STANDARD.encode(key.to_bytes()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        }
        Ok(DeviceKey { key })
    }

    /// Öffentlicher Schlüssel als base64url ohne Auffüllung (wie JWK "x").
    pub fn public_x(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.key.verifying_key().to_bytes())
    }

    pub fn sign_b64(&self, message: &[u8]) -> String {
        STANDARD.encode(self.key.sign(message).to_bytes())
    }
}

/// Prüft eine Signatur über `payload` mit einem öffentlichen Schlüssel im base64url-Format.
pub fn verify_payload(public_x: &str, payload: &str, signature_b64: &str) -> bool {
    let Ok(pk) = URL_SAFE_NO_PAD.decode(public_x) else { return false };
    let Ok(pk) = <[u8; 32]>::try_from(pk.as_slice()) else { return false };
    let Ok(vk) = VerifyingKey::from_bytes(&pk) else { return false };
    let Ok(sig) = STANDARD.decode(signature_b64) else { return false };
    let Ok(sig) = <[u8; 64]>::try_from(sig.as_slice()) else { return false };
    vk.verify(payload.as_bytes(), &Signature::from_bytes(&sig)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_and_verify() {
        let dir = std::env::temp_dir().join(format!("ah-key-{}", rand::random::<u32>()));
        let k = DeviceKey::load_or_create(&dir).unwrap();
        let again = DeviceKey::load_or_create(&dir).unwrap();
        assert_eq!(k.public_x(), again.public_x(), "Schlüssel bleibt nach Neustart gleich");
        let sig = k.sign_b64(b"hallo");
        assert!(verify_payload(&k.public_x(), "hallo", &sig));
        assert!(!verify_payload(&k.public_x(), "hallo!", &sig));
    }
}
