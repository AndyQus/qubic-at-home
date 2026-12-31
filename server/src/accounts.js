import { randomUUID } from 'node:crypto';
import { now } from './db.js';
import { publicKeyFromX, randomCode } from './crypto.js';
import { isQubicId, looksLikeSeed, cleanText, isCountry } from './validate.js';
import { ANONYMOUS_TEAM } from './stats.js';

// Kein Konto, keine Registrierung: Im Modus "self" genügt die Qubic-Adresse.
// Wer für ein Projekt oder für Qubic@home rechnet, ist über sein Gerät bekannt.
// Team und Land gehören zum Gerät, Namen von Personen speichert der Server nicht (App bis 0.0.5 sendet noch einen,
// er wird übergangen); die Adresse dient der Auszahlung. Weitere Geräte einer Adresse übernehmen
// zunächst das Profil des ersten. Trägt eines etwas anderes ein, bekommt es ein eigenes Profil (updateProfile):
// Die Adresse ist öffentlich, sie allein darf nie reichen, um das Profil eines anderen zu ändern.

export class HttpError extends Error {
  constructor(status, message) { super(message); this.status = status; }
}

export function registerDevice(db, body, projects) {
  const { publicKey, mode, address, projectId } = body ?? {};
  if (!publicKeyFromX(publicKey)) throw new HttpError(400, 'Ungültiger Geräteschlüssel');
  if (looksLikeSeed(address)) throw new HttpError(400, 'Das sieht aus wie ein Seed. Bitte niemals den Seed eingeben, nur die öffentliche Adresse (ID).');
  if (db.prepare('SELECT 1 FROM devices WHERE public_key = ?').get(publicKey)) throw new HttpError(409, 'Gerät ist schon angemeldet');

  let payout, participantKey, project = null;
  if (mode === 'self') {
    if (!isQubicId(address)) throw new HttpError(400, 'Ungültige Qubic-Adresse (60 Großbuchstaben)');
    payout = address;
    participantKey = address;
  } else if (mode === 'project') {
    project = projects.ok ? projects.projects.find((p) => p.id === projectId) : null;
    if (!project) throw new HttpError(400, 'Unbekanntes oder nicht geprüftes Projekt');
    payout = project.address;
  } else {
    // Zwei Möglichkeiten: für mich oder für ein Projekt. Qubic@home ist ein Projekt wie jedes andere.
    throw new HttpError(400, 'Modus muss "self" oder "project" sein');
  }

  const deviceId = randomUUID();
  const alias = `ah${randomCode(10).toLowerCase()}`;
  participantKey ??= deviceId;
  const t = now();

  transaction(db, () => {
    const existing = db.prepare('SELECT key FROM participants WHERE key = ?').get(participantKey);
    if (!existing) {
      db.prepare('INSERT INTO participants (key, owner_device, created_at) VALUES (?, ?, ?)').run(participantKey, deviceId, t);
    }
    db.prepare(`INSERT INTO devices (device_id, public_key, alias, mode, address, project_id, participant, created_at)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?)`).run(deviceId, publicKey, alias, mode, payout, project?.id ?? null, participantKey, t);
  });
  const owner = db.prepare('SELECT owner_device FROM participants WHERE key = ?').get(participantKey).owner_device;
  return { deviceId, alias, payoutAddress: payout, participant: participantKey, isOwner: owner === deviceId };
}

