fn main() {
    // Öffentlicher Prüfschlüssel: aus der Umgebung (AH_SIGNING_PUBKEY) oder aus app/signing-pubkey.txt,
    // die `npm run setup` im Server-Ordner schreibt. Der Schlüssel ist öffentlich und darf ins Repository.
    // Gilt für App und Server-Dienst, weil beide diesen Kern benutzen.
    println!("cargo:rerun-if-changed=../signing-pubkey.txt");
    println!("cargo:rerun-if-env-changed=AH_SIGNING_PUBKEY");
    println!("cargo:rerun-if-env-changed=AH_SERVER_URL");
    if std::env::var("AH_SIGNING_PUBKEY").map(|v| v.trim().is_empty()).unwrap_or(true) {
        if let Ok(k) = std::fs::read_to_string("../signing-pubkey.txt") {
            let k = k.trim();
            if !k.is_empty() {
                println!("cargo:rustc-env=AH_SIGNING_PUBKEY={k}");
            }
        }
    }
}
