// Erzeugt das Schlüsselpaar für die Projektliste.
// Den PRIVATEN Schlüssel nie auf den Server legen und nie ins Repository einchecken!
// Aufruf: node scripts/projects-keygen.js <pfad-für-privaten-schlüssel.json>
import { generateKeyPairSync } from 'node:crypto';
import { writeFileSync, existsSync } from 'node:fs';

const out = process.argv[2];
if (!out) { console.error('Pfad für den privaten Schlüssel angeben, z. B. ../../projekt-schluessel.json'); process.exit(1); }
if (existsSync(out)) { console.error(`${out} existiert schon – nicht überschrieben.`); process.exit(1); }

const { privateKey, publicKey } = generateKeyPairSync('ed25519');
writeFileSync(out, JSON.stringify(privateKey.export({ format: 'jwk' })), { mode: 0o600 });
console.log(`Privater Schlüssel gespeichert in: ${out} (sicher aufbewahren, nicht teilen)`);
console.log(`Öffentlicher Schlüssel für .env (PROJECTS_PUBLIC_KEY):\n${publicKey.export({ format: 'jwk' }).x}`);
