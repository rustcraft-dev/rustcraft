#!/usr/bin/env python3
"""Draws the icon of the game, a brazier block, and writes it wherever the icon is used: the icon
theme (`assets/icons/hicolor/`: the SVG, and PNGs from 16 to 512 px drawn from it by
`rsvg-convert`, the renderer of GNOME's icons), the launcher's icon and its Windows `.ico`, the
Android launcher icons, and the favicons and mark of the websites.

The block is the cube of rustcraft.dev, seen in isometric view with its shadow and its lit front
edge, in the "Brasier" colours of the launcher and of the title: a frame of dark riveted iron, a
grate of embers on top, and slits on the sides through which the embers glow. Each face is a
grid of 16x16 cells, lit from above (the left face brighter than the right one).

    python3 tools/assetgen/generate_app_icon.py   # needs rsvg-convert (librsvg) and ImageMagick
"""

import math
import random
import shutil
import subprocess
import tempfile
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
HICOLOR = ROOT / "assets/icons/hicolor"
SIZES = [16, 24, 32, 48, 64, 128, 256, 512]
ANDROID = {"mdpi": 48, "hdpi": 72, "xhdpi": 96, "xxhdpi": 144, "xxxhdpi": 192}
ICO_SIZES = [256, 64, 48, 32, 16]
FAVICONS = [
    "apps/web/ui/assets/mark.svg",
    "apps/web/site/src/lib/assets/favicon.svg",
    "apps/web/wiki/src/lib/assets/favicon.svg",
    "apps/web/account/src/lib/assets/favicon.svg",
    "apps/web/status/src/lib/assets/favicon.svg",
    "apps/web/admin/static/favicon.svg",
]

TEXELS = 16  # cells a face
EDGE = "#d9c4ae"  # the lit front edge
COS30 = math.cos(math.radians(30))


def rgb(*v):
    return np.array(v, float)


LIT = rgb(246, 238, 224)  # the daylight on an upper edge, as on the title
EMBER, EMBER_HI = rgb(255, 106, 26), rgb(255, 163, 106)
EMBER_PALE = rgb(255, 214, 150)
RUST, RUST_HI = rgb(137, 50, 9), rgb(184, 68, 10)
IRON, IRON_HI, IRON_LO = rgb(70, 62, 60), rgb(118, 104, 96), rgb(42, 36, 34)


def noise(rnd, base, amp):
    return np.array([[base * (1 + rnd.uniform(-amp, amp)) for _ in range(TEXELS)]
                     for _ in range(TEXELS)])


def top_face(rnd):
    """The grate: an iron rim, bars every 5 cells, embers between them."""
    t = np.array([[rnd.choice([EMBER, EMBER, EMBER_HI, RUST_HI, EMBER_PALE])
                   for _ in range(TEXELS)] for _ in range(TEXELS)])
    for i in range(TEXELS):
        for j in range(TEXELS):
            if i in (0, 15) or j in (0, 15):
                t[i, j] = IRON_HI
            elif i in (1, 14) or j in (1, 14):
                t[i, j] = IRON
            elif i % 5 == 0 or j % 5 == 0:
                t[i, j] = IRON_LO
    return t


def side_face(rnd):
    """A plate of iron: a lit rim, four rivets, two slits of embers, rust under the rim."""
    t = noise(rnd, IRON, .07)
    t[0], t[1] = IRON_HI, IRON_HI * .9
    t[15] = IRON_LO
    t[:, 0], t[:, 15] = IRON_HI * .95, IRON_LO
    for y, x in [(3, 3), (3, 12), (12, 3), (12, 12)]:
        t[y, x] = IRON_HI * 1.2
        t[y + 1, x] = IRON_LO
    for y in range(5, 11):
        for x in (6, 9):
            t[y, x] = EMBER if y in (6, 7, 8, 9) else RUST_HI
    for x in range(2, 14, 3):
        for y in range(2, 2 + rnd.randint(1, 4)):
            t[y, x] = t[y, x] * .5 + RUST * .5
    return t


