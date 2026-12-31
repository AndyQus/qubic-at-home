import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { generateKeyPairSync, sign } from 'node:crypto';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { openDb, kvSet } from '../src/db.js';
import { projectSupport, mapPoints, teams, recordHistory } from '../src/stats.js';
import { reportRate } from '../src/accounts.js';
import { createApp } from '../src/app.js';
import { loadProjects, loadMinerManifest } from '../src/projects.js';
import { demoAdapter } from '../src/pool/demo.js';
import { qubicLiAdapter } from '../src/pool/qubicli.js';
import { loadConfig } from '../src/config.js';
import { dropDemoWork } from '../src/pollers.js';
import { pollWork, pollNetwork, pollPrice, pollFx, pollTask, pollMinerRelease } from '../src/pollers.js';
import { compareVersions, notesFor, isMandatory, checkIntervalSeconds, releaseFiles, autoManifest } from '../src/minerRelease.js';
import { requestMessage } from '../src/crypto.js';
import { looksLikeSeed, isQubicId } from '../src/validate.js';

const ADDR_A = 'A'.repeat(60);
const ADDR_PROJECT = 'C'.repeat(60);
const SEED = 'a'.repeat(55);

function newDevice() {
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  return { privateKey, x: publicKey.export({ format: 'jwk' }).x, ts: Math.floor(Date.now() / 1000) - 100 };
}

let server, base, db, projectKey, cfg, getLoaded;

before(async () => {
  db = openDb(':memory:');
  const dir = mkdtempSync(join(tmpdir(), 'ah-'));
  projectKey = generateKeyPairSync('ed25519');
  const projects = [
    { id: 'qubic-at-home', name: 'Qubic@home', address: ADDR_PROJECT, short: 'QAH' },
    { id: 'entwickler', name: 'Entwickler', address: ADDR_PROJECT, developer: true },
    { id: 'andyqus', name: 'andyqus', address: 'D'.repeat(60), short: '<b>x' },
  ];
  const payload = JSON.stringify(projects);
  const signature = sign(null, Buffer.from(payload), projectKey.privateKey).toString('base64');
  const file = join(dir, 'projects.json');
  writeFileSync(file, JSON.stringify({ payload, signature }));
  const pub = projectKey.publicKey.export({ format: 'jwk' }).x;
  cfg = { pollSeconds: 60, activeMinutes: 15, rpcUrl: 'http://rpc', priceUrl: 'http://price', ecbUrl: 'http://ecb' };
  const loaded = loadProjects(file, pub);
  assert.equal(loaded.ok, true, loaded.reason);
  getLoaded = () => loaded;
  server = createServer(createApp({ db, cfg, pool: demoAdapter(), getProjects: () => loaded }));
  await new Promise((r) => server.listen(0, r));
  base = `http://127.0.0.1:${server.address().port}`;
});

after(() => server.close());

const call = async (method, path, body, dev) => {
  const raw = body === undefined ? '' : JSON.stringify(body);
  const headers = { 'content-type': 'application/json' };
  if (dev) {
    dev.ts += 1;
    headers['x-device-id'] = dev.id;
    headers['x-timestamp'] = String(dev.ts);
    headers['x-signature'] = sign(null, Buffer.from(requestMessage(method, path, dev.ts, raw)), dev.privateKey).toString('base64');
  }
  const res = await fetch(base + path, { method, headers, body: method === 'GET' ? undefined : raw });
  return { status: res.status, body: await res.json() };
};

test('Adressen und Seeds werden erkannt', () => {
  assert.equal(isQubicId(ADDR_A), true);
  assert.equal(isQubicId('abc'), false);
  assert.equal(looksLikeSeed(SEED), true);
  assert.equal(looksLikeSeed(ADDR_A), false);
});

test('Ein Seed wird bei der Anmeldung abgelehnt', async () => {
  const dev = newDevice();
  const r = await call('POST', '/v1/devices/register', { publicKey: dev.x, mode: 'self', address: SEED });
  assert.equal(r.status, 400);
  assert.match(r.body.error, /Seed/);
});

test('Anmelden mit eigener Adresse, Profil setzen, zweites Gerät übernimmt es oder bekommt ein eigenes', async () => {
  const a = newDevice();
  const r1 = await call('POST', '/v1/devices/register', { publicKey: a.x, mode: 'self', address: ADDR_A });
  assert.equal(r1.status, 200);
  assert.equal(r1.body.isOwner, true);
  a.id = r1.body.deviceId;

  // Ältere Apps senden noch einen Namen: Er wird weder gespeichert noch ausgegeben
  const p = await call('PUT', '/v1/me', { name: 'Andy', team: 'Team Deutschland', showOnMap: true, country: 'DE' }, a);
  assert.equal(p.status, 200, JSON.stringify(p.body));
  assert.equal(p.body.team, 'Team Deutschland');
  assert.equal(p.body.country, 'DE');
  assert.equal('name' in p.body, false);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM participants WHERE name IS NOT NULL').get().n, 0);
  // Stadt oder Koordinaten werden nicht mehr angenommen, ohne Land gibt es keine Karte
  const noCountry = await call('PUT', '/v1/me', { showOnMap: true, city: 'Köln', lat: 50.9, lon: 6.9 }, a);
  assert.equal(noCountry.status, 400);

  const b = newDevice();
  const r2 = await call('POST', '/v1/devices/register', { publicKey: b.x, mode: 'self', address: ADDR_A });
  assert.equal(r2.body.isOwner, false);
  b.id = r2.body.deviceId;
  const me = async (dev) => {
    const { team, showOnMap, country, isOwner } = (await call('GET', '/v1/me', undefined, dev)).body;
    return { team, showOnMap, country, isOwner };
  };
  const profiles = () => db.prepare('SELECT COUNT(DISTINCT participant) AS n FROM devices WHERE address = ?').get(ADDR_A).n;
  const shared = { team: 'Team Deutschland', showOnMap: true, country: 'DE' };
  // Ohne eigenen Eintrag gilt das Profil der Adresse; Speichern ohne Änderung trennt nicht
  assert.deepEqual(await me(b), { ...shared, isOwner: false });
  assert.equal((await call('PUT', '/v1/me', shared, b)).body.isOwner, false);
  assert.equal((await call('PUT', '/v1/me', { name: 'Büro' }, b)).body.isOwner, false, 'ein Name allein trennt nicht');
  assert.equal((await call('PUT', '/v1/me', { team: 'x' }, b)).status, 400);
  assert.equal(profiles(), 1);
  // Einen Code für das Profil erzeugt nur das Gerät, das es verwaltet: Die Adresse ist öffentlich
  assert.equal((await call('POST', '/v1/me/transfer-code', {}, b)).status, 403);

  // Eigener Eintrag: b bekommt ein eigenes Profil, das von a bleibt unverändert
  const own = await call('PUT', '/v1/me', { team: 'Anderes Team' }, b);
  assert.equal(own.status, 200, JSON.stringify(own.body));
  assert.deepEqual(await me(b), { ...shared, team: 'Anderes Team', isOwner: true });
  assert.deepEqual(await me(a), { ...shared, isOwner: true });
  assert.equal(profiles(), 2);
  await call('PUT', '/v1/me', { team: 'Drittes Team' }, b);
  assert.equal(profiles(), 2, 'weitere Änderungen legen kein neues Profil an');

  // Übertragungscode: a erzeugt ihn, b gibt ihn ein. Danach ein gemeinsames Profil, b verwaltet es
  const code = await call('POST', '/v1/me/transfer-code', {}, a);
  assert.match(code.body.code, /^[A-Z0-9]{4}-[A-Z0-9]{4}$/);
  const stranger = newDevice();
  stranger.id = (await call('POST', '/v1/devices/register', { publicKey: stranger.x, mode: 'self', address: 'S'.repeat(60) })).body.deviceId;
  assert.equal((await call('POST', '/v1/me/claim', { code: code.body.code }, stranger)).status, 400, 'andere Adresse');
  const before = db.prepare('SELECT COUNT(*) AS n FROM participants').get().n;
  const claim = await call('POST', '/v1/me/claim', { code: code.body.code }, b);
  assert.equal(claim.status, 200, JSON.stringify(claim.body));
  assert.deepEqual(await me(b), { ...shared, isOwner: true });
  assert.deepEqual(await me(a), { ...shared, isOwner: false });
  assert.equal(profiles(), 1);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM participants').get().n, before - 1, 'das verlassene Profil ist weg');

  // Umgekehrt: a trennt sich, b wechselt in dessen Profil. Das alte Profil geht an das verbliebene dritte Gerät
  const c = newDevice();
  c.id = (await call('POST', '/v1/devices/register', { publicKey: c.x, mode: 'self', address: ADDR_A })).body.deviceId;
  await call('PUT', '/v1/me', { team: 'Neues Team' }, a);
  const code2 = (await call('POST', '/v1/me/transfer-code', {}, a)).body.code;
  assert.equal((await call('POST', '/v1/me/claim', { code: code2 }, b)).body.team, 'Neues Team');
  assert.deepEqual(await me(c), { ...shared, isOwner: true });
  assert.deepEqual(await me(a), { ...shared, team: 'Neues Team', isOwner: false });
});

