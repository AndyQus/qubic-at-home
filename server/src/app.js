import { readFileSync, existsSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { kvGet, now } from './db.js';
import { verifySignature, requestMessage } from './crypto.js';
import { HttpError, registerDevice, updateProfile, getProfile, reportRate, createTransferCode, claimWithCode } from './accounts.js';
import { leaderboard, mapPoints, priceAt, projectSupport, teams } from './stats.js';
import { publicProjects } from './pollers.js';
import { compareVersions, autoManifest } from './minerRelease.js';

const VERSION = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8')).version;
const PUBLIC = join(dirname(fileURLToPath(import.meta.url)), '..', 'public');
// Feste Liste der ausgelieferten Dateien, kein Zugriff auf beliebige Pfade.
const STATIC = {
  '/': ['index.html', 'text/html; charset=utf-8'],
  '/index.html': ['index.html', 'text/html; charset=utf-8'],
  '/worldmap.js': ['worldmap.js', 'text/javascript; charset=utf-8'],
  '/guide.js': ['guide.js', 'text/javascript; charset=utf-8'],
  '/logo.svg': ['logo.svg', 'image/svg+xml'],
  '/favicon.ico': ['favicon.ico', 'image/x-icon'],
  '/apple-touch-icon.png': ['apple-touch-icon.png', 'image/png'],
};
// Bilder der Anleitung (Tab „Anleitung“): beim Start einmal eingelesen, nur public/guide/<de|en>/<name>.png|gif.
const IMAGE_TYPES = { png: 'image/png', gif: 'image/gif' };
for (const lang of ['de', 'en']) {
  let names = [];
  try { names = readdirSync(join(PUBLIC, 'guide', lang)); } catch { /* Ordner fehlt: keine Bilder */ }
  for (const name of names) {
    const m = /^[a-z0-9-]+\.(png|gif)$/.exec(name);
    if (m) STATIC[`/guide/${lang}/${name}`] = [`guide/${lang}/${name}`, IMAGE_TYPES[m[1]]];
  }
}
// Fassung der Webseite: ändert sich mit jeder neuen Fassung, auch bei gleicher Versionsnummer. Offene Seiten laden sich dann neu.
const PAGE = createHash('sha256').update(Buffer.concat(['index.html', 'worldmap.js', 'guide.js'].map((f) => readFileSync(join(PUBLIC, f))))).digest('hex').slice(0, 12);
const MAX_BODY = 10_000;

// Sehr einfache Begrenzung: höchstens 30 schreibende Anfragen pro Minute und IP.
function rateLimiter(limit = 30) {
  const hits = new Map();
  return (ip) => {
    const minute = Math.floor(Date.now() / 60_000);
    const key = `${ip}:${minute}`;
    const n = (hits.get(key) ?? 0) + 1;
    hits.set(key, n);
    // Aufräumen: nur Zähler früherer Minuten löschen. Die laufende Minute bleibt, damit viele
    // verschiedene IPs die Begrenzung für alle anderen nicht zurücksetzen können.
    if (hits.size > 10_000) {
      for (const k of hits.keys()) if (!k.endsWith(`:${minute}`)) hits.delete(k);
    }
    return n <= limit;
  };
}

// Loopback, private Netze (auch Docker-Bridges) und IPv6 Unique/Link-Local, ggf. als ::ffff:-Adresse.
export function isPrivateAddress(ip) {
  const a = String(ip ?? '').replace(/^::ffff:/i, '');
  if (a === '::1' || /^127\./.test(a) || /^10\./.test(a) || /^192\.168\./.test(a)) return true;
  if (/^172\.(1[6-9]|2\d|3[01])\./.test(a)) return true;
  return /^f[cd][0-9a-f]{2}:/i.test(a) || /^fe80:/i.test(a);
}

// Absender für die Begrenzung. Hinter einem Reverse Proxy kämen sonst alle Anfragen von derselben
// Adresse. Der Proxy hängt die echte Adresse hinten an X-Forwarded-For an, deshalb zählt der letzte Eintrag
// und nur dann, wenn die Verbindung selbst aus einem privaten Netz kommt (also vom Proxy).
export function clientIp(req, trustProxy = 'auto') {
  const socketIp = req.socket?.remoteAddress ?? '?';
  if (trustProxy === 'off' || !isPrivateAddress(socketIp)) return socketIp;
  const fwd = String(req.headers['x-forwarded-for'] ?? '').split(',').map((s) => s.trim()).filter(Boolean);
  return fwd.length ? fwd[fwd.length - 1] : socketIp;
}

function readBody(req) {
  return new Promise((resolve, reject) => {
    let size = 0;
    const chunks = [];
    req.on('data', (c) => {
      size += c.length;
      if (size > MAX_BODY) { reject(new HttpError(413, 'Anfrage zu groß')); req.destroy(); return; }
      chunks.push(c);
    });
    req.on('end', () => resolve(Buffer.concat(chunks).toString('utf8')));
    req.on('error', reject);
  });
}

const parseJson = (raw) => {
  if (!raw) return {};
  try { return JSON.parse(raw); } catch { throw new HttpError(400, 'Kein gültiges JSON'); }
};

// Jede ändernde Anfrage eines Geräts ist mit seinem Schlüssel signiert.
// Der Zeitstempel muss aktuell sein und immer größer werden (Schutz vor Wiederholung).
function authenticate(db, req, path, raw) {
  const deviceId = req.headers['x-device-id'];
  const ts = Number(req.headers['x-timestamp']);
  const sig = req.headers['x-signature'];
  const d = typeof deviceId === 'string' ? db.prepare('SELECT * FROM devices WHERE device_id = ?').get(deviceId) : null;
  if (!d || !Number.isInteger(ts) || Math.abs(now() - ts) > 300) throw new HttpError(401, 'Nicht angemeldet');
  if (!verifySignature(d.public_key, requestMessage(req.method, path, ts, raw), sig)) throw new HttpError(401, 'Signatur ungültig');
  if (ts <= d.last_ts) throw new HttpError(401, 'Anfrage wurde schon verwendet');
  db.prepare('UPDATE devices SET last_ts = ? WHERE device_id = ?').run(ts, d.device_id);
  return d.device_id;
}

export function createApp({ db, cfg, pool, getProjects, getMiner = () => ({ ok: false, reason: 'Kein Miner-Verzeichnis' }), getPending = () => [] }) {
  const allowWrite = rateLimiter();
  const demo = pool.demo === true;
  const waiting = pool.ready === false; // Der Pool stellt noch keine bestätigten Lösungen bereit

  const routes = {
    'GET /health': () => ({ ok: true, version: VERSION, page: PAGE, pool: pool.name, demo, waiting }),
    'GET /v1/network': () => {
      const n = kvGet(db, 'network');
      return n ? { ...n.value, updatedAt: n.updatedAt, stale: now() - n.updatedAt > 5 * cfg.pollSeconds } : { unavailable: true };
    },
    'GET /v1/price': () => {
      const t = now();
      return priceAt(db, t) ?? { unavailable: true };
    },
    'GET /v1/price/at': (q) => {
      const t = Number(q.get('t'));
      if (!Number.isInteger(t)) throw new HttpError(400, 'Parameter t (Unix-Sekunden) fehlt');
      return priceAt(db, t) ?? { unavailable: true, hint: 'Für diesen Zeitpunkt liegt keine eigene Messung vor' };
    },
    'GET /v1/leaderboard': (q) => ({
      demo, waiting,
      ...leaderboard(db, { by: q.get('by') === 'team' ? 'team' : 'person', epoch: q.has('epoch') ? Number(q.get('epoch')) : undefined, limit: q.get('limit') }),
    }),
    'GET /v1/teams': () => ({ demo, waiting, ...teams(db) }),
    'GET /v1/map': () => ({ demo, waiting, ...mapPoints(db, cfg.activeMinutes, cfg.mapHours) }),
    'GET /v1/task': () => {
      const t = kvGet(db, 'task');
      return t ? { ...t.value, updatedAt: t.updatedAt } : { unavailable: true };
    },
    'GET /v1/projects': () => {
      const p = getProjects();
      return p.ok ? { payload: p.payload, signature: p.signature, publicKey: p.publicKey, projects: p.projects } : { projects: [], unavailable: p.reason };
    },
    // Vorstellung der Projekte für die Webseite: ohne Entwickler-Eintrag, mit Name, Beschreibung,
    // öffentlicher Qubic-ID, Webseite und der Zahl der Geräte, die das Projekt gewählt haben (angemeldet / rechnen gerade).
    'GET /v1/projects/overview': () => {
      const support = projectSupport(db, cfg.activeMinutes);
      const safeUrl = (u) => (/^https:\/\//.test(u ?? '') ? u : null);
      // Kürzel im Protokoll der App (1–5 Großbuchstaben/Ziffern), sonst null
      const safeShort = (s) => (/^[A-Z0-9]{1,5}$/.test(s ?? '') ? s : null);
      return {
        submitUrl: safeUrl(cfg.projectSubmitUrl),
        projects: publicProjects(getProjects()).map((p) => ({
          id: p.id, name: p.name, description_de: p.description_de ?? '', description_en: p.description_en ?? '',
          website: safeUrl(p.website), short: safeShort(p.short),
          address: p.address,
          supporters: support[p.id] ?? { devices: 0, connected: 0, computing: 0, its: null },
        })).concat(getPending().map((p) => ({
          id: p.id, name: p.name, description_de: p.description_de ?? '', description_en: p.description_en ?? '',
          website: safeUrl(p.website), short: safeShort(p.short), address: null, pending: true,
        }))),
      };
    },
    // Signiertes Miner-Verzeichnis, dazu `latest`: eine neuere Version direkt von GitHub (unsigniert). Die App
    // übernimmt `latest` nur, wenn jede Datei aus den Releases von qubic-li/client stammt (siehe minerRelease.js).
    'GET /v1/miner': () => {
      const m = getMiner();
      const latest = autoManifest(kvGet(db, 'miner_release')?.value, m.ok ? m.value.version : null, cfg.minerAuto);
      const base = m.ok ? { payload: m.payload, signature: m.signature } : { unavailable: m.reason };
      return latest ? { ...base, latest } : base;
    },
    // Version, die die Apps laden (signiert oder automatisch), und neueste Version bei GitHub. Nur zur Anzeige.
    'GET /v1/miner/status': () => {
      const m = getMiner();
      const r = kvGet(db, 'miner_release');
      const auto = autoManifest(r?.value, m.ok ? m.value.version : null, cfg.minerAuto);
      const approved = auto ? { version: auto.version, mandatory: auto.mandatory, auto: true }
        : m.ok ? { version: m.value.version, mandatory: m.value.mandatory === true, auto: false } : null;
      const { files: _files, ...release } = r?.value ?? {};
      const latest = r ? { ...release, checkedAt: r.updatedAt } : null;
      return { approved, latest, updatePending: !!(approved && latest && compareVersions(latest.version, approved.version) > 0) };
    },
    'POST /v1/devices/register': (_q, body) => registerDevice(db, body, getProjects()),
    'GET /v1/me': (_q, _b, deviceId) => getProfile(db, deviceId),
    'PUT /v1/me': (_q, body, deviceId) => updateProfile(db, deviceId, body),
    'PUT /v1/me/rate': (_q, body, deviceId) => reportRate(db, deviceId, body),
    'POST /v1/me/transfer-code': (_q, _b, deviceId) => createTransferCode(db, deviceId),
    'POST /v1/me/claim': (_q, body, deviceId) => claimWithCode(db, deviceId, body),
  };
  const signed = new Set(['GET /v1/me', 'PUT /v1/me', 'PUT /v1/me/rate', 'POST /v1/me/transfer-code', 'POST /v1/me/claim']);

  return async function handle(req, res) {
    const url = new URL(req.url, 'http://local');
    const key = `${req.method} ${url.pathname}`;
    const send = (status, obj) => {
      res.writeHead(status, {
        'content-type': 'application/json; charset=utf-8',
        'cache-control': 'no-store',
        'access-control-allow-origin': '*',
        'x-content-type-options': 'nosniff',
      });
      res.end(JSON.stringify(obj));
    };
    try {
      if (req.method === 'OPTIONS') {
        res.writeHead(204, {
          'access-control-allow-origin': '*',
          'access-control-allow-methods': 'GET, POST, PUT',
          'access-control-allow-headers': 'content-type, x-device-id, x-timestamp, x-signature',
        });
        return res.end();
      }
      const handler = routes[key];
      if (!handler) {
        const asset = req.method === 'GET' && STATIC[url.pathname];
        if (asset) {
          const file = join(PUBLIC, asset[0]);
          if (existsSync(file)) {
            // Bilder einen Tag zwischenspeichern; die Seite selbst nicht, damit Änderungen sofort ankommen
            const cache = asset[1].startsWith('image/') ? 'public, max-age=86400' : 'no-cache';
            res.writeHead(200, { 'content-type': asset[1], 'x-content-type-options': 'nosniff', 'cache-control': cache });
            return res.end(readFileSync(file));
          }
        }
        return send(404, { error: 'Nicht gefunden' });
      }
      let raw = '';
      if (req.method !== 'GET') {
        if (!allowWrite(clientIp(req, cfg.trustProxy))) throw new HttpError(429, 'Zu viele Anfragen, bitte kurz warten');
        raw = await readBody(req);
      }
      const deviceId = signed.has(key) ? authenticate(db, req, url.pathname, raw) : null;
      const result = await handler(url.searchParams, parseJson(raw), deviceId);
      send(200, result);
    } catch (e) {
      if (e instanceof HttpError) return send(e.status, { error: e.message });
      console.error(e);
      send(500, { error: 'Interner Fehler' });
    }
  };
}
