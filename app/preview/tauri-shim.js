// Ersatz für window.__TAURI__ in der Browser-Vorschau (nur Entwicklung, nicht Teil der App).
// Echte Daten vom Server: Netzwerk, Kurs, Rangliste, Karte, Aufgabe, Projektliste.
// Nachgespielt: Einstellungen, Miner-Status, Profil, Auszahlungen, gemietete Server.
// Der Zustand liegt im localStorage des Browsers; „Vorschau zurücksetzen“ startet die Einrichtung neu.
(() => {
  const SERVER = window.AH_PREVIEW_SERVER || 'http://localhost:8080';
  const KEY = 'ah-preview-state';
  const NOT_HERE = 'In der Browser-Vorschau nicht verfügbar';
  const cores = navigator.hardwareConcurrency || 8;

  const defaults = () => ({
    settings: {
      onboarded: false, enabled: true, language: (navigator.language || 'de').toLowerCase().startsWith('de') ? 'de' : 'en', country: 'DE',
      server_url: SERVER, rpc_url: 'https://rpc.qubic.org', mode: 'self', address: null, project_id: null, alloc: [],
      dev_cores: Math.floor(cores / 2) >= 6 ? 1 : 0, dev_manual: false, dev_ask: Math.floor(cores / 2) < 6, gpu_target: null, threads: Math.max(1, Math.floor(cores / 2)), two_stage: false, threads_in_use: Math.min(2, cores),
      when: 'always', idle_minutes: 30, schedule_from: '22:00', schedule_to: '07:00',
      pause_on_battery: false, pause_on_load: false, load_threshold: 85, keep_awake: true, gpu: false, gpu_idle_only: true, gpu_pause_fullscreen: true, gpu_wait_minutes: 10, cpu_paused: false, gpu_paused: false, autostart: true,
    },
    device: null,
    profile: { name: null, team: null, showOnMap: false, country: null },
  });

  let db;
  try { db = { ...defaults(), ...JSON.parse(localStorage.getItem(KEY) || '{}') }; } catch { db = defaults(); }
  const save = () => localStorage.setItem(KEY, JSON.stringify(db));

  // ?schnellstart überspringt die Einrichtung (rechnet dann für das Entwickler-Projekt).
  // ?schnellstart=ich rechnet „für mich“ an eine erfundene Beispieladresse (für Bildschirmfotos ohne echte ID).
  const params = new URLSearchParams(location.search);
  const EXAMPLE_ADDRESS = 'EXAMPLE'.padEnd(60, 'A');
  if (params.has('schnellstart') && !db.settings.onboarded) {
    const self = params.get('schnellstart') === 'ich';
    Object.assign(db.settings, { onboarded: true, mode: self ? 'self' : 'project', address: self ? EXAMPLE_ADDRESS : null, project_id: self ? null : 'entwickler' });
    db.device = { deviceId: 'vorschau', alias: 'ah-vorschau', payoutAddress: self ? EXAMPLE_ADDRESS : '', isOwner: true };
    save();
  }
  // ?beispielrechner zeigt unter „Meine Rechner“ erfundene Rechner (IP-Adressen aus Dokumentationsbereichen)
  const sampleServers = params.has('beispielrechner') ? [
    { id: 'b1', name: 'vps-falkenstein', host: '203.0.113.10', port: 7451, kind: 'ssh', followPc: true, cores: 12, rate: 1580 },
    { id: 'b2', name: 'vps-helsinki', host: '203.0.113.24', port: 7451, kind: 'ssh', followPc: true, cores: 8, rate: 1040 },
    { id: 'b3', name: 'OFFICE-PC', host: '192.168.1.23', port: 7451, kind: 'lan', followPc: false, cores: 6, rate: 760 },
  ] : [];

  const hardware = {
    os: navigator.userAgentData?.platform || (navigator.userAgent.includes('Windows') ? 'Windows' : 'Linux'),
    arch: 'x86_64', cores, ram_gb: navigator.deviceMemory || 16, avx2: true, avx512: false, supported: true, problem: null, hint: null,
    gpus: [{ name: 'NVIDIA GeForce RTX 4060 Ti', vendor: 'nvidia' }],
  };

  const now = () => Math.floor(Date.now() / 1000);
  const started = Date.now();
  let lastEpoch = null; // Epoche laut Server, für den nachgespielten Zähler
  const DAY = 86400;
  // Beispiel-Auszahlungen (Mengen in QUBIC, Kurse grob wie im Dezember 2026)
  const payouts = [
    { at: now() - 2 * DAY, amount: 1850000, tick: 94000000, usd_per_qubic: 2.55e-7, eur_per_qubic: 2.38e-7, price_source: 'Vorschau', price_missing: false },
    { at: now() - 9 * DAY, amount: 2100000, tick: 93500000, usd_per_qubic: 2.61e-7, eur_per_qubic: 2.44e-7, price_source: 'Vorschau', price_missing: false },
    { at: now() - 16 * DAY, amount: 1720000, tick: 93000000, usd_per_qubic: null, eur_per_qubic: null, price_source: null, price_missing: true },
  ];
  // Ältere Beispiel-Auszahlungen, etwa wöchentlich über gut ein Jahr, damit die Aufschlüsselung nach Jahr und Monat etwas zeigt
  for (let w = 3; w < 70; w += 1) {
    if (w % 9 === 4) continue; // ab und zu eine Woche ohne Auszahlung
    const eur = 1.6e-7 + 0.9e-7 * Math.abs(Math.sin(w / 7));
    payouts.push({ at: now() - (w * 7 + 2) * DAY, amount: 1400000 + ((w * 37) % 11) * 90000, tick: 93000000 - w * 500000, usd_per_qubic: eur * 1.07, eur_per_qubic: eur, price_source: 'Vorschau', price_missing: false });
  }
  const yearEur = payouts.reduce((sum, p) => sum + (p.eur_per_qubic ? p.amount * p.eur_per_qubic : 0), 0);

  function status() {
    const s = db.settings;
    if (!s.onboarded) return { running: false, threads: 0, reason: 'status.setup', rate: null, miner_version: null, error: null, idle_seconds: null, on_battery: false, other_load: 5, target: null };
    if (!s.enabled) return { running: false, threads: 0, reason: 'status.paused_user', rate: null, miner_version: '3.14.1.0', error: null, idle_seconds: 600, on_battery: false, other_load: 5, target: null };
    const threads = s.cpu_paused ? 0 : s.threads;
    const gpuOn = !!s.gpu && !s.gpu_paused;
    const cpuRate = threads * (110 + Math.random() * 20);
    const gpuRate = gpuOn ? 900 + Math.random() * 80 : null;
    // Lösungszähler wie beim qli-Client: steigt in der Vorschau etwa jede halbe Minute
    const found = Math.floor((Date.now() - started) / 30_000) + 1;
    return {
      sols: [found, found, 0],
      // Wie die App: Lösungen dieser Epoche, in der Vorschau 9 Stunden Rechenzeit vorweg
      epoch_tally: { epoch: lastEpoch, solutions: lastEpoch == null ? 0 : 14 + found, rejected: 0, seconds: 9 * 3600 + Math.floor((Date.now() - started) / 1000) },
      running: threads > 0 || gpuOn, threads, gpu: gpuOn, reason: s.cpu_paused ? 'status.paused_cpu' : 'status.running',
      gpu_reason: s.gpu ? (s.gpu_paused ? 'status.paused_gpu' : 'status.running') : null,
      rate: threads || gpuOn ? (threads ? cpuRate : 0) + (gpuRate || 0) : null, cpu_rate: threads ? cpuRate : null, gpu_rate: gpuRate, miner_version: '3.14.1.0', error: null,
      miner_target: '3.14.1.0', miner_mandatory: false, miner_updated: { from: '3.14.0.0', to: '3.14.1.0', at: Math.floor(started / 1000) },
      // Heute 4 Std gelaufen, davon 3 Std 10 Min gerechnet
      today: { date: new Date().toLocaleDateString('sv-SE'), running_seconds: 14_400 + Math.floor((Date.now() - started) / 1000), working_seconds: 11_400 + Math.floor((Date.now() - started) / 1000) },
      // Beispielwerte: im Leerlauf 18 W, je rechnendem Kern gut 6 W; Grafikkarte etwa 150 W
      cpu_watts: 18 + threads * 6 + Math.random() * 4, gpu_watts: gpuOn ? 148 + Math.random() * 10 : null,
      waiting_seconds: null,
      idle_seconds: 600, on_battery: false, other_load: 5,
      target: primary(s),
      parts: s.cpu_paused ? (gpuOn ? [gpuPart(s)] : []) : [...allocate(s, threads).map(([target, n], i) => ({ target, gpu: false, threads: n, rate: i % 2 ? 0 : n * (110 + Math.random() * 20), state: i % 2 ? 'waiting' : 'working', waiting_seconds: i % 2 ? 240 : null })), ...(gpuOn ? [gpuPart(s)] : [])],
    };
  }

  // Wie `split.rs`: Entwickler zuerst, dann weitere Empfänger, Rest an den gewählten Empfänger
  const primary = (s) => (s.mode === 'self' ? 'self' : s.project_id);
  function allocate(s, threads) {
    const dev = Math.min(s.dev_cores || 0, threads);
    let free = threads - dev;
    const extra = [];
    for (const a of s.alloc || []) { const c = Math.min(a.cores, free); free -= c; if (c > 0) extra.push([a.target, c]); }
    return [...(free > 0 ? [[primary(s), free]] : []), ...extra, ...(dev > 0 ? [['developer', dev]] : [])];
  }
  const gpuPart = (s) => ({ target: s.gpu_target || primary(s), gpu: true, threads: 0, rate: 900 + Math.random() * 80, state: 'working' });
  // Regel für den Entwickler-Kern wie `Settings::dev_rule`
  function devRule(s) {
    if (!s.dev_manual && s.threads < 6) { s.dev_cores = 0; s.dev_ask = true; }
    if (s.dev_manual) s.dev_ask = false;
    s.dev_cores = Math.min(s.dev_cores || 0, s.threads);
  }

  const snapshot = () => ({
    settings: db.settings, device: db.device, status: status(), hardware, signingKey: true, version: '0.0.1-vorschau',
    payouts: { count: payouts.length, yearEur, year: new Date().getFullYear() },
    devQuestion: !db.settings.dev_manual && db.settings.dev_ask && !db.settings.dev_cores && db.settings.threads >= 6,
  });

  async function serverJson(path) {
    let r;
    try { r = await fetch(SERVER + path); } catch { throw new Error(`Server nicht erreichbar (${SERVER})`); }
    if (!r.ok) throw new Error(`Server antwortet mit ${r.status}`);
    const j = await r.json();
    if ((path === '/v1/network' || path === '/v1/task') && Number.isFinite(j.epoch)) lastEpoch = j.epoch;
    return j;
  }

  const ALLOWED = ['/v1/network', '/v1/price', '/v1/leaderboard', '/v1/leaderboard?by=team', '/v1/teams', '/v1/map', '/v1/task', '/v1/miner/status', '/health'];

  const commands = {
    get_state: () => snapshot(),
    save_settings: ({ settings }) => { db.settings = { ...db.settings, ...settings }; devRule(db.settings); save(); return db.settings; },
    set_enabled: ({ enabled }) => { db.settings.enabled = enabled; if (enabled) { db.settings.cpu_paused = false; db.settings.gpu_paused = false; } save(); emit('status', status()); return enabled; },
    set_paused: ({ part, paused }) => {
      const s = db.settings;
      s[part === 'gpu' ? 'gpu_paused' : 'cpu_paused'] = paused;
      if (!paused && !s.enabled) { s.enabled = true; s[part === 'gpu' ? 'cpu_paused' : 'gpu_paused'] = true; }
      save(); emit('status', status()); return { ...s };
    },
    setup: ({ mode, address, projectId, supportDev }) => {
      if (mode === 'self' && !/^[A-Z]{60}$/.test(address || '')) throw new Error('Keine gültige Qubic-Adresse (60 Großbuchstaben A–Z)');
      Object.assign(db.settings, { onboarded: true, mode, address: mode === 'self' ? address : null, project_id: mode === 'project' ? projectId : null, alloc: [], gpu_target: null });
      if (supportDev === false) Object.assign(db.settings, { dev_cores: 0, dev_manual: true, dev_ask: false });
      else Object.assign(db.settings, { dev_manual: false, dev_ask: db.settings.threads < 6, dev_cores: db.settings.threads >= 6 ? 1 : 0 });
      db.device = { deviceId: 'vorschau', alias: 'ah-vorschau', payoutAddress: address || '', isOwner: true };
      save();
      return { ok: true };
    },
    // Signatur wird in der Vorschau nicht geprüft (das macht die echte App)
    projects: async () => {
      const v = await serverJson('/v1/projects');
      if (v.unavailable) throw new Error(v.unavailable);
      return JSON.parse(v.payload);
    },
    server_get: async ({ path }) => {
      if (!ALLOWED.includes(path)) throw new Error('Pfad nicht erlaubt');
      return serverJson(path);
    },
    profile: () => ({ deviceId: 'vorschau', alias: 'ah-vorschau', mode: db.settings.mode, payoutAddress: db.settings.address, projectId: db.settings.project_id, isOwner: true, ...db.profile }),
    update_profile: ({ body }) => { db.profile = { ...db.profile, ...body }; save(); return commands.profile(); },
    transfer_code: () => ({ code: 'VORS-CHAU', expiresAt: now() + 900 }),
    claim: () => { throw new Error(NOT_HERE); },
    payout_list: () => payouts,
    app_info: () => ({ version: '0.0.1', projectUrl: 'https://github.com/AndyQus/qubic-at-home' }),
    // Vorschau: keine neuere Version (für den Hinweis newer: true setzen)
    app_update: () => ({ current: '0.0.1', latest: '0.0.1', newer: false }),
    open_release_page: () => { window.open('https://github.com/AndyQus/qubic-at-home/releases/latest', '_blank', 'noopener'); },
    open_project_page: () => { window.open('https://github.com/AndyQus/qubic-at-home', '_blank', 'noopener'); },
    open_qubic_li_page: () => { window.open('https://platform.qubic.li', '_blank', 'noopener'); },
    open_qubic_li_earnings: () => { window.open('https://platform.qubic.li/earnings', '_blank', 'noopener'); },
    open_credit_page: () => { window.open('https://github.com/computor-tools/ann-visualizer', '_blank', 'noopener'); },
    open_server_page: ({ tab }) => { window.open(`${SERVER}/${tab ? '#' + tab : ''}`, '_blank', 'noopener'); },
    export_csv: () => {
      const rows = [['Datum', 'Menge (QUBIC)', 'EUR je QUBIC', 'USD je QUBIC'], ...payouts.map((p) => [new Date(p.at * 1000).toISOString(), p.amount, p.eur_per_qubic ?? '', p.usd_per_qubic ?? ''])];
      const a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([rows.map((r) => r.join(';')).join('\n')], { type: 'text/csv' }));
      a.download = 'auszahlungen-vorschau.csv';
      a.click();
      return 'Download im Browser (Vorschau)';
    },
    // Zeilen im Stil des qli-Clients (Beispiel), damit die Startseite etwas zu zeigen hat
    miner_check_now: () => null,
    // Token für qubic.li: nur der Zustand, nie das Token selbst (wie in der App)
    qli_token_status: () => (db.tokenExp ? { set: true, expires: db.tokenExp, error: null } : { set: false }),
    qli_token_set: ({ token }) => {
      if (!token) { delete db.tokenExp; save(); return { set: false }; }
      let c; try { c = JSON.parse(atob(token.trim().split('.')[1].replace(/-/g, '+').replace(/_/g, '/'))); } catch { throw 'token_format'; }
      if (c.iss !== 'https://qubic.li/') throw 'token_issuer';
      if (!(c.exp > Date.now() / 1000)) throw 'token_expired';
      db.tokenExp = c.exp; save(); return { set: true, expires: c.exp, error: null };
    },
    miner_log: () => {
      if (!db.settings.onboarded || !db.settings.enabled) return [];
      const r = Math.round(status().rate || 0);
      const ts = () => new Date().toISOString().replace('T', ' ').slice(0, 19);
      return [
        `${ts()}  INFO  Version 3.14.1.0 (Vorschau)`,
        `${ts()}  INFO  Trainer: cpu trainer is running with ${db.settings.threads} threads`,
        `${ts()}  INFO  E:244 | SOLS: 3/3 (R:0) | ${r + 37} it/s | ${r} avg it/s`,
        `${ts()}  INFO  E:244 | SOLS: 4/4 (R:0) | ${r - 21} it/s | ${r} avg it/s`,
      ];
    },
    // Laufendes Protokoll: etwa eine Zeile pro Sekunde, mit fortlaufender Nummer wie die echte App
    miner_feed: ({ since }) => {
      if (!db.settings.onboarded || !db.settings.enabled) return { seq: feedSeq, lines: [] };
      const target = Math.floor((Date.now() - started) / 1000) + 12;
      const lines = [];
      while (feedSeq < target) {
        feedSeq++;
        const st = status(); const r = Math.round(st.rate || 0);
        const ts = new Date().toISOString().replace('T', ' ').slice(0, 19);
        lines.push(feedSeq % 17 === 0 ? `${ts} [Qubic@home] Beispielmeldung der App`
          : `${ts}  INFO  E:244 | SOLS: ${st.sols[0]}/${st.sols[1]} (R:0) | ${r + Math.round(Math.random() * 60 - 30)} it/s | ${r} avg it/s`);
      }
      return { seq: feedSeq, lines: lines.slice(-(feedSeq - since)) };
    },
    open_console: () => { throw new Error(NOT_HERE); },
    servers_list: () => sampleServers.map(({ cores: _c, rate: _r, ...s }) => s),
    server_status: ({ id }) => {
      const s = sampleServers.find((x) => x.id === id);
      if (!s) throw new Error('unreachable');
      const rate = s.rate + Math.random() * 40;
      return {
        status: { running: true, threads: s.cores, reason: 'status.running', rate, cpu_rate: rate, miner_version: '3.14.1.0', miner_target: '3.14.1.0', error: null },
        settings: { ...db.settings, enabled: true, threads: s.cores },
        differs: [],
      };
    },
    ssh_host_key: () => { throw new Error(NOT_HERE); },
    server_add: () => { throw new Error(NOT_HERE); },
    server_setup_like_pc: () => { throw new Error(NOT_HERE); },
    servers_sync: () => ({ ok: 0, fail: 0, errors: {} }),
    server_setup: () => { throw new Error(NOT_HERE); },
    server_enabled: () => { throw new Error(NOT_HERE); },
    server_settings: () => { throw new Error(NOT_HERE); },
    server_log: () => { throw new Error(NOT_HERE); },
    server_miner_check: () => { throw new Error(NOT_HERE); },
    server_rename: () => [],
    server_follow_pc: () => [],
    server_remove: () => ({ ok: true }),
    // PC im eigenen Netzwerk koppeln: Die Vorschau kann nichts verbinden, zeigt aber die Fehlermeldung
    lan_add: () => { throw new Error('unreachable'); },
    // Dieser PC: von einem anderen PC steuern lassen (nur Anzeige)
    host_status: () => ({ ...host }),
    host_set_enabled: ({ enabled }) => { host.enabled = enabled; host.running = enabled; return { ...host }; },
    host_pair_start: () => { host.enabled = true; host.running = true; host.pairingLeft = 600; return { ...host, code: 'K7QM-4XPA-9TBR' }; },
    host_pair_stop: () => { host.pairingLeft = null; return { ...host }; },
    host_remove_owner: ({ key }) => { host.owners = host.owners.filter((o) => o.key !== key); return { ...host }; },
  };
  const host = {
    enabled: false, running: false, port: 7451, error: null, pairingLeft: null, name: 'MAIN-PC', address: '192.168.1.23',
    owners: [{ key: 'A'.repeat(43), name: 'HOME-PC', added: 1766300000 }],
  };

  let feedSeq = 0;
  const listeners = {};
  function emit(event, payload) { for (const fn of listeners[event] || []) fn({ event, payload }); }

  async function invoke(cmd, args = {}) {
    const fn = commands[cmd];
    if (!fn) throw `Vorschau: Befehl "${cmd}" fehlt im Shim`;
    try { return await fn(args); } catch (e) { throw e?.message ?? String(e); } // Tauri liefert Fehler als Text
  }
  async function listen(event, fn) {
    (listeners[event] ||= []).push(fn);
    return () => { listeners[event] = listeners[event].filter((f) => f !== fn); };
  }

  // Miner-Status alle 5 Sekunden wie die echte App melden
  setInterval(() => emit('status', status()), 5000);

  window.__TAURI__ = { core: { invoke }, event: { listen } };

  // Hinweisleiste, damit die Vorschau nie mit der echten App verwechselt wird
  document.addEventListener('DOMContentLoaded', () => {
    const bar = document.createElement('div');
    bar.style.cssText = 'position:fixed;left:0;right:0;bottom:0;z-index:9999;display:flex;gap:12px;align-items:center;justify-content:center;padding:6px 10px;background:#3A2A0B;color:#F5B544;font:12px system-ui,sans-serif;border-top:1px solid #5A4520';
    const en = db.settings.language === 'en';
    bar.textContent = en ? 'Browser preview: server data is real, miner and payouts are sample data.' : 'Browser-Vorschau: Server-Daten echt, Miner und Auszahlungen sind Beispieldaten.';
    const reset = document.createElement('button');
    reset.textContent = en ? 'Reset preview' : 'Vorschau zurücksetzen';
    reset.style.cssText = 'background:none;border:1px solid #5A4520;color:#F5B544;border-radius:6px;padding:2px 8px;cursor:pointer;font:inherit';
    reset.onclick = () => { localStorage.removeItem(KEY); location.reload(); };
    bar.appendChild(reset);
    document.body.appendChild(bar);
    // Für Bildschirmfotos ohne Maus: ?klick=a,b,c klickt nacheinander auf diese Element-IDs bzw. CSS-Selektoren
    const clicks = (new URLSearchParams(location.search).get('klick') || '').split(',').filter(Boolean);
    clicks.forEach((sel, i) => setTimeout(() => {
      const el = document.getElementById(sel) || document.querySelector(sel);
      if (el) el.click();
    }, 1500 + i * 700));
  });
})();
