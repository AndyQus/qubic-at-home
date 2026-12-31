[English](DESIGN.md) · **Deutsch**

# Qubic@home – Gestaltung der Oberfläche

Für alle, die an der Oberfläche der Computer-App arbeiten (`app/ui`). Damit alle Seiten gleich aussehen, gibt es feste Bausteine. Alle Regeln stehen in [`app/ui/style.css`](../app/ui/style.css), aufgeteilt in fünf Abschnitte:

| Abschnitt | Inhalt |
| --- | --- |
| 1. Design-Tokens | Farben, Schriftgrößen, Abstände, Radien als CSS-Variablen |
| 2. Basis | Grundelemente: `body`, Überschriften, Formularfelder |
| 3. Layout | Seitenaufbau, Zeilen, Spalten, Raster |
| 4. Bausteine | wiederverwendbare Klassen für alle Seiten |
| 5. Seiten | was es genau einmal gibt (Weltkarte, Diagramm, Protokoll …) |

## Regeln

1. **Erst Bausteine, dann Neues.** Eine neue Seite besteht aus den Klassen in Abschnitt 4. Eigene Regeln nur, wenn es keinen passenden Baustein gibt; dann in Abschnitt 5 unter der Seite.
2. **Keine festen Werte.** Farben, Schriftgrößen, Radien und Abstände kommen aus den Tokens (`var(--…)`). Fehlt einer, zuerst als Token in Abschnitt 1 anlegen.
3. **Keine Inline-Styles** (`style="…"`) im HTML. Ausnahme: Werte, die JavaScript zur Laufzeit setzt (z. B. Balkenhöhe, `--n`).
4. **Wird ein Baustein zweimal gebraucht**, gehört er nach Abschnitt 4 und hier in die Liste.
5. Schmale Fenster und `prefers-reduced-motion` stehen gesammelt am Ende der Datei.
6. **Nie seitlich scrollen.** Inhalte passen sich der Fensterbreite an (kleinstes App-Fenster 900 px): Zeilen (`.row`, `.between`, `.tabs`) brechen um, Tabellenzellen umbrechen an Wortgrenzen (`td.wrap` für Namen und Adressen auch mitten im Wort), Zahlen mit Einheit (`td.num`) bleiben zusammen. Versteckte Tooltips haben `display: none`, damit sie keine Breite erzeugen; ein ⓘ nahe am rechten Rand öffnet von selbst nach links (`placeTip` in `app.js`). Prüfen: in der Vorschau `main.scrollWidth` = `main.clientWidth`.

## Design-Tokens

| Token | Wert | Wofür |
| --- | --- | --- |
| `--bg` / `--card` / `--raised` | dunkel → heller | Hintergrund / Panel / Tooltip, aktive Navigation |
| `--detail` / `--detail-line` | leicht blau | Panel mit Einstellungen eines anderen Rechners (`.card.detail`) |
| `--line` | Rahmen | Rahmen und Trennlinien |
| `--text` / `--muted` | hell / grau-blau | Werte und Text / Überschriften, Erklärungen |
| `--accent` / `--accent-soft` | grün | läuft, gut, Hauptaktion / Auswahl |
| `--amber`, `--red` | gelb, rot | Hinweis / Fehler, „fällt“ (immer mit Wort oder Symbol) |
| `--fs-sm` | 13 px | Panel-Überschrift, Text unter Werten, Tabellenkopf |
| `--fs-value` | 20 px | Wert in Panels |
| `--fs-xs` / `--fs-md` | 12 / 14 px | Diagramm, Badges / Fließtext |
| `--gap` / `--gap-lg` | 12 / 16 px | zwischen Panels / zwischen Blöcken |
| `--r-sm` / `--r-md` / `--r-lg` | 8 / 12 / 14 px | Buttons / Panels mit Wert, Tabellen / große Panels |
| `--touch` | 44 px | Mindesthöhe großer Klickflächen (Navigation, Chips) |
| `--btn-h` | 36 px | Höhe aller Buttons |
| `--viz-bg`, `--viz-grid`, `--viz-up`, `--viz-down`, `--viz-sol`, `--viz-brain`, `--viz-c1` … `--viz-c8` | #111, #444, gelb, lila, gold (Lösungswelle im Gehirn), rot (Neuronen und Geflecht im Gehirn, gedämpft gezeichnet), Farben je Rechner | nur Animationen: Neuronen (`neural.js`, Farben wie im Original „ann-visualizer“) und Gehirn (`brain.js`, gleiche Farben je Rechner) |

## Logo

Das Qubic-Zeichen im Verlauf von Violett nach Cyan, darum zwölf Punkte als Netzwerk; drei davon sind grün wie rechnende PCs. Die Kachel hat die Hintergrundfarbe `--bg`.

- Einzige Quelle: `tools/icons/build.py`. Das Skript erzeugt `app/ui/logo.svg` (Seitenleiste, Einrichtung), alle Dateien in `app/src-tauri/icons/` (Fenster, Taskleiste, Installer) sowie `logo.svg`, `favicon.ico` und `apple-touch-icon.png` in `server/public/`. Diese nicht von Hand ändern, sondern das Skript anpassen und `python tools/icons/build.py` ausführen.
- Bis 40 px gilt eine vereinfachte Fassung: größeres Zeichen, nur die drei grünen Punkte, Balken auf ganzen Pixeln. Das Symbol neben der Uhr nutzt immer diese Fassung (`icons/32x32.png`).
- Die Form des Qubic-Zeichens bleibt unverändert, es wird nur skaliert.
- Nach einer Änderung die Bilder in `docs/screenshots/` und `server/public/guide/` neu aufnehmen.

