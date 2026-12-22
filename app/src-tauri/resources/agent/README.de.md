[English](README.md) · **Deutsch**

# Server-Programm für „Meine Rechner”

Hier liegt beim Bauen `qubic-at-home-agent-linux-x64`: der Qubic@home-Dienst für Linux-Server (statisch gebaut, läuft auf
jedem x86_64-Linux mit systemd). Die App lädt ihn bei „Server hinzufügen“ per SSH auf den Server.

Die Datei wird nicht ins Repository eingecheckt. GitHub Actions baut sie (`.github/workflows/build.yml`, Job `agent`) und legt sie
vor dem Bauen der App hierher. Von Hand:

```
cd app/agent
cargo build --release --target x86_64-unknown-linux-musl
cp target/x86_64-unknown-linux-musl/release/qubic-at-home-agent ../src-tauri/resources/agent/qubic-at-home-agent-linux-x64
```

Zum Entwickeln geht auch die Umgebungsvariable `AH_AGENT_BINARY=<pfad>`.
