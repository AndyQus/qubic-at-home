//! Qubic@home – Programmkern ohne Oberfläche.
//! Benutzt von der Computer-App (`app/src-tauri`) und vom Server-Dienst ohne Bildschirm (`app/agent`).

pub mod api;
pub mod controller;
pub mod engine;
pub mod hardware;
pub mod host;
pub mod keys;
pub mod miner;
pub mod monitor;
pub mod pairing;
pub mod payouts;
pub mod power;
pub mod qli_token;
pub mod remote;
pub mod settings;
pub mod split;
pub mod tally;
