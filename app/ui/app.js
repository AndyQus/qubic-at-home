// Oberfläche von Qubic@home. Spricht nur über die Befehle der App (invoke) mit dem Rest.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

let state = null;
let lang = 'de';
const $ = (id) => document.getElementById(id);
const t = (k) => (window.I18N[lang] && window.I18N[lang][k]) || window.I18N.de[k] || k;

let appVersion = '';
function applyI18n() {
  document.documentElement.lang = lang;
  document.querySelectorAll('[data-i18n]').forEach((el) => { el.textContent = t(el.dataset.i18n); });
  // Tooltips aus i18n: data-i18n-tip="key" → data-tip und aria-label
  document.querySelectorAll('[data-i18n-tip]').forEach((el) => {
    const tip = t(el.dataset.i18nTip);
    el.dataset.tip = tip;
    el.setAttribute('aria-label', tip);
  });
  document.querySelectorAll('[data-i18n-placeholder]').forEach((el) => { el.placeholder = t(el.dataset.i18nPlaceholder); });
  document.querySelectorAll('[data-i18n-title]').forEach((el) => { el.title = t(el.dataset.i18nTitle); });
  document.querySelectorAll('[data-i18n-aria]').forEach((el) => { el.setAttribute('aria-label', t(el.dataset.i18nAria)); });
  document.querySelectorAll('.langswitch [data-lang]').forEach((b) => { b.setAttribute('aria-pressed', String(b.dataset.lang === lang)); });
  // Version mit Hinweis „Beta“ (gelbes Abzeichen, Erklärung beim Darüberfahren)
  const nv = $('nav-version'); nv.replaceChildren();
  if (appVersion) {
    const beta = document.createElement('span'); beta.className = 'badge beta'; beta.textContent = t('beta.badge'); beta.title = t('beta.tip');
    nv.append(`${t('set.version')} ${appVersion} `, beta);
  }
  renderAppUpdate();
}

// ---------- Neue Version der App (Hinweis, nichts wird automatisch installiert) ----------
// Ergebnis von `app_update`: { current, latest, newer }; null = noch nicht geprüft oder GitHub nicht erreichbar
let appUpdate = null;
async function checkAppUpdate() {
  try { appUpdate = await invoke('app_update'); } catch { appUpdate = null; }
  renderAppUpdate();
}
function renderAppUpdate() {
  const newer = !!appUpdate?.newer;
  $('nav-update').hidden = !newer;
  $('start-update').hidden = !newer;
  if (newer) $('start-update').textContent = `${t('update.available').replace('{v}', appUpdate.latest)} ›`;
  if (newer) $('nav-update').textContent = `${t('update.available').replace('{v}', appUpdate.latest)} ↗`;
  $('app-latest').textContent = appUpdate ? `${appUpdate.latest}${newer ? '' : ` · ${t('update.current')}`}` : '–';
  $('app-latest').className = newer ? 'small warntext' : 'small';
  $('app-download').hidden = !newer;
}
const openRelease = async () => { try { await invoke('open_release_page'); } catch (e) { alert(e); } };
$('nav-update').addEventListener('click', openRelease);
$('app-download').addEventListener('click', openRelease);
// Hinweis auf der Startseite: öffnet Einstellungen › Info (dort Version und „Herunterladen“)
$('start-update').addEventListener('click', () => { show('settings'); showSettingsTab('info'); });
// „Jetzt prüfen“ unter Einstellungen › Info: fragt sofort nach, statt auf die nächste Prüfung zu warten
$('app-update-check').addEventListener('click', async () => {
  const btn = $('app-update-check'); btn.disabled = true;
  $('app-update-msg').textContent = t('update.checking');
  await checkAppUpdate();
  $('app-update-msg').textContent = !appUpdate ? t('update.unreachable') : appUpdate.newer ? '' : t('update.none');
  btn.disabled = false;
});

// ⓘ innerhalb einer Beschriftung (label) soll nur die Erklärung zeigen, nicht den Haken umschalten
document.addEventListener('click', (e) => { if (e.target.closest?.('label .info')) e.preventDefault(); });
// ---------- Tooltip (ein Element für alle [data-tip]) ----------
// Bleibt innerhalb des Inhaltsbereichs (in Dialogen: des Fensters) und liegt über allem. Steht unter dem ⓘ, bei
// Diagrammspalten (.pcol) darüber; reicht der Platz dort nicht, auf der anderen Seite.
const tipBox = document.createElement('div'); tipBox.id = 'tooltip'; tipBox.hidden = true; tipBox.setAttribute('aria-hidden', 'true'); // Vorlesen übernimmt aria-label
document.body.append(tipBox);
let tipFor = null;
let tipTimer = null;
function placeTip() {
  const text = tipFor?.dataset.tip;
  const a = tipFor?.getBoundingClientRect();
  const area = tipFor?.closest('main')?.getBoundingClientRect() ?? { left: 0, top: 0, right: innerWidth, bottom: innerHeight };
  // Element weg, ausgeblendet oder aus dem Bild gescrollt
  if (!text || !a.width || a.bottom < area.top || a.top > area.bottom) { hideTip(); return; }
  if (tipBox.textContent !== text) tipBox.textContent = text;
  tipBox.hidden = false;
  const { width, height } = tipBox.getBoundingClientRect();
  const chart = tipFor.classList.contains('pcol');
  const x = chart ? a.left + (a.width - width) / 2 : a.left - 8;
  const above = a.top - height - 8;
  const below = a.bottom + 8;
  const y = chart ? (above >= 8 ? above : below) : (below + height <= innerHeight - 8 || above < 8 ? below : above);
  tipBox.style.left = `${Math.max(area.left + 8, Math.min(x, area.right - width - 8))}px`;
  tipBox.style.top = `${Math.max(8, Math.min(y, innerHeight - height - 8))}px`;
}
function showTip(el) {
  clearInterval(tipTimer);
  tipFor = el;
  tipTimer = setInterval(placeTip, 500); // Text oder Seite kann sich ändern, während der Tooltip offen ist
  placeTip();
}
function hideTip() { clearInterval(tipTimer); tipTimer = null; tipFor = null; tipBox.hidden = true; }
const tipTarget = (e) => e.target.closest?.('[data-tip]');
document.addEventListener('mouseover', (e) => { const el = tipTarget(e); if (el && el !== tipFor) showTip(el); });
document.addEventListener('mouseout', (e) => {
  const el = tipTarget(e);
  if (el && el === tipFor && !el.contains(e.relatedTarget) && !el.matches(':focus-visible')) hideTip();
});
document.addEventListener('focusin', (e) => { const el = tipTarget(e); if (el) showTip(el); });
document.addEventListener('focusout', (e) => { if (tipTarget(e) === tipFor) hideTip(); });
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') hideTip(); });
document.addEventListener('scroll', () => { if (tipFor) placeTip(); }, true);
window.addEventListener('resize', () => { if (tipFor) placeTip(); });

// Sprachumschalter in der Navigation: sofort umschalten und speichern
document.querySelectorAll('.langswitch [data-lang]').forEach((b) => b.addEventListener('click', async () => {
  if (b.dataset.lang === lang) return;
  lang = b.dataset.lang;
  applyI18n();
  try { state.settings = await invoke('save_settings', { settings: { ...state.settings, language: lang } }); } catch { /* Anzeige ist umgestellt, Speichern beim nächsten Mal */ }
  fillCountries();
  renderStatus(state.status);
  renderTask();
  show(document.querySelector('.nav.active')?.dataset.view || 'start'); // aktuelle Ansicht in der neuen Sprache neu aufbauen
}));

// Kurs pro QUBIC liegt weit unter 1 Cent: alle Nullen ausschreiben, 3 gültige Stellen, Format je Sprache
// (de: 0,000000255 $   en: $0.000000255).
const fmtPrice = (n, cur) => (n == null ? '–' : new Intl.NumberFormat(lang === 'de' ? 'de-DE' : 'en-US', { style: 'currency', currency: cur, minimumSignificantDigits: 3, maximumSignificantDigits: 3 }).format(n));
const fmtNum = (n) => (n == null ? '–' : Number(n).toLocaleString(lang === 'de' ? 'de-DE' : 'en-US'));
const fmtMoney = (n, cur) => (n == null ? '–' : new Intl.NumberFormat(lang === 'de' ? 'de-DE' : 'en-US', { style: 'currency', currency: cur, maximumFractionDigits: 2 }).format(n));

// Tabellenzeile sicher aufbauen (Namen kommen von anderen Nutzern: nie als HTML einsetzen)
function row(cells, cls) {
  const tr = document.createElement('tr');
  if (cls) tr.className = cls;
  for (const [text, num] of cells) {
    const td = document.createElement('td');
    td.textContent = text;
    if (num) td.className = 'num';
    tr.appendChild(td);
  }
  return tr;
}

// ---------- Navigation ----------
document.querySelectorAll('.nav').forEach((b) => b.addEventListener('click', () => show(b.dataset.view)));
function show(view) {
  document.querySelectorAll('.nav').forEach((b) => b.classList.toggle('active', b.dataset.view === view));
  document.querySelectorAll('.view').forEach((v) => { v.hidden = v.id !== `view-${view}`; });
  if (view === 'payouts') loadPayouts();
  clearInterval(mapTimer); mapTimer = null;
  clearInterval(srvTimer); srvTimer = null;
  clearInterval(liveTimer); liveTimer = null;
  clearInterval(feedTimer); feedTimer = null;
  clearInterval(neuralTimer); neuralTimer = null;
  // Neuronen: Stand der anderen Rechner alle 15 Sekunden (Farben und Tempo der Animation)
  if (view === 'neural') { loadFleet(); neuralTimer = setInterval(loadFleet, 15_000); }
  // Weltkarte und Teams: solange die Ansicht offen und das Fenster sichtbar ist, alle 30 Sekunden neu
  if (view === 'map') { loadMap(); loadTeams(); mapTimer = setInterval(() => { if (!document.hidden) { loadMap(); loadTeams(); } }, 30_000); }
  if (view === 'servers') { loadServers(); srvTimer = setInterval(loadServers, 15_000); }
  if (view === 'start') startLive();
  if (view === 'settings') loadSettings();
}

// ---------- Start ----------
// Fehlermeldungen aus dem Rust-Kern kommen auf Deutsch: bekannte Anfänge fürs Englische übersetzen
const BACKEND_EN = [
  ['Server nicht erreichbar', 'Server not reachable'], ['Signatur ungültig – Inhalt wird nicht verwendet', 'Invalid signature – content is not used'],
  ['Noch nicht eingerichtet', 'Not set up yet'], ['Plattform nicht unterstützt', 'Platform not supported'],
  ['Kein Miner für', 'No miner for'], ['Prüfsumme stimmt nicht', 'Checksum mismatch'],
  ['qli-Client nicht im Archiv gefunden', 'qli-Client not found in the archive'], ['Ungültiger Pfad', 'Invalid path'],
  ['Miner konnte nicht starten', 'Miner could not start'], ['Pfad nicht erlaubt', 'Path not allowed'], ['Fehler', 'Error'],
];
function backendMsg(msg) {
  if (!msg || lang === 'de') return msg;
  const hit = BACKEND_EN.find(([de]) => msg.startsWith(de));
  return hit ? hit[1] + msg.slice(hit[0].length) : msg;
}

// Text mit Dauer, wenn eine Wartezeit bekannt ist (ab 1 Minute), z. B. „… in der Warteschlange seit 12 Min“. Ältere
// Programmversionen auf anderen Rechnern melden keine Wartezeit: dann ohne Dauer.
function sinceText(key, seconds) {
  const timed = window.I18N.de[`${key}_since`];
  return timed && seconds >= 60 ? t(`${key}_since`).replace('{time}', fmtMinutes(Math.floor(seconds / 60))) : t(key);
}
// Die Kerne rechnen, aber der erste Auftrag ist noch nicht fertig: Bis dahin hat der qli-Client keinen Messwert
const firstJob = (st) => st?.reason === 'status.running' && st.cpu_rate == null && (st.parts || []).some((p) => !p.gpu && p.state === 'working');
// Zustand eines Rechners als Text
const reasonText = (st) => (firstJob(st) ? t('status.first_job') : sinceText(st?.reason || 'status.starting', st?.waiting_seconds));

// „Heute gerechnet: 3 Std 10 Min von 4 Std“; vor der ersten Minute und nach Mitternacht leer
function todayText(day) {
  const d = new Date();
  const date = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  if (day?.date !== date || day.running_seconds < 60) return '';
  const time = (sec) => (sec < 60 ? `0 ${t('time.m')}` : fmtMinutes(Math.floor(sec / 60)));
  return t('start.today').replace('{work}', time(day.working_seconds)).replace('{run}', time(day.running_seconds));
}

// „CPU 65 W · GPU 180 W“; ein Teil ohne Messwert fehlt, ohne jeden Messwert leer
function powerText(st) {
  const part = (name, w) => (w > 0 ? [`${name} ${fmtNum(Math.max(1, Math.round(w)))} W`] : []);
  return [...part('CPU', st.cpu_watts), ...part('GPU', st.gpu_watts)].join(' · ');
}

function renderStatus(st) {
  if (!st) return;
  const on = st.running;
  const s = state.settings;
  $('dot').classList.toggle('on', on);
  // Hauptzeile: Zustand der Kerne; die Grafikkarte steht daneben (eigener Miner, eigener Pause-Knopf)
  $('status-text').textContent = s.enabled ? reasonText(st) : t('status.paused_user');
  $('status-detail').textContent = s.enabled ? statusParts(st, s).join(' · ') : '';
  $('v-cores').textContent = st.threads ? st.threads : '0';
  $('v-power').textContent = powerText(st);
  // Oben neben dem Zustand, nicht in der Kachel „Kerne“: So bleiben die Kacheln flach
  const today = todayText(st.today);
  $('today').hidden = !today;
  $('v-today').textContent = today;
  $('v-rate').textContent = st.rate != null ? `${fmtNum(Math.round(st.rate))} it/s` : '–';
  // Rechnet die Grafikkarte, steht unter der Gesamtleistung, was von wem kommt
  $('v-rate-note').textContent = st.gpu ? `CPU ${st.threads && st.cpu_rate == null ? '–' : fmtNum(Math.round(st.cpu_rate || 0))} · GPU ${fmtNum(Math.round(st.gpu_rate || 0))} it/s` : '';
  renderSpark();
  // Gleiche Zahl wie im Vergleich mit dem Netzwerk (Kacheln der Aufgabe des Netzwerks)
  const own = ownTally(networkEpoch());
  $('v-sols').textContent = fmtNum(own.solutions);
  // Immer nur eine Zeile, sonst wird die ganze Kachelreihe höher; den Rest erklärt der ⓘ
  $('v-sols-note').textContent = own.rejected ? `${t('start.sols_rejected')} ${fmtNum(own.rejected)}` : t(own.solutions === 0 ? 'start.sols_zero' : 'start.sols_note');
  renderTask();
  renderPauseButtons();
  renderPartsNow(st);
  const err = st.error ? (st.error.includes('AH_SIGNING_PUBKEY') ? t('err.no_key') : backendMsg(st.error)) : '';
  $('error').hidden = !err;
  $('error').textContent = err;
  renderMinerNote(st);
  renderNeural();
}

