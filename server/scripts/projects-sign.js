// Signiert nur die Projektliste neu (nach Änderungen an server/projekte.json), ohne Miner-Verzeichnis und Docker.
// Aufruf im Ordner server:  npm run projects:sign  [-- --schluessel <pfad/zum/schlüssel.json>]
// Ohne Angabe wird der Schlüssel unter ~/.qubic-at-home/signatur-schluessel.json gesucht. Es wird nie ein neuer erzeugt.
import { readFileSync, existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { signProjects } from './setup.js';

const args = process.argv.slice(2);
const i = args.indexOf('--schluessel');
const keyPath = i >= 0 ? args[i + 1] : join(homedir(), '.qubic-at-home', 'signatur-schluessel.json');
if (!existsSync(keyPath)) {
  console.error(`✗ Schlüssel nicht gefunden: ${keyPath}`);
  process.exit(1);
}
signProjects(JSON.parse(readFileSync(keyPath, 'utf8')));
console.log('Danach das Server-Image neu veröffentlichen (.\\publish-dockerhub.ps1 -Push).');
