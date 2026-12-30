import { kvGet, now } from './db.js';

// Wer kein Team eingetragen hat, zählt auf der Webseite zur Gruppe „Anonymous“. Hat er auch kein Land
// freigegeben, steht er auf der Karte symbolisch bei den Malediven: Das ist kein Standort.
// Beides wird nur ausgewertet, nie gespeichert. Es steht in der Antwort getrennt von den echten Teams und
// Ländern (Feld `anonymous`), damit die App es nicht als wählbares Team oder echtes Land anzeigt.
export const ANONYMOUS_TEAM = 'Anonymous';
export const ANONYMOUS_COUNTRY = 'MV';

const currentEpoch = (db) => kvGet(db, 'network')?.value?.epoch ?? null;

// Rangliste: nur vom Pool bestätigte Lösungen, pro Teilnehmer oder pro Team.
export function leaderboard(db, { by = 'person', epoch, limit = 100 } = {}) {
  const ep = Number.isInteger(epoch) ? epoch : currentEpoch(db);
  if (ep === null) return { epoch: null, rows: [] };
  const lim = Math.min(Math.max(Number(limit) || 100, 1), 500);
  const rows = by === 'team'
    ? db.prepare(`SELECT p.team AS name, SUM(w.solutions) AS solutions, COUNT(DISTINCT p.key) AS members
        FROM work w JOIN devices d ON d.alias = w.alias JOIN participants p ON p.key = d.participant
        WHERE w.epoch = ? AND p.team IS NOT NULL GROUP BY p.team ORDER BY solutions DESC LIMIT ?`).all(ep, lim)
    : db.prepare(`SELECT p.key AS pkey, COALESCE(p.name, 'Anonym-' || substr(d.alias, 3, 4)) AS name, p.team AS team,
          SUM(w.solutions) AS solutions
        FROM work w JOIN devices d ON d.alias = w.alias JOIN participants p ON p.key = d.participant
        WHERE w.epoch = ? GROUP BY p.key ORDER BY solutions DESC LIMIT ?`).all(ep, lim);
  return {
    epoch: ep,
    by,
    rows: rows.map((r, i) => ({ rank: i + 1, name: r.name, team: r.team ?? null, solutions: r.solutions, members: r.members })),
  };
}

// Alle vorhandenen Teams mit Mitgliederzahl, zur Auswahl in der App und für die Webseite.
// Die Lösungen sind die bestätigten der aktuellen Epoche (0, wenn das Team gerade nicht rechnet).
export function teams(db) {
  const ep = currentEpoch(db) ?? -1;
  const rows = db.prepare(`SELECT p.team AS name, COUNT(*) AS members,
        COALESCE((SELECT SUM(w.solutions) FROM work w JOIN devices d ON d.alias = w.alias JOIN participants q ON q.key = d.participant
          WHERE q.team = p.team AND w.epoch = ?), 0) AS solutions
      FROM participants p WHERE p.team IS NOT NULL
      GROUP BY p.team ORDER BY members DESC, p.team COLLATE NOCASE LIMIT 1000`).all(ep);
  const members = db.prepare('SELECT COUNT(*) AS n FROM participants WHERE team IS NULL').get().n;
  const solutions = db.prepare(`SELECT COALESCE(SUM(w.solutions), 0) AS n FROM work w JOIN devices d ON d.alias = w.alias
      JOIN participants p ON p.key = d.participant WHERE p.team IS NULL AND w.epoch = ?`).get(ep).n;
  return {
    epoch: ep === -1 ? null : ep,
    teams: rows.map((r) => ({ name: r.name, members: r.members, solutions: r.solutions })),
    anonymous: { name: ANONYMOUS_TEAM, members, solutions },
  };
}