// Startseite: eine Zeile je laufendem Miner, z. B. „Solaris: 2 Kerne, rechnet (21 it/s)“
function renderPartsNow(st) {
  const box = $('target-now'); box.replaceChildren();
  for (const p of (st.running && st.parts) || []) {
    const what = p.gpu ? t('start.gpu') : `${p.threads} ${t(p.threads === 1 ? 'start.core' : 'start.cores')}`;
    const rate = p.rate != null ? ` (${fmtNum(Math.round(p.rate))} it/s)` : '';
    const line = document.createElement('div');
    line.textContent = `${targetName(p.target)}: ${what}, ${sinceText(`start.state_${p.state || 'starting'}`, p.waiting_seconds)}${rate}`;
    box.appendChild(line);
  }
}

// Neuronen-Animation (neural.js): alle Rechner bauen gemeinsam an einem Netz, jeder in seiner Farbe (dieser PC zuerst).
// Legende unten links: groß je Rechner Leistung, Kerne und Lösungen der Epoche; klein nur bei mehreren Rechnern.
function neuralMachines() {
  const list = [{ id: 'pc', name: t('srv.this_pc'), ...(state.status || {}) }];
  for (const s of servers) {
    const x = srvStatus[s.id];
    if (!x?.ok) { list.push({ id: s.id, name: s.name, running: false, offline: true }); continue; }
    list.push({ id: s.id, name: s.name, ...x.v.status, paused: !x.v.settings.enabled });
  }
  return list;
}
function renderNeural() {
  if (!state?.status) return;
  const list = neuralMachines();
  window.NeuralViz?.update(list);
  window.BrainViz?.update(list);
  if (!window.NeuralViz) return;
  const epoch = networkEpoch();
  const row = (m, i, full) => {
    const el = document.createElement('span');
    if (!m.running) el.className = 'off';
    const sw = document.createElement('span'); sw.className = 'sw'; sw.style.setProperty('--c', vizColor(i));
    let txt = m.running ? (m.rate != null ? `${fmtNum(Math.round(m.rate))} it/s` : '–')
      : m.offline ? t('viz.offline') : m.paused ? t('status.paused_user') : reasonText(m);
    if (full && m.running) txt += ` · ${m.threads} ${t('start.cores')}`;
    const tally = i === 0 ? ownTally(epoch) : (m.epoch_tally?.epoch === epoch ? m.epoch_tally : null);
    if (full && tally?.solutions != null) txt += ` · ${t('viz.sols').replace('{n}', fmtNum(tally.solutions))}`;
    el.append(sw, `${m.name} · ${txt}`);
    return el;
  };
  $('viz-legend').replaceChildren(...list.map((m, i) => row(m, i, true)));
  $('viz-legend-home').replaceChildren(...(list.length > 1 ? list.map((m, i) => row(m, i, false)) : []));
}
$('viz-open').addEventListener('click', () => show('neural'));
// Stufe der Animation (Lebhaft / Sparsam / Standbild): in der Oberfläche gespeichert, gilt für alle Flächen
const VIZ_MODES = ['live', 'calm', 'still'];
function setVizMode(m) {
  if (!VIZ_MODES.includes(m)) m = 'live';
  try { localStorage.setItem('ah.vizMode', m); } catch { /* nicht speicherbar: gilt bis zum Neustart */ }
  document.querySelectorAll('[data-vizmode]').forEach((b) => {
    b.classList.toggle('active', b.dataset.vizmode === m);
    b.setAttribute('aria-pressed', String(b.dataset.vizmode === m));
  });
  window.NeuralViz?.setMode(m);
  window.BrainViz?.setMode(m);
}
document.querySelectorAll('[data-vizmode]').forEach((b) => b.addEventListener('click', () => setVizMode(b.dataset.vizmode)));
// Welche Animation: „neural“ (Neuronen nach Christos Dukakis) oder „brain“ (Gehirn, feuert nach Leistung).
// Gewählt mit Knöpfen unter Einstellungen › Info, in der Oberfläche gespeichert wie die Stufe. CSS blendet die andere aus.
const VIZ_STYLES = ['neural', 'brain'];
// Farbe des i-ten Rechners in der gewählten Animation (beide nutzen dieselben Farben, dieser PC rot)
const vizColor = (i) => (document.documentElement.dataset.vizstyle === 'brain' && window.BrainViz ? BrainViz.color(i) : NeuralViz.color(i));
const VIZ_KEYS = { neural: ['nav.neural', 'viz.title', 'viz.tip'], brain: ['nav.brain', 'brain.title', 'brain.tip'] };
function setVizStyle(v) {
  if (!VIZ_STYLES.includes(v)) v = 'brain'; // ab Werk: Gehirn
  try { localStorage.setItem('ah.vizStyle', v); } catch { /* gilt bis zum Neustart */ }
  document.documentElement.dataset.vizstyle = v;
  document.querySelectorAll('button[data-vizstyle]').forEach((b) => {
    b.classList.toggle('active', b.dataset.vizstyle === v);
    b.setAttribute('aria-pressed', String(b.dataset.vizstyle === v));
  });
  const [nav, title, tip] = VIZ_KEYS[v];
  $('nav-neural').dataset.i18n = nav; $('viz-title').dataset.i18n = title; $('viz-tip').dataset.i18nTip = tip;
  $('viz-credit').hidden = v !== 'neural'; // Nennung gehört zur Neuronen-Animation
  applyI18n();
  renderNeural(); // Legende in den Farben der gewählten Animation
}
document.querySelectorAll('button[data-vizstyle]').forEach((b) => b.addEventListener('click', () => setVizStyle(b.dataset.vizstyle)));
let neuralTimer = null;

// Neuer Mining-Client: Hinweis auf der Startseite. Der Nutzer muss nichts tun, die App aktualisiert selbst.
// Schlägt die Installation fehl, steht der Grund oben als Fehler; die bisherige Version rechnet weiter.
function minerNoteText(st) {
  if (!st) return null;
  const pflicht = st.miner_mandatory ? ` ${t('miner.mandatory')}` : '';
  if (st.miner_target && st.miner_version && st.miner_target !== st.miner_version) {
    return { done: false, text: t(st.running ? 'miner.installing' : 'miner.next_start').replace('{v}', st.miner_target) + pflicht };
  }
  const u = st.miner_updated;
  if (u && Date.now() / 1000 - u.at < 24 * 3600) return { done: true, text: t('miner.updated').replace('{from}', u.from).replace('{to}', u.to) };
  return null;
}
// Neuer qli-Client: Abzeichen auf der Startseite neben dem Hinweis auf eine neue App-Version. Die App installiert
// ihn selbst (signiert freigegeben oder direkt aus den qli-Releases), das Abzeichen zeigt nur an, dass es ihn gibt.
// Quellen: die Version, die die App gerade installiert (miner_target), und die neueste bei qli (Server).
let minerStatus = null; // Antwort von /v1/miner/status; null = noch nicht geladen
const newerVersion = (a, b) => {
  const pa = String(a).split('.').map(Number); const pb = String(b).split('.').map(Number);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) { const d = (pa[i] || 0) - (pb[i] || 0); if (d) return d > 0; }
  return false;
};
async function checkMinerLatest() {
  try { minerStatus = await invoke('server_get', { path: '/v1/miner/status' }); } catch { /* Server nicht erreichbar: letzter Stand bleibt */ }
  renderMinerBadge(state.status);
}
function renderMinerBadge(st) {
  const running = st?.miner_version;
  const newest = [st?.miner_target, minerStatus?.latest?.version].filter(Boolean)
    .reduce((a, v) => (!a || newerVersion(v, a) ? v : a), null);
  const show = !!(running && newest && newerVersion(newest, running));
  $('start-miner-update').hidden = !show;
  if (!show) return;
  const pflicht = (newest === st.miner_target ? st.miner_mandatory : minerStatus?.latest?.mandatory) ? ` ${t('miner.mandatory')}` : '';
  $('start-miner-update').textContent = `${t('miner.available').replace('{v}', newest)}${pflicht} ›`;
}
$('start-miner-update').addEventListener('click', () => { show('settings'); showSettingsTab('info'); });
function renderMinerNote(st) {
  renderMinerBadge(st);
  const n = minerNoteText(st);
  $('miner-note').hidden = !n;
  if (!n) return;
  $('miner-note').textContent = n.text;
  $('miner-note').classList.toggle('done', n.done);
}
// Version des Miners: laufende Version, dazu die neue, falls gerade aktualisiert wird
function minerVersionText(st) {
  if (!st?.miner_version) return st?.miner_target ? `${t('info.not_loaded')} → ${st.miner_target}` : t('info.not_loaded');
  return st.miner_target && st.miner_target !== st.miner_version ? `${st.miner_version} → ${st.miner_target}` : st.miner_version;
}

// Zusatz zur Statuszeile: Kerne im Einsatz und Zustand der Grafikkarte (nur, wenn sie mitrechnen soll)
function statusParts(st, s) {
  const parts = [];
  if (st.threads) parts.push(`${st.threads} ${t('start.cores')}`);
  if (s.gpu) parts.push(st.gpu ? `${t('start.gpu')} ${t('start.gpu_on')}` : `${t('start.gpu')}: ${t(st.gpu_reason || 'status.starting')}`);
  return parts;
}
// Zwei Pause-Knöpfe: Kerne und Grafikkarte getrennt. Ist alles angehalten (Symbol neben der Uhr, „Meine Rechner“),
// zeigen beide „weiter“; ein Klick startet nur diesen Teil.
function cpuPaused() { return !state.settings.enabled || !!state.settings.cpu_paused; }
function gpuPaused() { return !state.settings.enabled || !!state.settings.gpu_paused; }
function renderPauseButtons() {
  // Angehalten: Knopf gelb („… weiter“), sonst grün wie alle Buttons
  $('toggle-cpu').textContent = t(cpuPaused() ? 'btn.resume_cpu' : 'btn.pause_cpu');
  $('toggle-cpu').classList.toggle('paused', cpuPaused());
  $('toggle-gpu').hidden = !state.settings.gpu;
  $('toggle-gpu').textContent = t(gpuPaused() ? 'btn.resume_gpu' : 'btn.pause_gpu');
  $('toggle-gpu').classList.toggle('paused', gpuPaused());
}
async function togglePart(part, paused) {
  try { state.settings = await invoke('set_paused', { part, paused: !paused }); } catch (e) { alert(e); }
  renderStatus(state.status);
}
$('toggle-cpu').addEventListener('click', () => togglePart('cpu', cpuPaused()));
$('toggle-gpu').addEventListener('click', () => togglePart('gpu', gpuPaused()));

async function loadStart() {
  const s = state.settings;
  const split = isSplit(s);
  // Rechnet alles für mich, entfällt das Panel: was erhalten wurde, steht unter „Auszahlungen“
  $('mode-card').hidden = !split && s.mode === 'self';
  $('mode-label').textContent = split ? t('start.split') : t('start.for_project');
  $('mode-value').textContent = split ? allocText(s) : projectName(s.project_id);
  try {
    const [net, price] = await Promise.all([invoke('server_get', { path: '/v1/network' }), invoke('server_get', { path: '/v1/price' })]);
    $('v-epoch').textContent = net.epoch ?? '–';
    if (Number.isFinite(net.epoch)) state.netEpoch = net.epoch;
    renderEpoch();
    $('v-price').textContent = price.usd ? `${fmtPrice(price.usd, 'USD')}\n${fmtPrice(price.eur, 'EUR')}` : '–'; // untereinander
  } catch { /* Server kurz nicht erreichbar: Werte bleiben stehen */ }
  loadTask();
  try {
    const me = await invoke('profile');
    $('team-name').textContent = me.team || t('no_team');
  } catch { $('team-name').textContent = t('no_team'); }
}

// Leistung der letzten 10 Minuten als kleine Kurve (ein Wert je Status-Meldung, also alle 5 Sekunden)
const RATE_WINDOW = 600_000;
let rateHistory = [];
function recordRate(st) {
  const now = Date.now();
  if (st?.running && st.rate != null) rateHistory.push({ t: now, v: st.rate });
  rateHistory = rateHistory.filter((p) => p.t > now - RATE_WINDOW);
}
function renderSpark() {
  const line = $('rate-spark').querySelector('polyline');
  if (rateHistory.length < 2) { line.setAttribute('points', ''); return; }
  const from = Date.now() - RATE_WINDOW;
  const vs = rateHistory.map((p) => p.v); const min = Math.min(...vs); const max = Math.max(...vs);
  line.setAttribute('points', rateHistory.map((p) => `${(((p.t - from) / RATE_WINDOW) * 120).toFixed(1)},${(26 - ((p.v - min) / (max - min || 1)) * 24).toFixed(1)}`).join(' '));
}

// Epoche: läuft von Mittwoch 12:00 UTC bis zum nächsten Mittwoch 12:00 UTC
function epochTimes(now) {
  const d = new Date(now);
  const end = new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate() + ((3 - d.getUTCDay() + 7) % 7), 12));
  if (end.getTime() <= now) end.setUTCDate(end.getUTCDate() + 7);
  return { start: end.getTime() - 7 * 86_400_000, end: end.getTime() };
}
function renderEpoch() {
  const now = Date.now(); const e = epochTimes(now);
  $('epoch-fill').style.width = `${(((now - e.start) / (e.end - e.start)) * 100).toFixed(1)}%`;
  $('v-epoch-left').textContent = `${t('start.epoch_left')} ${fmtMinutes(Math.floor((e.end - now) / 60_000))}`;
}
// Dauer in Minuten als „2 T 5 Std“ bzw. „3 Std 20 Min“ (höchstens zwei Teile)
function fmtMinutes(min) {
  const parts = [[Math.floor(min / 1440), 'time.d'], [Math.floor((min % 1440) / 60), 'time.h'], [min % 60, 'time.m']].filter(([n]) => n > 0).slice(0, 2);
  return parts.map(([n, k]) => `${n} ${t(k)}`).join(' ') || `< 1 ${t('time.m')}`;
}

