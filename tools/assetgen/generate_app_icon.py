#!/usr/bin/env python3
"""Draws the icon of the game, a brazier block, and writes it wherever the icon is used: the icon
theme (`assets/icons/hicolor/`: PNGs from 16 to 512 px and the SVG), the launcher's icon and its
Windows `.ico`, the Android launcher icons, and the favicons and mark of the websites.

The block is pixel art at 64x64 pixels, in the "Brasier" colours of the launcher and of the
title: a frame of dark riveted iron seen in 2:1 dimetric view, a grate of embers on top, and
slits on the sides through which the embers glow. 16 texels a face, lit from above (left face
brighter than the right one), with the dark brown outline of the title around it.

The PNGs of 64 px and more are the pixels scaled by a whole number, sampled to the nearest;
smaller ones are reduced from them. The SVGs hold the 64 px picture, drawn without smoothing.

    python3 tools/assetgen/generate_app_icon.py   # needs ImageMagick (`magick`)
"""

import base64
import random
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
    "web/ui/assets/mark.svg",
    "web/site/src/lib/assets/favicon.svg",
    "web/wiki/src/lib/assets/favicon.svg",
    "web/account/src/lib/assets/favicon.svg",
    "web/status/src/lib/assets/favicon.svg",
    "web/admin/static/favicon.svg",
]

N = 64  # the picture's own pixels
TEXELS = 16  # a face
SIDE = 30  # the top is a rhombus of 2*SIDE x SIDE pixels, the faces SIDE + 2 pixels high
TOP = 2  # pixels above the cube


def rgb(*v):
    return np.array(v, float)


LIT = rgb(246, 238, 224)  # the daylight on an upper edge, as on the title
EMBER, EMBER_HI = rgb(255, 106, 26), rgb(255, 163, 106)
EMBER_PALE = rgb(255, 214, 150)
RUST, RUST_HI = rgb(137, 50, 9), rgb(184, 68, 10)
IRON, IRON_HI, IRON_LO = rgb(70, 62, 60), rgb(118, 104, 96), rgb(42, 36, 34)
OUTLINE = rgb(26, 14, 8)


def noise(rnd, base, amp):
    return np.array([[base * (1 + rnd.uniform(-amp, amp)) for _ in range(TEXELS)]
                     for _ in range(TEXELS)])


def top_face(rnd):
    """The grate: an iron rim, bars every 5 texels, embers between them."""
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


def cube(top, left, right):
    """The three faces in 2:1 dimetric view, as an RGBA array of N x N."""
    img = np.zeros((N, N, 4))
    cx, height = N / 2, SIDE + 2
    for py in range(N):
        for px in range(N):
            x, y = px + .5 - cx, py + .5 - TOP
            a = (x / SIDE + 2 * y / SIDE) / 2
            b = (2 * y / SIDE - x / SIDE) / 2
            if 0 <= a < 1 and 0 <= b < 1:
                img[py, px, :3] = top[int(b * TEXELS), int(a * TEXELS)]
                img[py, px, 3] = 255
                continue
            u = (x + SIDE) / SIDE
            if 0 <= u < 1:
                v = (y - (SIDE / 2 + u * SIDE / 2)) / height
                if 0 <= v < 1:
                    img[py, px, :3] = left[int(v * TEXELS), int(u * TEXELS)]
                    img[py, px, 3] = 255
                    continue
            u = x / SIDE
            if 0 <= u < 1:
                v = (y - (SIDE - u * SIDE / 2)) / height
                if 0 <= v < 1:
                    img[py, px, :3] = right[int(v * TEXELS), int(u * TEXELS)]
                    img[py, px, 3] = 255
    return img


def outline(img):
    body = img[..., 3] > 0
    ring = np.zeros_like(body)
    for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        ring |= np.roll(body, (dy, dx), (0, 1))
    ring &= ~body
    img[ring, :3] = OUTLINE
    img[ring, 3] = 255
    return img


def draw():
    top = top_face(random.Random(6))
    side = side_face(random.Random(7))
    img = cube(top, lit_edge(side * .84, .25), lit_edge(side * .6, .15))
    return np.clip(outline(img).round(), 0, 255).astype(np.uint8)


def magick(pixels, *args):
    subprocess.run(["magick", "-size", f"{N}x{N}", "-depth", "8", "rgba:-", *args],
                   input=pixels.tobytes(), check=True)


def png(pixels, size, out):
    out.parent.mkdir(parents=True, exist_ok=True)
    # whole multiples stay sharp; smaller sizes are reduced by averaging
    resize = ["-filter", "point"] if size % N == 0 else ["-filter", "box"]
    magick(pixels, *resize, "-resize", f"{size}x{size}", "-strip",
           "-define", "png:color-type=6", str(out))


def svg(pixels):
    with tempfile.TemporaryDirectory() as tmp:
        native = Path(tmp) / "icon.png"
        magick(pixels, "-strip", "-define", "png:color-type=6", str(native))
        data = base64.b64encode(native.read_bytes()).decode()
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {N} {N}" width="{N}" height="{N}">'
            f'<image width="{N}" height="{N}" style="image-rendering:pixelated" '
            f'href="data:image/png;base64,{data}"/></svg>\n')


def main():
    pixels = draw()
    written = []

    def note(path):
        written.append(path.relative_to(ROOT))

    for size in SIZES:
        out = HICOLOR / f"{size}x{size}/apps/rustcraft.png"
        png(pixels, size, out)
        note(out)
    text = svg(pixels)
    for path in [HICOLOR / "scalable/apps/rustcraft.svg", *(ROOT / f for f in FAVICONS)]:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        note(path)
    out = ROOT / "launcher/assets/icon.png"
    png(pixels, 256, out)
    note(out)
    for density, size in ANDROID.items():
        out = ROOT / f"android/app/src/main/res/mipmap-{density}/ic_launcher.png"
        png(pixels, size, out)
        note(out)
    with tempfile.TemporaryDirectory() as tmp:
        parts = []
        for size in ICO_SIZES:
            part = Path(tmp) / f"{size}.png"
            png(pixels, size, part)
            parts.append(str(part))
        out = ROOT / "launcher/packaging/windows/rustcraft-launcher.ico"
        subprocess.run(["magick", *parts, str(out)], check=True)
        note(out)
    print("\n".join(str(p) for p in written))


if __name__ == "__main__":
    main()