test('Früher eingetragene Namen werden beim Start gelöscht, das Team bleibt', () => {
  const file = join(mkdtempSync(join(tmpdir(), 'ah-')), 'alt.db');
  const old = openDb(file);
  old.prepare("INSERT INTO participants (key, owner_device, name, team, created_at) VALUES ('k', 'd', 'Andy', 'Team X', 1)").run();
  old.close();
  const again = openDb(file);
  assert.deepEqual({ ...again.prepare('SELECT name, team FROM participants').get() }, { name: null, team: 'Team X' });
  again.close();
});

test('Teams: vorhandene Teams werden aufgelistet, gleiche Namen in anderer Schreibweise zusammengeführt', async () => {
  const join = async (addr, team) => {
    const d = newDevice();
    const r = await call('POST', '/v1/devices/register', { publicKey: d.x, mode: 'self', address: addr });
    d.id = r.body.deviceId;
    return call('PUT', '/v1/me', { team }, d);
  };
  const first = await join('E'.repeat(60), 'Rechenfreunde');
  assert.equal(first.body.team, 'Rechenfreunde');
  const second = await join('F'.repeat(60), 'rechenFREUNDE');
  assert.equal(second.body.team, 'Rechenfreunde');

  const t = await call('GET', '/v1/teams');
  assert.equal(t.status, 200);
  const row = t.body.teams.find((x) => x.name === 'Rechenfreunde');
  assert.equal(row.members, 2);
  assert.equal(typeof row.solutions, 'number');
  assert.equal(t.body.teams.filter((x) => x.name.toLowerCase() === 'rechenfreunde').length, 1);
  // keine persönlichen Daten in der Liste
  assert.deepEqual(Object.keys(row).sort(), ['its', 'members', 'name', 'solutions']);
});

test('Wiederholte oder gefälschte Signaturen werden abgelehnt', async () => {
  const d = newDevice();
  const r = await call('POST', '/v1/devices/register', { publicKey: d.x, mode: 'project', projectId: 'qubic-at-home' });
  d.id = r.body.deviceId;
  assert.equal(r.body.payoutAddress, ADDR_PROJECT);
  const ok = await call('GET', '/v1/me', undefined, d);
  assert.equal(ok.status, 200);
  d.ts -= 1; // gleicher Zeitstempel noch einmal
  const replay = await call('GET', '/v1/me', undefined, d);
  assert.equal(replay.status, 401);
  const evil = newDevice();
  evil.id = d.id; // fremder Schlüssel, gleiche Geräte-ID
  const forged = await call('GET', '/v1/me', undefined, evil);
  assert.equal(forged.status, 401);
});

test('Projekt-Modus nimmt die Adresse aus der signierten Liste', async () => {
  const d = newDevice();
  const r = await call('POST', '/v1/devices/register', { publicKey: d.x, mode: 'project', projectId: 'andyqus' });
  assert.equal(r.body.payoutAddress, 'D'.repeat(60));
  const bad = await call('POST', '/v1/devices/register', { publicKey: newDevice().x, mode: 'project', projectId: 'gibtsnicht' });
  assert.equal(bad.status, 400);
});

test('Manipulierte Projektliste wird verworfen', () => {
  const dir = mkdtempSync(join(tmpdir(), 'ah-'));
  const payload = JSON.stringify([{ id: 'x', name: 'x', address: ADDR_PROJECT }]);
  const signature = sign(null, Buffer.from(payload), projectKey.privateKey).toString('base64');
  const forged = payload.replace(ADDR_PROJECT, 'E'.repeat(60)); // Angreifer tauscht die Adresse
  writeFileSync(join(dir, 'p.json'), JSON.stringify({ payload: forged, signature }));
  const r = loadProjects(join(dir, 'p.json'), projectKey.publicKey.export({ format: 'jwk' }).x);
  assert.equal(r.ok, false);
});

test('Datenquellen werden gelesen; Rangliste und Karte zeigen nur bestätigte Arbeit', async () => {
  const fakeFetch = async (url) => {
    if (url.endsWith('/v1/latest-stats')) return new Response(JSON.stringify({ data: { epoch: 244, currentTick: 1, activeAddresses: 5, circulatingSupply: '1', epochTickQuality: 99.9, price: 2.5e-7 } }));
    if (url.endsWith('/v1/price/latest')) return new Response(JSON.stringify({ price: 2.5e-7, at: Math.floor(Date.now() / 1000) - 10 }));
    return new Response(`<Cube time='2026-12-18'><Cube currency='USD' rate='1.1000'/></Cube>`);
  };
  await pollNetwork(db, cfg, fakeFetch);
  await pollPrice(db, cfg, fakeFetch);
  await pollFx(db, cfg, fakeFetch);
  const n = await pollWork(db, demoAdapter());
  assert.ok(n > 0);

  const price = await call('GET', '/v1/price');
  assert.equal(price.body.usd, 2.5e-7);
  assert.ok(Math.abs(price.body.eur - 2.5e-7 / 1.1) < 1e-15);

  const lb = await call('GET', '/v1/leaderboard');
  assert.equal(lb.body.demo, true);
  assert.equal(lb.body.epoch, 244);
  assert.ok(lb.body.rows.length >= 1);
  assert.ok(lb.body.rows.every((r) => /^Anonym-[a-z0-9]{4}$/.test(r.name)), 'nie ein Name');

  const teams = await call('GET', '/v1/leaderboard?by=team');
  assert.ok(teams.body.rows.every((r) => r.name));

  const map = await call('GET', '/v1/map');
  assert.ok(map.body.activeParticipants >= 1);
  // nur Länder, keine Koordinaten
  assert.equal(map.body.points, undefined);
  for (const c of map.body.countries) { assert.match(c.country, /^[A-Z]{2}$/); assert.equal(c.lat, undefined); }
});

