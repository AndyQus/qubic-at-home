"""Bilder und GIFs für den Tab „Anleitung“ der Server-Webseite erzeugen.

Nimmt die Browser-Vorschau der App (app/preview) mit Playwright auf, auf Deutsch und Englisch.
Ergebnis: server/public/guide/<de|en>/*.png und *.gif

Voraussetzungen:
  - Server lokal auf http://localhost:8080 (z. B. docker run -p 127.0.0.1:8080:8080 andyqus/qubic-at-home)
  - App-Vorschau:  node app/preview/serve.mjs   (http://localhost:1420)
  - Python mit Playwright (pip install playwright; playwright install chromium) und ffmpeg im PATH

Aufruf im Projektordner:  python tools/guide-media/capture.py
"""
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "server" / "public" / "guide"
PREVIEW = "http://localhost:1420"
SIZE = {"width": 1120, "height": 720}  # Fenstergröße der App (tauri.conf.json)
# Erfundene Adresse für die Bilder, keine echte Qubic-ID
SAMPLE_ADDRESS = "EXAMPLE".ljust(60, "A")

# Läuft vor jeder Seite: blendet die Hinweisleiste der Vorschau aus (auch nach einem Neuladen) und
# zeichnet in Videos einen sichtbaren Mauszeiger, damit man in den GIFs sieht, wohin geklickt wird.
INIT = """
(() => {
  const drop = () => document.querySelectorAll('body > div').forEach((e) => {
    if (e.style.position === 'fixed' && e.style.bottom === '0px') e.remove();
  });
  new MutationObserver(drop).observe(document, { childList: true, subtree: true });
  if (!window.__GUIDE_CURSOR) return;
  addEventListener('DOMContentLoaded', () => {
    const c = document.createElement('div');
    c.id = '__cursor';
    c.style.cssText = 'position:fixed;z-index:100000;left:0;top:0;width:22px;height:22px;margin:-11px 0 0 -11px;border-radius:50%;'
      + 'background:rgba(255,255,255,.85);border:2px solid #0E131C;box-shadow:0 0 0 3px rgba(61,220,151,0);pointer-events:none;'
      + 'transition:transform .45s ease, box-shadow .2s ease;transform:translate(560px,600px)';
    document.body.appendChild(c);
  });
})();
"""


def fresh_page(browser, lang, query="", video_dir=None):
    ctx = browser.new_context(
        viewport=SIZE,
        locale="de-DE" if lang == "de" else "en-US",
        device_scale_factor=1,
        record_video_dir=video_dir,
        record_video_size=SIZE if video_dir else None,
    )
    if video_dir:
        ctx.add_init_script("window.__GUIDE_CURSOR = true;")
    ctx.add_init_script(INIT)
    page = ctx.new_page()
    page.goto(PREVIEW + "/")
    page.evaluate("() => localStorage.clear()")
    page.goto(PREVIEW + "/" + query)
    page.wait_for_timeout(1800)
    return ctx, page


def cursor_to(page, x, y, animate=True):
    page.evaluate("""([x, y, a]) => { const c = document.getElementById('__cursor'); if (!c) return;
      c.style.transition = a ? 'transform .45s ease, box-shadow .2s ease' : 'none';
      c.style.transform = `translate(${x}px, ${y}px)`; }""", [x, y, animate])


