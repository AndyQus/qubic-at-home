// Einrichtung in einem Schritt:  npm run setup
//
// Erledigt alles, was vorher von Hand ging:
//   1. Signatur-Schlüssel erzeugen (nur beim ersten Mal; liegt außerhalb des Projekts)
//   2. Neueste qli-Client-Version bei GitHub nachschlagen, Prüfsummen übernehmen, Miner-Verzeichnis signieren
//   3. Projektliste anlegen (beim ersten Mal mit deiner Adresse) und signieren
//   4. .env und app/signing-pubkey.txt schreiben
//   5. Server mit Docker starten
//
// Erneut ausführen, wenn du die Projektliste änderst. Nur eine neue qli-Version freigeben: npm run miner:release
// Optionen: --adresse <QUBIC-ID>   --ohne-docker   --schluessel <pfad>

import { generateKeyPairSync, createPrivateKey, createPublicKey, sign, createHash } from 'node:crypto';
import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createInterface } from 'node:readline/promises';
import { spawnSync } from 'node:child_process';
import { NOTES_URL, notesFor, isMandatory, WANTED } from '../src/minerRelease.js';

const SERVER = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const REPO = resolve(SERVER, '..');
export const RELEASES = 'https://api.github.com/repos/qubic-li/client/releases/latest';

const args = process.argv.slice(2);
const opt = (name) => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : undefined; };
const say = (s) => console.log(s);
const fail = (s) => { console.error(`\n✗ ${s}`); process.exit(1); };

export const isQubicId = (s) => /^[A-Z]{60}$/.test(s);
// Kürzel eines Projekts im Protokoll der App: 1–5 Großbuchstaben oder Ziffern. Für dich und den Entwickler
// vergibt die App eigene Kürzel, die deshalb nicht als Projektkürzel erlaubt sind.
export const SHORT_RE = /^[A-Z0-9]{1,5}$/;
export const RESERVED_SHORTS = ['ICH', 'YOU', 'ENT', 'DEV'];
export const looksLikeSeed = (s) => /^[a-z]{55}$/.test(s.trim());

export function signPayload(obj, privateJwk) {
  const payload = JSON.stringify(obj);
  const key = createPrivateKey({ key: privateJwk, format: 'jwk' });
  return { payload, signature: sign(null, Buffer.from(payload), key).toString('base64') };
}

// Liest die neueste Version und die SHA-256-Prüfsummen, die GitHub zu jeder Datei veröffentlicht.
export async function latestMiner(fetchFn = fetch) {
  const r = await fetchFn(RELEASES, { headers: { 'user-agent': 'qubic-at-home-setup', accept: 'application/vnd.github+json' } });
  if (!r.ok) throw new Error(`GitHub antwortet mit ${r.status}`);
  const rel = await r.json();
  const files = {};
  for (const [platform, re] of Object.entries(WANTED)) {
    const a = (rel.assets || []).find((x) => re.test(x.name));
    if (!a) throw new Error(`Keine Datei für ${platform} in ${rel.tag_name}`);
    let sha = /^sha256:([0-9a-f]{64})$/.exec(a.digest || '')?.[1];
    if (!sha) { // ältere Releases ohne Prüfsumme: Datei laden und selbst berechnen
      const d = await fetchFn(a.browser_download_url);
      if (!d.ok) throw new Error(`Download ${a.name}: ${d.status}`);
      sha = createHash('sha256').update(Buffer.from(await d.arrayBuffer())).digest('hex');
    }
    files[platform] = { url: a.browser_download_url, sha256: sha };
  }
  const version = String(rel.tag_name).replace(/^v/, '');
  // Pflicht-Version? Steht bei qli im Release-Text oder in den Release-Notes ("MANDATORY").
  let notes = '';
  try {
    const n = await fetchFn(NOTES_URL, { headers: { 'user-agent': 'qubic-at-home-setup' } });
    if (n.ok) notes = notesFor(await n.text(), version);
  } catch { /* nur Ergänzung */ }
  return { version, mandatory: isMandatory(rel.body, notes), files, notes, publishedAt: rel.published_at ?? null };
}

// Nur das, was die Apps brauchen, wird signiert (ohne Release-Notes und Datum).
export const minerPayload = (m) => ({ version: m.version, mandatory: m.mandatory === true, files: m.files });

export function loadOrCreateKey(path) {
  if (existsSync(path)) return { jwk: JSON.parse(readFileSync(path, 'utf8')), created: false };
  mkdirSync(dirname(path), { recursive: true });
  const { privateKey } = generateKeyPairSync('ed25519');
  const jwk = privateKey.export({ format: 'jwk' });
  writeFileSync(path, JSON.stringify(jwk), { mode: 0o600 });
  return { jwk, created: true };
}

