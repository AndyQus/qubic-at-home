**English** · [Deutsch](DESIGN.de.md)

# Qubic@home – UI design guide

For everyone working on the desktop app UI (`app/ui`). To keep all pages looking the same there are fixed building blocks. All rules live in [`app/ui/style.css`](../app/ui/style.css), split into five sections:

| Section | Contents |
| --- | --- |
| 1. Design tokens | Colours, font sizes, spacing, radii as CSS variables |
| 2. Base | Foundation elements: `body`, headings, form fields |
| 3. Layout | Page structure, rows, columns, grids |
| 4. Building blocks | Reusable classes for all pages |
| 5. Pages | Things that exist exactly once (world map, chart, log …) |

## Rules

1. **Building blocks first, then new things.** A new page is built from the classes in section 4. Own rules only when no matching block exists; then in section 5 under the page.
2. **No hard-coded values.** Colours, font sizes, radii and spacing come from tokens (`var(--…)`). If one is missing, add it as a token in section 1 first.
3. **No inline styles** (`style="…"`) in HTML. Exception: values JavaScript sets at runtime (e.g. bar height, `--n`).
4. **If a block is needed twice**, it belongs in section 4 and in this list.
5. Narrow windows and `prefers-reduced-motion` are collected at the end of the file.
6. **Never scroll horizontally.** Content adapts to the window width (smallest app window 900 px): rows (`.row`, `.between`, `.tabs`) wrap, table cells wrap at word boundaries (`td.wrap` for names and addresses also mid-word), numbers with units (`td.num`) stay together. Hidden tooltips have `display: none` so they create no width; a ⓘ near the right edge opens to the left by itself (`placeTip` in `app.js`). Check: in the preview `main.scrollWidth` = `main.clientWidth`.

## Design tokens

| Token | Value | Used for |
| --- | --- | --- |
| `--bg` / `--card` / `--raised` | dark → lighter | Background / panel / tooltip, active navigation |
| `--detail` / `--detail-line` | slightly blue | Panel with another computer's settings (`.card.detail`) |
| `--line` | border | Borders and dividers |
| `--text` / `--muted` | light / grey-blue | Values and text / headings, explanations |
| `--accent` / `--accent-soft` | green | Running, good, main action / selection |
| `--amber`, `--red` | yellow, red | Notice / error, "falling" (always with text or symbol) |
| `--fs-sm` | 13 px | Panel heading, text below values, table header |
| `--fs-value` | 20 px | Value in panels |
| `--fs-xs` / `--fs-md` | 12 / 14 px | Chart, badges / body text |
| `--gap` / `--gap-lg` | 12 / 16 px | Between panels / between blocks |
| `--r-sm` / `--r-md` / `--r-lg` | 8 / 12 / 14 px | Buttons / value panels, tables / large panels |
| `--touch` | 44 px | Minimum height of large click targets (navigation, chips) |
| `--btn-h` | 36 px | Height of all buttons |
| `--viz-bg`, `--viz-grid`, `--viz-up`, `--viz-down`, `--viz-sol`, `--viz-brain`, `--viz-c1` … `--viz-c8` | #111, #444, yellow, purple, gold (solution wave in brain), red (neurons and mesh in brain, drawn dampened), colours per computer | Animations only: neurons (`neural.js`, colours as in the original "ann-visualizer") and brain (`brain.js`, same colours per computer) |

## Logo

The Qubic mark in a violet-to-cyan gradient, surrounded by twelve dots as a network; three of them are green like computing PCs. The tile uses the background color `--bg`.

- Only source: `tools/icons/build.py`. It generates `app/ui/logo.svg` (sidebar, setup), all files in `app/src-tauri/icons/` (window, taskbar, installer) and `logo.svg`, `favicon.ico` and `apple-touch-icon.png` in `server/public/`. Do not edit these by hand; change the script and run `python tools/icons/build.py`.
- Up to 40 px a simplified version applies: larger mark, only the three green dots, bars aligned to whole pixels. The icon next to the clock always uses it (`icons/32x32.png`).
- The shape of the Qubic mark stays unchanged, it is only scaled.
- After a change, retake the pictures in `docs/screenshots/` and `server/public/guide/`.

## Building blocks

### Tile panel (`.card.tile`)

Heading, value, text below, optional ⓘ. The same on all pages: heading and text 13 px, value 20 px.

