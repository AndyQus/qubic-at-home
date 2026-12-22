// Neuronen-Animation im Stil von „ann-visualizer“ von Christos Dukakis (2022,
// https://github.com/computor-tools/ann-visualizer): gleiche Anordnung, gleiche Farben, gleiches Prinzip.
// Eigenständig umgesetzt, kein Code daraus übernommen.
//
// Was zu sehen ist (wie im Original):
//   - 10.000 Neuronen in einem Raster: rechts ein einzelner Ausgang, nach links schnell breiter, dann gleich hoch,
//     dann langsam schmaler bis zur geraden Kante der Eingänge links. Jedes Neuron hat bis zu 3 Eingänge.
//   - grau: alle Neuronen und Verbindungen; farbig: alles, wovon die Spitze des Netzes abhängt („lebende“ Neuronen).
//     Neuronen, die neu dazukommen, pulsieren auf.
//   - Maus über einem Neuron (nur große Ansicht): gelb, wovon es abhängt; lila, was von ihm abhängt; weiß das Neuron.
//
// Das Bild zeigt NICHT das echte Netz des Miners (der qli-Client gibt es nicht heraus). Es zeigt den Ablauf:
//   - Alle Rechner bauen gemeinsam an einem Netz, von links nach rechts, so schnell wie sie zusammen rechnen
//     (Summe der Leistung in it/s): stark etwa 1 Minute je Netz, 1.000 it/s etwa 3 Minuten, schwach bis 10 Minuten.
//   - Jedes neue Neuron gehört dem Rechner, der es „berechnet“ hat (Zufall, gewichtet nach Leistung), und leuchtet
//     in dessen Farbe: dieser PC rot wie im Original, die anderen in eigenen Farben (palette()).
//   - Fertig: kurz stehen lassen, dann beginnt ein neues Netz (der Miner probiert ständig neue Netze).
//   - Neue Lösung eines Rechners: alles Rote leuchtet als Welle in seiner Farbe auf; abgelehnt: lila.
//     Der Aufbau läuft dabei weiter, das Netz wandert immer bis ganz rechts (wie in MyLedger).
//   Bei Christos gab es keinen Aufbau: er holte alle 2,5 s das fertige Netz vom Miner und ließ Änderungen pulsieren.
//   - Kein Rechner rechnet: gedimmt, keine Bewegung.
// Sparsam: Raster, graue Verbindungen und lebende Neuronen liegen als eigene Ebenen vorgezeichnet; je Bild wird nur
// das Pulsieren gezeichnet, höchstens 24 Bilder/s. Hält an, wenn keine Fläche sichtbar ist oder das Fenster
// minimiert. Bei „weniger Bewegung“ (Systemeinstellung) nur das fertige Netz als Standbild.
//
// Nutzung: NeuralViz.create(canvas, { hover }) je Fläche; NeuralViz.update(rechner) mit
// [{ id, running, rate, sols, epoch_tally }, …], dieser PC zuerst; NeuralViz.color(i) = Farbe des i-ten Rechners.
(function () {
  const N = 10000;               // Neuronen wie im Original
  const INPUTS = 55;             // die ersten Neuronen sind Eingänge (ohne eigene Eingänge)
  const LINKS = 3;               // Eingänge je Neuron
  const NO_LINK = 0.1;           // Anteil der Eingänge ohne Verbindung
  // Anteil der Verbindungen zu nahen Neuronen (Rest: irgendwo links). Gemessen: so hängen im fertigen Netz im Mittel
  // rund 3.000 Neuronen vom Ausgang ab, gut 80 % davon im linken Drittel – dichtes Rot links wie im Original.
  // Mit gleichmäßig verteilten Verbindungen wären es nur einige hundert. Nach Änderungen nachmessen.
  const LOCAL = 0.65;
  // Stufen (Knöpfe auf der Seite „Neuronen“, gilt für alle Flächen):
  //   live  Lebhaft:   24 Bilder/s, Rot jede Sekunde neu, neue Neuronen pulsieren
  //   calm  Sparsam:    8 Bilder/s, Rot alle 3 s neu, kein Pulsieren beim Aufbau (Lösungen leuchten weiter auf)
  //   still Standbild: fertiges Netz ohne Bewegung (auch bei „weniger Bewegung“ im System)
  const MODES = { live: { frame: 1000 / 24, tick: 1000, pulses: true }, calm: { frame: 125, tick: 3000, pulses: false } };
  let mode = 'live';
  const PULSE_MS = 1600;         // Aufpulsieren
  const SHOW_MS = 2000;          // fertiges Netz so lange voll zeigen …
  const FADE_MS = 8000;          // … dann so lange verblassen lassen, danach beginnt ein neues

  const css = (name, fallback) => getComputedStyle(document.documentElement).getPropertyValue(name).trim() || fallback;
  const still = () => mode === 'still' || window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  // Aufbauzeit je Netz aus der Leistung, langsam wie damals (MyLedger: 100 s, Original: alle 2,5 s ein neuer Stand):
  // 1.000 it/s ≈ 3 Min., 8.000 ≈ 1 Min., 250 ≈ 6 Min.; zwischen 1 und 10 Min.
  const buildMs = (rate) => Math.min(600_000, Math.max(60_000, 180_000 * Math.sqrt(1000 / Math.max(rate, 1))));
  // Farben der Rechner (Tokens --viz-c1 … --viz-c8 in style.css); ab dem 9. Rechner wiederholen sie sich
  const FALLBACK = ['#FF0000', '#00D5FF', '#FF8C00', '#3DDC97', '#4D7CFF', '#FF4FD8', '#C6FF3D', '#FFD23F'];
  const palette = () => FALLBACK.map((f, i) => css(`--viz-c${i + 1}`, f));

  // ---------- Anordnung: Spaltenhöhen von rechts (Ausgang) nach links ----------
  const heights = [];
  { let left = N, h = 1;
    while (left > 0) {
      const take = Math.min(h, left); heights.push(take); left -= take;
      const used = N - left;
      if (used < N * 0.2) h += 3;               // rechts: schnell breiter
      else if (used >= N * 0.5 && h > 1) h -= 1; // links: langsam schmaler
    } }
  const COLS = heights.length;
  const ROWS = Math.max(...heights);
  // Spalte und Zeile jedes Neurons; Neuron N-1 (Ausgang) ganz rechts, Neuron 0 links
  const colOf = new Uint16Array(N), rowOf = new Uint16Array(N), colFirst = new Int32Array(COLS);
  { let i = N - 1;
    heights.forEach((h, c) => { for (let r = 0; r < h; r++, i--) { colOf[i] = c; rowOf[i] = r; } colFirst[c] = i + 1; }); }

  // ---------- Das Netz, an dem gerade gebaut wird (gemeinsam für alle Flächen) ----------
  const net = {
    links: new Int32Array(N * LINKS).fill(-1),
    owner: new Uint8Array(N),  // Index des Rechners (Farbe), der das Neuron gebaut hat
    refs: [], k: INPUTS, done: false, holdUntil: 0, gen: 0,
    live: new Uint8Array(N), liveList: [], lastTick: 0,
  };
  let machines = [];           // [{ id, running, rate }], Reihenfolge = Farben
  function resetNet() {
    for (const v of all) v.fade(1);
    net.links.fill(-1); net.owner.fill(0); net.refs = Array.from({ length: N }, () => []);
    net.k = INPUTS; net.done = false; net.live = new Uint8Array(N); net.liveList = []; net.gen++;
  }
  // Wer baut das nächste Neuron? Zufall, gewichtet nach Leistung der laufenden Rechner
  function pickOwner() {
    const total = machines.reduce((s, m) => s + (m.running ? m.rate : 0), 0);
    if (!total) return 0;
    let r = Math.random() * total;
    for (let j = 0; j < machines.length; j++) { if (machines[j].running) { r -= machines[j].rate; if (r <= 0) return j; } }
    return 0;
  }
  // Neuronen bis „target“ mit Eingängen versehen: zufällig aus allen Neuronen links davon
  function wire(target, owner = null) {
    target = Math.min(N, Math.floor(target));
    for (let i = net.k; i < target; i++) {
      net.owner[i] = owner ?? pickOwner();
      for (let s = 0; s < LINKS; s++) {
        if (Math.random() < NO_LINK) continue;
        const a = Math.random() < LOCAL ? Math.floor(i * (1 - Math.random() ** 3)) : Math.floor(Math.random() * i);
        net.links[i * LINKS + s] = a; net.refs[a].push(i);
      }
    }
    if (target > net.k) net.k = target;
  }
  // Lebend ist, wovon die Spitze abhängt: beim Aufbau die drei neuesten Neuronen, fertig der Ausgang allein
  function tickLive(now) {
    net.lastTick = now;
    const top = net.k - 1;
    const from = net.done ? top : Math.max(INPUTS, top - 2);
    const live = new Uint8Array(N); const queue = [];
    for (let i = from; i <= top; i++) { live[i] = 1; queue.push(i); }
    while (queue.length) {
      const i = queue.pop();
      if (i < INPUTS) continue;
      for (let s = 0; s < LINKS; s++) {
        const a = net.links[i * LINKS + s];
        if (a >= 0 && !live[a]) { live[a] = 1; queue.push(a); }
      }
    }
    const list = [], fresh = [];
    for (let i = 0; i < N; i++) if (live[i]) { list.push(i); if (!net.live[i]) fresh.push(i); }
    net.live = live; net.liveList = list;
    return fresh;
  }

  // ---------- Leuchtpunkte (vorgerendert je Farbe) ----------
  const sprites = {};
  function sprite(color) {
    if (sprites[color]) return sprites[color];
    const s = document.createElement('canvas'); s.width = s.height = 32;
    const g = s.getContext('2d');
    g.fillStyle = color; g.fillRect(0, 0, 1, 1);
    const [r, gg, b] = g.getImageData(0, 0, 1, 1).data; g.clearRect(0, 0, 1, 1);
    const grad = g.createRadialGradient(16, 16, 0.8, 16, 16, 16);
    grad.addColorStop(0, `rgba(${r}, ${gg}, ${b}, 1)`); grad.addColorStop(0.8, `rgba(${r}, ${gg}, ${b}, 0)`);
    g.fillStyle = grad; g.fillRect(0, 0, 32, 32);
    return (sprites[color] = s);
  }

  // ---------- Eine Fläche ----------
  class Viz {
    constructor(canvas, opts) {
      this.c = canvas; this.ctx = canvas.getContext('2d');
      const layer = () => { const l = document.createElement('canvas'); l.className = 'viz-layer'; l.setAttribute('aria-hidden', 'true'); return l; };
      // Ebenen wie im Original: Raster mit grauen Verbindungen, lebende Neuronen, darüber das Pulsieren, ggf. Maus
      this.grid = layer(); this.live = layer();
      canvas.before(this.grid, this.live);
      if (opts.hover) {
        this.hl = layer(); canvas.after(this.hl);
        const host = canvas.parentElement;
        host.addEventListener('mousemove', (e) => {
          this.mouse = e;
          if (!this.hoverQueued) { this.hoverQueued = true; requestAnimationFrame(() => { this.hoverQueued = false; this.hover(); }); }
        });
        host.addEventListener('mouseleave', () => { this.mouse = null; this.hover(); });
      }
      // Kleine Fläche (Startseite): feiner zeichnen, sonst verschwimmt das dichte Raster
      this.compact = !!opts.compact;
      this.pulses = []; this.visible = false; this.drawn = INPUTS; this.gen = -1;
      new ResizeObserver(() => this.resize()).observe(canvas);
    }
    resize() {
      const w = this.c.clientWidth, h = this.c.clientHeight;
      this.visible = !!(w && h);
      if (!this.visible) return;
      const d = Math.min(window.devicePixelRatio || 1, 2);
      const W = Math.round(w * d), H = Math.round(h * d);
      if (W === this.c.width && H === this.c.height && this.px) { kick(); return; }
      this.d = d;
      for (const l of [this.c, this.grid, this.live, this.hl]) if (l) { l.width = W; l.height = H; }
      // Positionen: Spalten gleichmäßig von rechts nach links, Zeilen um die Mitte
      this.pad = 12 * d;
      this.dx = (W - 2 * this.pad) / (COLS - 1); this.dy = (H - 2 * this.pad) / ROWS;
      this.px = new Float32Array(N); this.py = new Float32Array(N);
      for (let i = 0; i < N; i++) {
        this.px[i] = W - this.pad - colOf[i] * this.dx;
        this.py[i] = H / 2 + (rowOf[i] - (heights[colOf[i]] - 1) / 2) * this.dy;
      }
      this.gen = -1; this.syncGrid(); this.drawLive(); kick();
    }
    // Raster und graue Verbindungen: bei neuem Netz neu, sonst nur die seit dem letzten Bild gebauten Neuronen
    syncGrid() {
      const g = this.grid.getContext('2d'), d = this.d, grey = css('--viz-grid', '#444444');
      if (this.gen !== net.gen) {
        this.gen = net.gen; this.drawn = INPUTS;
        g.clearRect(0, 0, this.grid.width, this.grid.height);
        if (this.compact) {
          // je Neuron ein Bildpunkt: bleibt scharf, wo die Kreise ineinanderlaufen würden
          g.fillStyle = grey; const q = Math.max(1, Math.round(d * 0.75));
          for (let i = 0; i < N; i++) g.fillRect(Math.round(this.px[i]), Math.round(this.py[i]), q, q);
        } else {
          g.beginPath();
          for (let i = 0; i < N; i++) { g.moveTo(this.px[i] + 0.8 * d, this.py[i]); g.arc(this.px[i], this.py[i], 0.8 * d, 0, Math.PI * 2); }
          g.strokeStyle = grey; g.lineWidth = 0.6 * d; g.stroke();
        }
      }
      if (this.drawn >= net.k) return;
      g.beginPath();
      for (let i = this.drawn; i < net.k; i++) {
        for (let s = 0; s < LINKS; s++) {
          const a = net.links[i * LINKS + s];
          if (a >= 0) { g.moveTo(this.px[i], this.py[i]); g.lineTo(this.px[a], this.py[a]); }
        }
      }
      g.strokeStyle = grey; g.lineWidth = (this.compact ? 0.03 : 0.05) * d; g.stroke();
      this.drawn = net.k;
    }
    // Lebende Neuronen und ihre Verbindungen, je Rechner in seiner Farbe
    drawLive() {
      const g = this.live.getContext('2d'), d = this.d, colors = palette();
      g.clearRect(0, 0, this.live.width, this.live.height);
      const used = new Set(net.liveList.map((i) => net.owner[i]));
      for (const o of used) {
        g.strokeStyle = colors[o % colors.length];
        g.beginPath();
        for (const i of net.liveList) {
          if (i < INPUTS || net.owner[i] !== o) continue;
          for (let s = 0; s < LINKS; s++) {
            const a = net.links[i * LINKS + s];
            if (a >= 0) { g.moveTo(this.px[i], this.py[i]); g.lineTo(this.px[a], this.py[a]); }
          }
        }
        g.lineWidth = (this.compact ? 0.06 : 0.12) * d; g.stroke();
        if (this.compact) {
          g.fillStyle = g.strokeStyle; const q = Math.max(1, Math.round(d));
          for (const i of net.liveList) if (net.owner[i] === o) g.fillRect(Math.round(this.px[i]), Math.round(this.py[i]), q, q);
          continue;
        }
        g.beginPath();
        for (const i of net.liveList) {
          if (net.owner[i] !== o) continue;
          g.moveTo(this.px[i] + d, this.py[i]); g.arc(this.px[i], this.py[i], d, 0, Math.PI * 2);
        }
        g.lineWidth = d; g.stroke();
      }
    }
    // color: feste Farbe für alle, sonst die Farbe des Rechners; spread: Welle von links nach rechts (ms)
    pulse(list, now, color = null, spread = 0) {
      const colors = palette();
      const max = (color ? 1200 : 120) / (this.compact ? 2 : 1); const step = list.length > max ? list.length / max : 1; // viele: Stichprobe
      for (let j = 0; j < list.length; j += step) {
        const i = list[Math.floor(j)];
        this.pulses.push({ i, t0: now + (spread ? (1 - this.px[i] / this.c.width) * spread : 0), color: color || colors[net.owner[i] % colors.length] });
      }
    }
    frame(now) {
      if (!this.visible || !this.px) return;
      this.syncGrid();
      const g = this.ctx, s = (this.compact ? 9 : 22) * this.d, peak = this.compact ? 0.6 : 0.8;
      g.clearRect(0, 0, this.c.width, this.c.height);
      g.globalCompositeOperation = 'lighter';
      this.pulses = this.pulses.filter((p) => {
        const t = (now - p.t0) / PULSE_MS;
        if (t < 0) return true;
        if (t >= 1) return false;
        g.globalAlpha = peak * (t < 0.5 ? t * 2 : (1 - t) * 2); // auf und ab wie im Original
        g.drawImage(sprite(p.color), this.px[p.i] - s / 2, this.py[p.i] - s / 2, s, s);
        return true;
      });
      g.globalCompositeOperation = 'source-over'; g.globalAlpha = 1;
    }
    dim(on) { this.grid.classList.toggle('dim', on); this.live.classList.toggle('dim', on); }
    // Verblassen des fertigen Netzes: 1 = voll sichtbar, 0 = weg
    fade(f) {
      const o = f >= 1 ? '' : f.toFixed(3);
      for (const l of [this.grid, this.live, this.c]) if (l.style.opacity !== o) l.style.opacity = o;
    }
    // Maus: nächstes Neuron im Raster; gelb seine Vorgänger, lila seine Nachfolger, weiß es selbst, dazu die Nummer
    hover() {
      if (!this.hl || !this.px) return;
      const g = this.hl.getContext('2d'), d = this.d;
      g.clearRect(0, 0, this.hl.width, this.hl.height);
      if (!this.mouse) return;
      const r = this.hl.getBoundingClientRect();
      const mx = (this.mouse.clientX - r.left) * d, my = (this.mouse.clientY - r.top) * d;
      const c = Math.round((this.c.width - this.pad - mx) / this.dx);
      if (c < 0 || c >= COLS) return;
      const row = Math.round((my - this.c.height / 2) / this.dy + (heights[c] - 1) / 2);
      if (row < 0 || row >= heights[c]) return;
      const n = colFirst[c] + heights[c] - 1 - row;
      if (Math.hypot(this.px[n] - mx, this.py[n] - my) > Math.max(this.dx, this.dy) * 1.5) return;
      const inputsOf = (i) => (i < INPUTS ? [] : [0, 1, 2].map((s) => net.links[i * LINKS + s]).filter((a) => a >= 0));
      const usersOf = (i) => net.refs[i] || [];
      const walk = (start, next) => {
        const seen = new Uint8Array(N); const out = []; const q = [start]; seen[start] = 1;
        while (q.length) { const i = q.pop(); out.push(i); for (const a of next(i)) if (!seen[a]) { seen[a] = 1; q.push(a); } }
        return out;
      };
      const paint = (list, color, width, edges) => {
        g.strokeStyle = color;
        g.beginPath();
        for (const i of list) for (const a of edges(i)) { g.moveTo(this.px[i], this.py[i]); g.lineTo(this.px[a], this.py[a]); }
        g.lineWidth = width * d; g.stroke();
        g.beginPath();
        for (const i of list) { g.moveTo(this.px[i] + d, this.py[i]); g.arc(this.px[i], this.py[i], d, 0, Math.PI * 2); }
        g.lineWidth = d; g.stroke();
      };
      const yellow = css('--viz-up', '#FFFF00');
      paint(walk(n, inputsOf), yellow, 0.1, inputsOf);
      paint(walk(n, usersOf), css('--viz-down', '#800080'), 0.3, usersOf);
      g.beginPath(); g.arc(this.px[n], this.py[n], 1.5 * d, 0, Math.PI * 2); g.fillStyle = '#FFFFFF'; g.fill();
      g.font = `${12 * d}px ${css('--mono', 'monospace')}`; g.fillStyle = yellow;
      g.fillText(String(n), this.px[n] + 8 * d, this.py[n] + 18 * d);
    }
  }

  // ---------- Ablauf für alle Flächen ----------
  const all = [];
  let on = false, last = 0, run = 0;
  const base = new Map(); // letzte Zählerstände je Rechner, um neue Lösungen zu erkennen
  const anyRunning = () => machines.some((m) => m.running);
  const totalRate = () => machines.reduce((s, m) => s + (m.running ? m.rate : 0), 0);

  function liveChanged(now, color = null, spread = 0) {
    const fresh = tickLive(now);
    for (const v of all) {
      if (!v.visible || !v.px) continue;
      v.syncGrid(); v.drawLive(); v.hover?.();
      if (!still() && (color || MODES[mode].pulses)) v.pulse(color ? net.liveList : fresh, now, color, spread);
    }
  }
  function staticImage() {
    if (!net.done) { wire(N); net.done = true; }
    net.holdUntil = Infinity;
    for (const v of all) v.fade(1); // falls gerade verblasst wurde
    liveChanged(performance.now());
    for (const v of all) { v.pulses = []; v.frame(performance.now()); v.dim(!anyRunning()); }
  }
  function kick() {
    if (still()) { staticImage(); return; }
    if (on || document.hidden || !all.some((v) => v.visible)) return;
    on = true; last = 0;
    const mine = ++run;
    const step = (now) => {
      if (!on || mine !== run) return;
      frame(now);
      if (!on) return;
      // Nächstes Bild erst nach dem Takt der Stufe anfordern: der Browser wacht nicht 60-mal je Sekunde umsonst auf
      setTimeout(() => { if (on && mine === run) requestAnimationFrame(step); }, Math.max(0, MODES[mode].frame - (performance.now() - now)));
    };
    requestAnimationFrame(step);
  }
  function frame(now) {
    const dt = last ? Math.min(now - last, 250) : 0; last = now;
    if (anyRunning()) {
      if (net.done) {
        if (now >= net.holdUntil) { resetNet(); liveChanged(now); }
        else for (const v of all) v.fade(Math.min(1, (net.holdUntil - now) / FADE_MS));
      } else {
        wire(net.k + ((N - INPUTS) * dt) / buildMs(totalRate()));
        if (net.k >= N) { net.done = true; net.holdUntil = now + SHOW_MS + FADE_MS; liveChanged(now); }
        else if (now - net.lastTick >= MODES[mode].tick) liveChanged(now);
      }
    }
    for (const v of all) { v.dim(!anyRunning()); v.frame(now); }
    // Anhalten, wenn nichts mehr pulsiert und kein Rechner rechnet, oder keine Fläche zu sehen ist
    const busy = all.some((v) => v.visible && v.pulses.length);
    if ((!anyRunning() && !busy) || !all.some((v) => v.visible) || document.hidden) on = false;
  }

  document.addEventListener('visibilitychange', () => { if (document.hidden) on = false; else kick(); });
  resetNet();

  window.NeuralViz = {
    create(canvas, opts = {}) { const v = new Viz(canvas, opts); all.push(v); return v; },
    color(i) { const p = palette(); return p[i % p.length]; },
    // Stufe wechseln: 'live', 'calm' oder 'still'
    setMode(m) {
      mode = m === 'calm' || m === 'still' ? m : 'live';
      on = false; run++; // laufende Schleife beenden, mit neuem Takt neu starten
      for (const v of all) v.pulses = [];
      if (still()) { staticImage(); return; }
      if (net.holdUntil === Infinity) { resetNet(); liveChanged(performance.now()); } // vom Standbild: neues Netz
      for (const v of all) v.frame(performance.now());
      kick();
    },
    // Stand aller Rechner (dieser PC zuerst): Leistung und Lösungszähler der Miner
    update(list) {
      // Als „rechnet“ zählt nur ein Miner mit Leistung: Läuft der Prozess, meldet aber 0 it/s (Anlauf, keine Arbeit
      // vom Pool), soll das Netz nicht wachsen, sonst sähe es nach Arbeit aus, die nicht stattfindet.
      machines = list.map((st) => {
        const rate = st.running ? Number(st.rate) || 0 : 0;
        return { id: st.id, running: rate > 0, rate };
      });
      const now = performance.now();
      let solution = null, rejected = false;
      list.forEach((st, j) => {
        const found = st.sols?.[0] ?? st.epoch_tally?.solutions ?? null;
        const rej = st.sols?.[2] ?? st.epoch_tally?.rejected ?? null;
        const b = base.get(st.id);
        // Zähler fällt (Miner neu gestartet, neue Epoche): nur neu merken
        if (b && found != null && b.found != null && found > b.found && solution == null) solution = j;
        if (b && rej != null && b.rej != null && rej > b.rej) rejected = true;
        base.set(st.id, { found, rej });
      });
      if (still()) { staticImage(); return; }
      // Lösung oder Ablehnung ändern den Aufbau nicht: das Netz wandert immer bis ganz rechts (wie in MyLedger).
      // Lösung: alles Rote leuchtet als Welle von links nach rechts in der Farbe des Finders auf. Abgelehnt: lila.
      if (solution != null) liveChanged(now, this.color(solution), 1200);
      else if (rejected) liveChanged(now, css('--viz-down', '#800080'));
      for (const v of all) v.dim(!anyRunning());
      kick();
    },
  };
})();
