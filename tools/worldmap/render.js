// Zeichnet die Weltkarte in ein <svg>. Gemeinsam für App und Server-Seite.
// counts: { 'DE': 12, ... }  nameOf: Code -> Landesname in der aktuellen Sprache  label: Text für den Tooltip (Anzahl)
// Länder mit Teilnehmern werden grün gefüllt, je mehr Teilnehmer, desto kräftiger (logarithmisch, damit
// ein großes Land die anderen nicht ausbleicht). Kleinstaaten ohne Fläche erscheinen als Punkt.
window.drawWorldMap = function drawWorldMap(svg, counts, nameOf, label) {
  const NS = 'http://www.w3.org/2000/svg';
  const map = window.WORLDMAP;
  const max = Math.max(1, ...Object.values(counts));
  const strength = (n) => (n > 0 ? 0.35 + 0.65 * (Math.log(n + 1) / Math.log(max + 1)) : 0);
  const el = (tag, attrs) => {
    const e = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
    return e;
  };
  const decorate = (e, code) => {
    if (!code) return e;
    const n = counts[code] || 0;
    if (n) { e.classList.add('wm-on'); e.style.setProperty('--wm', strength(n).toFixed(2)); }
    const title = el('title', {});
    title.textContent = n ? `${nameOf(code)}: ${label(n)}` : nameOf(code);
    e.appendChild(title);
    return e;
  };
  svg.setAttribute('viewBox', `0 0 ${map.width} ${map.height}`);
  svg.replaceChildren();
  const land = el('g', { class: 'wm-land' });
  for (const [code, d] of map.countries) land.appendChild(decorate(el('path', { d }), code));
  svg.appendChild(land);
  const dots = el('g', { class: 'wm-dots' });
  for (const [code, [x, y]] of Object.entries(map.points)) dots.appendChild(decorate(el('circle', { cx: x, cy: y, r: counts[code] ? 3.5 : 2 }), code));
  svg.appendChild(dots);
};