// Was dein PC gerade macht: immer die letzten 13 Zeilen des Miner-Protokolls in fester Höhe. Neue Zeilen werden
// alle 5 Sekunden geholt und dann einzeln, eine pro Sekunde, von unten hereingeschoben. Die Anzeige läuft dem
// echten Protokoll also ein paar Sekunden hinterher; staut sich zu viel, springt sie vor.
const LIVE_ROWS = 13; // bestimmt über --live-h in style.css auch die Höhe der Animation daneben
const feed = { seq: 0, queue: [], started: false };
let liveTimer = null;
let feedTimer = null;
let fleetTick = 0;
const reduceMotion = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;
function startLive() {
  clearInterval(liveTimer); clearInterval(feedTimer);
  loadLive(); loadFleet(); renderEpoch();
  liveTimer = setInterval(() => { loadLive(); renderEpoch(); if (++fleetTick % 3 === 0) loadFleet(); }, 5000);
  feedTimer = setInterval(() => { if (feed.queue.length) addLiveLine(feed.queue.shift(), true); }, 1000);
}
async function loadLive() {
  let r = null;
  try { r = await invoke('miner_feed', { since: feed.seq }); } catch { /* Miner noch nicht gestartet */ }
  if (r) {
    const fresh = r.lines.filter((l) => l.trim());
    feed.seq = r.seq;
    if (!feed.started) { feed.started = true; for (const l of fresh.slice(-LIVE_ROWS)) addLiveLine(l, false); }
    else feed.queue.push(...fresh);
    if (feed.queue.length > LIVE_ROWS) feed.queue.splice(0, feed.queue.length - LIVE_ROWS);
  }
  const empty = $('live-lines').children.length === 0;
  $('live-empty').hidden = !empty;
  $('live-empty').textContent = state.status?.running ? t('live.starting') : `${t('live.idle')} ${t(state.status?.reason || 'status.starting')}`;
  $('live-state').textContent = state.status?.miner_version ? `qli-Client ${state.status.miner_version}` : '';
}
function liveClass(l) {
  if (l.includes('[Qubic@home]')) return 'note';
  if (/error|fehler|fail|exception/i.test(l)) return 'err';
  if (/solution|lösung/i.test(l)) return 'sol';
  return '';
}
function addLiveLine(text, animate) {
  const box = $('live-lines');
  const div = document.createElement('div');
  div.textContent = text; div.title = text;
  const c = liveClass(text); if (c) div.classList.add(c);
  const slide = animate && !reduceMotion();
  box.appendChild(div);
  if (slide) {
    div.classList.add('new');
    // Liste um eine Zeile nach unten setzen und dann sanft an ihren Platz gleiten lassen
    box.classList.remove('slide');
    box.style.transform = 'translateY(var(--lh))';
    void box.offsetHeight;
    box.classList.add('slide');
    box.style.transform = '';
  }
  // 13 sichtbare Zeilen und eine, die gerade oben hinausgleitet
  while (box.children.length > LIVE_ROWS + 1) box.firstElementChild.remove();
  $('live-empty').hidden = true;
}
$('open-console').addEventListener('click', async () => {
  $('console-msg').hidden = true;
  try { await invoke('open_console'); } catch (e) {
    const msg = String(e);
    $('console-msg').hidden = false;
    $('console-msg').textContent = msg.startsWith('no_terminal|') ? `${t('live.no_terminal')} ${msg.slice('no_terminal|'.length)}` : backendMsg(msg);
  }
});
// Mehrere Rechner: kurze Übersicht auf der Startseite (nur wenn gemietete Server eingerichtet sind)
async function loadFleet() {
  try { servers = await invoke('servers_list'); } catch { servers = []; }
  $('fleet-card').hidden = servers.length === 0;
  if (!servers.length) { renderNeural(); return; }
  await Promise.all(servers.map(async (s) => {
    try { srvStatus[s.id] = { ok: true, v: await invoke('server_status', { id: s.id }) }; } catch (e) { srvStatus[s.id] = { ok: false, err: e }; }
  }));
  await autoSyncServers();
  renderFleet();
  renderNeural();
}
function renderFleet() {
  const body = $('fleet-body'); body.replaceChildren();
  const pc = state.status || {};
  const me = document.createElement('tr');
  me.append(cell(t('srv.this_pc')), cell(reasonText(pc), pc.running ? 'accent' : 'off'),
    cell(pc.running ? String(pc.threads) : '0', 'num'), cell(pc.rate != null ? `${fmtNum(Math.round(pc.rate))} it/s` : '–', 'num'));
  body.appendChild(me);
  for (const s of servers) {
    const st = srvStatus[s.id];
    let stateTxt = t('srv.loading'); let cls = 'off'; let c = '–'; let r = '–';
    if (st && st.ok) {
      const x = st.v.status;
      stateTxt = st.v.settings.enabled ? reasonText(x) : t('status.paused_user');
      cls = x.running ? 'accent' : 'off';
      c = x.running ? String(x.threads) : '0';
      r = x.rate != null ? `${fmtNum(Math.round(x.rate))} it/s` : '–';
    } else if (st) { stateTxt = srvErr(st.err); cls = 'bad'; }
    const tr = document.createElement('tr');
    tr.append(cell(s.name), cell(stateTxt, cls), cell(c, 'num'), cell(r, 'num'));
    body.appendChild(tr);
  }
}
$('fleet-open').addEventListener('click', () => show('servers'));

// Aufgabe des Netzwerks: Texte und Werte kommen vom Server, damit neue Aufgaben kein App-Update brauchen.
// Diese Kennzahlen zeigen die Vergleichskacheln „Dein PC / Netzwerk“ und werden nicht doppelt gezeigt.
const COMPARED = ['solutions', 'per_minute'];
const networkEpoch = () => state.task?.epoch ?? state.netEpoch ?? null;

// Lösungen dieses PCs in der Epoche des Netzwerks. Gehört der Zähler noch zur vorigen Epoche,
// hat der PC in der aktuellen noch nichts gefunden: dann 0, nicht die alte Zahl.
function ownTally(epoch) {
  const tl = state.status?.epoch_tally;
  // Epoche des Netzwerks noch unbekannt (z. B. kurz nach dem Start): keine Zahl statt womöglich der von letzter Woche
  if (epoch == null) return { epoch: null, solutions: null, rejected: 0, seconds: 0 };
  if (!tl || tl.epoch == null || (epoch != null && tl.epoch < epoch)) return { epoch, solutions: 0, rejected: 0, seconds: 0 };
  return tl;
}

// Kleine Kachel wie in der ersten Zeile: Name mit Info-Symbol, Wert, kleine Zeile darunter.
// Die Kacheln werden einmal angelegt und danach nur befüllt, damit ein offener Tooltip beim Aktualisieren stehen bleibt.
function taskTile(key) {
  state.taskTiles ??= new Map();
  let tile = state.taskTiles.get(key);
  if (tile) return tile;
  const el = document.createElement('div'); el.className = 'card tile';
  const head = document.createElement('div'); head.className = 'label';
  const label = document.createElement('span');
  const info = document.createElement('span'); info.className = 'info'; info.tabIndex = 0; info.setAttribute('role', 'img'); info.textContent = 'i';
  head.append(label, ' ', info);
  const line = document.createElement('div'); // Wert, bei Bedarf mit Zusatz daneben (.valrow)
  const value = document.createElement('div'); value.className = 'big';
  const side = document.createElement('span'); side.className = 'muted tiny';
  line.append(value, side);
  const sub = document.createElement('div'); sub.className = 'muted tiny';
  el.append(head, line, sub);
  tile = { el, label, info, line, value, side, sub };
  state.taskTiles.set(key, tile);
  return tile;
}

// Füllt eine Kachel. Texte nie als HTML einsetzen (kommen teils vom Server).
function fillTile(key, { label, value, valueClass = '', side = '', sub = '', tip = '' }) {
  const tile = taskTile(key);
  tile.label.textContent = label;
  tile.value.textContent = value ?? '–';
  tile.value.className = `big${valueClass ? ` ${valueClass}` : ''}`;
  tile.line.className = side ? 'valrow' : '';
  tile.side.textContent = side;
  tile.side.hidden = !side;
  tile.sub.textContent = sub;
  tile.sub.hidden = !sub;
  tile.info.hidden = !tip;
  tile.info.dataset.tip = tip;
  tile.info.setAttribute('aria-label', tip);
  return tile.el;
}

// Alle Kacheln der Aufgabe: zuerst die Aufgabe selbst (Tipp der Kolonie, Regeln), dann dein PC im Vergleich.
function renderTask() {
  const task = state.task;
  if (!task) return;
  const locale = lang === 'de' ? 'de-DE' : 'en-US';
  const tx = (o) => o?.[lang] ?? o?.de ?? '';
  $('task-title').textContent = tx(task.title);
  const explain = tx(task.explain);
  $('task-info').dataset.tip = explain; $('task-info').setAttribute('aria-label', explain); $('task-info').hidden = !explain;

  const order = [];
  // Tipp der Kolonie: jetzt und als Nächstes in einer Kachel
  const c = task.colonyCall;
  // Kurz: „18–19 Uhr“, „6–7 PM“; Minuten nur in Zeitzonen, in denen die Stunde nicht zur vollen Stunde beginnt
  const hourText = (x) => {
    if (!x?.startsAt) return '';
    const from = new Date(x.startsAt * 1000);
    const fmt = (d) => d.toLocaleTimeString(locale, from.getMinutes() ? { hour: 'numeric', minute: '2-digit' } : { hour: 'numeric' });
    const [a, b] = [fmt(from), fmt(new Date((x.startsAt + 3600) * 1000))];
    const unit = b.match(/\s(Uhr|AM|PM)$/)?.[0];
    return `${unit && a.endsWith(unit) ? a.slice(0, -unit.length) : a}–${b}`;
  };
  if (c?.running?.direction || c?.next?.direction) {
    const now = c.running?.direction ? c.running : null;
    const next = c.next?.direction ? c.next : null;
    const main = now ?? next;
    const sub = now && next ? `${t('task.next')} ${hourText(next)}: ${t(`task.${next.direction}`)}` : '';
    order.push(fillTile('call', {
      label: t(now ? 'task.now' : 'task.next_only'),
      value: t(`task.${main.direction}`), valueClass: `dir ${main.direction}`, side: hourText(main), sub, tip: t('tip.call'),
    }));
  }
  // Regeln der Aufgabe (vom Server)
  for (const [i, h] of (task.highlights || []).entries()) {
    if (h.value == null || COMPARED.includes(h.key)) continue;
    const hint = tx(h.hint) || (window.I18N[lang]?.[`tip.${h.key}`] ?? window.I18N.de[`tip.${h.key}`] ?? '');
    order.push(fillTile(`h:${h.key ?? i}`, { label: tx(h.label), value: typeof h.value === 'number' ? fmtNum(h.value) : String(h.value), tip: hint }));
  }

  // Dein PC im Vergleich zum Netzwerk, immer für dieselbe Epoche
  const net = task.network ?? {};
  const netEp = networkEpoch();
  const own = ownTally(netEp);
  // Der PC ist schon in der neuen Epoche, die Netzwerkzahlen noch nicht: keine alten Zahlen danebenstellen
  const stale = own.epoch != null && netEp != null && own.epoch > netEp;
  const netSol = stale ? null : net.solutions;
  const netHour = stale || net.perMinute == null ? null : Math.round(net.perMinute * 60);
  const ownHour = own.seconds >= 3600 ? own.solutions / (own.seconds / 3600) : null;
  // Deine Lösungen stehen schon oben in der ersten Zeile: hier das Netzwerk groß, dein Anteil in einer Zeile darunter
  const share = stale || !own.solutions || !(netSol > 0) ? null : `1\u00A0:\u00A0${fmtNum(Math.max(1, Math.round(netSol / own.solutions)))}`;
  const solsSub = stale ? t('cmp.wait_network')
    : share ? `${t('cmp.share_label')}: ${share}` : `${t('cmp.pc')}: ${fmtNum(own.solutions)}`;
  order.push(fillTile('sols', { label: t('cmp.net_solutions'), value: fmtNum(netSol), sub: solsSub, tip: t('tip.sols') }));
  order.push(fillTile('hour', {
    label: t('cmp.per_hour'),
    value: ownHour != null ? ownHour.toLocaleString(locale, { maximumFractionDigits: 1 }) : t('cmp.too_short'),
    valueClass: ownHour != null ? 'accent' : 'small muted', sub: `${t('cmp.network')}: ${fmtNum(netHour)}`,
    tip: t('tip.per_hour').replace('{time}', own.seconds > 0 ? fmtMinutes(Math.floor(own.seconds / 60)) : t('cmp.no_time')),
  }));

  const tiles = $('task-tiles');
  tiles.style.setProperty('--n', String(Math.min(order.length, 5))); // so viele Spalten wie Kacheln, höchstens 5 wie die erste Zeile
  // Nur umhängen, wenn sich Anzahl oder Reihenfolge geändert hat
  if (tiles.children.length !== order.length || order.some((el, i) => tiles.children[i] !== el)) tiles.replaceChildren(...order);
}

async function loadTask() {
  try {
    const task = await invoke('server_get', { path: '/v1/task' });
    if (task.unavailable) { $('task-card').hidden = true; return; }
    $('task-card').hidden = false;
    state.task = task;
    renderTask();
  } catch { $('task-card').hidden = true; }
}

