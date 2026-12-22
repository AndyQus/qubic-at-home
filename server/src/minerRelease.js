// Neue Versionen des qli-Clients erkennen (nur zur Information).
//
// Der Server gibt eine neue Version NICHT selbst frei: Welche Version die Apps laden, steht allein im
// signierten Miner-Verzeichnis (config/miner.json). Freigeben: `npm run miner:release` beim Prüfer.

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

// Mittwochs ab 08:00 UTC bis Tagesende: Epochenwechsel um 12:00 UTC, Pflicht-Versionen kommen meist kurz
// davor oder einige Stunden danach. Dann alle 10 Minuten prüfen, sonst stündlich.
export function checkIntervalSeconds(date = new Date()) {
  return date.getUTCDay() === 3 && date.getUTCHours() >= 8 ? 600 : 3600;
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
  };
}
