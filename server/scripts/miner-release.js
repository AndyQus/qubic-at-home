// Neue qli-Client-Version freigeben, in einem Schritt:  npm run miner:release
//
//   1. Neueste Version bei GitHub nachschlagen, SHA-256 der Windows- und Linux-Datei übernehmen
//   2. Mit deinem Schlüssel signieren und config/miner.json schreiben
//
// Danach holen alle Apps und Server-Dienste die neue Version selbst: stündlich, mittwochs um den
// Epochenwechsel alle 10 Minuten, oder sofort über „Jetzt prüfen“ in der App.
//
// Optionen: --schluessel <pfad>   --erneut (auch wenn die Version schon freigegeben ist)

import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { latestMiner, signPayload, minerPayload } from './setup.js';
import { compareVersions } from '../src/minerRelease.js';

const SERVER = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const MINER_FILE = join(SERVER, 'config', 'miner.json');
const args = process.argv.slice(2);
const opt = (name) => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : undefined; };
const say = (s) => console.log(s);
const fail = (s) => { console.error(`\n✗ ${s}`); process.exit(1); };

// Bisher freigegebene Version (nur zum Vergleich, die Signatur prüft der Server)
export function approvedVersion(file) {
  try { return JSON.parse(JSON.parse(readFileSync(file, 'utf8')).payload).version ?? null; } catch { return null; }
}

async function main() {
  const keyPath = opt('--schluessel') || join(homedir(), '.qubic-at-home', 'signatur-schluessel.json');
  if (!existsSync(keyPath)) fail(`Schlüssel nicht gefunden: ${keyPath}\n  Beim ersten Mal "npm run setup" ausführen oder --schluessel <pfad> angeben.`);
  const jwk = JSON.parse(readFileSync(keyPath, 'utf8'));

  let m;
  try { m = await latestMiner(); } catch (e) { fail(`qli-Client-Version konnte nicht gelesen werden: ${e.message}`); }
  const before = approvedVersion(MINER_FILE);
  say(`Neueste Version bei GitHub: qli-Client ${m.version}${m.publishedAt ? ` (veröffentlicht ${m.publishedAt})` : ''}`);
  say(`Bisher freigegeben:         ${before ?? 'keine'}`);
  if (m.mandatory) say('⚠ qli kennzeichnet diese Version als PFLICHT-UPDATE.');
  if (m.notes) say(`\nRelease-Notes:\n${m.notes.split('\n').map((l) => `  ${l}`).join('\n')}\n`);

  if (before && compareVersions(m.version, before) === 0 && !args.includes('--erneut')) {
    say('✓ Diese Version ist bereits freigegeben. Nichts zu tun (mit --erneut trotzdem neu signieren).');
    return;
  }
  if (before && compareVersions(m.version, before) < 0) fail(`GitHub meldet eine ältere Version (${m.version}) als freigegeben (${before}). Abbruch.`);

  mkdirSync(dirname(MINER_FILE), { recursive: true });
  writeFileSync(MINER_FILE, JSON.stringify(signPayload(minerPayload(m), jwk), null, 2));
  say(`✓ Freigegeben und signiert: qli-Client ${m.version} -> ${MINER_FILE}`);

  say('\nNächster Schritt:');
  say('  Öffentlicher Server:    .\\publish-dockerhub.ps1 -Push, dann auf dem Server: docker compose -f docker-compose.hub.yml pull && docker compose -f docker-compose.hub.yml up -d');
  say('  Lokal mit ./config:    nichts zu tun, der Server liest die Datei innerhalb einer Minute neu.');
  say('\nApps und Server-Dienste übernehmen die Version selbst (stündlich, mittwochs alle 10 Minuten, oder „Jetzt prüfen“).');
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
