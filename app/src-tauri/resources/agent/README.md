**English** · [Deutsch](README.de.md)

# Agent binary for "My computers"

The file `qubic-at-home-agent-linux-x64` is placed here during the build: the Qubic@home agent for Linux servers (statically linked, runs on any x86_64 Linux with systemd). The app uploads it to the server via SSH when "Add server" is used.

The file is not checked into the repository. GitHub Actions builds it (`.github/workflows/build.yml`, job `agent`) and places it here before building the app. By hand:

```
cd app/agent
cargo build --release --target x86_64-unknown-linux-musl
cp target/x86_64-unknown-linux-musl/release/qubic-at-home-agent ../src-tauri/resources/agent/qubic-at-home-agent-linux-x64
```

For development, the environment variable `AH_AGENT_BINARY=<path>` can also be used.