def click(page, selector):
    """Sichtbaren Zeiger zum Element bewegen, kurz aufleuchten lassen, dann klicken."""
    el = page.locator(selector).first
    box = el.bounding_box()
    cursor_to(page, box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
    page.wait_for_timeout(650)
    page.evaluate("""() => { const c = document.getElementById('__cursor');
      if (c) { c.style.boxShadow = '0 0 0 10px rgba(61,220,151,.55)'; setTimeout(() => { c.style.boxShadow = '0 0 0 3px rgba(61,220,151,0)'; }, 350); } }""")
    page.wait_for_timeout(250)
    el.click()


def shot(page, name, lang, card=False):
    """Bildschirmfoto; card=True schneidet auf die Karte der Einrichtung zu (mit etwas Rand)."""
    page.wait_for_timeout(400)
    path = OUT / lang / f"{name}.png"
    if card:
        box = page.locator("#onboarding .ob-card").bounding_box()
        m = 24
        x, y = max(box["x"] - m, 0), max(box["y"] - m, 0)
        clip = {"x": x, "y": y, "width": min(box["width"] + 2 * m, SIZE["width"] - x),
                "height": min(box["height"] + 2 * m, SIZE["height"] - y)}
        page.screenshot(path=str(path), clip=clip)
    else:
        page.screenshot(path=str(path))
    print("  ", path.relative_to(ROOT))


def step(page, n):
    page.locator(f'#onboarding .ob-step[data-step="{n}"]').wait_for(state="visible")


def onboarding_stills(browser, lang):
    ctx, page = fresh_page(browser, lang)
    step(page, 1)
    shot(page, "1-welcome", lang, card=True)
    page.click('.ob-step[data-step="1"] [data-next="2"]')
    step(page, 2)
    page.wait_for_timeout(1500)  # Prüfung des Computers
    shot(page, "2-check", lang, card=True)
    page.click("#hw-next")
    step(page, 3)
    shot(page, "3-who", lang, card=True)
    page.fill("#ob-address", SAMPLE_ADDRESS)
    page.click("#ob-go")
    step(page, 4)
    shot(page, "4-done", lang, card=True)
    page.click("#ob-finish")
    page.wait_for_timeout(3500)  # Startseite füllt sich
    shot(page, "5-home", lang)
    ctx.close()


def settings_stills(browser, lang):
    ctx, page = fresh_page(browser, lang, "?schnellstart=ich&beispielrechner")
    page.click('.nav[data-view="settings"]')
    page.click('.tab[data-stab="recipients"]')
    shot(page, "7-settings-recipients", lang)
    page.click('.nav[data-view="servers"]')
    page.wait_for_timeout(1500)
    shot(page, "8-servers", lang)
    ctx.close()


def to_gif(webm, gif, start=0.0):
    """WebM in ein kleines GIF umwandeln (eigene Farbpalette, 10 Bilder/s, 800 px breit)."""
    vf = "fps=10,scale=800:-1:flags=lanczos"
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-ss", str(start), "-i", str(webm),
         "-vf", f"{vf},split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle",
         "-loop", "0", str(gif)],
        check=True,
    )
    print("  ", gif.relative_to(ROOT), f"{gif.stat().st_size // 1024} KB")


def record(browser, lang, name, query, actions):
    tmp = Path(tempfile.mkdtemp())
    ctx, page = fresh_page(browser, lang, query, video_dir=str(tmp))
    lead = 2.0  # Ladezeit am Anfang des Videos abschneiden
    actions(page)
    page.wait_for_timeout(1200)
    video = page.video.path()
    ctx.close()
    to_gif(Path(video), OUT / lang / f"{name}.gif", start=lead)
    shutil.rmtree(tmp, ignore_errors=True)


def setup_flow(page):
    """Erster Start: Willkommen → Prüfung → Für wen (Projekt wählen) → Mitmachen → Startseite."""
    pause = page.wait_for_timeout
    step(page, 1); pause(1400)
    click(page, '.ob-step[data-step="1"] [data-next="2"]')
    step(page, 2); pause(2200)
    click(page, "#hw-next")
    step(page, 3); pause(1400)
    click(page, "#ob-want-self"); pause(700)      # „Für mich“ abwählen
    click(page, "#ob-want-project"); pause(1800)  # „Für ein Projekt“ wählen
    click(page, "#ob-go")
    step(page, 4); pause(2200)
    click(page, "#ob-finish"); pause(3500)


def when_flow(page):
    """Einstellungen: Kerne verschieben und „Nur, wenn ich den PC nicht benutze“ wählen."""
    pause = page.wait_for_timeout
    click(page, '.nav[data-view="settings"]'); pause(1200)
    box = page.locator("#s-threads").bounding_box()
    y = box["y"] + box["height"] / 2
    x0 = box["x"] + box["width"] * 0.465  # Regler steht ab Werk auf der Hälfte
    cursor_to(page, x0, y); pause(700)
    page.mouse.move(x0, y)
    page.mouse.down()
    for i in range(1, 13):
        x = x0 - i * box["width"] * 0.02
        page.mouse.move(x, y)
        cursor_to(page, x, y, animate=False)
        pause(70)
    page.mouse.up(); pause(900)
    click(page, 'input[name="when"][value="idle"]'); pause(1400)
    click(page, "#save"); pause(2200)


def main():
    if shutil.which("ffmpeg") is None:
        sys.exit("ffmpeg fehlt im PATH")
    with sync_playwright() as p:
        browser = p.chromium.launch()
        for lang in ("de", "en"):
            print(f"[{lang}]")
            (OUT / lang).mkdir(parents=True, exist_ok=True)
            onboarding_stills(browser, lang)
            settings_stills(browser, lang)
            record(browser, lang, "setup", "", setup_flow)
            record(browser, lang, "when", "?schnellstart=ich", when_flow)
        browser.close()


if __name__ == "__main__":
    main()