test('Miner-Verzeichnis: nur signiert und mit SHA-256', () => {
  const dir = mkdtempSync(join(tmpdir(), 'ah-'));
  const pub = projectKey.publicKey.export({ format: 'jwk' }).x;
  const good = JSON.stringify({ version: '3.10.2', files: { 'linux-x64': { url: 'https://example.org/q.tar.gz', sha256: 'a'.repeat(64) } } });
  writeFileSync(join(dir, 'm.json'), JSON.stringify({ payload: good, signature: sign(null, Buffer.from(good), projectKey.privateKey).toString('base64') }));
  assert.equal(loadMinerManifest(join(dir, 'm.json'), pub).ok, true);
  const noHash = JSON.stringify({ version: '1', files: { 'linux-x64': { url: 'https://example.org/q', sha256: 'x' } } });
  writeFileSync(join(dir, 'n.json'), JSON.stringify({ payload: noHash, signature: sign(null, Buffer.from(noHash), projectKey.privateKey).toString('base64') }));
  assert.equal(loadMinerManifest(join(dir, 'n.json'), pub).ok, false);
});

test('Aufgabe des Netzwerks wird erkannt und erklärt', async () => {
  const fakeFetch = async (url) => {
    if (url.endsWith('/v1/mining')) return new Response(JSON.stringify({ epoch: { epoch: 244 }, task: { source: 'live-feed', shift_limit: 60, shift_cap: 168, hash_verified: true, base_hour: 40991, base_at: 1797418800 }, colony: { solution_count: 1447364, delta_per_min: 585.9, threshold: 4350 }, prediction: { phase: 'prediction' } }));
    return new Response(JSON.stringify({ call: { hour: 41053, call: 0, made_at: 1, running: { hour: 41052, call: 1, made_at: 0 }, upcoming: { hour: 41053, call: 0, made_at: 1 } } }));
  };
  const t = await pollTask(db, cfg, fakeFetch);
  assert.equal(t.type, 'btc-direction');
  assert.equal(t.colonyCall.running.direction, 'up');
  assert.equal(t.colonyCall.next.direction, 'down');
  assert.equal(t.colonyCall.next.startsAt, 1797418800 + (41053 - 40991) * 3600);
  const r = await call('GET', '/v1/task');
  assert.equal(r.body.known, true);
  assert.match(r.body.title.de, /Bitcoin/);
  assert.deepEqual(r.body.network, { solutions: 1447364, perMinute: 585.9 });
  assert.deepEqual(r.body.highlights.map((h) => h.key), ['solutions', 'per_minute', 'threshold', 'live_hours']);
  // Unbekannte künftige Aufgabe: kein Absturz, neutrale Beschreibung
  const u = (await import('../src/tasks.js')).normalizeTask({ task: { source: 'neu' } }, null);
  assert.equal(u.known, false);
});

test('Einrichtung: Miner-Version und Prüfsummen kommen automatisch von GitHub', async () => {
  const { latestMiner, signPayload, minerPayload, looksLikeSeed, isQubicId } = await import('../scripts/setup.js');
  const sha = 'a'.repeat(64);
  const fakeFetch = async () => new Response(JSON.stringify({
    tag_name: 'v3.14.1.0',
    assets: [
      { name: 'qli-Client-3.14.1.0-Windows-x64.zip', browser_download_url: 'https://github.com/x/w.zip', digest: `sha256:${sha}` },
      { name: 'qli-Client-3.14.1.0-Windows-x64.zip.sha256', browser_download_url: 'https://github.com/x/w.sha', digest: `sha256:${'b'.repeat(64)}` },
      { name: 'qli-Client-3.14.1.0-Linux-x64.tar.gz', browser_download_url: 'https://github.com/x/l.tgz', digest: `sha256:${sha}` },
    ],
  }));
  const m = await latestMiner(fakeFetch);
  assert.equal(m.version, '3.14.1.0');
  assert.equal(m.files['windows-x64'].url, 'https://github.com/x/w.zip');
  assert.equal(m.files['linux-x64'].sha256, sha);
  assert.equal(m.mandatory, false);
  // Signiertes Ergebnis wird vom Server akzeptiert
  const { generateKeyPairSync } = await import('node:crypto');
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const { writeFileSync, mkdtempSync } = await import('node:fs');
  const { join } = await import('node:path');
  const { tmpdir } = await import('node:os');
  const f = join(mkdtempSync(join(tmpdir(), 'ah-')), 'miner.json');
  writeFileSync(f, JSON.stringify(signPayload(minerPayload(m), privateKey.export({ format: 'jwk' }))));
  const { loadMinerManifest } = await import('../src/projects.js');
  const loaded = loadMinerManifest(f, publicKey.export({ format: 'jwk' }).x);
  assert.equal(loaded.manifest?.version ?? loaded.version ?? loaded.value?.version, '3.14.1.0');
  assert.equal(looksLikeSeed('a'.repeat(55)), true);
  assert.equal(isQubicId('A'.repeat(60)), true);
});

test('Es gibt nur noch zwei Modi: für mich oder für ein Projekt', async () => {
  const d = newDevice();
  const r = await call('POST', '/v1/devices/register', { publicKey: d.x, mode: 'aigarth' });
  assert.equal(r.status, 400);
});

test('Projekt-Übersicht: ohne Entwickler, nur Name, Beschreibung, Qubic-ID und Webseite', async () => {
  const r = await call('GET', '/v1/projects/overview');
  assert.deepEqual(r.body.projects.map((p) => p.id), ['qubic-at-home', 'andyqus']);
  const a = r.body.projects[0];
  assert.equal(a.address, ADDR_PROJECT);
  for (const k of ['balance', 'explorerUrl']) assert.ok(!(k in a), k);
  assert.ok(!('price' in r.body));
});

