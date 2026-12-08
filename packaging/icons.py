"""Generate the Khanlume app icon set from scratch (original artwork).

Brand: indigo #2e1f8f -> teal #0891b2, gold lumen accent #fbbf24.
Run from anywhere: `python packaging/icons.py`.
Needs Pillow (`pip install pillow`).
"""
import os
from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ICON = os.path.join(ROOT, "assets", "app-icon")
S = 1024
SS = 2  # supersample

INDIGO = (46, 31, 143)
TEAL = (8, 145, 178)
GOLD = (251, 191, 36)
WHITE = (255, 255, 255)
ICO_SIZES = [(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (128, 128), (256, 256)]


def gradient(size):
    img = Image.new("RGB", (size, size))
    px = img.load()
    for y in range(size):
        for x in range(size):
            t = (x + y) / (2 * (size - 1))
            px[x, y] = (
                round(INDIGO[0] + (TEAL[0] - INDIGO[0]) * t),
                round(INDIGO[1] + (TEAL[1] - INDIGO[1]) * t),
                round(INDIGO[2] + (TEAL[2] - INDIGO[2]) * t),
            )
    return img


def rounded_mask(size, radius):
    m = Image.new("L", (size, size), 0)
    ImageDraw.Draw(m).rounded_rectangle([0, 0, size - 1, size - 1], radius=radius, fill=255)
    return m


def draw_k(d, size, color, nightly=False):
    u = size / 1024.0
    stroke = 128 * u
    x0 = 300 * u
    top, bot = 250 * u, 774 * u
    r = stroke / 2
    d.rounded_rectangle([x0, top, x0 + stroke, bot], radius=r, fill=color)
    d.line([(x0 + stroke * 0.72, 512 * u), (720 * u, 268 * u)], fill=color, width=round(stroke))
    d.line([(x0 + stroke * 0.72, 512 * u), (742 * u, 760 * u)], fill=color, width=round(stroke))
    for cx, cy in [(720 * u, 268 * u), (742 * u, 760 * u)]:
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=color)
    cx, cy, arm = 560 * u, 512 * u, 46 * u
    d.polygon(
        [
            (cx, cy - arm),
            (cx + arm * 0.34, cy - arm * 0.34),
            (cx + arm, cy),
            (cx + arm * 0.34, cy + arm * 0.34),
            (cx, cy + arm),
            (cx - arm * 0.34, cy + arm * 0.34),
            (cx - arm, cy),
            (cx - arm * 0.34, cy - arm * 0.34),
        ],
        fill=GOLD,
    )
    if nightly:
        d.ellipse([764 * u, 160 * u, 864 * u, 260 * u], outline=GOLD, width=round(14 * u))


def render(nightly=False):
    size = S * SS
    base = gradient(size)
    draw_k(ImageDraw.Draw(base), size, WHITE, nightly)
    base = base.convert("RGBA")
    base.putalpha(rounded_mask(size, round(190 * SS)))
    return base.resize((S, S), Image.LANCZOS)


SVG = '''<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#2e1f8f"/>
      <stop offset="1" stop-color="#0891b2"/>
    </linearGradient>
  </defs>
  <rect width="1024" height="1024" rx="190" fill="url(#g)"/>
  <path d="M300 250h128v524H300z" fill="#fff"/>
  <path d="M392 512 720 268" stroke="#fff" stroke-width="128" stroke-linecap="round"/>
  <path d="M392 512 742 760" stroke="#fff" stroke-width="128" stroke-linecap="round"/>
  <path d="M560 466l15 31 31 15-31 15-15 31-15-31-31-15 31-15z" fill="#fbbf24"/>
</svg>
'''


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)


def main():
    os.makedirs(ICON, exist_ok=True)
    stable = render(False)
    night = render(True)
    stable.save(os.path.join(ICON, "khanlume-1024.png"))
    night.save(os.path.join(ICON, "khanlume-nightly.png"))
    stable.save(os.path.join(ICON, "khanlume.ico"), sizes=ICO_SIZES)
    night.save(os.path.join(ICON, "khanlume-nightly.ico"), sizes=ICO_SIZES)
    stable.save(os.path.join(ICON, "khanlume.icns"))
    night.save(os.path.join(ICON, "khanlume-nightly.icns"))
    for n in [16, 24, 32, 48, 64, 128, 256, 512]:
        folder = os.path.join(ICON, "hicolor", f"{n}x{n}", "apps")
        os.makedirs(folder, exist_ok=True)
        stable.resize((n, n), Image.LANCZOS).save(os.path.join(folder, "ai.khanlume.app.png"))
    write(os.path.join(ICON, "khanlume.svg"), SVG)
    write(os.path.join(ICON, "hicolor", "scalable", "apps", "ai.khanlume.app.svg"), SVG)
    print("icons written")


if __name__ == "__main__":
    main()
