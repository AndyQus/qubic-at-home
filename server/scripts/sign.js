// Signiert eine JSON-Datei (Projektliste oder Miner-Verzeichnis). Läuft beim Prüfer, nicht auf dem Server.
// Aufruf: node scripts/sign.js <privater-schlüssel.json> <eingabe.json> <ausgabe.json>
// Beispiele:
//   node scripts/sign.js ../../schluessel.json meine-projekte.json config/projects.json
//   node scripts/sign.js ../../schluessel.json miner.json config/miner.json
import { readFileSync, writeFileSync } from 'node:fs';
import { createPrivateKey, sign } from 'node:crypto';

const [keyFile, inFile, outFile] = process.argv.slice(2);
if (!keyFile || !inFile || !outFile) {
  console.error('Aufruf: node scripts/sign.js <schlüssel.json> <eingabe.json> <ausgabe.json>');
  process.exit(1);
}
const payload = JSON.stringify(JSON.parse(readFileSync(inFile, 'utf8')));
const key = createPrivateKey({ key: JSON.parse(readFileSync(keyFile, 'utf8')), format: 'jwk' });
const signature = sign(null, Buffer.from(payload), key).toString('base64');
writeFileSync(outFile, JSON.stringify({ payload, signature }, null, 2));
console.log(`Signiert -> ${outFile}`);
