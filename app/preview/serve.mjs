// Browser-Vorschau der App-Oberfläche (nur für die Entwicklung).
//
// Liefert app/ui aus und lädt davor preview/tauri-shim.js. Der Shim ersetzt die Tauri-Befehle:
// Daten des Servers (Rangliste, Kurs, Projekte …) kommen echt vom Server, alles, was in der
// Desktop-App lokal passiert (Miner, Einstellungen, Auszahlungen), wird mit Beispieldaten nachgespielt.
//
// Start:  node app/preview/serve.mjs   →  http://localhost:1420
// Umgebung: PREVIEW_PORT (Standard 1420), AH_SERVER_URL (Standard http://localhost:8080)

import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { join, dirname, extname, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const UI = join(HERE, '..', 'ui');
const PORT = Number(process.env.PREVIEW_PORT || 1420);
const SERVER_URL = (process.env.AH_SERVER_URL || 'http://localhost:8080').replace(/\/$/, '');
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8', '.png': 'image/png', '.svg': 'image/svg+xml', '.json': 'application/json' };
const READY = `App-Vorschau läuft: http://localhost:${PORT} (Server: ${SERVER_URL})`;

const server = createServer(async (req, res) => {
  const path = decodeURIComponent(new URL(req.url, 'http://local').pathname);
  try {
    if (path === '/__preview/tauri-shim.js') {
      const js = await readFile(join(HERE, 'tauri-shim.js'), 'utf8');
      res.writeHead(200, { 'content-type': TYPES['.js'], 'cache-control': 'no-store' });
      return res.end(`window.AH_PREVIEW_SERVER = ${JSON.stringify(SERVER_URL)};\n${js}`);
    }
    const rel = path === '/' ? 'index.html' : path.slice(1);
    const file = normalize(join(UI, rel));
    if (!file.startsWith(UI + sep)) { res.writeHead(403); return res.end(); }
    let body = await readFile(file);
    if (rel === 'index.html') {
      // Shim vor den eigenen Skripten der App laden
      body = Buffer.from(body.toString('utf8').replace('<script src="i18n.js"></script>', '<script src="/__preview/tauri-shim.js"></script>\n<script src="i18n.js"></script>'));
    }
    res.writeHead(200, { 'content-type': TYPES[extname(file)] || 'application/octet-stream', 'cache-control': 'no-store' });
    res.end(body);
  } catch {
    res.writeHead(404, { 'content-type': 'text/plain; charset=utf-8' });
    res.end('Nicht gefunden');
  }
});

server.on('error', (e) => {
  if (e.code === 'EADDRINUSE') {
    // Läuft schon (z. B. von einem früheren F5): einfach weiterverwenden.
    console.log(`Port ${PORT} ist schon belegt – vermutlich läuft die Vorschau bereits.`);
    console.log(READY);
    process.exit(0);
  }
  throw e;
});
server.listen(PORT, '127.0.0.1', () => console.log(READY));
