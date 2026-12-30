import { DatabaseSync } from 'node:sqlite';
import { mkdirSync } from 'node:fs';
import { dirname } from 'node:path';

const SCHEMA = `
CREATE TABLE IF NOT EXISTS participants (
  key          TEXT PRIMARY KEY,           -- Qubic-Adresse (Modus "self"), Geräte-ID (Projekt) oder UUID (eigenes Profil eines weiteren Geräts)
  owner_device TEXT NOT NULL,              -- nur dieses Gerät darf das Profil ändern
  name         TEXT,                       -- unbenutzt und immer leer (siehe migrate)
  team         TEXT,
  show_on_map  INTEGER NOT NULL DEFAULT 0,
  city         TEXT,
  lat          REAL,
  lon          REAL,
  created_at   INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS devices (
  device_id    TEXT PRIMARY KEY,
  public_key   TEXT NOT NULL,              -- Ed25519, base64url (JWK "x")
  alias        TEXT NOT NULL UNIQUE,       -- Name beim Pool (qli alias)
  mode         TEXT NOT NULL CHECK (mode IN ('self','project')),
  address      TEXT NOT NULL,              -- Auszahlungsadresse, nie ein Seed
  project_id   TEXT,
  participant  TEXT NOT NULL REFERENCES participants(key),
  last_ts      INTEGER NOT NULL DEFAULT 0, -- Schutz gegen wiederholte Anfragen
  created_at   INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS work (
  epoch      INTEGER NOT NULL,
  alias      TEXT NOT NULL,
  solutions  INTEGER NOT NULL,             -- vom Pool bestätigt
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (epoch, alias)
);
CREATE TABLE IF NOT EXISTS transfer_codes (
  code        TEXT PRIMARY KEY,
  participant TEXT NOT NULL,
  expires_at  INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS prices (
  at      INTEGER PRIMARY KEY,             -- Unix-Sekunden
  usd     REAL NOT NULL,                   -- USD je QUBIC
  source  TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS fx (
  date        TEXT PRIMARY KEY,            -- YYYY-MM-DD (EZB)
  usd_per_eur REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS rate_history (
  hour        INTEGER PRIMARY KEY,         -- Beginn der Stunde (Unix-Sekunden)
  samples     INTEGER NOT NULL,            -- Zahl der Messungen; Mittelwert = Summe / samples
  its_sum     REAL NOT NULL,               -- gemeldete Leistung aller Geräte (it/s)
  devices_sum INTEGER NOT NULL             -- Geräte, die Leistung gemeldet haben
);
CREATE TABLE IF NOT EXISTS kv (
  k TEXT PRIMARY KEY,
  v TEXT NOT NULL,
  updated_at INTEGER NOT NULL
);
`;

export function openDb(path) {
  if (path !== ':memory:') mkdirSync(dirname(path), { recursive: true });
  const db = new DatabaseSync(path);
  db.exec('PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;');
  db.exec(SCHEMA);
  migrate(db);
  return db;
}

// Weltkarte nur noch pro Land: Spalte country ergänzen, frühere Stadt- und Koordinatenangaben löschen.
// Namen von Personen werden nicht mehr gespeichert: früher eingetragene löschen.
function migrate(db) {
  const cols = db.prepare('PRAGMA table_info(participants)').all().map((c) => c.name);
  if (!cols.includes('country')) db.exec('ALTER TABLE participants ADD COLUMN country TEXT');
  // Leistung, die die App selbst meldet (it/s, Kerne und Grafikkarte zusammen), und wann. Nur der letzte Wert.
  const dev = db.prepare('PRAGMA table_info(devices)').all().map((c) => c.name);
  if (!dev.includes('rate_its')) db.exec('ALTER TABLE devices ADD COLUMN rate_its REAL; ALTER TABLE devices ADD COLUMN rate_at INTEGER');
  // Letzte Meldung, dass das Gerät rechnet: „rechnet gerade“ soll zwischen zwei Arbeitsschüben des Pools nicht flackern
  if (!dev.includes('busy_at')) db.exec('ALTER TABLE devices ADD COLUMN busy_at INTEGER');
  db.exec('UPDATE participants SET name = NULL WHERE name IS NOT NULL');
  db.exec('UPDATE participants SET city = NULL, lat = NULL, lon = NULL WHERE city IS NOT NULL OR lat IS NOT NULL OR lon IS NOT NULL');
}

export const now = () => Math.floor(Date.now() / 1000);

export function kvSet(db, k, value) {
  db.prepare('INSERT INTO kv (k, v, updated_at) VALUES (?, ?, ?) ON CONFLICT(k) DO UPDATE SET v = excluded.v, updated_at = excluded.updated_at')
    .run(k, JSON.stringify(value), now());
}

export function kvGet(db, k) {
  const row = db.prepare('SELECT v, updated_at FROM kv WHERE k = ?').get(k);
  return row ? { value: JSON.parse(row.v), updatedAt: row.updated_at } : null;
}