function setEnv(file, key, value) {
  let text = existsSync(file) ? readFileSync(file, 'utf8') : readFileSync(join(SERVER, '.env.example'), 'utf8');
  const line = `${key}=${value}`;
  text = new RegExp(`^${key}=.*$`, 'm').test(text) ? text.replace(new RegExp(`^${key}=.*$`, 'm'), line) : `${text.trimEnd()}\n${line}\n`;
  writeFileSync(file, text);
}

async function askAddress() {
  const given = opt('--adresse');
  if (given) return given.trim();
  const rl = createInterface({ input: process.stdin, output: process.stdout });
  const a = await rl.question('Deine Qubic-Adresse (60 Großbuchstaben, NICHT der Seed): ');
  rl.close();
  return a.trim();
}

// Prüft projekte.json und schreibt die signierten Listen nach config/ (mit Adresse: projects.json, für die App;
// ohne Adresse: projects-pending.json, nur für die Webseite). Bricht bei Fehlern ab.
export function checkProjects(all) {
  const errors = [];
  const notes = [];
  if (!Array.isArray(all)) return { errors: ['projekte.json muss eine Liste sein.'], notes, list: [], pending: [] };
  const seen = new Map();
  for (const p of all) {
    if (p.developer === true) continue; // Entwickler: Kürzel ENT/DEV vergibt die App
    const short = p.short;
    if (!short) { errors.push(`Projekt "${p.id}": Kürzel fehlt ("short", 1–5 Großbuchstaben oder Ziffern, z. B. "CORE").`); continue; }
    if (!SHORT_RE.test(short)) { errors.push(`Projekt "${p.id}": Kürzel "${short}" ungültig (1–5 Großbuchstaben A–Z oder Ziffern).`); continue; }
    if (RESERVED_SHORTS.includes(short)) { errors.push(`Projekt "${p.id}": Kürzel "${short}" ist für die App reserviert (${RESERVED_SHORTS.join(', ')}).`); continue; }
    if (seen.has(short)) errors.push(`Projekt "${p.id}": Kürzel "${short}" hat schon "${seen.get(short)}".`);
    seen.set(short, p.id);
  }
  // Leere Adresse = noch nicht bekannt: Projekt nur auf der Webseite. Eine falsch eingetragene Adresse ist ein Fehler.
  const pending = all.filter((p) => !(p.address || '').trim());
  for (const p of pending) notes.push(`Projekt "${p.id}" hat noch keine Adresse. Es erscheint nicht in der App, auf der Webseite mit „Adresse folgt“.`);
  const list = all.filter((p) => (p.address || '').trim());
  for (const p of list) {
    if (looksLikeSeed(p.address)) errors.push(`Projekt "${p.id}": Das ist ein Seed! Bitte die öffentliche Adresse verwenden.`);
    else if (!isQubicId(p.address)) errors.push(`Projekt "${p.id}": Adresse ungültig.`);
  }
  if (list.length === 0) errors.push('Kein Projekt mit gültiger Adresse in projekte.json.');
  const devs = list.filter((p) => p.developer === true);
  if (devs.length > 1) errors.push('Nur ein Projekt darf "developer": true haben.');
  if (devs.length === 0) notes.push('Kein Eintrag mit "developer": true – der Entwickler-Anteil in der App ist dann aus.');
  return { errors, notes, list, pending };
}

export function signProjects(jwk, listFile = join(SERVER, 'projekte.json')) {
  let all;
  try { all = JSON.parse(readFileSync(listFile, 'utf8')); } catch (e) { fail(`projekte.json ist kein gültiges JSON: ${e.message}`); }
  const { errors, notes, list, pending } = checkProjects(all);
  for (const n of notes) say(`  Hinweis: ${n}`);
  if (errors.length) fail(errors.join('\n  '));
  mkdirSync(join(SERVER, 'config'), { recursive: true });
  writeFileSync(join(SERVER, 'config', 'projects.json'), JSON.stringify(signPayload(list, jwk), null, 2));
  say(`✓ Projektliste signiert (${list.length} Projekt${list.length === 1 ? '' : 'e'})`);
  // Projekte ohne Adresse: nur zur Vorstellung auf der Webseite, ebenfalls signiert, nie in der App.
  const preview = pending.map(({ id, name, short, description_de, description_en, website }) => ({ id, name, short, description_de, description_en, website }));
  writeFileSync(join(SERVER, 'config', 'projects-pending.json'), JSON.stringify(signPayload(preview, jwk), null, 2));
  if (preview.length) say(`✓ ${preview.length} Projekt${preview.length === 1 ? '' : 'e'} ohne Adresse für die Webseite signiert`);
}

