#!/usr/bin/env python3
"""Draws the RUSTCRAFT title of the main menu (#218, #231): `assets/graphics/title.png`, pixel
art at its own small size, which the menu shows scaled by a whole number of screen pixels a
pixel, sampled to the nearest (`ui::menus::home`), so that it is sharp at every size of the
window. Its size is `TITLE_TEXELS` there: change both together.

The lettering is the classic one of the genre: heavy block letters cut in cells of 3x3 pixels,
straight and aligned on one line, with a face of pale cracked stone, a dark outline and a depth
below. It is in the "Brasier" colours of the launcher: a warm cream stone whose strokes catch the
light on top and fall in a warm shade below and on the right, over a depth of dark rust going
down to embers' brown, inside a dark brown outline. No glow, no gradient beyond that.

    python3 tools/assetgen/generate_title.py   # writes assets/graphics/title.png and its copies, with ImageMagick
"""

import random
import shutil
import subprocess
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/graphics/title.png"
# The launcher and the websites show the same title
COPIES = [ROOT / "apps/launcher/assets/title.png", ROOT / "apps/web/ui/assets/title.png"]
SEED = 218

# The letters, 8 cells high, `#` filled
LETTERS = {
    "R": ["#####.",
          "######",
          "##..##",
          "######",
          "#####.",
          "##.##.",
          "##..##",
          "##..##"],
    "U": ["##..##",
          "##..##",
          "##..##",
          "##..##",
          "##..##",
          "##..##",
          "######",
          ".####."],
    "S": [".#####",
          "######",
          "##....",
          "#####.",
          ".#####",
          "....##",
          "######",
          "#####."],
    "T": ["######",
          "######",
          "..##..",
          "..##..",
          "..##..",
          "..##..",
          "..##..",
          "..##.."],
    "C": [".#####",
          "######",
          "##....",
          "##....",
          "##....",
          "##....",
          "######",
          ".#####"],
    "A": [".####.",
          "######",
          "##..##",
          "##..##",
          "######",
          "######",
          "##..##",
          "##..##"],
    "F": ["######",
          "######",
          "##....",
          "#####.",
          "#####.",
          "##....",
          "##....",
          "##...."],
}
WORD = "RUSTCRAFT"
CELL = 3
GAP = 1  # cells between two letters
DEPTH = 3  # pixels of depth under the face
MARGIN = 2

STONE = np.array([208, 200, 188], float)  # the warm cream stone of the face
LIT = np.array([246, 238, 224], float)  # the top of a stroke, in the light
SHADE = np.array([168, 150, 134], float)  # the underside of a stroke, in a warm shade
CRACK = np.array([124, 110, 100], float)
DEPTH_TOP = np.array([184, 68, 10], float)  # the depth: rust under the face, the launcher's edge
DEPTH_BOTTOM = np.array([90, 32, 8], float)
OUTLINE = np.array([26, 14, 8], float)


def letter_mask(letter):
    """The pixels of `letter`, upright, as a boolean array."""
    rows = LETTERS[letter]
    grid = np.array([[c == "#" for c in row] for row in rows])
    return np.kron(grid, np.ones((CELL, CELL), bool))


def word_mask():
    """The letters of `WORD` side by side on one line, `GAP` cells apart."""
    masks = [letter_mask(letter) for letter in WORD]
    h = masks[0].shape[0]
    gap = np.zeros((h, GAP * CELL), bool)
    parts = []
    for i, mask in enumerate(masks):
        if i:
            parts.append(gap)
        parts.append(mask)
    return np.concatenate(parts, axis=1)


def shifted(mask, dy, dx):
    out = np.zeros_like(mask)
    h, w = mask.shape
    out[max(dy, 0):h + min(dy, 0), max(dx, 0):w + min(dx, 0)] = \
        mask[max(-dy, 0):h - max(dy, 0), max(-dx, 0):w - max(dx, 0)]
    return out


def cracks(face, rnd):
    """Short broken lines across the face, as those of a cobblestone: `1` a crack."""
    h, w = face.shape
    out = np.zeros(face.shape, int)
    inner = face & shifted(face, 1, 0) & shifted(face, -1, 0) & shifted(face, 0, 1) \
        & shifted(face, 0, -1)
    starts = list(zip(*np.where(inner)))
    rnd.shuffle(starts)
    for y, x in starts[: len(starts) // 22]:
        kind = 1
        length = rnd.randint(2, 5)
        dy, dx = rnd.choice([(0, 1), (0, -1), (1, 0), (-1, 0)])
        for _ in range(length):
            if not (0 <= y < h and 0 <= x < w) or not inner[y, x]:
                break
            out[y, x] = kind
            # a crack turns now and then, at right angles, as those of a cobblestone
            if rnd.random() < 0.35:
                dy, dx = (dx, dy) if rnd.random() < 0.5 else (-dx, -dy)
            y, x = y + dy, x + dx
    return out


def draw():
    rnd = random.Random(SEED)
    face = word_mask()
    face = np.pad(face, ((MARGIN, MARGIN + DEPTH), (MARGIN, MARGIN)))
    h, w = face.shape
    img = np.zeros((h, w, 4), float)

    # the depth under the face, then the outline around both
    depth = np.zeros_like(face)
    for d in range(1, DEPTH + 1):
        layer = shifted(face, d, 0) & ~face & ~depth
        t = (d - 1) / max(DEPTH - 1, 1)
        img[layer, :3] = DEPTH_TOP * (1 - t) + DEPTH_BOTTOM * t
        depth |= layer
    body = face | depth
    ring = (shifted(body, 1, 0) | shifted(body, -1, 0) | shifted(body, 0, 1)
            | shifted(body, 0, -1)) & ~body
    img[ring, :3] = OUTLINE
    img[ring | body, 3] = 255

    # the face: the stone, grained pixel by pixel, lit from above by the daylight
    crack = cracks(face, rnd)
    for y, x in zip(*np.where(face)):
        colour = STONE * (1 + rnd.uniform(-0.04, 0.04))
        if not face[y - 1, x]:
            colour = LIT
        elif not face[y + 1, x]:
            colour = SHADE
        elif not face[y, x - 1]:
            colour = colour * 1.05
        elif not face[y, x + 1]:
            colour = colour * 0.88
        elif crack[y, x] == 1:
            colour = CRACK
        img[y, x, :3] = colour
    return np.clip(img.round(), 0, 255).astype(np.uint8)


def main():
    img = draw()
    h, w = img.shape[:2]
    subprocess.run(
        ["magick", "-size", f"{w}x{h}", "-depth", "8", "rgba:-", "-strip",
         "-define", "png:color-type=6", str(OUT)],
        input=img.tobytes(), check=True)
    for copy in COPIES:
        shutil.copyfile(OUT, copy)
    print(f"{OUT}: {w}x{h}, copied to the launcher and the websites")


if __name__ == "__main__":
    main()
