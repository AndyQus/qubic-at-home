// Neue Versionen des qli-Clients erkennen und den Apps automatisch anbieten.
//
// Zwei Wege zur Version, die die Apps laden:
//   1. Das signierte Miner-Verzeichnis (config/miner.json, `npm run miner:release`). Immer gültig.
//   2. Die neueste Version direkt von GitHub (qubic-li/client) mit den Prüfsummen, die GitHub zu jeder Datei
//      angibt. Der Server signiert sie nicht. Die App nimmt sie nur, wenn sie neuer ist als die signierte und
//      jede Datei exakt aus den Releases von qubic-li/client stammt. Ein manipulierter Server kann so keine
//      fremde Datei unterschieben. Abschalten: MINER_AUTO=off.

export const RELEASES_URL = 'https://api.github.com/repos/qubic-li/client/releases/latest';
export const NOTES_URL = 'https://raw.githubusercontent.com/qubic-li/client/main/Releasenotes.md';
const HEADERS = { 'user-agent': 'qubic-at-home-server', accept: 'application/vnd.github+json' };

// Vergleicht Versionen wie "3.14.1.0" und "3.14.1" (fehlende Stellen zählen als 0). Ergebnis <0, 0 oder >0.
export function compareVersions(a, b) {
  const pa = String(a).replace(/^v/, '').split('.').map((n) => parseInt(n, 10) || 0);
  const pb = String(b).replace(/^v/, '').split('.').map((n) => parseInt(n, 10) || 0);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const d = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (d) return d;
  }
  return 0;
}

// Abschnitt "# Version 3.14.0" aus Releasenotes.md. Die Datei nennt die Version ohne vierte Stelle.
export function notesFor(markdown, version) {
  const sections = String(markdown).split(/^#\s+Version\s+/m).slice(1);
  for (const s of sections) {
    const [head, ...rest] = s.split('\n');
    if (compareVersions(head.trim(), version) === 0) return rest.join('\n').trim();
  }
  return '';
}

// qli kennzeichnet Pflicht-Versionen mit "MANDATORY" im Release-Text oder in den Release-Notes.
export const isMandatory = (...texts) => texts.some((t) => /mandatory/i.test(t ?? ''));

// Dateien je Plattform in einem qli-Release
export const WANTED = { 'windows-x64': /-Windows-x64\.zip$/, 'linux-x64': /-Linux-x64\.tar\.gz$/ };
// Versionsnummer, wie qli sie vergibt (3.14.1.0)
export const VERSION_RE = /^\d+(\.\d+){1,3}$/;
// Einzige erlaubte Herkunft automatisch übernommener Dateien (die App prüft dasselbe)
export const downloadPrefix = (version) => `https://github.com/qubic-li/client/releases/download/v${version}/`;

// Mittwochs ab 08:00 UTC bis Tagesende: Epochenwechsel um 12:00 UTC, Pflicht-Versionen kommen meist kurz
// davor oder einige Stunden danach. Dann alle 10 Minuten prüfen, rund um den Wechsel (11:50–13:00) alle
// 2 Minuten, sonst stündlich. Die App fragt den Server im selben Takt.
export function checkIntervalSeconds(date = new Date()) {
  if (date.getUTCDay() !== 3 || date.getUTCHours() < 8) return 3600;
  const min = date.getUTCHours() * 60 + date.getUTCMinutes();
  return min >= 11 * 60 + 50 && min < 13 * 60 ? 120 : 600;
}

// Dateien für Windows und Linux mit der Prüfsumme, die GitHub selbst angibt. null, wenn eine fehlt oder
// nicht aus den Releases von qubic-li/client stammt: dann bleibt es beim signierten Verzeichnis.
export function releaseFiles(rel, version) {
  if (!VERSION_RE.test(version) || rel?.tag_name !== `v${version}`) return null;
  const files = {};
  for (const [platform, re] of Object.entries(WANTED)) {
    const a = (rel.assets || []).find((x) => re.test(x.name ?? ''));
    const sha = /^sha256:([0-9a-f]{64})$/.exec(a?.digest ?? '')?.[1];
    const url = a?.browser_download_url ?? '';
    const rest = url.slice(downloadPrefix(version).length);
    if (!sha || !url.startsWith(downloadPrefix(version)) || !/^[A-Za-z0-9._-]+$/.test(rest)) return null;
    files[platform] = { url, sha256: sha };
  }
  return files;
}

// Automatisch angebotene Version: nur wenn sie neuer ist als die signierte und vollständig ist.
export function autoManifest(release, approvedVersion, enabled = true) {
  if (!enabled || !release?.files || !VERSION_RE.test(release.version ?? '')) return null;
  if (approvedVersion && compareVersions(release.version, approvedVersion) <= 0) return null;
  return { version: release.version, mandatory: release.mandatory === true, files: release.files };
}

// Neueste Version bei GitHub, mit Hinweis, ob qli sie als Pflicht kennzeichnet.
export async function fetchLatestRelease(fetchFn = fetch) {
  const r = await fetchFn(RELEASES_URL, { headers: HEADERS, signal: AbortSignal.timeout(15_000) });
  if (!r.ok) throw new Error(`GitHub antwortet mit ${r.status}`);
  const rel = await r.json();
  if (!rel?.tag_name) throw new Error('GitHub-Antwort ohne Version');
  const version = String(rel.tag_name).replace(/^v/, '');
  let notes = '';
  try {
    const n = await fetchFn(NOTES_URL, { headers: { 'user-agent': HEADERS['user-agent'] }, signal: AbortSignal.timeout(15_000) });
    if (n.ok) notes = notesFor(await n.text(), version);
  } catch { /* Release-Notes sind nur eine Ergänzung */ }
  return {
    version,
    publishedAt: rel.published_at ?? null,
    url: /^https:\/\//.test(rel.html_url ?? '') ? rel.html_url : null,
    mandatory: isMandatory(rel.body, notes),
    notes: notes.slice(0, 2000),
    files: releaseFiles(rel, version),
  };
}