// Weltkarte: nur Teilnehmer, die zugestimmt haben UND in den letzten mapHours Stunden bestätigte Arbeit
// geliefert haben (über den Epochenwechsel hinweg). Ausgegeben wird nur die Anzahl pro Land,
// keine Städte, keine Koordinaten, keine Personen.
// activeParticipants zählt dagegen alle, die gerade (letzte activeMinutes Minuten, aktuelle Epoche) liefern.
// registeredDevices, registered (je Land, nur mit Zustimmung) und anonymous zählen alle Anmeldungen, auch ohne
// bestätigte Arbeit. Daraus zeichnet die Webseite ihre Karte; die App zeigt countries.
export function mapPoints(db, activeMinutes, mapHours = 24) {
  const since = now() - activeMinutes * 60;
  const mapSince = now() - mapHours * 3600;
  const ep = currentEpoch(db);
  const countries = db.prepare(`SELECT p.country AS country, COUNT(DISTINCT p.key) AS count
      FROM participants p JOIN devices d ON d.participant = p.key JOIN work w ON w.alias = d.alias
      WHERE p.show_on_map = 1 AND p.country IS NOT NULL AND w.solutions > 0 AND w.updated_at >= ?
      GROUP BY p.country ORDER BY count DESC, p.country`).all(mapSince);
  const active = db.prepare(`SELECT COUNT(DISTINCT d.participant) AS n FROM devices d JOIN work w ON w.alias = d.alias
      WHERE w.epoch = ? AND w.updated_at >= ?`).get(ep ?? -1, since).n;
  const registeredDevices = db.prepare('SELECT COUNT(*) AS n FROM devices').get().n;
  // Die App fragt etwa jede Minute signiert ihr Profil ab; last_ts ist also ihr letztes Lebenszeichen.
  // Das heißt „App läuft und erreicht den Server“, nicht „rechnet gerade“. Der Server-Dienst (Agent) meldet sich nicht.
  const connected = db.prepare('SELECT COUNT(*) AS n FROM devices WHERE last_ts >= ?').get(since).n;
  const registered = db.prepare(`SELECT country, COUNT(*) AS count FROM participants
      WHERE show_on_map = 1 AND country IS NOT NULL GROUP BY country ORDER BY count DESC, country`).all();
  const anonymous = db.prepare('SELECT COUNT(*) AS n FROM participants WHERE team IS NULL AND (show_on_map = 0 OR country IS NULL)').get().n;
  return { registeredDevices, connectedDevices: connected, activeParticipants: active, mapHours, countries, registered, anonymous: { country: ANONYMOUS_COUNTRY, count: anonymous } };
}

// Unterstützer je Projekt: angemeldete Geräte im Modus "Für ein Projekt" und davon die,
// die gerade bestätigte Arbeit liefern (aktuelle Epoche, letzte activeMinutes Minuten).
// Nur Anzahlen, keine Namen oder Geräte.
export function projectSupport(db, activeMinutes) {
  const since = now() - activeMinutes * 60;
  const ep = currentEpoch(db) ?? -1;
  const rows = db.prepare(`SELECT d.project_id AS id, COUNT(*) AS devices,
        SUM(EXISTS (SELECT 1 FROM work w WHERE w.alias = d.alias AND w.epoch = ? AND w.updated_at >= ?)) AS active
      FROM devices d WHERE d.mode = 'project' AND d.project_id IS NOT NULL GROUP BY d.project_id`).all(ep, since);
  return Object.fromEntries(rows.map((r) => [r.id, { devices: r.devices, active: r.active ?? 0 }]));
}

// Kurs zu einem Zeitpunkt aus den eigenen Messungen (höchstens 2 Stunden alt) plus EZB-Kurs.
export function priceAt(db, t) {
  const p = db.prepare('SELECT at, usd, source FROM prices WHERE at <= ? AND at >= ? ORDER BY at DESC LIMIT 1').get(t, t - 7200);
  if (!p) return null;
  const day = new Date(t * 1000).toISOString().slice(0, 10);
  const fx = db.prepare('SELECT date, usd_per_eur FROM fx WHERE date <= ? ORDER BY date DESC LIMIT 1').get(day);
  return {
    at: p.at,
    usd: p.usd,
    eur: fx ? p.usd / fx.usd_per_eur : null,
    sources: { usd: p.source, eur: fx ? `EZB-Referenzkurs ${fx.date}` : null },
  };
}
