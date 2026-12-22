import { kvGet, now } from './db.js';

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
  return { epoch: ep === -1 ? null : ep, teams: rows.map((r) => ({ name: r.name, members: r.members, solutions: r.solutions })) };
}

// Weltkarte: nur Teilnehmer, die zugestimmt haben UND in den letzten mapHours Stunden bestätigte Arbeit
// geliefert haben (über den Epochenwechsel hinweg). Ausgegeben wird nur die Anzahl pro Land,
// keine Städte, keine Koordinaten, keine Personen.
// activeParticipants zählt dagegen alle, die gerade (letzte activeMinutes Minuten, aktuelle Epoche) liefern.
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
  return { activeParticipants: active, mapHours, countries };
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
