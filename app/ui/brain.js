// Animation „Gehirn“: zweite Wahl neben Neuronen (neural.js), gewählt unter Einstellungen › Info.
// Sinnbild dafür, dass die Miner neuronale Netze trainieren, angetrieben von echten Werten.
//
// Was zu sehen ist: ein Blick ins Innere eines Gehirns, über die ganze Fläche.
//   - Schwarzer Raum (--viz-bg wie bei den Neuronen), darin rund 1.000 Neuronen-Kugeln in verschiedenen Tiefen
//     (vorn größer und heller), ein feines Geflecht aus Verbindungen und einige lange Nervenbahnen, die über den Rand
//     hinauslaufen (wie hineingezoomt). Alles in gedämpftem Rot (--viz-brain) wie bei Christos Dukakis.
//   - Neuronen feuern: ein Leuchtfleck, von dort zucken grelle, verästelte Lichtblitze (aufgehellter Kern, Schein)
//     zu Nachbarn, die weiterfeuern können. Trifft es eine Nervenbahn, rast der Blitz an ihr entlang.
//   - Jeder Impuls gehört einem Rechner, zufällig gewichtet nach Leistung: dieser PC im grellen Rot von Christos
//     (--viz-c1), weitere Rechner in ihren Farben wie bei den Neuronen (BrainViz.color).
//   - Wie viel feuert, folgt der Leistung (Summe aller Rechner) logarithmisch: ein Notebook mit ein paar hundert it/s
//     zeigt ruhige, gut sichtbare Aktivität (etwa 6 Impulse/s), ein Spitzenrechner mit 100.000 it/s flackert stark
//     (etwa 26 Impulse/s, lange Kaskaden, mehr Bahnen). Oben rechts steht, wie viele Impulse es gerade sind.
//   - Lösung: eine goldene Welle (--viz-sol) läuft von einem Punkt aus durch das ganze Bild; abgelehnt: schwach lila.
//   - Kein Rechner rechnet: gedimmt, nichts feuert.
// Sparsam: Hintergrund, Kugeln und Geflecht liegen vorgezeichnet auf einer eigenen Ebene; je Bild werden nur die
// aktiven Blitze (gesammelt je Farbe und Helligkeit, höchstens 260 gleichzeitig) und Leuchtflecken gezeichnet,
// höchstens 20 Bilder/s, bei „Sparsam“ 8 Bilder/s und halb so viele Impulse. Hält an, wenn nichts zu sehen ist oder das
// Fenster minimiert ist; „Standbild“ und „weniger Bewegung“ zeigen nur das ruhende Bild.
//
// Nutzung wie NeuralViz: BrainViz.create(canvas, { compact, legend, text, num }), BrainViz.update(rechner),
// BrainViz.setMode('live' | 'calm' | 'still'), BrainViz.color(i).
(function () {
  const MODES = { live: { frame: 1000 / 20, seeds: 1, cap: 260 }, calm: { frame: 125, seeds: 0.5, cap: 120 } };
  let mode = 'live';
  const FLASH_MS = 560;          // Leuchtfleck eines feuernden Neurons
  const LINGER_MS = 220;         // Blitz bleibt nach dem Ankommen noch so lange sichtbar
  const WAVE_MS = 1800;          // Lösungswelle: so lange braucht sie durch das ganze Bild

  const css = (name, fallback) => getComputedStyle(document.documentElement).getPropertyValue(name).trim() || fallback;
  const still = () => mode === 'still' || window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  // Farben der Rechner wie bei den Neuronen (--viz-c1 … --viz-c8): dieser PC im grellen Rot von Christos
  const FALLBACK = ['#FF0000', '#00D5FF', '#FF8C00', '#3DDC97', '#4D7CFF', '#FF4FD8', '#C6FF3D', '#FFD23F'];
  const palette = () => FALLBACK.map((f, i) => css(`--viz-c${i + 1}`, f));
  // Kern eines Blitzes: dieselbe Farbe, zu Weiß hin aufgehellt (grell, aber nicht weiß)
  const cores = {};
  const core = (color) => cores[color] || (cores[color] = (() => { const [r, g, b] = rgb(color); const m = (v) => Math.round(v + (255 - v) * 0.35); return `rgb(${m(r)}, ${m(g)}, ${m(b)})`; })());
  const rgb = (color) => {
    const c = document.createElement('canvas').getContext('2d'); c.fillStyle = color; c.fillRect(0, 0, 1, 1);
    return c.getImageData(0, 0, 1, 1).data;
  };

  // ---------- Raum und Netz (einmal, mit festem Startwert: immer dasselbe Bild) ----------
  // Einheiten: Breite 1,6, Höhe 1; beim Zeichnen auf die Fläche gestreckt (das Geflecht verträgt das).
  let seed = 11;
  const rnd = () => { seed = (seed + 0x6D2B79F5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t ^= t + Math.imul(t ^ (t >>> 7), 61 | t); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  const UW = 1.6, UH = 1;
  const nx = [], ny = [], nz = [], kind = [];  // nz: Tiefe 0 (hinten) … 1 (vorn); kind: 0 Geflecht, 1 Nervenbahn
  const adj = [], edges = [], edgeKind = new Map();
  const add = (x, y, k) => { nx.push(x); ny.push(y); nz.push(k ? 0.6 + rnd() * 0.4 : rnd() ** 1.4); kind.push(k); adj.push([]); return nx.length - 1; };
  const ekey = (a, b) => (a < b ? a * 8192 + b : b * 8192 + a);
  const link = (a, b, k) => { if (a === b || adj[a].includes(b)) return; adj[a].push(b); adj[b].push(a); edges.push([a, b, k]); edgeKind.set(ekey(a, b), k); };
  // Nervenbahnen: lange, geschwungene Kurven quer durchs Bild, Anfang und Ende außerhalb
  function pathway() {
    const horiz = rnd() < 0.6;
    const pts = [];
    for (let i = 0; i <= 4; i++) {
      const f = i / 4;
      pts.push(horiz ? [-0.08 + f * (UW + 0.16), 0.1 + rnd() * 0.8] : [0.1 + rnd() * (UW - 0.2), -0.08 + f * (UH + 0.16)]);
    }
    // Catmull-Rom, in gleichen Abständen abgetastet
    const P = [pts[0], ...pts, pts[pts.length - 1]], out = [];
    let acc = 0, prev = null;
    for (let i = 1; i < P.length - 2; i++) for (let k = 0; k < 30; k++) {
      const t = k / 30, t2 = t * t, t3 = t2 * t;
      const f = (a, b, c, d) => 0.5 * (2 * b + (-a + c) * t + (2 * a - 5 * b + 4 * c - d) * t2 + (-a + 3 * b - 3 * c + d) * t3);
      const p = [f(P[i - 1][0], P[i][0], P[i + 1][0], P[i + 2][0]), f(P[i - 1][1], P[i][1], P[i + 1][1], P[i + 2][1])];
      if (prev) acc += Math.hypot(p[0] - prev[0], p[1] - prev[1]);
      if (!prev || acc >= 0.03) { out.push(p); acc = 0; }
      prev = p;
    }
    return out;
  }
  for (let n = 0; n < 9; n++) {
    const ids = pathway().map(([x, y]) => add(x, y, 1));
    for (let i = 1; i < ids.length; i++) link(ids[i - 1], ids[i], 1);
  }
  // Geflecht: Neuronen mit Mindestabstand über die ganze Fläche (etwas über den Rand hinaus)
  { const MIN_D = 0.036, cell = MIN_D, grid = new Map(), key = (i, j) => (i + 2048) * 8192 + j + 2048;
    const put = (k) => { const g = key(Math.floor(nx[k] / cell), Math.floor(ny[k] / cell)); if (!grid.has(g)) grid.set(g, []); grid.get(g).push(k); };
    for (let k = 0; k < nx.length; k++) put(k);
    for (let tries = 0; tries < 30000; tries++) {
      const x = -0.03 + rnd() * (UW + 0.06), y = -0.03 + rnd() * (UH + 0.06);
      const ci = Math.floor(x / cell), cj = Math.floor(y / cell); let ok = true;
      for (let a = -1; a <= 1 && ok; a++) for (let b = -1; b <= 1 && ok; b++) {
        for (const k of grid.get(key(ci + a, cj + b)) || []) if (Math.hypot(nx[k] - x, ny[k] - y) < (kind[k] ? 0.026 : MIN_D)) { ok = false; break; }
      }
      if (ok) put(add(x, y, 0));
    } }
  const COUNT = nx.length;
  // Verbindungen: je Neuron die 3 nächsten (Nervenbahn-Neuronen 2), mit 5 % eine weite (0,15–0,4)
  { const NEAR = 0.1, cells = new Map(), ck = (x, y) => (Math.floor(x / NEAR) + 100) * 4096 + Math.floor(y / NEAR) + 100;
    for (let i = 0; i < COUNT; i++) { const k = ck(nx[i], ny[i]); if (!cells.has(k)) cells.set(k, []); cells.get(k).push(i); }
    for (let i = 0; i < COUNT; i++) {
      const near = [];
      for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) {
        for (const j of cells.get(ck(nx[i] + a * NEAR, ny[i] + b * NEAR)) || []) {
          if (j !== i) { const d = Math.hypot(nx[i] - nx[j], ny[i] - ny[j]); if (d < NEAR) near.push([d, j]); }
        }
      }
      near.sort((p, q) => p[0] - q[0]);
      let n = 0;
      for (const [, j] of near) { if (n >= (kind[i] ? 2 : 3)) break; if (!adj[i].includes(j)) { link(i, j, 0); n++; } }
      if (rnd() < 0.05) {
        for (let t = 0; t < 20; t++) { const j = Math.floor(rnd() * COUNT); const d = Math.hypot(nx[i] - nx[j], ny[i] - ny[j]); if (d > 0.15 && d < 0.4) { link(i, j, 0); break; } }
      }
    } }
  const pathNodes = [];
  for (let i = 0; i < COUNT; i++) if (kind[i]) pathNodes.push(i);
  // Nebel: einige große, weiche Aufhellungen für Tiefe
  const fog = Array.from({ length: 7 }, () => [rnd() * UW, rnd() * UH, 0.18 + rnd() * 0.3]);

  // ---------- Aktivität (gemeinsam für alle Flächen; Zeiten in performance.now()) ----------
  let machines = [];
  let signals = [];              // Blitze: { a, b, t0, dur, color, depth, hops, path, jit, twig }
  let flashes = [];              // Leuchtflecken: { i, t0, color, size }
  const fired = new Float64Array(COUNT);
  const base = new Map();
  let carry = 0, rateShown = 0;
  const anyRunning = () => machines.some((m) => m.running);
  const totalRate = () => machines.reduce((s, m) => s + (m.running ? m.rate : 0), 0);
  // Leistung → Aktivität 0…1, logarithmisch: 10 it/s 0,05 · 300 it/s 0,37 · 1.000 0,5 · 10.000 0,75 · 100.000 1
  const activity = (r) => Math.max(0.05, Math.min(1, (Math.log10(Math.max(r, 1)) - 1) / 4));
  const seedsPerSec = (r) => (r > 0 ? 0.8 + 25 * activity(r) ** 1.5 : 0);
  function pickColor() {
    const total = totalRate(), colors = palette();
    let x = Math.random() * total;
    for (let j = 0; j < machines.length; j++) { if (machines[j].running) { x -= machines[j].rate; if (x <= 0) return colors[j % colors.length]; } }
    return colors[0];
  }
  const JIT = 12; // höchstens so viele Knicke je Blitz
  const jitter = () => Array.from({ length: JIT }, () => Math.random() - 0.5);
  function send(a, b, color, depth, hops, path, now, delay = 0) {
    const dist = Math.hypot(nx[a] - nx[b], ny[a] - ny[b]);
    signals.push({ a, b, t0: now + delay, dur: (path ? 40 : 70) + dist * (path ? 900 : 2000), color, depth, hops, path, jit: jitter(),
      twig: Math.random() < 0.45 ? { at: 0.2 + Math.random() * 0.5, side: Math.random() < 0.5 ? -1 : 1, len: 0.35 + Math.random() * 0.4 } : null, next: delay === 0 });
  }
  // Neuron feuert: Leuchtfleck, Blitze zu Nachbarn; entlang einer Nervenbahn läuft der Blitz fast sicher weiter
  function fire(i, color, depth, hops, now) {
    if (now - fired[i] < 380) return;
    fired[i] = now;
    // Leuchtfleck: entlang einer Nervenbahn nur an jedem dritten Neuron (Flecken kosten die meiste Zeichenzeit)
    if (!hops || hops % 3 === 0) flashes.push({ i, t0: now, color, size: depth === 0 ? 1.4 : hops ? 0.85 : 1 });
    const a = activity(rateShown), cap = MODES[mode]?.cap ?? 0;
    const p = 0.26 + 0.4 * a, maxDepth = 2 + Math.round(3 * a);
    for (const b of adj[i]) {
      if (signals.length >= cap) break;
      const onPath = edgeKind.get(ekey(i, b)) === 1;
      if (onPath && hops < 60) { if (Math.random() < 0.93) send(i, b, color, depth, hops + 1, true, now); }
      else if (depth < maxDepth && Math.random() < (hops ? p * 0.35 : p)) send(i, b, color, depth + 1, 0, false, now);
    }
  }
  // Lösung: Welle von einem Punkt durch das ganze Bild, Leuchtflecken und Blitze nach Abstand verzögert
  function wave(color, strength, now) {
    const o = Math.floor(Math.random() * COUNT), far = Math.hypot(UW, UH);
    for (let i = 0; i < COUNT; i++) {
      if (Math.random() > strength * 0.7) continue;
      flashes.push({ i, t0: now + (Math.hypot(nx[i] - nx[o], ny[i] - ny[o]) / far) * WAVE_MS, color, size: 1 });
    }
    for (const [a, b, k] of edges) {
      if (Math.random() > strength * (k ? 1 : 0.22)) continue;
      const delay = (Math.hypot(nx[a] - nx[o], ny[a] - ny[o]) / far) * WAVE_MS;
      send(a, b, color, 9, 0, !!k, now, delay);
    }
  }
  function simulate(now, dt) {
    if (anyRunning() && !still()) {
      rateShown += (totalRate() - rateShown) * Math.min(1, dt / 1500);
      carry += seedsPerSec(rateShown) * (MODES[mode]?.seeds ?? 0) * (dt / 1000);
      const pathShare = 0.08 + 0.3 * activity(rateShown); // mehr Leistung: öfter schießt ein Blitz eine Bahn entlang
      while (carry >= 1) {
        carry -= 1;
        const i = Math.random() < pathShare ? pathNodes[Math.floor(Math.random() * pathNodes.length)] : Math.floor(Math.random() * COUNT);
        fire(i, pickColor(), 0, 0, now);
      }
    }
    for (const s of signals) if (s.next && now >= s.t0 + s.dur) { s.next = false; fire(s.b, s.color, s.depth, s.hops, now); }
    signals = signals.filter((s) => now < s.t0 + s.dur + LINGER_MS);
    flashes = flashes.filter((f) => now < f.t0 + FLASH_MS);
  }

  // ---------- Vorgerenderte Bilder ----------
  const sprites = {};
  // Leuchtfleck: aufgehellter Kern, Schein in der Farbe, mit feinen Strahlen (Stern)
  function glow(color) {
    if (sprites[color]) return sprites[color];
    const S = 64, s = document.createElement('canvas'); s.width = s.height = S;
    const g = s.getContext('2d'), [r, gg, b] = rgb(color);
    const grad = g.createRadialGradient(S / 2, S / 2, 0, S / 2, S / 2, S / 2);
    const [cr, cg, cb] = rgb(core(color));
    grad.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, 1)`); grad.addColorStop(0.08, `rgba(${cr}, ${cg}, ${cb}, 0.95)`);
    grad.addColorStop(0.22, `rgba(${r}, ${gg}, ${b}, 0.6)`); grad.addColorStop(1, `rgba(${r}, ${gg}, ${b}, 0)`);
    g.fillStyle = grad; g.fillRect(0, 0, S, S);
    for (const [w, h] of [[S, 1.2], [1.2, S]]) {
      const lg = w > h ? g.createLinearGradient(0, 0, S, 0) : g.createLinearGradient(0, 0, 0, S);
      lg.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, 0)`); lg.addColorStop(0.5, `rgba(${cr}, ${cg}, ${cb}, 0.8)`); lg.addColorStop(1, `rgba(${cr}, ${cg}, ${cb}, 0)`);
      g.fillStyle = lg; g.fillRect((S - w) / 2, (S - h) / 2, w, h);
    }
    return (sprites[color] = s);
  }
  // Kugel in gedämpftem Rot: Licht von links oben, dunkler Rand
  let glass = null;
  function glassSprite(color) {
    if (glass) return glass;
    const S = 32, s = document.createElement('canvas'); s.width = s.height = S;
    const g = s.getContext('2d'), [r, gg, b] = rgb(color);
    const body = g.createRadialGradient(S * 0.38, S * 0.36, S * 0.04, S / 2, S / 2, S * 0.48);
    body.addColorStop(0, `rgba(${Math.min(255, r + 80)}, ${gg + 110}, ${b + 110}, 1)`); body.addColorStop(0.3, `rgba(${r}, ${gg + 40}, ${b + 40}, 0.9)`);
    body.addColorStop(0.8, `rgba(${Math.round(r * 0.45)}, ${Math.round(gg * 0.45)}, ${Math.round(b * 0.45)}, 0.85)`); body.addColorStop(1, `rgba(${Math.round(r * 0.3)}, 0, 0, 0)`);
    g.fillStyle = body; g.beginPath(); g.arc(S / 2, S / 2, S * 0.48, 0, Math.PI * 2); g.fill();
    return (glass = s);
  }

  // ---------- Eine Fläche ----------
  class Viz {
    constructor(canvas, opts) {
      this.c = canvas; this.ctx = canvas.getContext('2d');
      this.base = document.createElement('canvas'); this.base.className = 'viz-brain viz-brain-base'; this.base.setAttribute('aria-hidden', 'true');
      canvas.before(this.base);
      this.compact = !!opts.compact;
      this.text = opts.text || ((k) => k); this.num = opts.num || ((n) => String(n));
      this.visible = false;
      new ResizeObserver(() => this.resize()).observe(canvas);
    }
    resize() {
      const w = this.c.clientWidth, h = this.c.clientHeight;
      this.visible = !!(w && h);
      if (!this.visible) return;
      const d = (this.d = Math.min(window.devicePixelRatio || 1, 2));
      const W = Math.round(w * d), H = Math.round(h * d);
      for (const l of [this.c, this.base]) { l.width = W; l.height = H; }
      this.sx = W / UW; this.sy = H / UH;
      this.px = new Float32Array(COUNT); this.py = new Float32Array(COUNT);
      for (let i = 0; i < COUNT; i++) { this.px[i] = nx[i] * this.sx; this.py[i] = ny[i] * this.sy; }
      this.drawBase(); this.blank = false; this.draw(performance.now()); kick();
    }
    // Ruhender Raum: schwarz, kaum sichtbarer roter Nebel, Geflecht und Nervenbahnen in gedämpftem Rot, rote Kugeln
    // (hinten klein und blass, vorn groß). Die Blitze darüber bleiben hell.
    drawBase() {
      const g = this.base.getContext('2d'), d = this.d, W = this.base.width, H = this.base.height, c = this.compact;
      const red = css('--viz-brain', '#FF0000'), [r, gg, b] = rgb(red);
      g.fillStyle = css('--viz-bg', '#111111'); g.fillRect(0, 0, W, H);
      for (const [x, y, rad] of fog) {
        const f = g.createRadialGradient(x * this.sx, y * this.sy, 0, x * this.sx, y * this.sy, rad * this.sy);
        f.addColorStop(0, `rgba(${r}, ${gg}, ${b}, 0.025)`); f.addColorStop(1, `rgba(${r}, ${gg}, ${b}, 0)`);
        g.fillStyle = f; g.fillRect(0, 0, W, H);
      }
      g.strokeStyle = red; g.lineCap = 'round';
      g.beginPath();
      for (const [a, bb, k] of edges) if (!k) { g.moveTo(this.px[a], this.py[a]); g.lineTo(this.px[bb], this.py[bb]); }
      g.globalAlpha = 0.16; g.lineWidth = (c ? 0.35 : 0.5) * d; g.stroke();
      g.beginPath();
      for (const [a, bb, k] of edges) if (k) { g.moveTo(this.px[a], this.py[a]); g.lineTo(this.px[bb], this.py[bb]); }
      g.globalAlpha = 0.32; g.lineWidth = (c ? 0.6 : 1) * d; g.stroke();
      g.globalAlpha = 1;
      const sp = glassSprite(red);
      for (let i = 0; i < COUNT; i++) {
        const sz = (c ? 0.55 : 1) * (2.2 + 5 * nz[i]) * d;
        g.globalAlpha = 0.25 + 0.45 * nz[i];
        g.drawImage(sp, this.px[i] - sz / 2, this.py[i] - sz / 2, sz, sz);
      }
      g.globalAlpha = 1;
    }
    dim(on) { const o = on ? '0.5' : ''; if (this.base.style.opacity !== o) this.base.style.opacity = o; }
    draw(now) {
      if (!this.visible || !this.px) return;
      const g = this.ctx, d = this.d, W = this.c.width, H = this.c.height, c = this.compact;
      this.dim(!anyRunning());
      const idle = !signals.length && !flashes.length && (c || !anyRunning() || still());
      if (idle && this.blank) return;
      g.clearRect(0, 0, W, H); this.blank = idle;
      g.globalCompositeOperation = 'lighter'; g.lineCap = 'round'; g.lineJoin = 'round';
      // Blitze: gezackt, mit Ästchen; zucken bei jedem Bild ein wenig. Gesammelt je Farbe und Helligkeitsstufe.
      const paths = new Map();
      for (const s of signals) {
        const t = (now - s.t0) / s.dur; if (t < 0) continue;
        const prog = Math.min(1, t), fade = t <= 1 ? 1 : 1 - (now - s.t0 - s.dur) / LINGER_MS;
        if (Math.random() < 0.4) s.jit = jitter();
        const ax = this.px[s.a], ay = this.py[s.a], bx = this.px[s.b], by = this.py[s.b];
        const len = Math.hypot(bx - ax, by - ay), ux = (bx - ax) / (len || 1), uy = (by - ay) / (len || 1), qx = -uy, qy = ux;
        // Knicke nach Länge: kurze Blitze 5, lange bis 12 (sonst wirken sie wie gerade Striche)
        const segs = Math.max(5, Math.min(JIT, Math.round(len / (14 * d))));
        const amp = Math.min(len * 0.2, 6 * d + len * 0.05);
        const twigAt = s.twig ? Math.max(1, Math.round(s.twig.at * segs)) : -1;
        const key = `${s.color}|${fade > 0.66 ? 0 : fade > 0.33 ? 1 : 2}`;
        let p = paths.get(key); if (!p) paths.set(key, (p = new Path2D()));
        p.moveTo(ax, ay);
        for (let k = 1; k <= segs; k++) {
          const f = k / segs; if (f > prog + 0.15) break;
          const ff = Math.min(f, prog), off = k < segs ? s.jit[k - 1] * amp : 0;
          const x = ax + (bx - ax) * ff + qx * off, y = ay + (by - ay) * ff + qy * off;
          p.lineTo(x, y);
          if (k === twigAt && ff === f) {   // Ästchen seitlich ab, wie bei echten Blitzen
            const tl = Math.min(len * s.twig.len, 40 * d), j = s.jit[JIT - 1] * amp;
            const ex = x + ux * tl * 0.5 + qx * s.twig.side * tl, ey = y + uy * tl * 0.5 + qy * s.twig.side * tl;
            p.lineTo((x + ex) / 2 + qx * j, (y + ey) / 2 + qy * j); p.lineTo(ex, ey); p.moveTo(x, y);
          }
        }
      }
      const LEVEL = [1, 0.55, 0.22];
      for (const [key, p] of paths) {
        const [color, level] = key.split('|'), L = LEVEL[level];
        g.strokeStyle = color;
        g.globalAlpha = 0.25 * L; g.lineWidth = (c ? 5 : 10) * d; g.stroke(p);    // Schein
        g.globalAlpha = 0.7 * L; g.lineWidth = (c ? 1.3 : 2.4) * d; g.stroke(p);   // Saum
        g.strokeStyle = core(color); g.globalAlpha = L; g.lineWidth = (c ? 0.6 : 1) * d; g.stroke(p); // grell aufgehellter Kern
      }
      // Leuchtflecken
      const size = (c ? 16 : 30) * d;
      for (const f of flashes) {
        const t = (now - f.t0) / FLASH_MS; if (t < 0) continue;
        const a = t < 0.1 ? t / 0.1 : (1 - t) ** 1.5;
        const sz = size * f.size * (0.6 + 0.5 * a);
        g.globalAlpha = a; g.drawImage(glow(f.color), this.px[f.i] - sz / 2, this.py[f.i] - sz / 2, sz, sz);
      }
      g.globalAlpha = 1; g.globalCompositeOperation = 'source-over';
      if (!c && anyRunning() && !still()) {
        g.font = `${11 * d}px ${css('--mono', 'monospace')}`; g.fillStyle = css('--muted', '#888888'); g.textAlign = 'right';
        const n = seedsPerSec(rateShown) * (MODES[mode]?.seeds ?? 0);
        g.fillText(this.text('brain.rate').replace('{rate}', this.num(Math.round(rateShown))).replace('{n}', n.toLocaleString(this.text('brain.locale'), { maximumFractionDigits: 1 })), W - 16 * d, 20 * d);
      }
    }
  }

  // ---------- Ablauf ----------
  const all = [];
  let on = false, last = 0, run = 0;
  function kick() {
    if (still()) { for (const v of all) v.draw(performance.now()); return; }
    if (on || document.hidden || !all.some((v) => v.visible)) return;
    on = true; last = 0;
    const mine = ++run;
    const step = (now) => {
      if (!on || mine !== run) return;
      const dt = last ? Math.min(now - last, 250) : 0; last = now;
      simulate(now, dt);
      for (const v of all) if (v.visible) v.draw(now);
      if ((!anyRunning() && !signals.length && !flashes.length) || !all.some((v) => v.visible) || document.hidden) { on = false; return; }
      setTimeout(() => { if (on && mine === run) requestAnimationFrame(step); }, Math.max(0, MODES[mode].frame - (performance.now() - now)));
    };
    requestAnimationFrame(step);
  }
  document.addEventListener('visibilitychange', () => { if (document.hidden) on = false; else kick(); });

  window.BrainViz = {
    create(canvas, opts = {}) { const v = new Viz(canvas, opts); all.push(v); return v; },
    color(i) { const p = palette(); return p[i % p.length]; },
    setMode(m) {
      mode = m === 'calm' || m === 'still' ? m : 'live';
      on = false; run++;
      if (still()) { signals = []; flashes = []; }
      for (const v of all) v.draw(performance.now());
      kick();
    },
    update(list) {
      machines = list.map((st) => { const rate = st.running ? Number(st.rate) || 0 : 0; return { id: st.id, running: rate > 0, rate }; });
      if (!rateShown) rateShown = totalRate();
      const now = performance.now();
      let sol = false, rej = false;
      for (const st of list) {
        const found = st.sols?.[0] ?? st.epoch_tally?.solutions ?? null;
        const r = st.sols?.[2] ?? st.epoch_tally?.rejected ?? null;
        const b = base.get(st.id);
        if (b && found != null && b.found != null && found > b.found) sol = true;
        if (b && r != null && b.rej != null && r > b.rej) rej = true;
        base.set(st.id, { found, rej: r });
      }
      // Lösungen nur zeichnen, wenn eine Fläche zu sehen ist (sonst stauen sich hunderte Punkte für später)
      if (!still() && all.some((v) => v.visible)) {
        if (sol) wave(css('--viz-sol', '#FFD700'), 0.85, now);
        else if (rej) wave(css('--viz-down', '#800080'), 0.4, now);
      }
      for (const v of all) v.dim(!anyRunning());
      kick();
    },
  };
})();