test('Unterstützer je Projekt: angemeldete Geräte und die, die gerade rechnen', async () => {
  const own = openDb(':memory:');
  kvSet(own, 'network', { epoch: 200 });
  const t = Math.floor(Date.now() / 1000);
  const dev = (id, mode, project) => {
    own.prepare('INSERT INTO participants (key, owner_device, created_at) VALUES (?, ?, ?)').run(id, id, t);
    own.prepare(`INSERT INTO devices (device_id, public_key, alias, mode, address, project_id, participant, created_at)
      VALUES (?, 'x', ?, ?, ?, ?, ?, ?)`).run(id, `ah${id}`, mode, ADDR_PROJECT, project, id, t);
  };
  dev('d1', 'project', 'qubic-at-home');
  dev('d2', 'project', 'qubic-at-home');
  dev('d3', 'project', 'andyqus');
  dev('d4', 'self', null);
  dev('d5', 'project', 'alt');
  // Live aus den Meldungen der Apps, ganz ohne bestätigte Lösungen
  const seen = (id, ago, its) => own.prepare('UPDATE devices SET last_ts = ? WHERE device_id = ?').run(t - ago, id) && its != null && reportRate(own, id, { its });
  const empty = { devices: 1, connected: 0, computing: 0, its: null };
  assert.deepEqual(projectSupport(own, 15), { 'qubic-at-home': { ...empty, devices: 2 }, andyqus: empty, alt: empty });
  seen('d1', 0, 100);
  seen('d2', 0, 0);       // verbunden, rechnet aber nicht
  seen('d3', 3600);       // App längst aus
  seen('d4', 0, 50);      // für sich selbst: kein Projekt, zählt aber insgesamt
  seen('d5', 0);          // ältere App: verbunden, meldet keine Leistung
  const live1 = { devices: 2, connected: 2, computing: 1, its: 100 };
  assert.deepEqual(projectSupport(own, 15), { 'qubic-at-home': live1, andyqus: empty, alt: { ...empty, connected: 1, computing: null } });
  assert.equal(mapPoints(own, 15).computingDevices, 2);
  // Kurze Pause zwischen zwei Arbeitsschüben: rechnet weiter, bis 5 Minuten lang nichts kam
  reportRate(own, 'd1', { its: 0 });
  assert.deepEqual(projectSupport(own, 15)['qubic-at-home'], { ...live1, its: 0 });
  own.prepare("UPDATE devices SET busy_at = busy_at - 400 WHERE device_id = 'd1'").run();
  assert.deepEqual(projectSupport(own, 15)['qubic-at-home'], { ...live1, computing: 0, its: 0 });
  // Erster Auftrag: noch kein Messwert, die App meldet trotzdem, dass sie rechnet
  reportRate(own, 'd1', { its: 0, computing: true });
  assert.deepEqual(projectSupport(own, 15)['qubic-at-home'], { ...live1, its: 0 });
  // Umgekehrt: alter Messwert, aber der Miner wartet
  own.prepare("UPDATE devices SET busy_at = busy_at - 400 WHERE device_id = 'd1'").run();
  reportRate(own, 'd1', { its: 100, computing: false });
  assert.deepEqual(projectSupport(own, 15)['qubic-at-home'], { ...live1, computing: 0 });
  reportRate(own, 'd1', { its: 100 });
  const s = createServer(createApp({ db: own, cfg, pool: demoAdapter(), getProjects: getLoaded }));
  await new Promise((r) => s.listen(0, r));
  const res = await fetch(`http://127.0.0.1:${s.address().port}/v1/projects/overview`).then((x) => x.json());
  s.close();
  assert.deepEqual(res.projects.find((p) => p.id === 'qubic-at-home').supporters, live1);
  // Kürzel im Protokoll: nur in gültiger Form an die Webseite
  assert.equal(res.projects.find((p) => p.id === 'qubic-at-home').short, 'QAH');
  assert.equal(res.projects.find((p) => p.id === 'andyqus').short, null);
});

test('Unterstützer je Projekt: die App meldet auch zusätzlich unterstützte Projekte, je mit ihrem Anteil', async () => {
  const own = openDb(':memory:');
  const srv = createServer(createApp({ db: own, cfg, pool: demoAdapter(), getProjects: getLoaded }));
  await new Promise((r) => srv.listen(0, r));
  const old = base;
  base = `http://127.0.0.1:${srv.address().port}`;
  try {
    const join = async (body) => {
      const d = newDevice();
      const r = await call('POST', '/v1/devices/register', { publicKey: d.x, ...body });
      assert.equal(r.status, 200);
      return Object.assign(d, { id: r.body.deviceId });
    };
    const rate = async (d, body) => (await call('PUT', '/v1/me/rate', body, d)).status;
    const support = () => projectSupport(own, 15);
    const none = { devices: 1, connected: 1, computing: 0, its: 0 };
    // „Für mich und ein Projekt“: angemeldet als self, zählt trotzdem beim Projekt, nur mit dessen Anteil
    const a = await join({ mode: 'self', address: ADDR_A });
    assert.deepEqual(support(), {});
    assert.equal(await rate(a, { its: 100, computing: true, projects: [{ id: 'andyqus', its: 40, computing: true }, { id: 'qubic-at-home', its: 0, computing: false }] }), 200);
    assert.deepEqual(support(), { andyqus: { ...none, computing: 1, its: 40 }, 'qubic-at-home': none });
    assert.equal(mapPoints(own, 15).reportedRate.its, 100, 'insgesamt zählt das Gerät einmal');
    // Projekt abgewählt: zählt dort nicht mehr. Kurze Pause: rechnet bis 5 Minuten weiter
    await rate(a, { its: 60, computing: true, projects: [{ id: 'andyqus', its: 0, computing: false }] });
    assert.deepEqual(support(), { andyqus: { ...none, computing: 1 } });
    // Als Projekt angemeldet, gibt einen Teil ab: nur der eigene Anteil, nicht doppelt
    const b = await join({ mode: 'project', projectId: 'qubic-at-home' });
    await rate(b, { its: 50 });
    assert.deepEqual(support()['qubic-at-home'], { ...none, computing: 1, its: 50 }, 'ältere App: ganze Leistung');
    await rate(b, { its: 50, computing: true, projects: [{ id: 'qubic-at-home', its: 30, computing: true }] });
    assert.deepEqual(support()['qubic-at-home'], { ...none, computing: 1, its: 30 });
    // Zurück zu einer älteren App: wieder das Projekt aus der Anmeldung
    await rate(b, { its: 50 });
    assert.deepEqual(support()['qubic-at-home'], { ...none, computing: 1, its: 50 });
    // Ungültiges ändert nichts; unbekannte Projekte stören die Meldung nicht und erscheinen nicht auf der Webseite
    const p = { id: 'andyqus', its: 1 };
    for (const projects of ['x', null, [null], [{ its: 1 }], [{ id: '', its: 1 }], [{ id: 'x'.repeat(65), its: 1 }], [{ id: 'andyqus' }],
      [{ ...p, its: -1 }], [{ ...p, computing: 'ja' }], [p, p], Array.from({ length: 9 }, (_, i) => ({ id: `p${i}`, its: 1 }))]) {
      assert.equal(await rate(a, { its: 7, projects }), 400, JSON.stringify(projects));
    }
    assert.deepEqual(support().andyqus, { ...none, computing: 1 });
    assert.equal(await rate(a, { its: 7, projects: [{ id: 'gibtsnicht', its: 7 }] }), 200);
    const ov = (await call('GET', '/v1/projects/overview')).body.projects;
    assert.deepEqual(ov.map((x) => x.id), ['qubic-at-home', 'andyqus']);
    assert.equal(ov[1].supporters.devices, 0);
  } finally { base = old; srv.close(); own.close(); }
});