// ---------- Weltkarte ----------
let mapTimer = null;
let mapDrawn = null; // zuletzt gezeichneter Stand: nur bei Änderungen neu zeichnen, sonst verschwindet ein offener Tooltip
async function loadMap() {
  try {
    const [map, net] = await Promise.all([invoke('server_get', { path: '/v1/map' }), invoke('server_get', { path: '/v1/network' })]);
    $('demo-map').hidden = !map.demo;
    $('m-epoch').textContent = net.epoch ?? '–';
    $('m-connected').textContent = fmtNum(map.connectedDevices);
    $('m-active').textContent = fmtNum(map.computingDevices);
    $('m-rate').textContent = map.reportedRate?.its == null ? '–' : `${fmtNum(Math.round(map.reportedRate.its))} it/s`;
    $('m-registered').textContent = fmtNum(map.registeredDevices);
    $('m-network').textContent = fmtNum(net.activeAddresses);
    const tb = $('m-countries'); tb.replaceChildren();
    // Wie auf der Webseite: alle Angemeldeten mit freigegebenem Land, unabhängig vom Pool (ältere Server kennen nur countries).
    // Angemeldete ohne Team und Land stehen als eigene Zeile und symbolischer Punkt (Malediven) getrennt von echten Ländern.
    const list = map.registered ?? map.countries ?? [];
    const anon = map.anonymous?.count > 0 ? map.anonymous : null;
    if (anon) tb.appendChild(row([[t('map.anonymous')], [fmtNum(anon.count), 1]]));
    if (!list.length && !anon) tb.appendChild(row([[t('map.no_countries')]]));
    for (const c of list) tb.appendChild(row([[countryName(c.country)], [fmtNum(c.count), 1]]));
    const key = lang + JSON.stringify([list, anon]);
    if (key === mapDrawn) return;
    const counts = Object.fromEntries(list.map((c) => [c.country, c.count]));
    const real = anon ? counts[anon.country] ?? 0 : 0;
    if (anon) counts[anon.country] = real + anon.count;
    const nameOf = (code) => (code !== anon?.country ? countryName(code)
      : real ? `${countryName(code)} + ${t('map.anonymous')}` : t('map.anonymous'));
    drawWorldMap($('worldmap'), counts, nameOf,
      (n) => `${fmtNum(n)} ${t(n === 1 ? 'map.tip_one' : 'map.tip_other')}`);
    mapDrawn = key;
  } catch { if (!mapDrawn) $('m-countries').replaceChildren(row([[t('err.server')]])); } // sonst bleibt der letzte Stand stehen
}

// ---------- Teams (unter der Weltkarte) ----------
// Alle vorhandenen Teams in der Reihenfolge des Servers (nach Mitgliedern), ohne Plätze. Zuletzt „Anonymous“: alle ohne Team.
async function loadTeams() {
  const body = $('teams-body');
  try {
    const tm = await invoke('server_get', { path: '/v1/teams' });
    $('teams-waiting').hidden = !tm.waiting;
    $('teams-epoch').textContent = tm.epoch != null ? ` · ${t('start.epoch')} ${tm.epoch}` : '';
    // Demo-Adapter des Servers: erfundene Zahlen nicht zeigen, sie sähen sonst wie echte aus.
    if (tm.demo) { body.replaceChildren(row([[t('teams.demo_note')], [''], [''], ['']])); return; }
    const list = [...(tm.teams || [])];
    if (tm.anonymous?.members > 0) list.push(tm.anonymous); // ältere Server senden das Feld nicht
    body.replaceChildren(...(list.length
      ? list.map((r) => row([[r.name], [fmtNum(r.members), 1], [r.its == null ? '–' : `${fmtNum(Math.round(r.its))} it/s`, 1], [tm.waiting ? '–' : fmtNum(r.solutions), 1]]))
      : [row([[t('teams.empty')], [''], [''], ['']])]));
  } catch { if (!body.children.length) body.replaceChildren(row([[t('err.server')], [''], [''], ['']])); } // sonst bleibt der letzte Stand stehen
}

// ---------- Auszahlungen ----------
// Wert eines Eingangs in EUR/USD (null, solange der Kurs fehlt)
const payEur = (p) => (p.eur_per_qubic != null ? p.eur_per_qubic * p.amount : null);
const payUsd = (p) => (p.usd_per_qubic != null ? p.usd_per_qubic * p.amount : null);
const locTag = () => (lang === 'de' ? 'de-DE' : 'en-US');

// Summen einer Gruppe von Eingängen
function paySum(list) {
  const s = { count: list.length, qubic: 0, eur: 0, usd: 0, noPrice: 0 };
  for (const p of list) {
    s.qubic += Number(p.amount);
    const e = payEur(p); const u = payUsd(p);
    if (e == null) s.noPrice += 1; else s.eur += e;
    if (u != null) s.usd += u;
  }
  return s;
}
const nIn = (n) => (n === 1 ? t('pay.n_in_one') : t('pay.n_in').replace('{n}', fmtNum(n)));

// Kachel auf der Auszahlungsseite (gleicher Aufbau wie die Kacheln der Startseite)
function payTile(label, value, sub, tip) {
  const el = document.createElement('div'); el.className = 'card tile';
  const head = document.createElement('div'); head.className = 'label';
  const l = document.createElement('span'); l.textContent = label; head.append(l);
  if (tip) { const i = document.createElement('span'); i.className = 'info'; i.tabIndex = 0; i.setAttribute('role', 'img'); i.textContent = 'i'; i.dataset.tip = tip; i.setAttribute('aria-label', tip); head.append(i); }
  const v = document.createElement('div'); v.className = 'big'; v.textContent = value;
  el.append(head, v);
  if (sub) { const s = document.createElement('div'); s.className = 'muted tiny'; s.textContent = sub; el.append(s); }
  return el;
}

// Ausgewähltes Jahr der Aufschlüsselung (bleibt beim Wechsel der Ansicht erhalten)
let payYear = null;
let payCache = [];

function renderPayBreakdown() {
  const list = payCache;
  const byYear = new Map();
  for (const p of list) { const y = new Date(p.at * 1000).getFullYear(); if (!byYear.has(y)) byYear.set(y, []); byYear.get(y).push(p); }
  const years = [...byYear.keys()].sort((a, b) => b - a);
  $('pay-break').hidden = !years.length;
  if (!years.length) return;
  if (!years.includes(payYear)) payYear = years[0];

  // Jahre als Schalter, jeweils mit Jahressumme
  const chips = $('pay-years'); chips.replaceChildren(); chips.setAttribute('aria-label', t('pay.years'));
  for (const y of years) {
    const s = paySum(byYear.get(y));
    const b = document.createElement('button'); b.type = 'button'; b.className = 'chip';
    b.setAttribute('aria-pressed', String(y === payYear));
    const yy = document.createElement('strong'); yy.textContent = String(y);
    const vv = document.createElement('span'); vv.textContent = fmtMoney(s.eur, 'EUR');
    b.append(yy, vv);
    b.addEventListener('click', () => { payYear = y; renderPayBreakdown(); });
    chips.appendChild(b);
  }

  // Monate des gewählten Jahres
  const months = Array.from({ length: 12 }, () => []);
  for (const p of byYear.get(payYear)) months[new Date(p.at * 1000).getMonth()].push(p);
  const sums = months.map(paySum);
  const max = Math.max(...sums.map((s) => s.eur), 0);
  const now = new Date();
  const monthName = (m, style) => new Date(payYear, m, 1).toLocaleString(locTag(), { month: style });

  // Balkendiagramm: eine Reihe (EUR je Monat), Wert beim Darüberfahren, Spitzenmonat direkt beschriftet
  const chart = $('pay-chart'); chart.replaceChildren();
  chart.setAttribute('aria-label', `${t('pay.by_month')} ${payYear}`);
  const peak = max > 0 ? sums.findIndex((s) => s.eur === max) : -1;
  sums.forEach((s, m) => {
    const col = document.createElement('div'); col.className = 'pcol';
    const future = payYear === now.getFullYear() && m > now.getMonth();
    if (future) col.classList.add('future');
    const track = document.createElement('div'); track.className = 'ptrack';
    const bar = document.createElement('div'); bar.className = 'pbar';
    bar.style.height = max > 0 && s.eur > 0 ? `${Math.max(3, (s.eur / max) * 100)}%` : '0';
    if (m === peak) { const v = document.createElement('span'); v.className = 'pval'; v.textContent = fmtMoney(s.eur, 'EUR'); bar.appendChild(v); }
    track.appendChild(bar);
    const tip = s.count
      ? `${monthName(m, 'long')} ${payYear}: ${fmtMoney(s.eur, 'EUR')} · ${fmtNum(s.qubic)} QUBIC · ${nIn(s.count)}${s.noPrice ? ` · ${t('pay.no_price').replace('{n}', s.noPrice)}` : ''}`
      : `${monthName(m, 'long')} ${payYear}: –`;
    col.tabIndex = 0; col.dataset.tip = tip; col.setAttribute('aria-label', tip);
    const lab = document.createElement('div'); lab.className = 'plab'; lab.textContent = monthName(m, 'short');
    col.append(track, lab);
    chart.appendChild(col);
  });

  // Tabelle: nur Monate mit Eingängen, neueste oben, Summe unten
  const body = $('pay-months'); body.replaceChildren();
  for (let m = 11; m >= 0; m -= 1) {
    const s = sums[m]; if (!s.count) continue;
    body.appendChild(row([[`${monthName(m, 'long')} ${payYear}`], [fmtNum(s.count), 1], [fmtNum(s.qubic), 1], [fmtMoney(s.eur, 'EUR') + (s.noPrice ? ' *' : ''), 1], [fmtMoney(s.usd, 'USD'), 1]]));
  }
  const ys = paySum(byYear.get(payYear));
  body.appendChild(row([[`${t('pay.sum')} ${payYear}`], [fmtNum(ys.count), 1], [fmtNum(ys.qubic), 1], [fmtMoney(ys.eur, 'EUR'), 1], [fmtMoney(ys.usd, 'USD'), 1]], 'sumrow'));
}

async function loadPayouts() {
  const self = state.settings.mode === 'self';
  const payTip = self ? t('pay.note') : t('pay.only_self');
  $('pay-note-info').dataset.tip = payTip;
  $('pay-note-info').setAttribute('aria-label', payTip);
  $('export').disabled = !self;
  const de = state.settings.country === 'DE';
  $('pay-de').hidden = !(self && de);
  const body = $('pay-body');
  body.replaceChildren();
  const list = await invoke('payout_list');
  payCache = [...list].sort((a, b) => b.at - a.at);

  // Kacheln oben: dieses Jahr, dieser Monat, insgesamt, letzte Auszahlung
  const now = new Date();
  const inYear = payCache.filter((p) => new Date(p.at * 1000).getFullYear() === now.getFullYear());
  const inMonth = inYear.filter((p) => new Date(p.at * 1000).getMonth() === now.getMonth());
  const y = paySum(inYear); const mo = paySum(inMonth); const all = paySum(payCache);
  const last = payCache[0];
  const ySub = [`${fmtNum(y.qubic)} QUBIC · ${nIn(y.count)}`, y.noPrice ? t('pay.no_price').replace('{n}', y.noPrice) : '', self && de ? t('pay.limit').replace('{p}', fmtNum(Math.round((y.eur / 256) * 100))) : ''].filter(Boolean).join('\n');
  const oldest = payCache[payCache.length - 1];
  const tiles = [
    payTile(t('pay.year'), fmtMoney(y.eur, 'EUR'), ySub, t('tip.pay_year')),
    payTile(t('pay.month_now'), fmtMoney(mo.eur, 'EUR'), `${fmtNum(mo.qubic)} QUBIC · ${nIn(mo.count)}`),
    payTile(t('pay.total'), fmtMoney(all.eur, 'EUR'), [`${fmtNum(all.qubic)} QUBIC`, oldest ? t('pay.since').replace('{d}', new Date(oldest.at * 1000).toLocaleDateString(locTag())) : ''].filter(Boolean).join(' · '), t('tip.pay_total')),
    payTile(t('pay.last'), last ? new Date(last.at * 1000).toLocaleDateString(locTag()) : '–', last ? `${fmtNum(last.amount)} QUBIC · ${payEur(last) != null ? fmtMoney(payEur(last), 'EUR') : t('pay.missing')}` : ''),
  ];
  $('pay-tiles').replaceChildren(...tiles);
  renderPayBreakdown();

  if (!list.length) { body.appendChild(row([[t('pay.empty')], [''], [''], ['']])); return; }
  for (const p of payCache) {
    const date = new Date(p.at * 1000).toLocaleString(locTag());
    const eur = payEur(p) != null ? fmtMoney(payEur(p), 'EUR') : t('pay.missing');
    const usd = payUsd(p) != null ? fmtMoney(payUsd(p), 'USD') : t('pay.missing');
    body.appendChild(row([[date], [fmtNum(p.amount), 1], [eur, 1], [usd, 1]]));
  }
}
$('export').addEventListener('click', async () => {
  const path = await invoke('export_csv');
  $('pay-saved').hidden = false;
  $('pay-saved').textContent = `${t('pay.saved')} ${path}`;
});

// ---------- Länder ----------
function countryName(code) {
  try { return new Intl.DisplayNames([lang === 'de' ? 'de' : 'en'], { type: 'region' }).of(code) || code; } catch { return code; }
}
function fillCountries() {
  const sel = $('p-country'); const keep = sel.value;
  sel.replaceChildren();
  const list = window.COUNTRIES.map(([code]) => [code, countryName(code)]).sort((a, b) => a[1].localeCompare(b[1], lang));
  for (const [code, name] of list) { const o = document.createElement('option'); o.value = code; o.textContent = name; sel.appendChild(o); }
  if (keep) sel.value = keep;
}

