**English** · [Deutsch](SECURITY.de.md)

# Security policy

## Reporting a vulnerability

Please do **not** open a public issue for security vulnerabilities. Report them privately via GitHub: *Security › Report a vulnerability* in this repository. Include what you found, where (file and line, if possible) and how to reproduce it. You will get an answer as soon as possible; once a fix is released, the finding is credited in the [CHANGELOG](CHANGELOG.md) if you wish.

Ordinary bugs and questions are welcome as normal issues.

## Supported versions

Only the latest release receives fixes. Qubic@home is in early development (below 1.0.0).

## Auditing the code

The code is open so that anyone can check it, also with an AI assistant such as Claude. Areas that matter most for trust:

| Area | Where |
| --- | --- |
| Which address each miner mines to, and how cores are shared out (including the developer core) | `app/core/src/split.rs`, `app/core/src/miner.rs`, `app/core/src/settings.rs` |
| Signature and checksum checks of the miner and the project list | `app/core/src/keys.rs`, `app/core/src/api.rs`, `app/core/src/miner.rs`, `app/signing-pubkey.txt`, `server/scripts/sign.js` |
| Remote control of further computers (pairing, TLS pinning, signed commands, SSH setup) | `app/core/src/host/`, `app/core/src/remote.rs`, `app/core/src/pairing.rs`, `app/src-tauri/src/ssh.rs`, `app/agent/install.sh` |
| Server API and input validation | `server/src/` |

The app never asks for a seed. If anyone asks you for your seed in the name of Qubic@home, it is a scam.