def lit_edge(t, k):
    """The top row of a face catches the light."""
    t = t.copy()
    t[0] = t[0] * (1 - k) + LIT * k
    return t


def corners():
    """The corners of the cube scaled to fit 214x222 px, centred on (128, 122)."""
    side = min(214 / (2 * COS30), 222 / 2)
    cx, cy = 128, 122

    def point(x, y, z):
        return (cx + (x - y) * side * COS30, cy + (x + y - 1) * side * 0.5 - (z - 0.5) * side)
    return point


def face(paths, origin, u, v, cells):
    """`cells[j][i]` drawn on the parallelogram `origin`, `u`, `v`, one path a cell."""
    n = len(cells)
    for j in range(n):
        for i in range(n):
            colour = "#%02x%02x%02x" % tuple(int(round(min(255, max(0, c)))) for c in cells[j][i])
            points = [(origin[0] + u[0] * a / n + v[0] * b / n, origin[1] + u[1] * a / n + v[1] * b / n)
                      for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))]
            # the stroke of the fill colour closes the hairlines between the cells
            paths.append('<path d="M%sZ" fill="%s" stroke="%s"/>'
                         % ("L".join("%.1f %.1f" % q for q in points), colour, colour))


def svg():
    p = corners()

    def sub(a, b):
        return (a[0] - b[0], a[1] - b[1])
    top = top_face(random.Random(6))
    side = side_face(random.Random(7))
    paths = ['<ellipse cx="128" cy="240" rx="92" ry="9" fill="#000" opacity=".26"/>',
             '<g stroke-width=".45" stroke-linejoin="round">']
    o = p(0, 1, 1)
    face(paths, o, sub(p(1, 1, 1), o), sub(p(0, 1, 0), o), lit_edge(side * .84, .25))
    o = p(1, 1, 1)
    face(paths, o, sub(p(1, 0, 1), o), sub(p(1, 1, 0), o), lit_edge(side * .6, .15))
    o = p(0, 0, 1)
    face(paths, o, sub(p(1, 0, 1), o), sub(p(0, 1, 1), o), top)
    paths.append('</g>')
    edge = p(0, 1, 1) + p(1, 1, 1) + p(1, 0, 1)
    paths.append('<path d="M%.1f %.1f L%.1f %.1f L%.1f %.1f" fill="none" stroke="%s" stroke-width="3.5" '
                 'stroke-linejoin="round" stroke-linecap="round" opacity=".9"/>' % (edge + (EDGE,)))
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256">\n'
            + "\n".join(paths) + "\n</svg>\n")


def png(scalable, size, out):
    out.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), str(scalable), "-o", str(out)],
                   check=True)


def main():
    if shutil.which("rsvg-convert") is None:
        raise SystemExit("rsvg-convert is missing (librsvg)")
    written = []

    def note(path):
        written.append(path.relative_to(ROOT))

    text = svg()
    scalable = HICOLOR / "scalable/apps/rustcraft.svg"
    for path in [scalable, *(ROOT / f for f in FAVICONS)]:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        note(path)
    for size in SIZES:
        out = HICOLOR / f"{size}x{size}/apps/rustcraft.png"
        png(scalable, size, out)
        note(out)
    out = ROOT / "apps/launcher/assets/icon.png"
    png(scalable, 256, out)
    note(out)
    for density, size in ANDROID.items():
        out = ROOT / f"apps/android/app/src/main/res/mipmap-{density}/ic_launcher.png"
        png(scalable, size, out)
        note(out)
    with tempfile.TemporaryDirectory() as tmp:
        parts = []
        for size in ICO_SIZES:
            part = Path(tmp) / f"{size}.png"
            png(scalable, size, part)
            parts.append(str(part))
        out = ROOT / "apps/launcher/packaging/windows/rustcraft-launcher.ico"
        subprocess.run(["magick", *parts, str(out)], check=True)
        note(out)
    print("\n".join(str(p) for p in written))


if __name__ == "__main__":
    main()
