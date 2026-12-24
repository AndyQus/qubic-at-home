"""Logo und App-Symbole von Qubic@home erzeugen.

Einzige Quelle des Logos: das Qubic-Zeichen im Verlauf, darum zwölf Punkte als Netzwerk, drei davon
grün wie rechnende Computer. Bis 40 px gilt eine vereinfachte Fassung (größeres Zeichen, nur die drei
grünen Punkte), weil die kleinen Punkte dort nicht mehr zu erkennen sind.

Ergebnis:
  app/ui/logo.svg            Logo in der Navigation der App
  app/src-tauri/icons/*      Symbole für Fenster, Taskleiste, Infobereich und Installer
  server/public/*            Logo und Browser-Symbole der Server-Webseite

Voraussetzung: Python mit Pillow.  Aufruf im Projektordner:  python tools/icons/build.py
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
ICONS = ROOT / "app" / "src-tauri" / "icons"
WEB = ROOT / "server" / "public"

GRID = 512                    # Zeichenraster
TILE, RADIUS = "#0E131C", 114  # Kachel (Farbe wie --bg)
GREEN, GREY = "#3DDC97", "#4A5D7A"
VIOLET, CYAN = "#7E6FFF", "#4EE0FC"

# Qubic-Zeichen: zwei Balken (x, y, Breite, Höhe) im Original-Raster 14.0035 × 24, unverändert übernommen
MARK_W, MARK_H = 14.0035, 24
BARS = [(0, 0, 6.01795, 18.0012), (8.02734, 0, 5.97616, 24)]


def mark(height):
    k = height / MARK_H
    x0, y0 = (GRID - MARK_W * k) / 2, (GRID - height) / 2
    return [(x0 + x * k, y0 + y * k, w * k, h * k) for x, y, w, h in BARS]


def dot(angle, distance, r, color):
    a = math.radians(angle)
    return (GRID / 2 + distance * math.cos(a), GRID / 2 + distance * math.sin(a), r, color)


LIT = (-45, 105, 195)  # Winkel der drei grünen Punkte
FULL = (mark(226), [dot(a, 188, 32, GREEN) if a in LIT else dot(a, 188, 14, GREY) for a in range(-75, 285, 30)])
SMALL_DOTS = [dot(a, 212, 40, GREEN) for a in LIT]
# Kleine Symbole: Balken auf ganze Pixel legen (Breite Balken, Breite Lücke), sonst verschwimmt die Lücke
SMALL = {16: (2, 1), 20: (3, 1), 24: (4, 1), 32: (5, 2), 40: (6, 2)}


def small(size):
    bar, gap = SMALL[size]
    width = 2 * bar + gap
    height = round(width * MARK_H / MARK_W)
    x, y, k = (size - width) // 2, (size - height) // 2, GRID / size
    return ([(x * k, y * k, bar * k, round(height * 0.75) * k), ((x + bar + gap) * k, y * k, bar * k, height * k)], SMALL_DOTS)


def svg(bars, dots):
    x0, y0 = bars[0][0], bars[0][1]
    x1, y1 = bars[1][0] + bars[1][2], bars[1][1] + bars[1][3]
    n = lambda v: f"{v:.2f}".rstrip("0").rstrip(".")
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {GRID} {GRID}">',
        "  <!-- Erzeugt von tools/icons/build.py, nicht von Hand ändern -->",
        f'  <defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="{n(x0)}" y1="{n(y0)}" x2="{n(x1)}" y2="{n(y1)}">'
        f'<stop stop-color="{VIOLET}"/><stop offset="1" stop-color="{CYAN}"/></linearGradient></defs>',
        f'  <rect width="{GRID}" height="{GRID}" rx="{RADIUS}" fill="{TILE}"/>',
    ]
    out += [f'  <circle cx="{n(x)}" cy="{n(y)}" r="{r}" fill="{c}"/>' for x, y, r, c in dots]
    out += [f'  <rect x="{n(x)}" y="{n(y)}" width="{n(w)}" height="{n(h)}" fill="url(#g)"/>' for x, y, w, h in bars]
    return "\n".join(out + ["</svg>", ""])


def rgb(color):
    return tuple(int(color[i:i + 2], 16) for i in (1, 3, 5))


def png(size):
    """Achtfach größer zeichnen und verkleinern, damit die Kanten glatt werden."""
    bars, dots = small(size) if size in SMALL else FULL
    big = size * 8
    k = big / GRID
    shape = lambda: Image.new("L", (big, big), 0)

    img = Image.new("RGB", (big, big), TILE)
    d = ImageDraw.Draw(img)
    for x, y, r, c in dots:
        d.ellipse([(x - r) * k, (y - r) * k, (x + r) * k - 1, (y + r) * k - 1], fill=c)

    # Verlauf entlang der Diagonale des Zeichens
    x0, y0 = bars[0][0], bars[0][1]
    dx, dy = bars[1][0] + bars[1][2] - x0, bars[1][1] + bars[1][3] - y0
    g = min(big, 512)
    a, b, s, ramp = rgb(VIOLET), rgb(CYAN), GRID / g, Image.new("RGB", (g, g))
    px = ramp.load()
    for j in range(g):
        for i in range(g):
            t = ((i * s - x0) * dx + (j * s - y0) * dy) / (dx * dx + dy * dy)
            t = min(max(t, 0), 1)
            px[i, j] = tuple(round(p + (q - p) * t) for p, q in zip(a, b))
    m = shape()
    dm = ImageDraw.Draw(m)
    for x, y, w, h in bars:
        dm.rectangle([round(x * k), round(y * k), round((x + w) * k) - 1, round((y + h) * k) - 1], fill=255)
    img.paste(ramp.resize((big, big), Image.BICUBIC), (0, 0), m)

    tile = shape()
    ImageDraw.Draw(tile).rounded_rectangle([0, 0, big - 1, big - 1], radius=RADIUS * k, fill=255)
    img = img.resize((size, size), Image.BOX).convert("RGBA")
    img.putalpha(tile.resize((size, size), Image.BOX))
    return img


def save_ico(path, sizes):
    images = [png(s) for s in sizes]
    images[0].save(path, sizes=[i.size for i in images], append_images=images[1:])


def main():
    for folder in (ROOT / "app" / "ui", WEB):
        (folder / "logo.svg").write_text(svg(*FULL), encoding="utf-8", newline="\n")
    for name, size in (("32x32.png", 32), ("128x128.png", 128), ("icon.png", 512)):
        png(size).save(ICONS / name, optimize=True)
    # Jede Größe eigens gezeichnet; Windows wählt daraus die passende für Taskleiste und Infobereich
    save_ico(ICONS / "icon.ico", (256, 128, 64, 48, 40, 32, 24, 20, 16))
    save_ico(WEB / "favicon.ico", (48, 32, 16))
    png(180).save(WEB / "apple-touch-icon.png", optimize=True)
    print("Logo und Symbole erzeugt")


if __name__ == "__main__":
    main()