// Aktuelle Leistung eines Geräts in it/s, von der App selbst gemeldet und deshalb nicht überprüfbar.
// Sie dient nur der Anzeige (Summen) und zählt nie für die Rangliste. Die Obergrenze hält Unsinn aus der Summe.
// `computing`: Ein Miner rechnet, auch wenn der qli-Client noch keinen Messwert hat (bei den Kernen bis zu 25 Minuten nach
// dem Start). Apps bis 0.0.5 senden es nicht, dann gilt eine Leistung über 0 als „rechnet“.
// `projects`: alle Projekte, denen das Gerät Kerne oder die Grafikkarte gibt, je mit ihrem Anteil, auch wenn es gerade
// pausiert. Die Liste ersetzt die vorige. Apps bis 0.0.6 senden sie nicht, dann gilt das Projekt aus der Anmeldung.
export const MAX_RATE = 1_000_000;
export const MAX_PROJECTS = 8; // die App erlaubt höchstens 4 (gewählter Empfänger, 2 weitere, Grafikkarte)
function checkRate(r) {
  const its = r?.its;
  if (typeof its !== 'number' || !Number.isFinite(its) || its < 0 || its > MAX_RATE) throw new HttpError(400, 'Ungültige Leistung');
  const computing = r.computing ?? its > 0;
  if (typeof computing !== 'boolean') throw new HttpError(400, 'Ungültige Leistung');
  return { its, computing: computing ? 1 : 0 };
}
export function reportRate(db, deviceId, body) {
  const { its, computing } = checkRate(body);
  // Unbekannte IDs (z. B. ein entferntes Projekt) sind kein Fehler, sonst ginge die ganze Meldung verloren;
  // die Webseite zeigt nur Projekte der signierten Liste.
  const list = body.projects;
  if (list !== undefined && (!Array.isArray(list) || list.length > MAX_PROJECTS)) throw new HttpError(400, 'Ungültige Projektliste');
  const projects = (list ?? []).map((p) => {
    if (typeof p?.id !== 'string' || !p.id || p.id.length > 64) throw new HttpError(400, 'Ungültige Projektliste');
    return { id: p.id, ...checkRate(p) };
  });
  const ids = projects.map((p) => p.id);
  if (new Set(ids).size !== ids.length) throw new HttpError(400, 'Ungültige Projektliste');
  const t = now();
  transaction(db, () => {
    db.prepare('UPDATE devices SET rate_its = ?, rate_at = ?, busy_at = CASE WHEN ? THEN ? ELSE busy_at END, reports_projects = ? WHERE device_id = ?')
      .run(its, t, computing, t, list ? 1 : 0, deviceId);
    db.prepare(`DELETE FROM device_projects WHERE device_id = ? AND project_id NOT IN (${ids.map(() => '?').join(',')})`).run(deviceId, ...ids);
    const put = db.prepare(`INSERT INTO device_projects (device_id, project_id, its, busy_at) VALUES (?, ?, ?, ?)
      ON CONFLICT(device_id, project_id) DO UPDATE SET its = excluded.its, busy_at = COALESCE(excluded.busy_at, busy_at)`);
    for (const p of projects) put.run(deviceId, p.id, p.its, p.computing ? t : null);
  });
  return { ok: true };
}

function profileOf(db, deviceId) {
  return db.prepare('SELECT p.* FROM participants p JOIN devices d ON d.participant = p.key WHERE d.device_id = ?').get(deviceId);
}

function requireOwner(db, deviceId) {
  const p = profileOf(db, deviceId);
  if (p.owner_device !== deviceId) {
    throw new HttpError(403, 'Dieses Gerät nutzt das Profil eines anderen Geräts. Den Übertragungscode erzeugt das andere Gerät.');
  }
  return p;
}

// Ändert das Profil. Nutzt das Gerät noch das Profil eines anderen Geräts, bleibt dieses unverändert:
// Das Gerät bekommt dann ein eigenes. Ohne echte Änderung passiert nichts, sonst würde schon Speichern trennen.
export function updateProfile(db, deviceId, body) {
  const p = profileOf(db, deviceId);
  let team = body.team === undefined ? p.team : body.team === null ? null : cleanText(body.team, 3, 32);
  if (team === null && body.team) throw new HttpError(400, 'Team: 3–32 Zeichen, Buchstaben, Ziffern, Leerzeichen . _ - @');
  // „Anonymous“ ist die Gruppe aller ohne Team und kein eigenes Team
  if (team?.toLowerCase() === ANONYMOUS_TEAM.toLowerCase()) team = null;
  // Vorhandenes Team: dessen Schreibweise übernehmen, damit aus „team x“ und „Team X“ kein zweites Team wird.
  if (team !== null && team !== p.team) {
    const existing = db.prepare('SELECT team FROM participants WHERE team = ? COLLATE NOCASE LIMIT 1').get(team);
    if (existing) team = existing.team;
  }

  // Weltkarte: nur das Land, keine Stadt und keine Koordinaten
  let showOnMap = p.show_on_map, country = p.country;
  if (body.showOnMap === false) { showOnMap = 0; country = null; }
  if (body.showOnMap === true) {
    if (!isCountry(body.country)) throw new HttpError(400, 'Für die Karte wird das Land gebraucht (z. B. DE)');
    showOnMap = 1; country = body.country;
  }
  if (team === p.team && showOnMap === p.show_on_map && country === p.country) return getProfile(db, deviceId);
  if (p.owner_device === deviceId) {
    db.prepare('UPDATE participants SET team = ?, show_on_map = ?, country = ?, city = NULL, lat = NULL, lon = NULL WHERE key = ?')
      .run(team, showOnMap, country, p.key);
  } else {
    transaction(db, () => {
      const key = randomUUID();
      db.prepare('INSERT INTO participants (key, owner_device, team, show_on_map, country, created_at) VALUES (?, ?, ?, ?, ?, ?)')
        .run(key, deviceId, team, showOnMap, country, now());
      db.prepare('UPDATE devices SET participant = ? WHERE device_id = ?').run(key, deviceId);
    });
  }
  return getProfile(db, deviceId);
}