test('Projektliste: Kürzel sind Pflicht, gültig, eindeutig und nicht reserviert', async () => {
  const { checkProjects } = await import('../scripts/setup.js');
  const dev = { id: 'entwickler', name: 'Dev', developer: true, address: 'B'.repeat(60) };
  const ok = checkProjects([dev, { id: 'a', name: 'A', short: 'CORE', address: 'C'.repeat(60) }, { id: 'b', name: 'B', short: 'CHURC', address: '' }]);
  assert.deepEqual(ok.errors, []);
  assert.equal(ok.list.length, 2);
  assert.equal(ok.pending.length, 1);
  const err = (p) => checkProjects([dev, { id: 'x', name: 'X', address: 'C'.repeat(60), ...p }]).errors.join(' ');
  assert.match(err({}), /Kürzel fehlt/);
  assert.match(err({ short: 'core' }), /ungültig/);
  assert.match(err({ short: 'TOOLONG' }), /ungültig/);
  assert.match(err({ short: 'ENT' }), /reserviert/);
  const dup = checkProjects([dev, { id: 'a', name: 'A', short: 'CORE', address: 'C'.repeat(60) }, { id: 'b', name: 'B', short: 'CORE', address: '' }]);
  assert.match(dup.errors.join(' '), /hat schon "a"/);
});

test('Projekt ohne Adresse erscheint nur in der Übersicht, mit "Adresse folgt"', async () => {
  const app = createApp({ db, cfg, pool: demoAdapter(), getProjects: getLoaded, getPending: () => [{ id: 'core-dev', name: 'Core', website: 'javascript:alert(1)' }] });
  const s = createServer(app);
  await new Promise((r) => s.listen(0, r));
  const res = await fetch(`http://127.0.0.1:${s.address().port}/v1/projects/overview`).then((x) => x.json());
  s.close();
  const p = res.projects.find((x) => x.id === 'core-dev');
  assert.equal(p.pending, true);
  assert.equal(p.address, null);
  assert.equal(p.website, null); // nur https-Links
  const signedList = await call('GET', '/v1/projects');
  assert.ok(!signedList.body.projects.some((x) => x.id === 'core-dev'));
});

