import { createServer } from 'node:http';
import { loadConfig } from './config.js';
import { openDb } from './db.js';
import { createPoolAdapter } from './pool/index.js';
import { loadProjects, loadMinerManifest, loadPendingProjects } from './projects.js';
import { createApp } from './app.js';
import { startPollers, dropDemoWork } from './pollers.js';

const cfg = loadConfig();
const db = openDb(cfg.dbPath);
const pool = createPoolAdapter(cfg.poolAdapter);
const dropped = dropDemoWork(db, pool);
if (dropped) console.log(`[pool] ${dropped} erfundene Einträge aus dem Demo-Betrieb gelöscht.`);

// Projektliste: beim Start und danach jede Minute neu laden (falls ersetzt).
// Projektliste und Miner-Verzeichnis: beim Start und danach jede Minute neu laden.
let projects = loadProjects(cfg.projectsFile, cfg.projectsPublicKey);
let miner = loadMinerManifest(cfg.minerFile, cfg.projectsPublicKey);
let pending = loadPendingProjects(cfg.pendingProjectsFile, cfg.projectsPublicKey);
setInterval(() => {
  pending = loadPendingProjects(cfg.pendingProjectsFile, cfg.projectsPublicKey);
  projects = loadProjects(cfg.projectsFile, cfg.projectsPublicKey);
  miner = loadMinerManifest(cfg.minerFile, cfg.projectsPublicKey);
}, 60_000);

const server = createServer(createApp({ db, cfg, pool, getProjects: () => projects, getMiner: () => miner, getPending: () => pending }));
server.listen(cfg.port, () => {
  console.log(`Qubic@home-Server läuft auf Port ${cfg.port} (Pool: ${pool.name}${pool.demo ? ', DEMO-Daten' : ''})`);
  console.log(`Projektliste: ${projects.ok ? `${projects.projects.length} geprüfte Projekte` : projects.reason}`);
  console.log(`Miner-Verzeichnis: ${miner.ok ? `qli-Client ${miner.value.version}` : miner.reason}`);
});
if (cfg.pollers) startPollers(db, cfg, pool, console, () => projects, () => miner);

const stop = () => server.close(() => { db.close(); process.exit(0); });
process.on('SIGTERM', stop);
process.on('SIGINT', stop);
