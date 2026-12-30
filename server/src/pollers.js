import { kvSet, kvGet, now } from './db.js';
import { normalizeTask } from './tasks.js';
import { recordHistory } from './stats.js';
import { fetchLatestRelease, checkIntervalSeconds, autoManifest } from './minerRelease.js';

// Holt regelmäßig Netzwerkdaten, Kurs, EZB-Kurs und die bestätigte Arbeit.
// Fällt eine Quelle aus, bleibt der letzte Wert stehen und wird als "veraltet" markiert.

async function getJson(fetchFn, url) {
  const res = await fetchFn(url, { headers: { accept: 'application/json' }, signal: AbortSignal.timeout(15_000) });
  if (!res.ok) throw new Error(`${url} -> HTTP ${res.status}`);
  return res.json();
}

export async function pollNetwork(db, cfg, fetchFn = fetch) {
  const j = await getJson(fetchFn, `${cfg.rpcUrl}/v1/latest-stats`);
  const d = j.data ?? j;
  const value = {
    epoch: Number(d.epoch),
    tick: Number(d.currentTick),
    activeAddresses: Number(d.activeAddresses),
    circulatingSupply: Number(d.circulatingSupply),
    epochTickQuality: Number(d.epochTickQuality),
    priceUsd: Number(d.price),
    source: 'Qubic RPC /v1/latest-stats',
  };
  if (!Number.isFinite(value.epoch)) throw new Error('latest-stats ohne Epoche');
  kvSet(db, 'network', value);
  return value;
}

export async function pollPrice(db, cfg, fetchFn = fetch) {
  const j = await getJson(fetchFn, `${cfg.priceUrl}/v1/price/latest`);
  const usd = Number(j.price);
  if (!(usd > 0)) throw new Error('Kurs fehlt');
  const at = Number(j.at) || now();
  db.prepare('INSERT OR IGNORE INTO prices (at, usd, source) VALUES (?, ?, ?)').run(at, usd, 'report.qubic.tools');
  return { at, usd };
}

// EZB-Referenzkurse: XML mit <Cube currency='USD' rate='1.0812'/> und dem Datum.
export async function pollFx(db, cfg, fetchFn = fetch) {
  const res = await fetchFn(cfg.ecbUrl, { signal: AbortSignal.timeout(15_000) });
  if (!res.ok) throw new Error(`EZB -> HTTP ${res.status}`);
  const xml = await res.text();
  const date = xml.match(/time=['"](\d{4}-\d{2}-\d{2})['"]/)?.[1];
  const rate = Number(xml.match(/currency=['"]USD['"]\s+rate=['"]([\d.]+)['"]/)?.[1]);
  if (!date || !(rate > 0)) throw new Error('EZB-Kurs nicht lesbar');
  db.prepare('INSERT OR REPLACE INTO fx (date, usd_per_eur) VALUES (?, ?)').run(date, rate);
  return { date, rate };
}

// Aktuelle Aufgabe des Netzwerks (z. B. Bitcoin-Richtung) von report.qubic.tools
export async function pollTask(db, cfg, fetchFn = fetch) {
  const mining = await getJson(fetchFn, `${cfg.priceUrl}/v1/mining`);
  let btc = null;
  try { btc = await getJson(fetchFn, `${cfg.priceUrl}/v1/btc`); } catch { /* optional */ }
  const task = normalizeTask(mining, btc);
  kvSet(db, 'task', task);
  return task;
}

// Vorgestellte Projekte: alle aus der signierten Liste außer dem Entwickler-Eintrag.
export const publicProjects = (projects) => (projects?.ok ? projects.projects.filter((p) => p.developer !== true) : []);

// Neueste qli-Version bei GitHub (Anzeige und automatische Übernahme, siehe minerRelease.js).
export async function pollMinerRelease(db, fetchFn = fetch) {
  const release = await fetchLatestRelease(fetchFn);
  const old = kvGet(db, 'miner_release')?.value;
  kvSet(db, 'miner_release', release);
  return { release, isNew: old?.version !== release.version };
}

// Solange der Adapter noch gar keine Daten liefern kann (ready: false), kann gespeicherte Arbeit nur aus dem
// Demo-Betrieb stammen, ist also erfunden. Sie wird beim Start gelöscht und erscheint nie als bestätigt.
export function dropDemoWork(db, pool) {
  if (pool.ready !== false) return 0;
  return Number(db.prepare('DELETE FROM work').run().changes);
}

export async function pollWork(db, pool) {
  const network = kvGet(db, 'network')?.value;
  if (!network) return 0;
  const aliases = db.prepare('SELECT alias FROM devices').all().map((r) => r.alias);
  if (aliases.length === 0) return 0;
  const rows = await pool.fetchWork({ epoch: network.epoch, aliases });
  const known = new Set(aliases);
  const upsert = db.prepare(`INSERT INTO work (epoch, alias, solutions, updated_at) VALUES (?, ?, ?, ?)
    ON CONFLICT(epoch, alias) DO UPDATE SET
      updated_at = CASE WHEN excluded.solutions > work.solutions THEN excluded.updated_at ELSE work.updated_at END,
      solutions = MAX(work.solutions, excluded.solutions)`);
  let n = 0;
  for (const r of rows) {
    if (!known.has(r.alias) || !Number.isInteger(r.solutions) || r.solutions < 0) continue;
    upsert.run(network.epoch, r.alias, r.solutions, now());
    n++;
  }
  return n;
}

export function startPollers(db, cfg, pool, log = console, getProjects = () => null, getMiner = () => null) {
  const run = async (name, fn) => {
    try {
      await fn();
    } catch (e) {
      log.warn(`[poll] ${name}: ${e.message}`);
    }
  };
  const tick = async () => {
    await run('network', () => pollNetwork(db, cfg));
    await run('price', () => pollPrice(db, cfg));
    await run('task', () => pollTask(db, cfg));
    await run('work', () => pollWork(db, pool));
    await run('history', () => recordHistory(db));
  };
  tick();
  run('fx', () => pollFx(db, cfg));
  const t1 = setInterval(tick, cfg.pollSeconds * 1000);
  const t2 = setInterval(() => run('fx', () => pollFx(db, cfg)), 6 * 3600 * 1000);
  // qli-Client: stündlich, mittwochs alle 10 Minuten, um den Epochenwechsel alle 2 Minuten
  const minerRelease = () => run('miner-release', async () => {
    const last = kvGet(db, 'miner_release')?.updatedAt ?? 0;
    if (now() - last < checkIntervalSeconds() - 30) return;
    const { release, isNew } = await pollMinerRelease(db);
    const m = getMiner();
    const approved = m?.ok ? m.value.version : null;
    if (isNew && release.version !== approved) {
      const pflicht = release.mandatory ? ' (PFLICHT-UPDATE)' : '';
      if (autoManifest(release, approved, cfg.minerAuto)) {
        log.warn(`[miner] Neue qli-Version ${release.version}${pflicht} bei GitHub. Die Apps übernehmen sie automatisch (signiert ist ${approved ?? 'keine'}).`);
      } else {
        log.warn(`[miner] Neue qli-Version ${release.version}${pflicht} bei GitHub, freigegeben ist ${approved ?? 'keine'}. ${cfg.minerAuto ? 'Keine Prüfsummen von GitHub, daher nicht automatisch.' : 'MINER_AUTO=off.'} Freigeben: npm run miner:release`);
      }
    }
  });
  minerRelease();
  const t4 = setInterval(minerRelease, 60 * 1000);
  return () => { clearInterval(t1); clearInterval(t2); clearInterval(t4); };
}