async function main() {
  say('Qubic@home – Einrichtung\n');

  // 1. Schlüssel
  const keyPath = opt('--schluessel') || join(homedir(), '.qubic-at-home', 'signatur-schluessel.json');
  const { jwk, created } = loadOrCreateKey(keyPath);
  const pub = createPublicKey({ key: jwk, format: 'jwk' }).export({ format: 'jwk' }).x;
  say(`✓ Schlüssel ${created ? 'erzeugt' : 'gefunden'}: ${keyPath}`);
  if (created) say('  Bitte sichern (z. B. USB-Stick). Nie weitergeben, nie ins Repository.');

  // 2. Miner-Verzeichnis
  let miner;
  try { miner = await latestMiner(); } catch (e) { fail(`qli-Client-Version konnte nicht gelesen werden: ${e.message}`); }
  mkdirSync(join(SERVER, 'config'), { recursive: true });
  writeFileSync(join(SERVER, 'config', 'miner.json'), JSON.stringify(signPayload(minerPayload(miner), jwk), null, 2));
  say(`✓ Miner-Verzeichnis: qli-Client ${miner.version}${miner.mandatory ? ' (Pflicht-Update)' : ''} (Windows und Linux, Prüfsummen von GitHub)`);

  // 3. Projektliste
  const listFile = join(SERVER, 'projekte.json');
  if (!existsSync(listFile)) {
    const address = await askAddress();
    if (looksLikeSeed(address)) fail('Das ist ein Seed! Den niemals eingeben. Bitte die öffentliche Adresse (60 Großbuchstaben) verwenden.');
    if (!isQubicId(address)) fail('Das ist keine gültige Qubic-Adresse (60 Großbuchstaben A–Z).');
    const list = [
      {
        // Empfänger des Entwickler-Kerns (ab 6 freigegebenen Kernen 1 Kern, in der App einstellbar).
        // Zugleich das Projekt für Betrieb und Weiterentwicklung von Qubic@home.
        id: 'entwickler', name: 'andyqus – Entwickler von Qubic@home', developer: true,
        description_de: 'Entwickelt und betreibt Qubic@home und die Werkzeuge auf qubic.tools.', description_en: 'Builds and runs Qubic@home and the tools on qubic.tools.',
        address, website: 'https://report.qubic.tools',
      },
      {
        // Adresse wird nachgetragen. Solange sie leer ist, bleibt das Projekt aus der signierten Liste draußen.
        id: 'core-dev', name: 'Qubic Core-Entwicklerteam', short: 'CORE',
        description_de: 'Das Core-Team entwickelt die Grundlage des Qubic-Netzwerks: die Node-Software, das Protokoll und Aigarth. Ohne diese Arbeit gäbe es keine Epochen, keine Rechenaufgaben und keine Belohnungen für Miner. Wer das Team unterstützt, hilft dabei, dass Qubic sicher, offen und unabhängig weiterentwickelt wird.',
        description_en: 'The core team builds the foundation of the Qubic network: the node software, the protocol and Aigarth. Without their work there would be no epochs, no computing tasks and no rewards for miners. Supporting the team helps keep Qubic secure, open and independently developed.',
        address: '', website: 'https://qubic.org',
      },
    ];
    writeFileSync(listFile, JSON.stringify(list, null, 2));
    say(`✓ Projektliste angelegt: ${listFile} (weitere Projekte kannst du dort später eintragen)`);
  }
  signProjects(jwk, listFile);

  // 4. Öffentlichen Schlüssel eintragen
  setEnv(join(SERVER, '.env'), 'PROJECTS_PUBLIC_KEY', pub);
  writeFileSync(join(REPO, 'app', 'signing-pubkey.txt'), `${pub}\n`);
  // Liegt mit im Docker-Image, damit der Server auch ohne .env die Signaturen prüfen kann.
  writeFileSync(join(SERVER, 'config', 'signing-pubkey.txt'), `${pub}\n`);
  say('✓ Öffentlicher Schlüssel in server/.env, server/config/signing-pubkey.txt und app/signing-pubkey.txt eingetragen');

  // 5. Docker
  if (args.includes('--ohne-docker')) { say('\nFertig. Server starten mit: docker compose up -d --build'); return; }
  say('\nStarte den Server mit Docker …');
  const r = spawnSync('docker', ['compose', 'up', '-d', '--build'], { cwd: SERVER, stdio: 'inherit', shell: process.platform === 'win32' });
  if (r.status !== 0) fail('Docker konnte den Server nicht starten. Läuft Docker Desktop?');
  say('\n✓ Fertig. Der Server läuft: http://localhost:8080');
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
