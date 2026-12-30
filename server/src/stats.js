import { kvGet, now } from './db.js';

// Wer kein Team eingetragen hat, zählt auf der Webseite zur Gruppe „Anonymous“. Hat er auch kein Land
// freigegeben, steht er auf der Karte symbolisch bei den Malediven: Das ist kein Standort.
// Beides wird nur ausgewertet, nie gespeichert. Es steht in der Antwort getrennt von den echten Teams und
// Ländern (Feld `anonymous`), damit die App es nicht als wählbares Team oder echtes Land anzeigt.
export const ANONYMOUS_TEAM = 'Anonymous';
export const ANONYMOUS_COUNTRY = 'MV';

// Gemeldete Leistung zählt, solange die Meldung höchstens so alt ist (die App meldet sich jede Minute).
const RATE_SECONDS = 5 * 60;
const round1 = (n) => (n == null ? null : Math.round(n * 10) / 10);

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

// Aktuelle Leistung je Team (Schlüssel null: ohne Team); es fehlt, wer nichts meldet (z. B. ältere App-Versionen).
// Privatsphäre: Rechnet in einem Team gerade nur eine Person, wäre die Summe ihre persönliche Leistung, also fehlt es.
// Gehören alle fehlenden Teams derselben Person, ließe sie sich als Gesamtleistung minus alle anderen Teams ausrechnen.
// Dann fehlt zusätzlich das kleinste sichtbare Team, sodass die Differenz immer mehrere Personen umfasst.
// Geräte mit gleicher Adresse zählen dafür als eine Person, auch wenn sie eigene Profile oder Teams haben.
function teamRates(db) {
  const byTeam = new Map();
  for (const d of db.prepare(`SELECT p.team AS team, d.rate_its AS its, CASE d.mode WHEN 'self' THEN d.address ELSE d.device_id END AS person
      FROM devices d JOIN participants p ON p.key = d.participant WHERE d.rate_at >= ?`).all(now() - RATE_SECONDS)) {
    if (!byTeam.has(d.team)) byTeam.set(d.team, { team: d.team, its: 0, computing: new Set() });
    const r = byTeam.get(d.team);
    r.its += d.its;
    if (d.its > 0) r.computing.add(d.person);
  }
  const rows = [...byTeam.values()].sort((a, b) => a.its - b.its);
  const hidden = rows.filter((r) => r.computing.size === 1);
  if (new Set(hidden.flatMap((r) => [...r.computing])).size === 1) hidden.push(rows.find((r) => r.computing.size > 1));
  return new Map(rows.filter((r) => !hidden.includes(r)).map((r) => [r.team, round1(r.its)]));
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
  const rates = teamRates(db);
  const members = db.prepare('SELECT COUNT(*) AS n FROM participants WHERE team IS NULL').get().n;
  const solutions = db.prepare(`SELECT COALESCE(SUM(w.solutions), 0) AS n FROM work w JOIN devices d ON d.alias = w.alias
      JOIN participants p ON p.key = d.participant WHERE p.team IS NULL AND w.epoch = ?`).get(ep).n;
  return {
    epoch: ep === -1 ? null : ep,
    teams: rows.map((r) => ({ name: r.name, members: r.members, solutions: r.solutions, its: rates.get(r.name) ?? null })),
    anonymous: { name: ANONYMOUS_TEAM, members, solutions, its: rates.get(null) ?? null },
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
  // Das heißt „App läuft und erreicht den Server“, nicht „rechnet gerade“. Der Server-Dienst (Agent) meldet sich ab 0.0.5.
  const connected = db.prepare('SELECT COUNT(*) AS n FROM devices WHERE last_ts >= ?').get(since).n;
  const rate = db.prepare('SELECT SUM(rate_its) AS its, COUNT(*) AS devices FROM devices WHERE rate_at >= ?').get(now() - RATE_SECONDS);
  const registered = db.prepare(`SELECT country, COUNT(*) AS count FROM participants
      WHERE show_on_map = 1 AND country IS NOT NULL GROUP BY country ORDER BY count DESC, country`).all();
  const anonymous = db.prepare('SELECT COUNT(*) AS n FROM participants WHERE team IS NULL AND (show_on_map = 0 OR country IS NULL)').get().n;
  return { registeredDevices, connectedDevices: connected, reportedRate: { its: round1(rate.its), devices: rate.devices }, activeParticipants: active, mapHours, countries, registered, anonymous: { country: ANONYMOUS_COUNTRY, count: anonymous } };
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

// Verlauf für eine spätere Kurve: je Stunde die Summe der Messungen (alle POLL_SECONDS) und ihre Anzahl, also Mittelwerte
// über alle Geräte. Keine Geräte, Teams oder Personen. Ohne gemeldete Leistung entsteht kein Eintrag.
export function recordHistory(db, at = now()) {
  const r = db.prepare('SELECT SUM(rate_its) AS its, COUNT(*) AS devices FROM devices WHERE rate_at >= ?').get(at - RATE_SECONDS);
  if (!r.devices) return false;
  db.prepare(`INSERT INTO rate_history (hour, samples, its_sum, devices_sum) VALUES (?, 1, ?, ?)
    ON CONFLICT(hour) DO UPDATE SET samples = samples + 1, its_sum = its_sum + excluded.its_sum, devices_sum = devices_sum + excluded.devices_sum`)
    .run(at - (at % 3600), r.its, r.devices);
  return true;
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
