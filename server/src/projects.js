import { readFileSync, existsSync } from 'node:fs';
import { verifySignature } from './crypto.js';
import { isQubicId } from './validate.js';

// Die Projektliste und das Miner-Verzeichnis werden NICHT auf dem Server signiert.
// Der private Schlüssel liegt beim Prüfer (scripts/sign.js). Server und jede App prüfen die
// Signatur. So kann ein Angreifer, der den Server übernimmt, nichts austauschen.
//
// Format der Datei: { "payload": "<JSON als Text>", "signature": "<base64>" }
// Signiert wird der Text "payload" Byte für Byte. Apps prüfen genau diesen Text und lesen ihn
// erst danach, so gibt es keine Unterschiede durch Formatierung oder Reihenfolge.

export function loadSigned(file, publicKeyX) {
  if (!existsSync(file)) return { ok: false, reason: `Datei fehlt: ${file}` };
  if (!publicKeyX) return { ok: false, reason: 'PROJECTS_PUBLIC_KEY ist nicht gesetzt' };
  let data;
  try {
    data = JSON.parse(readFileSync(file, 'utf8'));
  } catch {
    return { ok: false, reason: 'Datei ist kein gültiges JSON' };
  }
  const { payload, signature } = data ?? {};
  if (typeof payload !== 'string' || !verifySignature(publicKeyX, payload, signature)) {
    return { ok: false, reason: 'Signatur ist ungültig' };
  }
  try {
    return { ok: true, payload, signature, value: JSON.parse(payload) };
  } catch {
    return { ok: false, reason: 'Signierter Inhalt ist kein JSON' };
  }
}

export function loadProjects(file, publicKeyX) {
  const s = loadSigned(file, publicKeyX);
  if (!s.ok) return { ok: false, reason: s.reason, projects: [] };
  const projects = s.value;
  if (!Array.isArray(projects)) return { ok: false, reason: 'Projektliste muss eine Liste sein', projects: [] };
  const bad = projects.find((p) => !p.id || !p.name || !isQubicId(p.address));
  if (bad) return { ok: false, reason: `Ungültiger Eintrag: ${bad.id ?? '?'}`, projects: [] };
  return { ok: true, projects, payload: s.payload, signature: s.signature, publicKey: publicKeyX };
}

// Miner-Verzeichnis: welche Version des qli-Clients die Apps laden dürfen, mit SHA-256.
// { "version": "3.10.2", "mandatory": false, "files": { "windows-x64": { "url": "...", "sha256": "..." }, "linux-x64": {...} } }
// "mandatory" (optional): qli kennzeichnet die Version als Pflicht, die Apps heben den Hinweis hervor.
export function loadMinerManifest(file, publicKeyX) {
  const s = loadSigned(file, publicKeyX);
  if (!s.ok) return s;
  const m = s.value;
  const okFile = (f) => f && /^https:\/\//.test(f.url) && /^[0-9a-f]{64}$/.test(f.sha256);
  if (!m?.version || !m.files || !Object.values(m.files).every(okFile) || (m.mandatory !== undefined && typeof m.mandatory !== 'boolean')) {
    return { ok: false, reason: 'Miner-Verzeichnis unvollständig' };
  }
  return s;
}

// Projekte, deren Adresse noch fehlt: nur Name, Beschreibung, Webseite. Ebenfalls signiert.
export function loadPendingProjects(file, publicKeyX) {
  const s = loadSigned(file, publicKeyX);
  if (!s.ok || !Array.isArray(s.value)) return [];
  return s.value.filter((p) => p && p.id && p.name);
}