test('Statische Dateien: Startseite und Weltkarte, sonst nichts aus dem Ordner', async () => {
  const page = await fetch(base + '/');
  assert.equal(page.status, 200);
  assert.match(page.headers.get('content-type'), /text\/html/);
  assert.match(await page.text(), /src="\/worldmap\.js"/);
  assert.match((await (await fetch(base + '/health')).json()).page, /^[0-9a-f]{12}$/); // Fassung der Seite, damit offene Seiten eine neue erkennen
  const map = await fetch(base + '/worldmap.js');
  assert.equal(map.status, 200);
  assert.match(map.headers.get('content-type'), /text\/javascript/);
  const js = await map.text();
  assert.match(js, /window\.WORLDMAP = /);
  assert.match(js, /\["DE","M/);
  assert.match(js, /window\.drawWorldMap = /);
  assert.equal((await fetch(base + '/../src/app.js')).status, 404);
  assert.equal((await fetch(base + '/README.md')).status, 404);
  // Logo auf der Seite und im Browser-Tab
  for (const [path, type] of [['/logo.svg', 'image/svg+xml'], ['/favicon.ico', 'image/x-icon'], ['/apple-touch-icon.png', 'image/png']]) {
    const icon = await fetch(base + path);
    assert.equal(icon.status, 200);
    assert.equal(icon.headers.get('content-type'), type);
  }
  // Anleitung: Skript und Bilder je Sprache, sonst nichts aus dem Ordner
  const guide = await fetch(base + '/guide.js');
  assert.equal(guide.status, 200);
  assert.match(await guide.text(), /window\.renderGuide = /);
  for (const lang of ['de', 'en']) {
    const img = await fetch(`${base}/guide/${lang}/3-who.png`);
    assert.equal(img.status, 200);
    assert.equal(img.headers.get('content-type'), 'image/png');
    assert.match(img.headers.get('cache-control'), /max-age/);
    const gif = await fetch(`${base}/guide/${lang}/setup.gif`);
    assert.equal(gif.status, 200);
    assert.equal(gif.headers.get('content-type'), 'image/gif');
  }
  assert.equal((await fetch(base + '/guide/')).status, 404);
  assert.equal((await fetch(base + '/guide/fr/3-who.png')).status, 404);
  assert.equal((await fetch(base + '/guide/de/../../src/app.js')).status, 404);
});

test('qli-Versionen: vergleichen, Release-Notes lesen, Pflicht erkennen, Prüftakt', () => {
  assert.equal(compareVersions('3.14.1.0', '3.14.1'), 0);
  assert.ok(compareVersions('v3.15.0.0', '3.14.1.0') > 0);
  assert.ok(compareVersions('3.9.2', '3.10.0') < 0);
  const md = '# Version 3.14.1\n- Fixed: race\n\n# Version 3.14.0\n**MANDATORY UPDATE FOR QUBIC EP240 - 2026-11-18**\n- Updated: algo\n';
  assert.match(notesFor(md, '3.14.0.0'), /MANDATORY/);
  assert.equal(notesFor(md, '3.13.0.0'), '');
  assert.equal(isMandatory('Version 3.14.0.0', notesFor(md, '3.14.0.0')), true);
  assert.equal(isMandatory('Version 3.14.1.0', notesFor(md, '3.14.1.0')), false);
  // Mittwoch 18.11.2026: ab 08:00 UTC alle 10 Minuten, 11:50–13:00 alle 2 Minuten, sonst stündlich
  assert.equal(checkIntervalSeconds(new Date('2026-11-18T07:59:00Z')), 3600);
  assert.equal(checkIntervalSeconds(new Date('2026-11-18T10:08:00Z')), 600);
  assert.equal(checkIntervalSeconds(new Date('2026-11-18T11:49:00Z')), 600);
  assert.equal(checkIntervalSeconds(new Date('2026-11-18T11:50:00Z')), 120);
  assert.equal(checkIntervalSeconds(new Date('2026-11-18T12:59:00Z')), 120);
  assert.equal(checkIntervalSeconds(new Date('2026-11-18T13:00:00Z')), 600);
  assert.equal(checkIntervalSeconds(new Date('2026-11-19T10:00:00Z')), 3600);
});

test('Miner-Status: neue Version bei GitHub wird erkannt, aber nicht freigegeben', async () => {
  const fakeFetch = async (url) => {
    if (url.includes('Releasenotes')) return new Response('# Version 3.15.0\nMANDATORY UPDATE FOR QUBIC EP245\n- Updated: algo\n');
    return new Response(JSON.stringify({ tag_name: 'v3.15.0.0', published_at: '2026-12-23T10:00:00Z', html_url: 'https://github.com/qubic-li/client/releases/tag/v3.15.0.0', body: 'Version 3.15.0.0' }));
  };
  const first = await pollMinerRelease(db, fakeFetch);
  assert.equal(first.release.version, '3.15.0.0');
  assert.equal(first.release.mandatory, true);
  assert.equal((await pollMinerRelease(db, fakeFetch)).isNew, false);

  // Ohne Miner-Verzeichnis: nichts freigegeben, also auch kein "Update ausstehend"
  const r = await call('GET', '/v1/miner/status');
  assert.equal(r.body.approved, null);
  assert.equal(r.body.latest.version, '3.15.0.0');
  assert.equal(r.body.updatePending, false);

  // Mit freigegebener älterer Version: Update ausstehend
  const payload = JSON.stringify({ version: '3.14.1.0', files: { 'linux-x64': { url: 'https://example.org/q.tar.gz', sha256: 'a'.repeat(64) } } });
  const f = join(mkdtempSync(join(tmpdir(), 'ah-')), 'miner.json');
  writeFileSync(f, JSON.stringify({ payload, signature: sign(null, Buffer.from(payload), projectKey.privateKey).toString('base64') }));
  const miner = loadMinerManifest(f, projectKey.publicKey.export({ format: 'jwk' }).x);
  const srv = createServer(createApp({ db, cfg, pool: demoAdapter(), getProjects: getLoaded, getMiner: () => miner }));
  await new Promise((res) => srv.listen(0, res));
  try {
    const s = await (await fetch(`http://127.0.0.1:${srv.address().port}/v1/miner/status`)).json();
    assert.deepEqual(s.approved, { version: '3.14.1.0', mandatory: false, auto: false });
    assert.equal(s.updatePending, true);
    assert.equal(s.latest.mandatory, true);
  } finally { srv.close(); }
});

// GitHub-Antwort eines qli-Releases mit Prüfsummen (wie die echte API sie liefert)
const ghRelease = (tag, over = {}) => ({
  tag_name: tag, published_at: '2026-12-30T12:01:00Z', html_url: `https://github.com/qubic-li/client/releases/tag/${tag}`, body: '',
  assets: [
    { name: `qli-Client-${tag.slice(1)}-Windows-x64.zip`, browser_download_url: `https://github.com/qubic-li/client/releases/download/${tag}/qli-Client-${tag.slice(1)}-Windows-x64.zip`, digest: `sha256:${'b'.repeat(64)}` },
    { name: `qli-Client-${tag.slice(1)}-Linux-x64.tar.gz`, browser_download_url: `https://github.com/qubic-li/client/releases/download/${tag}/qli-Client-${tag.slice(1)}-Linux-x64.tar.gz`, digest: `sha256:${'c'.repeat(64)}` },
  ],
  ...over,
});

test('qli-Dateien von GitHub: nur aus qubic-li/client, nur mit Prüfsumme', () => {
  const files = releaseFiles(ghRelease('v3.16.0.0'), '3.16.0.0');
  assert.equal(files['linux-x64'].sha256, 'c'.repeat(64));
  assert.match(files['windows-x64'].url, /^https:\/\/github\.com\/qubic-li\/client\/releases\/download\/v3\.16\.0\.0\//);
  const changed = (i, k, v) => { const rel = ghRelease('v3.16.0.0'); rel.assets[i] = { ...rel.assets[i], [k]: v }; return rel; };
  // fehlende Prüfsumme, fremdes Repository, Pfad-Tricks, andere Version im Pfad: nichts automatisch
  assert.equal(releaseFiles(changed(0, 'digest', null), '3.16.0.0'), null);
  assert.equal(releaseFiles(changed(1, 'browser_download_url', 'https://github.com/evil/client/releases/download/v3.16.0.0/x.tar.gz'), '3.16.0.0'), null);
  assert.equal(releaseFiles(changed(1, 'browser_download_url', 'https://github.com/qubic-li/client/releases/download/v3.16.0.0/../../../../evil/x.tar.gz'), '3.16.0.0'), null);
  assert.equal(releaseFiles(changed(1, 'browser_download_url', 'https://github.com/qubic-li/client/releases/download/v3.15.0.0/x-Linux-x64.tar.gz'), '3.16.0.0'), null);
  assert.equal(releaseFiles(ghRelease('v3.16.0.0', { assets: ghRelease('v3.16.0.0').assets.slice(0, 1) }), '3.16.0.0'), null);
  // nur neuer als die signierte und nur, wenn eingeschaltet
  const rel = { version: '3.16.0.0', mandatory: true, files };
  assert.equal(autoManifest(rel, '3.16.0.0'), null);
  assert.equal(autoManifest(rel, '3.17.0.0'), null);
  assert.equal(autoManifest(rel, '3.15.0.0', false), null);
  assert.deepEqual(autoManifest(rel, '3.15.0.0'), { version: '3.16.0.0', mandatory: true, files });
  assert.equal(autoManifest({ ...rel, files: null }, '3.15.0.0'), null);
});

test('Miner-Verzeichnis: neue Version von GitHub wird ohne Freigabe automatisch angeboten', async () => {
  const fakeFetch = async (url) => (url.includes('Releasenotes') ? new Response('') : new Response(JSON.stringify(ghRelease('v3.16.0.0'))));
  await pollMinerRelease(db, fakeFetch);
  const payload = JSON.stringify({ version: '3.15.0.0', files: { 'linux-x64': { url: 'https://example.org/q.tar.gz', sha256: 'a'.repeat(64) } } });
  const f = join(mkdtempSync(join(tmpdir(), 'ah-')), 'miner.json');
  writeFileSync(f, JSON.stringify({ payload, signature: sign(null, Buffer.from(payload), projectKey.privateKey).toString('base64') }));
  const miner = loadMinerManifest(f, projectKey.publicKey.export({ format: 'jwk' }).x);
  for (const minerAuto of [true, false]) {
    const srv = createServer(createApp({ db, cfg: { ...cfg, minerAuto }, pool: demoAdapter(), getProjects: getLoaded, getMiner: () => miner }));
    await new Promise((res) => srv.listen(0, res));
    try {
      const url = `http://127.0.0.1:${srv.address().port}`;
      const m = await (await fetch(`${url}/v1/miner`)).json();
      assert.equal(m.payload, payload); // das signierte Verzeichnis bleibt immer dabei
      const s = await (await fetch(`${url}/v1/miner/status`)).json();
      assert.equal(s.latest.files, undefined);
      if (minerAuto) {
        assert.equal(m.latest.version, '3.16.0.0');
        assert.equal(m.latest.files['windows-x64'].sha256, 'b'.repeat(64));
        assert.deepEqual(s.approved, { version: '3.16.0.0', mandatory: false, auto: true });
        assert.equal(s.updatePending, false);
      } else {
        assert.equal(m.latest, undefined);
        assert.equal(s.approved.version, '3.15.0.0');
        assert.equal(s.updatePending, true);
      }
    } finally { srv.close(); }
  }
});

test('Miner-Verzeichnis: "mandatory" muss wahr oder falsch sein', () => {
  const dir = mkdtempSync(join(tmpdir(), 'ah-'));
  const pub = projectKey.publicKey.export({ format: 'jwk' }).x;
  const write = (name, obj) => {
    const payload = JSON.stringify(obj);
    writeFileSync(join(dir, name), JSON.stringify({ payload, signature: sign(null, Buffer.from(payload), projectKey.privateKey).toString('base64') }));
    return loadMinerManifest(join(dir, name), pub);
  };
  const files = { 'linux-x64': { url: 'https://example.org/q.tar.gz', sha256: 'a'.repeat(64) } };
  assert.equal(write('a.json', { version: '3.15.0.0', mandatory: true, files }).ok, true);
  assert.equal(write('b.json', { version: '3.15.0.0', mandatory: 'ja', files }).ok, false);
});

test('Weltkarte zählt bestätigte Arbeit der letzten 24 Stunden, auch über den Epochenwechsel', () => {
  const own = openDb(':memory:');
  kvSet(own, 'network', { epoch: 201 });
  const t = Math.floor(Date.now() / 1000);
  const add = (id, country, epoch, updated, show = 1) => {
    own.prepare('INSERT INTO participants (key, owner_device, show_on_map, country, created_at) VALUES (?, ?, ?, ?, ?)').run(id, id, show, country, t);
    own.prepare(`INSERT INTO devices (device_id, public_key, alias, mode, address, participant, created_at)
      VALUES (?, 'x', ?, 'self', ?, ?, ?)`).run(id, `ah${id}`, ADDR_PROJECT, id, t);
    own.prepare('INSERT INTO work (epoch, alias, solutions, updated_at) VALUES (?, ?, 5, ?)').run(epoch, `ah${id}`, updated);
  };
  add('a', 'DE', 201, t - 3 * 3600);    // vor 3 Stunden: auf der Karte, aber nicht "gerade aktiv"
  add('b', 'DE', 200, t - 20 * 3600);   // vorige Epoche, vor 20 Stunden: noch auf der Karte
  add('c', 'AT', 201, t - 30 * 3600);   // vor 30 Stunden: nicht mehr
  add('d', 'US', 201, t, 0);            // ohne Zustimmung: nie auf der Karte, aber gerade aktiv
  const m = mapPoints(own, 15, 24);
  assert.deepEqual(m.countries.map((c) => ({ ...c })), [{ country: 'DE', count: 2 }]);
  assert.equal(m.activeParticipants, 1);
  assert.equal(m.mapHours, 24);
});

test('Begrenzung: hinter einem Reverse Proxy zählt die weitergereichte Adresse', async () => {
  const { clientIp, isPrivateAddress } = await import('../src/app.js');
  const req = (remoteAddress, xff) => ({ socket: { remoteAddress }, headers: xff ? { 'x-forwarded-for': xff } : {} });
  // Vom Proxy (privates Netz/Docker-Bridge): letzter Eintrag ist der, den der Proxy angehängt hat
  assert.equal(clientIp(req('172.17.0.1', '1.2.3.4, 5.6.7.8')), '5.6.7.8');
  assert.equal(clientIp(req('::ffff:127.0.0.1', '9.9.9.9')), '9.9.9.9');
  // Direkt aus dem Internet: Kopfzeile wird ignoriert, sonst könnte jeder sie fälschen
  assert.equal(clientIp(req('8.8.8.8', '1.1.1.1')), '8.8.8.8');
  // Ohne Kopfzeile und mit TRUST_PROXY=off: Adresse der Verbindung
  assert.equal(clientIp(req('192.168.1.5')), '192.168.1.5');
  assert.equal(clientIp(req('10.0.0.2', '1.1.1.1'), 'off'), '10.0.0.2');
  assert.equal(isPrivateAddress('172.32.0.1'), false);
  assert.equal(isPrivateAddress('fd12:3456::1'), true);
});

test('Einstellungen: öffentlicher Schlüssel aus Datei, wenn keine Umgebungsvariable gesetzt ist', async () => {
  const { loadConfig } = await import('../src/config.js');
  const dir = mkdtempSync(join(tmpdir(), 'ah-key-'));
  const file = join(dir, 'signing-pubkey.txt');
  writeFileSync(file, 'SCHLUESSEL\n');
  assert.equal(loadConfig({ PROJECTS_PUBLIC_KEY_FILE: file }).projectsPublicKey, 'SCHLUESSEL');
  assert.equal(loadConfig({ PROJECTS_PUBLIC_KEY_FILE: file, PROJECTS_PUBLIC_KEY: 'AUS_ENV' }).projectsPublicKey, 'AUS_ENV');
  assert.equal(loadConfig({ PROJECTS_PUBLIC_KEY_FILE: join(dir, 'fehlt.txt') }).projectsPublicKey, '');
  assert.equal(loadConfig({}).trustProxy, 'auto');
  assert.equal(loadConfig({ TRUST_PROXY: 'off' }).trustProxy, 'off');
});

test('Ohne Team und Land: Gruppe „Anonymous“, auf der Karte symbolisch Malediven, sofort nach der Anmeldung', async () => {
  const own = openDb(':memory:');
  kvSet(own, 'network', { epoch: 201 });
  const srv = createServer(createApp({ db: own, cfg, pool: qubicLiAdapter(), getProjects: getLoaded }));
  await new Promise((r) => srv.listen(0, '127.0.0.1', r));
  const old = base;
  base = `http://127.0.0.1:${srv.address().port}`;
  try {
    const join = async (letter) => {
      const d = newDevice();
      d.id = (await call('POST', '/v1/devices/register', { publicKey: d.x, mode: 'self', address: letter.repeat(60) })).body.deviceId;
      return d;
    };
    const state = async () => {
      const m = (await call('GET', '/v1/map')).body;
      const tm = (await call('GET', '/v1/teams')).body;
      return { devices: m.registeredDevices, map: m.anonymous, countries: m.registered, group: tm.anonymous.members, teams: tm.teams.map((x) => [x.name, x.members]) };
    };
    const a = await join('A');
    const b = await join('B');
    await join('A'); // zweites Gerät derselben Adresse: ein Gerät mehr, aber keine Person mehr
    assert.deepEqual(await state(), { devices: 3, map: { country: 'MV', count: 2 }, countries: [], group: 2, teams: [] });
    // Gerade verbunden: erst nach einer signierten Anfrage der App, und nicht mehr nach activeMinutes
    const connected = async () => (await call('GET', '/v1/map')).body.connectedDevices;
    assert.equal(await connected(), 0);
    await call('GET', '/v1/me', undefined, a);
    assert.equal(await connected(), 1);
    const seen = own.prepare('SELECT last_ts FROM devices WHERE device_id = ?').get(a.id).last_ts;
    own.prepare('UPDATE devices SET last_ts = last_ts - 1200 WHERE device_id = ?').run(a.id);
    assert.equal(await connected(), 0);
    own.prepare('UPDATE devices SET last_ts = ? WHERE device_id = ?').run(seen, a.id);
    // Team eingetragen: raus aus der Gruppe. Der Name „Anonymous“ legt kein eigenes Team an.
    await call('PUT', '/v1/me', { team: 'Team Germany' }, a);
    assert.equal((await call('PUT', '/v1/me', { team: 'anonymous' }, b)).body.team, null);
    assert.deepEqual(await state(), { devices: 3, map: { country: 'MV', count: 1 }, countries: [], group: 1, teams: [['Team Germany', 1]] });
    // Nur ein Land eingetragen: weiter in der Gruppe, aber nicht mehr bei den Malediven
    await call('PUT', '/v1/me', { showOnMap: true, country: 'AT' }, b);
    const s = await state();
    assert.equal(s.group, 1);
    assert.equal(s.map.count, 0);
    assert.deepEqual(s.countries, [{ country: 'AT', count: 1 }], 'Land sofort auf der Karte, ohne bestätigte Arbeit');
    assert.deepEqual((await call('GET', '/v1/map')).body.countries, [], 'für die App weiter nur bestätigte Arbeit');
    // Lösungen der Gruppe zählen nur die ohne Team
    const add = own.prepare('INSERT INTO work (epoch, alias, solutions, updated_at) SELECT 201, alias, ?, 1 FROM devices WHERE device_id = ?');
    add.run(5, a.id);
    add.run(3, b.id);
    assert.deepEqual(teams(own).anonymous, { name: 'Anonymous', members: 1, solutions: 3, its: null });
  } finally { base = old; srv.close(); own.close(); }
});

test('Leistung: Summe gesamt und je Team, nur signiert, nur gültige und frische Werte', async () => {
  const own = openDb(':memory:');
  kvSet(own, 'network', { epoch: 201 });
  const srv = createServer(createApp({ db: own, cfg, pool: qubicLiAdapter(), getProjects: getLoaded }));
  await new Promise((r) => srv.listen(0, '127.0.0.1', r));
  const old = base;
  base = `http://127.0.0.1:${srv.address().port}`;
  try {
    const join = async (letter, team) => {
      const d = newDevice();
      d.id = (await call('POST', '/v1/devices/register', { publicKey: d.x, mode: 'self', address: letter.repeat(60) })).body.deviceId;
      if (team) await call('PUT', '/v1/me', { team }, d);
      return d;
    };
    const a = await join('A', 'Team Germany');
    const a2 = await join('A'); // zweites Gerät derselben Person zählt zum selben Team
    const b = await join('B');
    const total = async () => (await call('GET', '/v1/map')).body.reportedRate;
    assert.deepEqual(await total(), { its: null, devices: 0 }, 'ohne Meldung kein erfundener Wert');
    assert.equal((await call('PUT', '/v1/me/rate', { its: 5 })).status, 401);
    for (const its of [-1, 1e9, '5', null]) assert.equal((await call('PUT', '/v1/me/rate', { its }, a)).status, 400, String(its));
    assert.equal((await call('PUT', '/v1/me/rate', { its: 1, computing: 'ja' }, a)).status, 400);
    await call('PUT', '/v1/me/rate', { its: 100.04 }, a);
    await call('PUT', '/v1/me/rate', { its: 20 }, a2);
    await call('PUT', '/v1/me/rate', { its: 7 }, b);
    assert.deepEqual(await total(), { its: 127, devices: 3 });
    // Auch mit nur einer rechnenden Person; ohne Meldung steht nichts da
    const rates = () => [teams(own).teams[0].its, teams(own).anonymous.its];
    assert.deepEqual(rates(), [120, 7]);
    const c = await join('C', 'Team Germany');
    await call('PUT', '/v1/me/rate', { its: 0 }, c);
    assert.deepEqual(rates(), [120, 7]);
    own.prepare('UPDATE devices SET rate_its = 3 WHERE device_id = ?').run(c.id);
    assert.deepEqual(rates(), [123, 7]);
    const e = await join('E');
    await call('PUT', '/v1/me/rate', { its: 1 }, e);
    assert.deepEqual(rates(), [123, 8]);
    own.prepare('UPDATE devices SET rate_its = 0 WHERE device_id IN (?, ?)').run(b.id, e.id);
    assert.deepEqual(rates(), [123, 0]);
    own.prepare('UPDATE devices SET rate_its = 7 WHERE device_id = ?').run(b.id);
    own.prepare('UPDATE devices SET rate_at = NULL, rate_its = NULL WHERE device_id = ?').run(e.id);
    // Verlauf: Mittelwerte je Stunde
    const t0 = Math.floor(Date.now() / 1000);
    assert.equal(recordHistory(own, t0), true);
    own.prepare('UPDATE devices SET rate_its = 0 WHERE device_id = ?').run(c.id);
    recordHistory(own, t0);
    const h = own.prepare('SELECT * FROM rate_history').all();
    assert.equal(h.length, 1);
    assert.equal(h[0].hour % 3600, 0);
    assert.deepEqual([h[0].samples, Math.round(h[0].its_sum), h[0].devices_sum], [2, 257, 8]);
    assert.equal(recordHistory(own, t0 + 86400), false, 'ohne frische Meldung kein Eintrag');
    // Meldung älter als 5 Minuten: Gerät ist aus und zählt nicht mehr
    own.prepare('UPDATE devices SET rate_at = rate_at - 400 WHERE device_id = ?').run(a.id);
    assert.deepEqual(await total(), { its: 27, devices: 3 });
  } finally { base = old; srv.close(); own.close(); }
});

test('Ab Werk kein Demo-Betrieb: Hinweis statt Zahlen, alte Demo-Arbeit wird gelöscht', async () => {
  assert.equal(loadConfig({}).poolAdapter, 'qubicli');
  const own = openDb(':memory:');
  own.prepare('INSERT INTO work (epoch, alias, solutions, updated_at) VALUES (1, ?, 5, 1)').run('x');
  assert.equal(dropDemoWork(own, demoAdapter()), 0, 'Demo-Betrieb behält seine Zahlen');
  assert.equal(dropDemoWork(own, { name: 'spaeter', demo: false }), 0, 'Ein Adapter mit echten Daten löscht nie');
  assert.equal(dropDemoWork(own, qubicLiAdapter()), 1);
  const srv = createServer(createApp({ db: own, cfg, pool: qubicLiAdapter(), getProjects: getLoaded }));
  await new Promise((r) => srv.listen(0, '127.0.0.1', r));
  try {
    for (const p of ['/health', '/v1/leaderboard', '/v1/teams', '/v1/map']) {
      const b = await (await fetch(`http://127.0.0.1:${srv.address().port}${p}`)).json();
      assert.equal(b.waiting, true, p);
      assert.equal(b.demo, false, p);
      // Die Webseite zeigt die Version des Servers aus /health
      if (p === '/health') assert.match(b.version, /^\d+\.\d+\.\d+$/);
    }
  } finally { srv.close(); own.close(); }
});