// ---------- Einstellungen ----------
document.querySelectorAll('.tab[data-stab]').forEach((b) => b.addEventListener('click', () => showSettingsTab(b.dataset.stab)));
function showSettingsTab(name) {
  document.querySelectorAll('.tab[data-stab]').forEach((x) => x.classList.toggle('active', x.dataset.stab === name));
  document.querySelectorAll('.stab-panel').forEach((p) => { p.hidden = p.dataset.stab !== name; });
  $('save-bar').hidden = name === 'info'; // Info hat nichts zu speichern
}
async function loadSettings() {
  const s = state.settings;
  const cores = state.hardware.cores;
  $('s-threads').max = String(cores); $('s-threads').value = String(s.threads);
  $('cores-val').textContent = `${s.threads} / ${cores}`;
  $('s-gpu').checked = !!s.gpu; $('s-gpu-idle').checked = s.gpu_idle_only !== false;
  $('s-gpu-fullscreen').checked = s.gpu_pause_fullscreen !== false; $('s-gpu-wait').value = s.gpu_wait_minutes ?? 10;
  $('s-gpu-found').textContent = gpuText(state.hardware); syncGpu();
  document.querySelectorAll('input[name=when]').forEach((r) => { r.checked = r.value === s.when; });
  $('s-idle').value = s.idle_minutes; $('s-from').value = s.schedule_from; $('s-to').value = s.schedule_to;
  $('s-battery').checked = s.pause_on_battery; $('s-load').checked = s.pause_on_load; $('s-threshold').value = s.load_threshold;
  $('s-awake').checked = s.keep_awake !== false; $('s-autostart').checked = s.autostart; $('s-server').value = s.server_url;
  $('s-autostart-show').checked = s.show_on_autostart !== false; syncAutostart();
  fillCountries(); $('p-country').value = (s.country || 'DE').toUpperCase();
  $('s-mode').textContent = `${t(`mode.${s.mode}`)}${s.mode === 'self' && s.address ? ` (${s.address.slice(0, 6)}…${s.address.slice(-4)})` : s.project_id ? ` (${projectName(s.project_id)})` : ''}`;
  renderSplit();
  try {
    const me = await invoke('profile');
    $('p-map').checked = !!me.showOnMap;
    // Gemeinsames Profil: Alles bleibt änderbar, das Gerät bekommt dann ein eigenes. Nur den Code erzeugt das andere Gerät.
    $('not-owner').hidden = me.isOwner;
    $('make-code').disabled = !me.isOwner;
    await fillTeams(me.team);
    profileShown = readProfile();
    // Weicht das Land beim Server ab, gleicht das nächste Speichern es an (nur beim eigenen Profil)
    if (me.isOwner && me.showOnMap) profileShown.country = me.country;
  } catch { profileShown = readProfile(); /* noch nicht angemeldet oder Server nicht erreichbar */ }
  try { $('log').textContent = (await invoke('miner_log')).join('\n'); } catch { /* leer */ }
  try {
    const info = await invoke('app_info');
    $('app-version').textContent = info.version; $('project-url').textContent = info.projectUrl.replace(/^https:\/\//, '');
  } catch { /* ältere Version ohne diesen Befehl */ }
  // Info-Tab
  const hw = state.hardware;
  $('info-miner').textContent = minerVersionText(state.status);
  loadMinerLatest();
  loadTokenState();
  $('info-server').textContent = s.server_url.replace(/^https?:\/\//, '').replace(/\/$/, '');
  $('info-cpu').textContent = `${hw.cores} ${t('start.cores')}, AVX2 ${hw.avx2 ? '✓' : '✗'}, ${hw.os} (${hw.arch})`;
  $('info-gpu').textContent = (hw.gpus || []).map((g) => g.name).join(', ') || '–';
  $('info-server-state').textContent = '…';
  invoke('server_get', { path: '/health' }).then((h) => { $('info-server-state').textContent = h.ok ? t('info.reachable') : t('err.server'); $('info-server-state').className = h.ok ? 'accent' : 'warntext'; })
    .catch(() => { $('info-server-state').textContent = t('err.server'); $('info-server-state').className = 'warntext'; });
}
// Neueste Version bei qli (GitHub) und ob die App sie lädt (signiert oder automatisch). Nur zur Information.
async function loadMinerLatest() {
  $('info-miner-latest').textContent = '…'; $('info-miner-latest').className = 'small';
  try {
    const m = await invoke('server_get', { path: '/v1/miner/status' });
    if (!m.latest) { $('info-miner-latest').textContent = '–'; return; }
    minerStatus = m; renderMinerBadge(state.status);
    const pflicht = m.latest.mandatory ? ` ${t('miner.mandatory')}` : '';
    const freigabe = m.updatePending ? 'miner.not_approved' : m.approved?.auto ? 'miner.auto_approved' : 'miner.approved';
    $('info-miner-latest').textContent = `${m.latest.version}${pflicht} · ${t(freigabe)}`;
    if (m.updatePending) $('info-miner-latest').className = 'small warntext';
  } catch { $('info-miner-latest').textContent = '–'; }
}
// Persönliches Token für qubic.li: Die App zeigt nur, ob eins hinterlegt ist und bis wann es gilt, nie das Token selbst.
const tokenError = (e) => (['token_format', 'token_issuer', 'token_expired'].includes(e) ? t(`err.${e}`) : `${t('err.server')}: ${e}`);
function showTokenState(st) {
  const el = $('token-state');
  if (!st || !st.set) { el.textContent = t('token.none'); el.className = ''; }
  else if (st.error) { el.textContent = t(st.error === 'token_expired' ? 'token.expired' : 'token.invalid'); el.className = 'warntext'; }
  else { el.textContent = t('token.valid').replace('{d}', new Date(st.expires * 1000).toLocaleDateString(locTag())); el.className = 'accent'; }
  $('token-remove').hidden = !(st && st.set);
}
async function loadTokenState() {
  try { showTokenState(await invoke('qli_token_status')); } catch { $('token-state').textContent = '–'; }
}
function tokenMsg(text, bad) { $('token-msg').textContent = text; $('token-msg').className = bad ? 'small warntext' : 'small accent'; }
$('token-save').addEventListener('click', async () => {
  const token = $('token-input').value.trim();
  if (!token) return;
  try { showTokenState(await invoke('qli_token_set', { token })); $('token-input').value = ''; tokenMsg(t('token.saved')); } catch (e) { tokenMsg(tokenError(e), true); }
});
$('token-remove').addEventListener('click', async () => {
  try { showTokenState(await invoke('qli_token_set', { token: null })); tokenMsg(t('token.removed')); } catch (e) { tokenMsg(tokenError(e), true); }
});
$('info-miner-check').addEventListener('click', async () => {
  await invoke('miner_check_now');
  $('info-miner-msg').textContent = t('miner.check_sent');
  loadMinerLatest();
});

// Team-Auswahl: alle Teams vom Server, dazu "Kein Team" und "Eigenes Team anlegen".
async function fillTeams(current) {
  const pick = $('p-team-pick');
  const opt = (value, text) => { const o = document.createElement('option'); o.value = value; o.textContent = text; return o; };
  let list = [];
  try { list = (await invoke('server_get', { path: '/v1/teams' })).teams || []; } catch { /* Server nicht erreichbar: nur das eigene Team */ }
  if (current && !list.some((x) => x.name === current)) list.unshift({ name: current, members: 1 });
  const none = opt('', t('set.team_none'));
  const create = opt('', t('set.team_create')); create.dataset.new = '1';
  pick.replaceChildren(none, ...list.map((x) => opt(x.name, `${x.name} (${fmtNum(x.members)} ${t('set.team_members')})`)), create);
  if (current) pick.value = current; else none.selected = true;
  $('p-team').value = '';
  $('p-team-new').hidden = true;
}
const creatingTeam = () => $('p-team-pick').selectedOptions[0]?.dataset.new === '1';

// Team und Karte gehen nur an den Server, wenn sie hier wirklich geändert wurden. Sonst bekäme ein Gerät mit
// gemeinsamem Profil schon durch das Speichern anderer Einstellungen ein eigenes.
let profileShown = null; // Stand beim Laden
function readProfile() {
  return { team: creatingTeam() ? $('p-team').value.trim() : $('p-team-pick').value, map: $('p-map').checked, country: $('p-country').value };
}
function profileChanges() {
  if (!profileShown) return null; // Felder noch nicht geladen
  const was = profileShown, is = readProfile(), body = {};
  if (is.team !== was.team && (is.team || !creatingTeam())) body.team = is.team || null;
  // Weltkarte: nur das Land
  const changed = Object.keys(body).length > 0;
  if (is.map !== was.map || (is.map && (changed || is.country !== was.country))) {
    body.showOnMap = is.map;
    if (is.map) body.country = is.country;
  }
  return Object.keys(body).length ? body : null;
}
$('p-team-pick').addEventListener('change', () => {
  $('p-team-new').hidden = !creatingTeam();
  if (creatingTeam()) $('p-team').focus();
});

$('open-project').addEventListener('click', async () => { try { await invoke('open_project_page'); } catch (e) { alert(e); } });
$('open-qubic-li').addEventListener('click', async () => { try { await invoke('open_qubic_li_page'); } catch (e) { alert(e); } });
// Ertragsrechner von qubic.li: was die eigenen it/s ungefähr einbringen
$('open-qli-earnings').addEventListener('click', async () => { try { await invoke('open_qubic_li_earnings'); } catch (e) { alert(e); } });
// Seite „Neuronen“: Projekt von Christos Dukakis, auf dem die Animation beruht
$('viz-credit').addEventListener('click', async () => { try { await invoke('open_credit_page'); } catch (e) { alert(e); } });
// Webseite des eingestellten Servers im Browser öffnen (Info-Tab, Weltkarte, Teams); data-server-tab wählt den Bereich
document.querySelectorAll('[data-server-tab]').forEach((b) => b.addEventListener('click', async () => {
  try { await invoke('open_server_page', { tab: b.dataset.serverTab || null }); } catch (e) { alert(e); }
}));
$('s-threads').addEventListener('input', (e) => { $('cores-val').textContent = `${e.target.value} / ${state.hardware.cores}`; updateSplit(); });

// Grafikkarte: welche erkannt wurde (nur Anzeige; ob sie rechnet, entscheidet der qli-Client). Ältere Versionen
// (z. B. ein Rechner bei „Meine Rechner“) kennen `gpus` nicht: dann null.
function gpuText(hw) {
  if (!hw || !Array.isArray(hw.gpus)) return null;
  const usable = hw.gpus.filter((g) => g.vendor === 'nvidia' || g.vendor === 'amd');
  if (!usable.length) return t('gpu.none');
  const amd = usable.some((g) => g.vendor === 'amd') ? ` ${t('gpu.amd_note')}` : '';
  return `${t('gpu.found')} ${usable.map((g) => g.name).join(', ')}.${amd}`;
}
// „Fenster gleich zeigen“ gehört zum Autostart
function syncAutostart() { $('s-autostart-show').disabled = !$('s-autostart').checked; }
$('s-autostart').addEventListener('change', syncAutostart);
// „Nur im Leerlauf“, „Vollbild“ und Wartezeit gehören zum GPU-Schalter
function syncGpu() { ['s-gpu-idle', 's-gpu-fullscreen', 's-gpu-wait'].forEach((id) => { $(id).disabled = !$('s-gpu').checked; }); }
$('s-gpu').addEventListener('change', syncGpu);

$('save').addEventListener('click', async () => {
  const s = { ...state.settings };
  const profileBody = profileChanges();
  s.threads = Number($('s-threads').value); s.two_stage = false; // „Zwei Stufen“ gibt es nicht mehr: der Regler gilt, sobald gerechnet wird
  s.gpu = $('s-gpu').checked; s.gpu_idle_only = $('s-gpu-idle').checked;
  s.gpu_pause_fullscreen = $('s-gpu-fullscreen').checked; s.gpu_wait_minutes = Number($('s-gpu-wait').value) || 10;
  s.when = document.querySelector('input[name=when]:checked')?.value || 'idle';
  s.idle_minutes = Number($('s-idle').value); s.schedule_from = $('s-from').value || '22:00'; s.schedule_to = $('s-to').value || '07:00';
  s.pause_on_battery = $('s-battery').checked; s.pause_on_load = $('s-load').checked; s.load_threshold = Number($('s-threshold').value);
  s.keep_awake = $('s-awake').checked; s.autostart = $('s-autostart').checked; s.show_on_autostart = $('s-autostart-show').checked; s.country = $('p-country').value; s.server_url = $('s-server').value;
  s.alloc = readAlloc();
  if (devTouched) { s.dev_cores = Number($('s-dev-cores').value) || 0; s.dev_manual = true; s.dev_ask = false; }
  const gpuFor = $('s-gpu-target').value;
  s.gpu_target = gpuFor && gpuFor !== primaryKey(s) ? gpuFor : null;
  if (!s.address && s.alloc.some((x) => x.target === 'self')) s.address = $('split-address').value.trim().toUpperCase();
  $('split-error').hidden = true;
  if (assigned(s.alloc, devShown(s, s.threads)) > s.threads) {
    $('split-error').textContent = t('err.split_cores'); $('split-error').hidden = false; showSettingsTab('recipients'); return;
  }
  // Wieder 6 oder mehr Kerne frei und der Entwickler-Kern war automatisch weggefallen: nachfragen
  if (needsDevQuestion(s)) { s.dev_ask = false; if (await askDev(s.threads)) s.dev_cores = 1; }
  try {
    state.settings = await invoke('save_settings', { settings: s });
  } catch (e) {
    $('split-error').textContent = t(`err.${e}`) !== `err.${e}` ? t(`err.${e}`) : String(e);
    $('split-error').hidden = false;
    return;
  }
  if (profileBody) {
    try { await invoke('update_profile', { body: profileBody }); } catch (e) { alert(e); }
  }
  lang = state.settings.language; applyI18n(); fillCountries(); loadSettings();
  $('saved').hidden = false; setTimeout(() => { $('saved').hidden = true; }, 2000);
  syncServers();
});

// „Für wen“ auf alle Rechner mit Haken „Wie dieser PC“ übertragen (Auswahl unter „Meine Rechner“). Die App meldet
// einen Rechner nur neu an, wenn sich der Empfänger ändert; Aufteilung und Entwickler-Anteil werden einfach gesetzt.
async function syncServers() {
  $('sync-msg').hidden = true;
  let r;
  try { r = await invoke('servers_sync'); } catch (e) { r = { ok: 0, fail: 1, error: e }; }
  if (!r.ok && !r.fail) return; // kein Rechner mit Haken
  $('sync-msg').hidden = false;
  $('sync-msg').className = r.fail ? 'warntext small' : 'accent small';
  $('sync-msg').textContent = t(r.fail ? 'sync.partly' : 'sync.done').replace('{ok}', r.ok).replace('{fail}', r.fail);
}
// Fingerabdruck von „Für wen“ dieses PCs: Ein Server wird je Stand höchstens einmal automatisch angeglichen.
function recipientPrint(s) { return JSON.stringify([s.mode, s.address, s.project_id, s.alloc, s.dev_cores, s.gpu_target, s.server_url]); }
const syncTried = {};
// Weicht ein erreichbarer Rechner mit Haken „Wie dieser PC“ ab (z. B. weil er beim Speichern aus war), gleicht die App ihn nach.
async function autoSyncServers() {
  if (!state.settings?.onboarded) return false;
  const print = recipientPrint(state.settings);
  const due = servers.filter((s) => s.followPc && srvStatus[s.id]?.ok && srvStatus[s.id].v.differs?.length && syncTried[s.id] !== print);
  for (const s of due) {
    syncTried[s.id] = print;
    try { await invoke('server_setup_like_pc', { id: s.id }); srvStatus[s.id] = { ok: true, v: await invoke('server_status', { id: s.id }) }; } catch { /* nächster Stand versucht es wieder */ }
  }
  return due.length > 0;
}
// Abweichungen von diesem PC in Worten, z. B. „Aufteilung, Entwickler-Anteil“
function differsText(list) { return list.map((k) => t(`diff.${k}`)).join(', '); }

$('make-code').addEventListener('click', async () => {
  try { const r = await invoke('transfer_code'); $('code-out').textContent = `${r.code} – ${t('set.code_valid')}`; } catch (e) { $('code-out').textContent = e; }
});
$('claim').addEventListener('click', async () => {
  try { await invoke('claim', { code: $('claim-code').value }); loadSettings(); } catch (e) { alert(e); }
});
$('change-mode').addEventListener('click', () => startOnboarding(3));

// ---------- Erste Einrichtung ----------
let projectList = [];
function obStep(n) { n = Number(n); document.querySelectorAll('.ob-step').forEach((s) => { s.hidden = s.dataset.step !== String(n); }); if (n === 2) renderHw(); if (n === 3) loadProjects(); }
document.querySelectorAll('[data-next]').forEach((b) => b.addEventListener('click', () => obStep(b.dataset.next)));
$('ob-lang').addEventListener('change', (e) => { lang = e.target.value; state.settings.language = lang; applyI18n(); });

function renderHw() {
  const hw = state.hardware;
  const ul = $('hw-list'); ul.replaceChildren();
  for (const line of [`${t('ob.cpu')}: ${hw.cores} ${t('start.cores')}, AVX2 ${hw.avx2 ? '✓' : '✗'}`, `${t('ob.ram')}: ${hw.ram_gb} GB`, `${hw.os} (${hw.arch})`]) {
    const li = document.createElement('li'); li.textContent = line; ul.appendChild(li);
  }
  $('hw-result').textContent = hw.supported ? `${t('ob.ok')} ${hw.hint ? t(hw.hint) : ''}` : t(hw.problem);
  $('hw-result').className = hw.supported ? 'accent' : 'alert';
  // Ungeeigneter PC: trotzdem weiter, die App verwaltet dann andere Rechner (Mining hier bleibt aus).
  $('hw-other').hidden = hw.supported;
}

// Projektname statt ID anzeigen; die Liste wird einmal geladen.
let projectNames = null;
function projectName(id) {
  if (!id) return '';
  if (projectNames) return projectNames[id] || id;
  projectNames = {};
  invoke('projects').then((list) => { for (const p of list) projectNames[p.id] = p.name; loadStart(); }).catch(() => {});
  return id;
}

function targetName(key) {
  if (key === 'self') return t('mode.self');
  if (key === 'developer') return t('dev.short');
  return projectName(key);
}
// ---------- Kerne je Empfänger (wie `split.rs`) ----------
const DEV_MIN = 6; // ab so vielen freigegebenen Kernen ist der Entwickler-Kern ab Werk an
function primaryKey(s) { return s.mode === 'self' ? (s.address ? 'self' : null) : s.project_id; }
function assigned(alloc, dev) { return dev + alloc.reduce((a, x) => a + x.cores, 0); }
// Kerne je Empfänger: Entwickler zuerst, dann weitere Empfänger (von hinten gekürzt, wenn es nicht reicht), Rest an den gewählten
function allocate(s, threads) {
  const dev = Math.min(s.dev_cores || 0, threads);
  let free = threads - dev;
  const extra = [];
  for (const a of s.alloc || []) { const c = Math.min(a.cores, free); free -= c; if (c > 0) extra.push([a.target, c]); }
  return [...(free > 0 ? [[primaryKey(s), free]] : []), ...extra, ...(dev > 0 ? [['developer', dev]] : [])];
}
function isSplit(s) { return (s.alloc || []).length > 0 || (s.dev_cores || 0) > 0 || (s.gpu && s.gpu_target); }
// z. B. „Für mich 7 · Solaris 2 · Entwickler 1 · Grafikkarte: Solaris“
function allocText(s) {
  const parts = allocate(s, s.threads).map(([k, c]) => `${targetName(k)} ${c}`);
  if (s.gpu) parts.push(`${t('start.gpu')}: ${targetName(s.gpu_target || primaryKey(s))}`);
  return parts.join(' · ');
}
// Entwickler-Kerne, wie sie nach dem Speichern gelten (Regel aus `Settings::dev_rule`)
let devTouched = false;
function devShown(s, threads) {
  if (devTouched) return Number($('s-dev-cores').value) || 0;
  if (s.dev_manual) return Math.min(s.dev_cores || 0, threads);
  return threads < DEV_MIN ? 0 : Math.min(s.dev_cores || 0, threads);
}
function needsDevQuestion(s) { return !s.dev_manual && !!s.dev_ask && !s.dev_cores && s.threads >= DEV_MIN; }
// Rückfrage „Den Entwickler wieder unterstützen?“; Ergebnis true = ja
function askDev(threads) {
  return new Promise((resolve) => {
    $('dev-ask-text').textContent = t('dev.ask_text').replace('{n}', threads);
    $('dev-modal').hidden = false;
    const done = (yes) => { $('dev-modal').hidden = true; $('dev-yes').onclick = null; $('dev-no').onclick = null; resolve(yes); };
    $('dev-yes').onclick = () => done(true);
    $('dev-no').onclick = () => done(false);
  });
}

// ---------- Aufteilung in den Einstellungen ----------
let splitProjects = [];
async function renderSplit() {
  const s = state.settings;
  try { splitProjects = (await invoke('projects')).filter((p) => !p.developer); } catch { splitProjects = []; }
  devTouched = false;
  const rows = $('split-rows'); rows.replaceChildren();
  // Erste Zeile: der gewählte Empfänger bekommt den Rest (nicht einstellbar)
  const first = document.createElement('div'); first.className = 'split-row primary';
  const name = document.createElement('span'); name.innerHTML = `<strong></strong> <span class="muted small"></span>`;
  name.querySelector('strong').textContent = targetName(primaryKey(s)) || t('srv.not_setup');
  name.querySelector('.muted').textContent = t('split.rest');
  const rest = document.createElement('input'); rest.type = 'number'; rest.id = 'split-rest'; rest.className = 'num rest'; rest.disabled = true;
  first.append(name, rest, document.createElement('span')); rows.appendChild(first);
  for (const a of s.alloc || []) addSplitRow(a.target, a.cores);
  $('s-dev-cores').value = String(devShown(s, curThreads()));
  updateSplit();
  renderSyncInfo();
}
// Kerne laut Regler unter „Wie viel und wann“ (noch nicht gespeichert)
function curThreads() { return Number($('s-threads').value) || state.settings.threads; }
// Wählbare weitere Empfänger: ich selbst (wenn ich nicht schon der gewählte bin) und alle Projekte außer dem gewählten
function splitOptions() {
  const primary = primaryKey(state.settings);
  return [...(primary !== 'self' ? [['self', t('mode.self')]] : []), ...splitProjects.filter((p) => p.id !== primary).map((p) => [p.id, p.name])];
}
// Unter „Für wen“: an wie viele Rechner die Einstellungen beim Speichern gehen
async function renderSyncInfo() {
  let list = servers;
  try { list = await invoke('servers_list'); } catch { /* bisherige Liste */ }
  const n = list.filter((s) => s.followPc).length;
  $('sync-row').hidden = list.length === 0;
  $('sync-info').textContent = n ? t('sync.count').replace('{n}', n).replace('{all}', list.length) : t('sync.none');
}
$('sync-open').addEventListener('click', () => show('servers'));
function addSplitRow(target, cores) {
  const row = document.createElement('div'); row.className = 'split-row extra';
  const sel = document.createElement('select');
  const opts = splitOptions();
  if (target && !opts.some(([v]) => v === target)) opts.push([target, targetName(target)]);
  for (const [v, label] of opts) { const o = document.createElement('option'); o.value = v; o.textContent = label; sel.appendChild(o); }
  if (target) sel.value = target;
  const num = document.createElement('input'); num.type = 'number'; num.min = '1'; num.step = '1'; num.value = String(cores); num.className = 'num';
  const x = document.createElement('button'); x.className = 'btn x'; x.textContent = '×'; x.title = '–';
  x.addEventListener('click', () => { row.remove(); updateSplit(); });
  sel.addEventListener('change', updateSplit); num.addEventListener('input', updateSplit);
  row.append(sel, num, x); $('split-rows').appendChild(row);
}
function readAlloc() {
  return [...document.querySelectorAll('#split-rows .split-row.extra')].map((r) => ({ target: r.querySelector('select').value, cores: Math.max(1, Number(r.querySelector('input').value) || 1) }));
}
function updateSplit() {
  const s = state.settings;
  const n = curThreads();
  const alloc = readAlloc();
  const dev = devShown(s, n);
  const used = assigned(alloc, dev);
  $('split-free').textContent = t('split.free').replace('{n}', n);
  if ($('split-rest')) $('split-rest').value = String(Math.max(0, n - used));
  $('split-sum').textContent = used > n ? t('split.too_many').replace('{used}', used).replace('{n}', n) : `${t('split.sum')}: ${used} / ${n} ${t('split.cores')}`;
  $('split-sum').className = used > n ? 'small warntext' : 'small muted';
  const free = splitOptions().map(([v]) => v).filter((v) => !alloc.some((a) => a.target === v));
  $('split-add').disabled = alloc.length >= 2 || free.length === 0;
  $('split-own').hidden = !(alloc.some((x) => x.target === 'self') && !s.address);
  // Entwickler: Hinweis unter 6 Kernen bzw. Anteil in Prozent
  $('s-dev-cores').max = String(n);
  if (!devTouched) $('s-dev-cores').value = String(dev);
  $('dev-note').textContent = !s.dev_manual && !devTouched && n < DEV_MIN ? t('dev.below').replace('{min}', DEV_MIN) : dev > 0 ? t('dev.share').replace('{pct}', Math.round((dev * 100) / n)) : '';
  // Grafikkarte: ein fester Empfänger aus den gewählten
  $('gpu-for-row').hidden = !$('s-gpu').checked;
  const sel = $('s-gpu-target'); const keep = sel.value || s.gpu_target || primaryKey(s);
  sel.replaceChildren();
  for (const k of [primaryKey(s), ...alloc.map((a) => a.target)].filter(Boolean)) { const o = document.createElement('option'); o.value = k; o.textContent = targetName(k); sel.appendChild(o); }
  sel.value = [...sel.options].some((o) => o.value === keep) ? keep : (primaryKey(s) || '');
}
$('split-add').addEventListener('click', () => {
  const used = new Set(readAlloc().map((x) => x.target));
  const free = splitOptions().map(([v]) => v).find((id) => !used.has(id));
  if (free) { addSplitRow(free, 1); updateSplit(); }
});
$('s-dev-cores').addEventListener('input', () => { devTouched = true; updateSplit(); });
$('s-gpu').addEventListener('change', updateSplit);
$('split-address').addEventListener('input', (e) => {
  const seed = /^[a-z]{55}$/.test(e.target.value.trim());
  $('split-error').hidden = !seed; $('split-error').textContent = seed ? t('err.seed') : '';
});

async function loadProjects() {
  const sel = $('ob-project-sel'); sel.replaceChildren();
  try {
    projectList = await invoke('projects');
    for (const p of projectList) { const o = document.createElement('option'); o.value = p.id; o.textContent = p.name; sel.appendChild(o); }
    showProjectDesc();
  } catch { projectList = []; $('ob-project-desc').textContent = t('err.no_projects'); }
}
function showProjectDesc() {
  const p = projectList.find((x) => x.id === $('ob-project-sel').value);
  $('ob-project-desc').textContent = p ? `${lang === 'de' ? p.description_de || '' : p.description_en || ''} · ${p.address.slice(0, 6)}…${p.address.slice(-4)}` : '';
}
$('ob-project-sel').addEventListener('change', showProjectDesc);
// Für mich und/oder für ein Projekt: beides geht. Bei beidem startet die Aufteilung mit 50 % zu 50 %,
// genauer einstellbar unter Einstellungen > Für wen.
function obWants() { return { self: $('ob-want-self').checked, project: $('ob-want-project').checked }; }
function obUpdate() {
  const w = obWants();
  $('ob-self').hidden = !w.self; $('ob-project').hidden = !w.project; $('ob-both').hidden = !(w.self && w.project);
}
['ob-want-self', 'ob-want-project'].forEach((id) => $(id).addEventListener('change', obUpdate));

// Warnung sofort beim Tippen, falls jemand einen Seed einfügt
$('ob-address').addEventListener('input', (e) => {
  const v = e.target.value.trim();
  const seed = /^[a-z]{55}$/.test(v);
  $('ob-error').hidden = !seed; $('ob-error').textContent = seed ? t('err.seed') : '';
});

$('ob-go').addEventListener('click', async () => {
  const w = obWants();
  const address = $('ob-address').value.trim().toUpperCase();
  const projectId = $('ob-project-sel').value;
  $('ob-error').hidden = true;
  if (!w.self && !w.project) { $('ob-error').hidden = false; $('ob-error').textContent = t('err.pick_one'); return; }
  if (w.project && !projectId) { $('ob-error').hidden = false; $('ob-error').textContent = t('err.no_projects'); return; }
  $('ob-go').disabled = true;
  try {
    // Token zuerst prüfen und hinterlegen: Ist es ungültig, bleibt die Einrichtung auf dieser Seite.
    const token = w.self ? $('ob-token').value.trim() : '';
    if (token) {
      try { await invoke('qli_token_set', { token }); $('ob-token').value = ''; } catch (e) { $('ob-error').hidden = false; $('ob-error').textContent = tokenError(e); return; }
    }
    await invoke('save_settings', { settings: { ...state.settings, language: lang } });
    const mode = w.self ? 'self' : 'project';
    await invoke('setup', { mode, address: w.self ? address : null, projectId: w.self ? null : projectId, supportDev: $('ob-dev').checked });
    if (w.self && w.project) {
      const fresh = await invoke('get_state');
      // Für mich und ein Projekt: die freien Kerne halb und halb (ohne Entwickler-Kern)
      const free = fresh.settings.threads - (fresh.settings.dev_cores || 0);
      if (free >= 2) await invoke('save_settings', { settings: { ...fresh.settings, alloc: [{ target: projectId, cores: Math.floor(free / 2) }] } });
    }
    try { await invoke('servers_sync'); } catch { /* wird unter „Meine Rechner“ nachgeholt */ }
    const done = state.hardware.supported ? 'ob.done_text' : 'ob.done_text_other';
    $('ob-done-text').dataset.i18n = done; $('ob-done-text').textContent = t(done);
    obStep(4);
  } catch (e) {
    const msg = e === 'seed' ? t('err.seed') : e === 'bad_address' ? t('err.bad_address') : `${t('err.server')}: ${e}`;
    $('ob-error').hidden = false; $('ob-error').textContent = msg;
  } finally { $('ob-go').disabled = false; }
});
$('ob-finish').addEventListener('click', async () => { $('onboarding').hidden = true; await refresh(); $('app').hidden = false; showSettingsTab('compute'); show('start'); });

function startOnboarding(step = 1) {
  $('onboarding').hidden = false; $('ob-lang').value = lang; obUpdate(); obStep(step);
}

// ---------- Meine Rechner (gemietete Server) ----------
let servers = [];
const srvStatus = {};
let srvSelected = null;
let srvFilledFor = null;
let srvTimer = null;

// Fehler kommen als kurze Schlüssel, teils mit Details nach ':' (z. B. "arch:aarch64")
function srvErr(e) {
  const [key, ...rest] = String(e).split(':');
  const k = `srv.err.${key}`;
  const txt = t(k);
  if (txt === k) return String(e);
  return rest.length && rest.join(':').trim() ? `${txt} (${rest.join(':').trim()})` : txt;
}
function forText(s) {
  if (!s || !s.onboarded) return t('srv.not_setup');
  if (isSplit(s)) return allocText(s);
  return s.mode === 'self' ? `${t('mode.self')}${s.address ? ` (${s.address.slice(0, 6)}…${s.address.slice(-4)})` : ''}` : projectName(s.project_id);
}

async function loadServers() {
  loadHost();
  servers = await invoke('servers_list');
  renderServers();
  await Promise.all(servers.map(async (s) => {
    try { srvStatus[s.id] = { ok: true, v: await invoke('server_status', { id: s.id }) }; } catch (e) { srvStatus[s.id] = { ok: false, err: e }; }
  }));
  await autoSyncServers();
  renderServers();
  if (srvSelected) renderDetail();
}

function cell(text, cls) { const td = document.createElement('td'); td.textContent = text; if (cls) td.className = cls; return td; }

// Haken „Wie dieser PC“: bekommt der Rechner beim Speichern „Für wen“ von diesem PC?
function followCell(s) {
  const td = cell('', 'center');
  const box = document.createElement('input'); box.type = 'checkbox'; box.checked = !!s.followPc; box.title = t('srv.follow_hint');
  box.addEventListener('click', (e) => e.stopPropagation());
  box.addEventListener('change', () => setFollow(s.id, box.checked));
  td.appendChild(box);
  return td;
}
// Haken setzen; neu gesetzt, wird der Rechner gleich angeglichen.
async function setFollow(id, follow) {
  try { servers = await invoke('server_follow_pc', { id, follow }); } catch (e) { alert(srvErr(e)); }
  if (follow && srvStatus[id]?.ok && srvStatus[id].v.differs?.length) {
    try { await invoke('server_setup_like_pc', { id }); srvStatus[id] = { ok: true, v: await invoke('server_status', { id }) }; } catch (e) { if (id === srvSelected) detailMsg(srvErr(e), false); }
  }
  renderServers(); renderDetail();
}

function renderServers() {
  const body = $('srv-body'); body.replaceChildren();
  const pc = state.status || {};
  let running = pc.running ? 1 : 0; let rate = pc.rate || 0; let cores = pc.running ? pc.threads : 0;
  // Dieser PC zuerst
  const me = document.createElement('tr');
  me.append(cell('–', 'center'), cell(t('srv.this_pc')), cell('–'), cell(reasonText(pc), pc.running ? 'accent' : 'off'),
    cell(pc.running ? String(pc.threads) : '0', 'num'), cell(pc.rate != null ? `${Math.round(pc.rate)} it/s` : '–', 'num'), cell(forText(state.settings)));
  me.addEventListener('click', () => show('start'));
  body.appendChild(me);
  for (const s of servers) {
    const st = srvStatus[s.id];
    const tr = document.createElement('tr');
    if (s.id === srvSelected) tr.className = 'selected';
    let stateTxt = t('srv.loading'); let cls = 'off'; let c = '–'; let r = '–'; let who = '–'; let diff = [];
    if (st && st.ok) {
      const x = st.v.status;
      stateTxt = st.v.settings.enabled ? reasonText(x) : t('status.paused_user');
      cls = x.running ? 'accent' : 'off';
      if (x.error && !x.running && st.v.settings.enabled) { stateTxt = t('srv.miner_error'); cls = 'bad'; }
      if (x.miner_target && x.miner_version && x.miner_target !== x.miner_version) stateTxt += ` · ${t('miner.updating_short')}`;
      c = x.running ? String(x.threads) : '0';
      r = x.rate != null ? `${Math.round(x.rate)} it/s` : '–';
      who = forText(st.v.settings);
      diff = st.v.differs || [];
      if (x.running) { running += 1; rate += x.rate || 0; cores += x.threads; }
    } else if (st) { stateTxt = srvErr(st.err); cls = 'bad'; }
    const whoCell = cell(who);
    if (diff.length) {
      // Hinweis, wenn der Rechner bei „Für wen“ anders eingestellt ist als dieser PC. Ohne Haken ist das gewollt: nur neutral.
      const mark = document.createElement('span'); mark.className = s.followPc ? 'differs' : 'differs neutral';
      mark.textContent = `≠ ${t('srv.this_pc')}`; mark.title = `${t('srv.differs')} ${differsText(diff)}`;
      whoCell.appendChild(mark);
    }
    tr.append(followCell(s), cell(s.name), cell(`${s.host} · ${t(s.kind === 'lan' ? 'srv.kind_lan' : 'srv.kind_ssh')}`, 'wrap'), cell(stateTxt, cls), cell(c, 'num'), cell(r, 'num'), whoCell);
    tr.addEventListener('click', () => { srvSelected = s.id; srvFilledFor = null; renderServers(); renderDetail(); });
    body.appendChild(tr);
  }
  $('srv-total').textContent = String(1 + servers.length);
  $('srv-running').textContent = String(running);
  $('srv-rate').textContent = rate ? `${fmtNum(Math.round(rate))} it/s` : '–';
  $('srv-cores').textContent = String(cores);
}

function renderDetail() {
  const s = servers.find((x) => x.id === srvSelected);
  $('srv-detail').hidden = !s;
  if (!s) return;
  const st = srvStatus[s.id];
  $('d-title').textContent = s.name;
  $('d-msg').hidden = true;
  $('d-body').hidden = !(st && st.ok);
  $('d-error').hidden = !(st && !st.ok);
  const lan = s.kind === 'lan';
  $('d-when-idle').hidden = !lan;
  $('d-remove-hint').dataset.i18n = lan ? 'srv.remove_hint_lan' : 'srv.remove_hint'; $('d-remove-hint').textContent = t($('d-remove-hint').dataset.i18n);
  if (st && !st.ok) {
    const hint = st.err === 'unreachable' ? ` ${t(lan ? 'srv.unreachable_hint_lan' : 'srv.unreachable_hint').replace('{port}', s.port)}` : '';
    $('d-error').textContent = srvErr(st.err) + hint;
  }
  $('d-info').textContent = `${s.host} · ${t('srv.port')} ${s.port}`;
  if (!st || !st.ok) return;
  const v = st.v; const x = v.status; const hw = v.hardware;
  // Name beim Pool: Jeder Rechner hat einen eigenen, auch wenn alle an dieselbe Qubic-Adresse auszahlen
  const alias = v.device?.alias ? ` · ${t('srv.pool_name')} ${v.device.alias}` : '';
  $('d-info').textContent = `${s.host} · ${v.hostname || ''} · ${hw.cores} ${t('start.cores')}, ${hw.ram_gb} GB · ${t('srv.version')} ${v.version}${alias}`;
  $('d-dot').classList.toggle('on', x.running);
  $('d-state').textContent = `${v.settings.enabled ? reasonText(x) : t('status.paused_user')}${x.running ? ` · ${x.threads} ${t('start.cores')}${x.gpu ? ` + ${t('start.gpu')}` : ''}` : ''}${x.rate != null ? ` · ${Math.round(x.rate)} it/s` : ''}`;
  // GPU-Schalter nur bei Rechnern, deren App ihn kennt (ab dieser Version meldet sie die Grafikkarten)
  const gpuFound = gpuText(hw);
  $('d-gpu-row').hidden = gpuFound == null;
  $('d-gpu-found').textContent = gpuFound || '';
  if (x.error) { $('d-error').hidden = false; $('d-error').textContent = x.error.includes('AH_SIGNING_PUBKEY') || x.error.includes('Prüfschlüssel') ? t('err.no_key') : backendMsg(x.error); }
  $('d-toggle').textContent = v.settings.enabled ? t('btn.pause') : t('btn.resume');
  $('d-miner').textContent = `${t('info.miner')}: ${minerVersionText(x)}`;
  $('d-miner').className = x.miner_target && x.miner_version && x.miner_target !== x.miner_version ? 'small warntext' : 'small';
  $('d-for').textContent = forText(v.settings);
  const diff = v.differs || [];
  $('d-differs').hidden = diff.length === 0;
  $('d-differs').className = s.followPc ? 'warntext small' : 'muted small';
  $('d-differs').textContent = diff.length ? `${t('srv.differs')} ${differsText(diff)}. ${t(s.followPc ? 'srv.differs_auto' : 'srv.differs_fix')}` : '';
  $('d-follow').checked = !!s.followPc;
  if (srvFilledFor !== s.id) {
    // Formular nur beim Auswählen füllen, damit das Abfragen alle 15 s keine Eingaben überschreibt
    srvFilledFor = s.id;
    $('d-threads').max = String(hw.cores); $('d-threads').value = String(v.settings.threads);
    $('d-cores-val').textContent = `${v.settings.threads} / ${hw.cores}`;
    $('d-gpu').checked = !!v.settings.gpu;
    const when = v.settings.when === 'idle' && !lan ? 'always' : v.settings.when;
    document.querySelectorAll('input[name=d-when]').forEach((r) => { r.checked = r.value === when; });
    $('d-from').value = v.settings.schedule_from; $('d-to').value = v.settings.schedule_to;
    $('d-dev-cores').max = String(v.settings.threads); $('d-dev-cores').value = String(v.settings.dev_cores || 0);
    $('d-name').value = s.name;
    $('d-log').textContent = '';
  }
}
// Tabs im Panel eines anderen Rechners: dieselben Bereiche wie bei „Einstellungen“
document.querySelectorAll('.tab[data-dtab]').forEach((b) => b.addEventListener('click', () => showDetailTab(b.dataset.dtab)));
function showDetailTab(name) {
  document.querySelectorAll('.tab[data-dtab]').forEach((x) => x.classList.toggle('active', x.dataset.dtab === name));
  document.querySelectorAll('.dtab-panel').forEach((p) => { p.hidden = p.dataset.dtab !== name; });
  $('d-save-bar').hidden = name === 'info'; // Info: Name und Protokoll haben eigene Knöpfe
}
$('d-threads').addEventListener('input', (e) => { $('d-cores-val').textContent = `${e.target.value} / ${e.target.max}`; });
$('d-close').addEventListener('click', () => { srvSelected = null; renderServers(); renderDetail(); });

// Gemieteter Server: immer volle Leistung, ohne Leerlauf- und Akku-Erkennung. Ein PC im Netzwerk behält sein Verhalten.
// Die Grafikkarte hängt dort nicht am Leerlauf (den gibt es ohne Bildschirm nicht).
function serverOnly(s, kind) { if (kind !== 'lan') { s.two_stage = false; s.pause_on_battery = false; s.gpu_idle_only = false; if (s.when === 'idle') s.when = 'always'; } return s; }
function detailSettings(base) {
  const s = { ...base };
  s.threads = Number($('d-threads').value);
  if (!$('d-gpu-row').hidden) s.gpu = $('d-gpu').checked;
  s.when = document.querySelector('input[name=d-when]:checked')?.value || 'always';
  serverOnly(s, servers.find((x) => x.id === srvSelected)?.kind);
  s.schedule_from = $('d-from').value || '22:00'; s.schedule_to = $('d-to').value || '07:00';
  // Entwickler-Kerne: nur wenn hier geändert, gelten sie als selbst eingestellt
  const dev = Number($('d-dev-cores').value) || 0;
  if (dev !== (base.dev_cores || 0)) { s.dev_cores = dev; s.dev_manual = true; s.dev_ask = false; }
  s.two_stage = false; // wie bei diesem PC: keine zweite Stufe mehr
  return s;
}
function detailMsg(text, ok = true) { $('d-msg').hidden = false; $('d-msg').className = ok ? 'accent small' : 'warntext small'; $('d-msg').textContent = text; }

$('d-save').addEventListener('click', async () => {
  const st = srvStatus[srvSelected]; if (!st?.ok) return;
  try {
    const next = detailSettings(st.v.settings);
    if (needsDevQuestion(next)) { next.dev_ask = false; if (await askDev(next.threads)) next.dev_cores = 1; }
    st.v.settings = await invoke('server_settings', { id: srvSelected, settings: next });
    detailMsg(t('set.saved'));
  } catch (e) { detailMsg(t(`err.${e}`) !== `err.${e}` ? t(`err.${e}`) : srvErr(e), false); }
});
// Zeitplan und Entwickler-Anteil auf alle anderen erreichbaren Server übertragen (Kerne bleiben je Server)
$('d-apply-all').addEventListener('click', async () => {
  const st = srvStatus[srvSelected]; if (!st?.ok) return;
  const src = detailSettings(st.v.settings);
  let ok = 0; let fail = 0;
  for (const s of servers) {
    const o = srvStatus[s.id];
    if (!o?.ok) { if (s.id !== srvSelected) fail += 1; continue; }
    const merged = serverOnly({ ...o.v.settings, when: src.when, schedule_from: src.schedule_from, schedule_to: src.schedule_to, dev_cores: src.dev_cores, dev_manual: src.dev_manual, dev_ask: src.dev_ask }, s.kind);
    if (s.id === srvSelected) merged.threads = src.threads;
    try { o.v.settings = await invoke('server_settings', { id: s.id, settings: merged }); ok += 1; } catch { fail += 1; }
  }
  detailMsg(t('srv.applied').replace('{ok}', ok).replace('{fail}', fail), fail === 0);
});
$('d-toggle').addEventListener('click', async () => {
  const st = srvStatus[srvSelected]; if (!st?.ok) return;
  try { await invoke('server_enabled', { id: srvSelected, enabled: !st.v.settings.enabled }); st.v.settings.enabled = !st.v.settings.enabled; renderDetail(); renderServers(); } catch (e) { detailMsg(srvErr(e), false); }
});
$('d-follow').addEventListener('change', (e) => setFollow(srvSelected, e.target.checked));
$('d-like-pc').addEventListener('click', async () => {
  $('d-like-pc').disabled = true;
  try { await invoke('server_setup_like_pc', { id: srvSelected }); detailMsg(t('srv.setup_done')); await loadServers(); } catch (e) { detailMsg(srvErr(e), false); } finally { $('d-like-pc').disabled = false; }
});
$('d-miner-check').addEventListener('click', async () => {
  try { await invoke('server_miner_check', { id: srvSelected }); detailMsg(t('miner.check_sent')); } catch (e) { detailMsg(srvErr(e), false); }
});
$('d-rename').addEventListener('click', async () => { servers = await invoke('server_rename', { id: srvSelected, name: $('d-name').value }); renderServers(); renderDetail(); });
document.querySelector('#srv-detail details').addEventListener('toggle', async (e) => {
  if (!e.target.open) return;
  try { $('d-log').textContent = (await invoke('server_log', { id: srvSelected })).join('\n'); } catch (err) { $('d-log').textContent = srvErr(err); }
});
$('d-remove').addEventListener('click', async () => {
  const lan = servers.find((x) => x.id === srvSelected)?.kind === 'lan';
  if (!confirm(t('srv.remove_confirm'))) return;
  const r = await invoke('server_remove', { id: srvSelected });
  if (!r.unpaired) alert(t(lan ? 'srv.removed_offline_lan' : 'srv.removed_offline'));
  srvSelected = null; await loadServers(); renderDetail();
});

// ---------- Server hinzufügen ----------
const ADD_STEPS = ['connect', 'check', 'upload', 'files', 'pair', 'firewall', 'start', 'verify', 'setup'];
let addAuth = 'password';
let addHostKey = null;
function addStep(n) { document.querySelectorAll('#add-modal .add-step').forEach((el) => { el.hidden = el.dataset.step !== String(n); }); }
function closeAdd() {
  $('add-modal').hidden = true;
  ['add-password', 'add-key-pass', 'add-sudo'].forEach((id) => { $(id).value = ''; }); // Passwörter nicht im Formular stehen lassen
}
$('srv-add').addEventListener('click', () => { addStep(0); $('add-modal').hidden = false; });
$('add-kind-next').addEventListener('click', () => {
  if (document.querySelector('input[name=add-kind]:checked').value === 'ssh') { $('add-error1').hidden = true; addStep(1); return; }
  $('lan-result').hidden = true; $('lan-pair').hidden = false; $('lan-back').hidden = false; $('lan-done').hidden = true;
  addStep('lan');
});

// PC im eigenen Netzwerk: Rechnername (oder IP) und Code eingeben, den der andere PC anzeigt
function lanResult(text, cls) { $('lan-result').hidden = false; $('lan-result').className = cls; $('lan-result').textContent = text; }
$('lan-pair').addEventListener('click', async () => {
  const host = $('lan-host').value.trim(); const code = $('lan-code').value.trim();
  if (!host) return lanResult(t('srv.err.bad_host'), 'alert');
  if (!code) return lanResult(t('srv.err.bad_code_format'), 'alert');
  $('lan-pair').disabled = true; lanResult(t('lan.pairing'), 'muted');
  try {
    const r = await invoke('lan_add', { req: { name: $('lan-name').value.trim(), host, code } });
    if (r.setupError) lanResult(`${t('lan.paired_not_setup')} ${srvErr(r.setupError)}`, 'warntext');
    else lanResult(t('lan.success').replace('{name}', r.server.name), 'accent');
    ['lan-code', 'lan-host', 'lan-name'].forEach((id) => { $(id).value = ''; });
    $('lan-pair').hidden = true; $('lan-back').hidden = true; $('lan-done').hidden = false;
    srvSelected = r.server.id; srvFilledFor = null;
  } catch (e) {
    lanResult(srvErr(e) + (e === 'unreachable' ? ` ${t('lan.unreachable_hint')}` : ''), 'alert');
  } finally { $('lan-pair').disabled = false; }
});
document.querySelectorAll('[data-add-close]').forEach((b) => b.addEventListener('click', () => { closeAdd(); if (srvTimer) loadServers(); }));
document.querySelectorAll('[data-add-step]').forEach((b) => b.addEventListener('click', () => addStep(b.dataset.addStep)));
document.querySelectorAll('.tab[data-auth]').forEach((b) => b.addEventListener('click', () => {
  addAuth = b.dataset.auth;
  document.querySelectorAll('.tab[data-auth]').forEach((x) => x.classList.toggle('active', x === b));
  $('add-auth-password').hidden = addAuth !== 'password'; $('add-auth-key').hidden = addAuth !== 'key';
}));
function addError(e) { $('add-error1').hidden = false; $('add-error1').textContent = e; }

$('add-connect').addEventListener('click', async () => {
  $('add-error1').hidden = true;
  if (!$('add-tos').checked) return addError(t('add.tos_missing'));
  const host = $('add-host').value.trim();
  if (!host) return addError(t('srv.err.bad_host'));
  if (addAuth === 'password' && !$('add-password').value) return addError(t('add.password_missing'));
  $('add-connect').disabled = true;
  try {
    addHostKey = await invoke('ssh_host_key', { host, sshPort: Number($('add-ssh-port').value) || 22 });
    $('add-hostkey').textContent = addHostKey;
    addStep(2);
  } catch (e) { addError(srvErr(e)); } finally { $('add-connect').disabled = false; }
});

function renderAddSteps(current, failed) {
  const ul = $('add-steps'); ul.replaceChildren();
  const idx = ADD_STEPS.indexOf(current);
  ADD_STEPS.forEach((k, i) => {
    const li = document.createElement('li');
    li.textContent = t(`add.step.${k}`);
    li.className = i < idx || current === 'done' ? 'done' : i === idx ? (failed ? 'todo' : 'now') : 'todo';
    ul.appendChild(li);
  });
}
listen('server-install', (e) => {
  const step = e.payload.step === 'user' ? 'files' : e.payload.step === 'checked' ? 'check' : e.payload.step;
  if (ADD_STEPS.includes(step)) renderAddSteps(step);
});

$('add-install').addEventListener('click', async () => {
  const req = {
    name: $('add-name').value.trim(),
    host: $('add-host').value.trim(),
    sshPort: Number($('add-ssh-port').value) || 22,
    user: $('add-user').value.trim() || 'root',
    auth: addAuth === 'password' ? { kind: 'password', password: $('add-password').value } : { kind: 'key', path: $('add-key-path').value.trim(), passphrase: $('add-key-pass').value || null },
    sudoPassword: addAuth === 'key' ? ($('add-sudo').value || null) : null,
    hostKey: addHostKey,
    firewall: document.querySelector('input[name=add-fw]:checked').value,
  };
  addStep(3); renderAddSteps('connect');
  $('add-result').textContent = ''; $('add-result').className = '';
  $('add-done').disabled = true; $('add-retry').hidden = true;
  try {
    const r = await invoke('server_add', { req });
    ['add-password', 'add-key-pass', 'add-sudo'].forEach((id) => { $(id).value = ''; });
    renderAddSteps(r.reachable && !r.setupError ? 'done' : r.reachable ? 'setup' : 'verify', true);
    const lines = [];
    if (!r.reachable) { lines.push(t('add.unreachable').replace('{port}', r.server.port)); $('add-result').className = 'warntext'; }
    else if (r.setupError) { lines.push(`${t('add.setup_failed')} ${srvErr(r.setupError)}`); $('add-result').className = 'warntext'; }
    else { lines.push(t('add.success')); $('add-result').className = 'accent'; }
    if (r.firewall === 'opened' || r.firewall === 'opened_ip') lines.push(t('add.fw_opened'));
    if (r.probe && r.probe.ramGb < 15) lines.push(t('hw.low_ram'));
    $('add-result').textContent = lines.join(' ');
    srvSelected = r.server.id; srvFilledFor = null;
  } catch (e) {
    $('add-result').className = 'alert';
    $('add-result').textContent = srvErr(e);
    $('add-retry').hidden = false;
    document.querySelectorAll('#add-steps li.now').forEach((li) => { li.className = 'todo'; });
  } finally { $('add-done').disabled = false; }
});

// ---------- Dieser PC: von einem anderen PC im eigenen Netzwerk steuern lassen ----------
let pairTimer = null;
let pairOwners = 0;
let pairFromOnboarding = false;

function hostErr(e) {
  const [key, port] = String(e).split('|');
  return key === 'port_in_use' ? t('host.err.port_in_use').replace('{port}', port) : String(e);
}
function renderHost(h) {
  $('h-enabled').checked = !!h.enabled;
  $('h-error').hidden = !h.error;
  if (h.error) $('h-error').textContent = hostErr(h.error);
  $('h-info').textContent = !h.enabled ? t('host.off')
    : t(h.running ? 'host.running' : 'host.not_running').replace('{name}', h.name || h.address || '–').replace('{port}', h.port);
  const owners = h.owners || [];
  $('h-owners-box').hidden = owners.length === 0;
  const body = $('h-owners'); body.replaceChildren();
  for (const o of owners) {
    const tr = document.createElement('tr');
    const td = document.createElement('td'); td.className = 'num';
    const b = document.createElement('button'); b.className = 'btn danger'; b.textContent = t('host.remove');
    b.addEventListener('click', async () => {
      if (!confirm(t('host.remove_confirm').replace('{name}', o.name))) return;
      try { renderHost(await invoke('host_remove_owner', { key: o.key })); } catch (e) { $('h-error').hidden = false; $('h-error').textContent = String(e); }
    });
    td.appendChild(b);
    tr.append(cell(o.name), cell(`${t('host.since')} ${new Date(o.added * 1000).toLocaleDateString(lang)}`, 'muted'), td);
    body.appendChild(tr);
  }
}
async function loadHost() { try { renderHost(await invoke('host_status')); } catch { /* Karte bleibt, wie sie ist */ } }
$('h-enabled').addEventListener('change', async (e) => {
  try { renderHost(await invoke('host_set_enabled', { enabled: e.target.checked })); } catch (err) { $('h-error').hidden = false; $('h-error').textContent = hostErr(err); }
});
$('h-pair').addEventListener('click', () => openPair(false));

// Dialog mit Code: fragt alle 2 s nach, ob ein PC gekoppelt hat (und im Ersteinrichten, ob er diesen PC eingerichtet hat)
function pairResult(text, cls) { $('pm-result').hidden = false; $('pm-result').className = cls; $('pm-result').textContent = text; }
function showPairLeft(h) { $('pm-left').textContent = h.pairingLeft ? t('pair.left').replace('{min}', Math.ceil(h.pairingLeft / 60)) : t('pair.expired'); }
async function newPairCode() {
  $('pm-result').hidden = true;
  try {
    const h = await invoke('host_pair_start');
    pairOwners = (h.owners || []).length;
    $('pm-code').textContent = h.code; $('pm-name').textContent = h.name || '–'; $('pm-address').textContent = h.address || '–';
    showPairLeft(h); renderHost(h);
  } catch (e) { $('pm-code').textContent = '–'; pairResult(hostErr(e), 'alert'); }
}
async function openPair(fromOnboarding) {
  pairFromOnboarding = fromOnboarding;
  $('pair-modal').hidden = false;
  await newPairCode();
  clearInterval(pairTimer); pairTimer = setInterval(pollPair, 2000);
}
async function pollPair() {
  let h; try { h = await invoke('host_status'); } catch { return; }
  renderHost(h);
  const owners = h.owners || [];
  if (owners.length > pairOwners) {
    pairOwners = owners.length;
    const newest = owners.reduce((a, b) => (b.added > a.added ? b : a));
    pairResult(t(pairFromOnboarding ? 'pair.done_wait' : 'pair.done').replace('{name}', newest.name), 'accent');
    $('pm-code').textContent = '–'; $('pm-left').textContent = '';
  } else if ($('pm-code').textContent !== '–') showPairLeft(h);
  if (pairFromOnboarding) {
    // Der andere PC hat „Für wen“ übertragen: Die Einrichtung hier ist damit fertig
    const s = await invoke('get_state');
    if (s.settings.onboarded && s.device) {
      await closePair();
      $('onboarding').hidden = true; await refresh(); $('app').hidden = false; show('start');
    }
  }
}
async function closePair() {
  clearInterval(pairTimer); pairTimer = null;
  $('pair-modal').hidden = true;
  try { renderHost(await invoke('host_pair_stop')); } catch { /* nichts zu beenden */ }
}
$('pm-close').addEventListener('click', closePair);
$('pm-new').addEventListener('click', newPairCode);
$('ob-remote').addEventListener('click', async () => {
  try { await invoke('save_settings', { settings: { ...state.settings, language: lang } }); } catch { /* Sprache später */ }
  openPair(true);
});

// ---------- Start der Oberfläche ----------
async function refresh() {
  state = await invoke('get_state');
  lang = state.settings.language;
  applyI18n();
  renderStatus(state.status);
  loadStart();
}

(async function init() {
  window.NeuralViz?.create($('viz-home'), { compact: true });
  window.NeuralViz?.create($('viz-full'), { hover: true });
  const brainOpts = { text: t, num: fmtNum };
  window.BrainViz?.create($('brain-home'), { ...brainOpts, compact: true, legend: $('viz-legend-home') });
  window.BrainViz?.create($('brain-full'), { ...brainOpts, legend: $('viz-legend') });
  let vizMode = null; let vizStyle = null;
  try { vizMode = localStorage.getItem('ah.vizMode'); vizStyle = localStorage.getItem('ah.vizStyle'); } catch { /* Standard */ }
  setVizStyle(vizStyle);
  setVizMode(vizMode);
  try { appVersion = (await invoke('app_info')).version; } catch { /* ältere Version ohne diesen Befehl */ }
  fillCountries();
  await refresh();
  if (!state.settings.onboarded || !state.device) {
    if (!state.settings.onboarded) lang = (navigator.language || 'de').startsWith('de') ? 'de' : 'en';
    applyI18n();
    startOnboarding(1);
  } else {
    $('app').hidden = false;
    startLive();
  }
  await listen('status', (e) => { state.status = e.payload; recordRate(e.payload); renderStatus(e.payload); });
  await listen('payout', () => refresh());
  setInterval(loadStart, 60_000);
  // Neue App-Version: beim Start und danach jede Stunde (die App läuft oft tagelang im Hintergrund)
  checkAppUpdate();
  setInterval(checkAppUpdate, 3600_000);
  // Neuer qli-Client: wie die App selbst alle 10 Minuten (die Installation läuft unabhängig davon im Hintergrund)
  checkMinerLatest();
  setInterval(checkMinerLatest, 600_000);
})();