export function getProfile(db, deviceId) {
  const d = db.prepare('SELECT * FROM devices WHERE device_id = ?').get(deviceId);
  const p = db.prepare('SELECT * FROM participants WHERE key = ?').get(d.participant);
  return {
    deviceId, alias: d.alias, mode: d.mode, payoutAddress: d.address, projectId: d.project_id,
    isOwner: p.owner_device === deviceId,
    team: p.team, showOnMap: !!p.show_on_map, country: p.country ?? null,
  };
}

// Gemeinsames Profil: Ein Gerät erzeugt einen Code, ein anderes mit derselben Adresse gibt ihn ein.
// Danach nutzen beide dasselbe Profil, und das Gerät mit der Eingabe darf es ändern.
export function createTransferCode(db, deviceId) {
  const p = requireOwner(db, deviceId);
  db.prepare('DELETE FROM transfer_codes WHERE participant = ? OR expires_at < ?').run(p.key, now());
  const code = randomCode(8);
  const expiresAt = now() + 15 * 60;
  db.prepare('INSERT INTO transfer_codes (code, participant, expires_at) VALUES (?, ?, ?)').run(code, p.key, expiresAt);
  return { code: `${code.slice(0, 4)}-${code.slice(4)}`, expiresAt };
}

export function claimWithCode(db, deviceId, body) {
  const code = typeof body?.code === 'string' ? body.code.toUpperCase().replace(/[^A-Z0-9]/g, '') : '';
  const row = db.prepare('SELECT * FROM transfer_codes WHERE code = ?').get(code);
  if (!row || row.expires_at < now()) throw new HttpError(400, 'Code unbekannt oder abgelaufen');
  const d = db.prepare('SELECT participant, mode, address FROM devices WHERE device_id = ?').get(deviceId);
  const owner = db.prepare('SELECT d.mode, d.address FROM participants p JOIN devices d ON d.device_id = p.owner_device WHERE p.key = ?').get(row.participant);
  const sameAddress = d.mode === 'self' && owner?.mode === 'self' && d.address === owner.address;
  if (d.participant !== row.participant && !sameAddress) throw new HttpError(400, 'Dieses Gerät gehört nicht zu derselben Adresse');
  transaction(db, () => {
    db.prepare('UPDATE devices SET participant = ? WHERE device_id = ?').run(row.participant, deviceId);
    db.prepare('UPDATE participants SET owner_device = ? WHERE key = ?').run(deviceId, row.participant);
    db.prepare('DELETE FROM transfer_codes WHERE code = ?').run(code);
    if (d.participant !== row.participant) releaseProfile(db, d.participant, deviceId);
  });
  return getProfile(db, deviceId);
}

// Ein Gerät hat sein bisheriges Profil verlassen: Nutzen es noch andere, darf es das zuletzt aktive ändern, sonst entfällt es.
function releaseProfile(db, key, deviceId) {
  const next = db.prepare('SELECT device_id FROM devices WHERE participant = ? ORDER BY last_ts DESC, created_at LIMIT 1').get(key);
  if (next) {
    db.prepare('UPDATE participants SET owner_device = ? WHERE key = ? AND owner_device = ?').run(next.device_id, key, deviceId);
  } else {
    db.prepare('DELETE FROM transfer_codes WHERE participant = ?').run(key);
    db.prepare('DELETE FROM participants WHERE key = ?').run(key);
  }
}

function transaction(db, fn) {
  db.exec('BEGIN');
  try { fn(); db.exec('COMMIT'); } catch (e) { db.exec('ROLLBACK'); throw e; }
}