## Bausteine

### Panel mit Wert (`.card.tile`)

Überschrift, Wert, Text darunter, optional ⓘ. Auf allen Seiten gleich: Überschrift und Text 13 px, Wert 20 px.

```html
<div class="card tile">
  <div class="label"><span>Überschrift</span><span class="info" data-i18n-tip="tip.key" tabindex="0" role="img" aria-label="">i</span></div>
  <div class="big">1.234</div>
  <div class="muted tiny">Text darunter</div>
</div>
```

- Wert und Zusatz in einer Zeile (spart Höhe): `<div class="valrow"><div class="big">244</div><span class="muted tiny">endet in …</span></div>`
- Zwei Werte untereinander: `<div class="big lines">` und im Text `\n`.
- Platzhalter statt Wert (z. B. „ab 1 Std.“): `<div class="big small muted">`.
- Farbe des Werts: `accent` (gut) oder `dir up` / `dir down` (▲ / ▼).
- Fortschritt: `<div class="bar"><span style="width: …"></span></div>` (Breite setzt JavaScript).
- In JavaScript: `payTile()` und `fillTile()` in `app.js` bauen dieses Panel.

### Raster für Panels (`.tiles`)

`<div class="tiles">` legt Panels nebeneinander: so viele Spalten wie `--n` (Standard 5), unter 1180 px 3, unter 760 px 2. Für genau vier Panels `<div class="tiles tiles-4">` (unter 980 px 2 Spalten). Wechselt die Anzahl zur Laufzeit, setzt JavaScript `--n`.

### Erklärung hinter ⓘ (`.info`)

Längere Erklärungen stehen nicht sichtbar auf der Seite, sondern hinter einem ⓘ. Sichtbar bleiben nur Warnungen und Hinweise, die man vor einem Klick lesen muss.

```html
<span class="info" data-i18n-tip="schluessel" tabindex="0" role="img" aria-label="">i</span>
```

- `applyI18n()` setzt Text und `aria-label` aus `data-i18n-tip`, auch beim Sprachwechsel. Text aus JavaScript: `el.dataset.tip = …` und `aria-label` setzen.
- Die Position berechnet `placeTip()` in `app.js`: unter dem ⓘ, bei wenig Platz darüber, immer innerhalb des Inhaltsbereichs (in Dialogen: des Fensters). Keine eigenen Regeln je Seite nötig.
- In einer Beschriftung mit Haken (`label.check`) schaltet ein Klick auf ⓘ den Haken nicht um (`app.js`).
- Es gibt nur ein Tooltip-Element (`#tooltip`) für alles mit `data-tip`, auch für andere Elemente wie Diagrammspalten (`.pcol`, Tooltip darüber).

### Weitere Bausteine

| Klasse | Wofür |
| --- | --- |
| `.card` | Fläche mit Rahmen; `.card.warn` für Hinweise; `.card.detail` (blau) für Einstellungen eines anderen Rechners, darin dieselben Tabs wie bei *Einstellungen* |
| `.row` | Kopfzeile einer Seite: `<h1>` links, Button rechts; mehrere Buttons hintereinander stehen rechts zusammen (z. B. *CPU pausieren*, *GPU pausieren*) |
| `.between` | Zeile mit Inhalt links und rechts; `.between.tight` für Label + ⓘ |
| `.stack`, `.cols`, `.split`, `.grid2` | Spalten und Stapel |
| `.link` (+ `.small`) | Textlink, der eine Webseite im Browser öffnet (z. B. Serverseite); unauffälliger als ein Button, Text endet auf ↗ |
| `.btn`, `.btn.danger` | Buttons: alle gleich (umrandet, grün, 36 px hoch, Token `--btn-h`); `.danger` rot für Löschen; `.paused` gelb (`--amber`) für einen angehaltenen Teil (*CPU weiter* / *GPU weiter*) |
| `.tabs` + `.tab` | Bereiche einer Seite umschalten |
| `.chips` + `.chip` | Auswahl mit Zusatzwert (z. B. Jahr + Summe), `aria-pressed` markiert die Auswahl |
| `.pill`, `.dot`, `.badge` | Status; `button.badge` ist ein anklickbares Abzeichen (z. B. „Neue Version“ auf der Startseite) |
| `.alert`, `.warntext`, `.differs` | Fehler, Warnung, Abweichung |
| `.navversion .badge.beta` | Abzeichen „Beta“ neben der Version in der Seitenleiste (Erklärung als `title`) |
| `.sources` | Aufzählung der Datenquellen (*Einstellungen › Info*) |
| `.table` (+ `.compact`, `.clickable`, `td.num`, `tr.sumrow`, `tr.me`) | Tabellen |
| `.form`, `.check`, `.choice`, `.inset` | Formulare, Haken, Auswahlkarten, hervorgehobener Kasten |
| `.label`, `.muted`, `.small`, `.tiny`, `.accent` | Text |
| `.push-right` | Element in einer Flex-Zeile nach rechts schieben |
| `.modal` | Dialog über der Seite |

## Neue Seite anlegen

1. `<section id="view-…" class="view" hidden>` mit `.row` als Kopfzeile.
2. Kennzahlen als `.tiles` mit `.card.tile`.
3. Erklärungen hinter ⓘ, Texte in `i18n.js` (Deutsch und Englisch).
4. Tabellen mit `.table`, Auswahl mit `.tabs` oder `.chips`.
5. Prüfen in der Vorschau (`node app/preview/serve.mjs`, siehe [TECHNICAL.de.md](TECHNICAL.de.md)) bei 1280 px und 900 px.