```html
<div class="card tile">
  <div class="label"><span>Heading</span><span class="info" data-i18n-tip="tip.key" tabindex="0" role="img" aria-label="">i</span></div>
  <div class="big">1,234</div>
  <div class="muted tiny">Text below</div>
</div>
```

- Value and note on one line (saves height): `<div class="valrow"><div class="big">244</div><span class="muted tiny">ends in …</span></div>`
- Two values stacked: `<div class="big lines">` with `\n` in the text.
- Placeholder instead of value (e.g. "after 1 h"): `<div class="big small muted">`.
- Value colour: `accent` (good) or `dir up` / `dir down` (▲ / ▼).
- Progress: `<div class="bar"><span style="width: …"></span></div>` (width set by JavaScript).
- In JavaScript: `payTile()` and `fillTile()` in `app.js` build this panel.

### Panel grid (`.tiles`)

`<div class="tiles">` places panels side by side: as many columns as `--n` (default 5), below 1180 px 3, below 760 px 2. For exactly four panels `<div class="tiles tiles-4">` (below 980 px 2 columns). When the count changes at runtime, JavaScript sets `--n`.

### Explanation behind ⓘ (`.info`)

Longer explanations are not shown visibly on the page but behind a ⓘ. Only warnings and notices that must be read before clicking stay visible.

```html
<span class="info" data-i18n-tip="key" tabindex="0" role="img" aria-label="">i</span>
```

- `applyI18n()` sets text and `aria-label` from `data-i18n-tip`, also on language change. Text from JavaScript: set `el.dataset.tip = …` and `aria-label`.
- `placeTip()` in `app.js` computes the position: below the ⓘ, above it when space is short, always inside the content area (in dialogs: the window). No rules per page needed.
- In a checkbox label (`label.check`) a click on ⓘ does not toggle the checkbox (`app.js`).
- There is only one tooltip element (`#tooltip`) for everything with `data-tip`, including other elements such as chart columns (`.pcol`, tooltip above).

### More building blocks

| Class | Used for |
| --- | --- |
| `.card` | Surface with border; `.card.warn` for notices; `.card.detail` (blue) for another computer's settings, containing the same tabs as *Settings* |
| `.row` | Page heading row: `<h1>` on the left, button on the right; multiple buttons next to each other stand together on the right (e.g. *Pause CPU*, *Pause GPU*) |
| `.between` | Row with content left and right; `.between.tight` for label + ⓘ |
| `.stack`, `.cols`, `.split`, `.grid2` | Columns and stacks |
| `.link` (+ `.small`) | Text link that opens a website in the browser (e.g. server page); less prominent than a button, text ends with ↗ |
| `.btn`, `.btn.danger` | Buttons: all the same (outlined, green, 36 px high, token `--btn-h`); `.danger` red for delete; `.paused` yellow (`--amber`) for a paused part (*Resume CPU* / *Resume GPU*) |
| `.tabs` + `.tab` | Switch between sections of a page |
| `.chips` + `.chip` | Selection with an extra value (e.g. year + total), `aria-pressed` marks the selection |
| `.pill`, `.dot`, `.badge` | Status; `button.badge` is a clickable badge (e.g. "New version" on the home page) |
| `.alert`, `.warntext`, `.differs` | Error, warning, difference |
| `.navversion .badge.beta` | "Beta" badge next to the version in the sidebar (explanation as `title`) |
| `.sources` | Bulleted list of data sources (*Settings › Info*) |
| `.table` (+ `.compact`, `.clickable`, `td.num`, `tr.sumrow`, `tr.me`) | Tables |
| `.form`, `.check`, `.choice`, `.inset` | Forms, checkboxes, choice cards, highlighted box |
| `.label`, `.muted`, `.small`, `.tiny`, `.accent` | Text |
| `.push-right` | Push an element to the right in a flex row |
| `.modal` | Dialog over the page |

## Adding a new page

1. `<section id="view-…" class="view" hidden>` with `.row` as heading row.
2. Key figures as `.tiles` with `.card.tile`.
3. Explanations behind ⓘ, texts in `i18n.js` (German and English).
4. Tables with `.table`, selection with `.tabs` or `.chips`.
5. Check in the preview (`node app/preview/serve.mjs`, see [TECHNICAL.md](TECHNICAL.md)) at 1280 px and 900 px.
