// Erzeugt die Weltkarte für App und Server-Seite: app/ui/worldmap.js und server/public/worldmap.js
// (Kartendaten plus die Zeichenfunktion aus render.js).
// Quelle: Natural Earth, Admin 0 Countries 1:110 Mio. (gemeinfrei), Version fest auf v5.1.2.
// Nur beim Aktualisieren der Karte nötig: `npm install` und `npm run build` in diesem Ordner.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { geoNaturalEarth1, geoPath } from 'd3-geo';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, '..', '..');
const SOURCE = 'https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_110m_admin_0_countries.geojson';
const W = 800;

const res = await fetch(SOURCE);
if (!res.ok) throw new Error(`Download fehlgeschlagen: ${res.status}`);
const geo = await res.json();

// Antarktis weglassen: niemand rechnet dort, und die bewohnten Länder bekommen mehr Platz.
const features = geo.features.filter((f) => f.properties.ISO_A2_EH !== 'AQ');
const all = { type: 'FeatureCollection', features };
const projection = geoNaturalEarth1().fitWidth(W - 8, all);
const [[, top]] = geoPath(projection).bounds(all);
projection.translate([projection.translate()[0] + 4, projection.translate()[1] - top + 4]);
const path = geoPath(projection).digits(1);
const H = Math.ceil(path.bounds(all)[1][1] + 4);

// ISO_A2_EH statt ISO_A2: dort haben z. B. Frankreich und Norwegen ihren Code. Gebiete ohne Code ('-99')
// werden als Land ohne Code gezeichnet (leerer String) und nie eingefärbt.
const countries = features
  .map((f) => [/^[A-Z]{2}$/.test(f.properties.ISO_A2_EH) ? f.properties.ISO_A2_EH : '', path(f)])
  .sort((a, b) => a[0].localeCompare(b[0]));
const codes = new Set(countries.map(([c]) => c));

// Länder aus der App-Liste, die bei dieser Auflösung keine Fläche haben (Kleinstaaten), bekommen einen Punkt.
const list = readFileSync(join(ROOT, 'app', 'ui', 'countries.js'), 'utf8');
const points = {};
for (const [, code, lat, lon] of list.matchAll(/\['([A-Z]{2})',\s*(-?[\d.]+),\s*(-?[\d.]+)\]/g)) {
  if (codes.has(code)) continue;
  const [x, y] = projection([Number(lon), Number(lat)]);
  points[code] = [Math.round(x * 10) / 10, Math.round(y * 10) / 10];
}

const out = `// Erzeugt von tools/worldmap/build.mjs – nicht von Hand ändern.
// Kartendaten: Made with Natural Earth (naturalearthdata.com), gemeinfrei. Projektion: Natural Earth, ohne Antarktis.
// countries: [ISO-3166-Code, SVG-Pfad]; points: Kleinstaaten ohne eigene Fläche als [x, y].
window.WORLDMAP = ${JSON.stringify({ width: W, height: H, countries, points })};

${readFileSync(join(HERE, 'render.js'), 'utf8')}`;
for (const target of [join(ROOT, 'app', 'ui', 'worldmap.js'), join(ROOT, 'server', 'public', 'worldmap.js')]) {
  writeFileSync(target, out);
  console.log(`${target}: ${(out.length / 1024).toFixed(0)} KB, ${countries.length} Flächen, ${Object.keys(points).length} Punkte`);
}
