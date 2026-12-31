import { readFileSync } from 'node:fs';

// Öffentlicher Schlüssel der Projektliste: aus PROJECTS_PUBLIC_KEY, sonst aus der Datei, die mit
// der signierten Liste im Image liegt. So läuft das veröffentlichte Image auch ohne jede Umgebungsvariable.
function publicKey(env) {
  if (env.PROJECTS_PUBLIC_KEY) return env.PROJECTS_PUBLIC_KEY.trim();
  try {
    return readFileSync(env.PROJECTS_PUBLIC_KEY_FILE || '/config/signing-pubkey.txt', 'utf8').trim();
  } catch {
    return '';
  }
}

// Alle Einstellungen kommen aus Umgebungsvariablen (siehe .env.example).
export function loadConfig(env = process.env) {
  return {
    port: Number(env.PORT || 8080),
    dbPath: env.DB_PATH || '/data/qubic-at-home.db',
    rpcUrl: (env.QUBIC_RPC_URL || 'https://rpc.qubic.org').replace(/\/$/, ''),
    priceUrl: (env.PRICE_URL || 'https://report.qubic.tools').replace(/\/$/, ''),
    ecbUrl: env.ECB_URL || 'https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml',
    poolAdapter: env.POOL_ADAPTER || 'qubicli',
    projectsFile: env.PROJECTS_FILE || '/config/projects.json',
    minerFile: env.MINER_FILE || '/config/miner.json',
    pendingProjectsFile: env.PENDING_PROJECTS_FILE || '/config/projects-pending.json',
    projectsPublicKey: publicKey(env),
    // Link, unter dem die Community neue Projekte vorschlagen kann. Leer = öffentliches Repository, "off" = kein Link.
    projectSubmitUrl: env.PROJECT_SUBMIT_URL === 'off' ? '' : env.PROJECT_SUBMIT_URL || 'https://github.com/AndyQus/qubic-at-home',
    pollSeconds: Number(env.POLL_SECONDS || 60),
    // Neue qli-Versionen direkt von GitHub an die Apps weitergeben (ohne `npm run miner:release`). "off" = nur signiert.
    minerAuto: env.MINER_AUTO !== 'off',
    activeMinutes: Number(env.ACTIVE_MINUTES || 15),
    // Weltkarte: wer in diesem Zeitraum bestätigte Arbeit geliefert hat, zählt für sein Land.
    mapHours: Number(env.MAP_HOURS || 24),
    pollers: env.POLLERS !== 'off',
    // Reverse Proxy (z. B. Caddy/nginx vor qubic-at-home.qubic.tools): "auto" glaubt X-Forwarded-For nur,
    // wenn die Verbindung aus einem privaten Netz kommt; "off" nie.
    trustProxy: env.TRUST_PROXY === 'off' ? 'off' : 'auto',
  };
}
