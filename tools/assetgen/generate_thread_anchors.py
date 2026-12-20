"""Draws the textures of the two anchors of the thread and of its dock, the space elevator (assets/content/space,
`docs/rfcs/orbital-stations.md`, 11), 16x16, in the look of the ship modules
(`generate_ship_modules.py`) and of the orbital core (`generate_orbital_core.py`): white thermal
panels in graphite frames, burnt orange, and the cyan light of the cable.

- OrbitalAnchor: a white panel crossed by a graphite saddle, a cyan eye where the cable is held,
  orange clamps on its four sides.
- GroundAnchor: the sides of a heavy graphite foot, white bolted plates and an orange band.
- GroundAnchorTop: its top, a ring of orange around the cyan eye the cable leaves from.
- ThreadDock: the sides of a crate in a graphite frame, two white rows of hatches over an
  orange one, the part to send over the part received, a cyan arrow up its middle.
- ThreadDockTop: its lid, a white hatch crossed by graphite bars.

Pixel Perfection has nothing like them. Deterministic.

Usage (from the repository root): just assetgen run thread_anchors
"""

from pathlib import Path

import numpy as np
from PIL import Image

BLOCKS = Path(__file__).resolve().parents[2] / "assets/graphics/base_textures/blocks"


def colour(code):
    return np.array([int(code[i:i + 2], 16) for i in (0, 2, 4)]) / 255.0


# the colours of the ship modules
WHITE, DARK, INK = colour("e9e8e2"), colour("3a3e46"), colour("22252b")
ORANGE, STEEL, CYAN = colour("e2621a"), colour("a4a9b0"), colour("5fe4ff")

ROWS, COLS = np.indices((16, 16))
EDGE = np.minimum.reduce([ROWS, 15 - ROWS, COLS, 15 - COLS])
OFF = np.hypot(ROWS - 7.5, COLS - 7.5)


def finish(img, seed):
    rng = np.random.default_rng(seed)
    img = img * (1 + rng.uniform(-0.04, 0.04, (16, 16, 1)))
    return Image.fromarray((img.clip(0, 1) * 255).astype(np.uint8), "RGB")


def orbital_anchor():
    img = np.zeros((16, 16, 3)) + WHITE * 0.92
    img[EDGE == 0] = DARK
    img[EDGE == 1] = STEEL * 0.85
    # the graphite saddle across, under the eye
    img[(np.abs(ROWS - 7.5) < 3) & (EDGE >= 1)] = DARK * 1.1
    # the orange clamps in the middle of each side
    clamp = (EDGE == 1) & ((np.abs(ROWS - 7.5) < 2) | (np.abs(COLS - 7.5) < 2))
    img[clamp] = ORANGE
    # the eye the cable is held in
    img[OFF < 3.6] = INK
    img[(OFF >= 1.6) & (OFF < 2.8)] = CYAN
    img[OFF < 1.2] = CYAN * 0.6 + WHITE * 0.4
    return finish(img, 31)


def ground_anchor():
    img = np.zeros((16, 16, 3)) + DARK
    img[EDGE == 0] = INK
    # white plates, bolted, over an orange band low down
    plate = (ROWS >= 2) & (ROWS <= 9) & (EDGE >= 2)
    img[plate] = WHITE * 0.9
    img[plate & ((ROWS == 2) | (ROWS == 9))] = STEEL
    bolts = plate & ((ROWS == 3) | (ROWS == 8)) & ((COLS == 3) | (COLS == 12))
    img[bolts] = DARK
    img[(ROWS >= 11) & (ROWS <= 12) & (EDGE >= 1)] = ORANGE
    img[(ROWS >= 13) & (EDGE >= 1)] = DARK * 0.8
    # a seam of light up the middle, where the cable rises
    img[(np.abs(COLS - 7.5) < 1) & (ROWS <= 9) & (ROWS >= 2)] = CYAN * 0.8
    return finish(img, 32)


def ground_anchor_top():
    img = np.zeros((16, 16, 3)) + DARK
    img[EDGE == 0] = INK
    img[(EDGE >= 1) & (OFF >= 6.2)] = WHITE * 0.85
    img[(OFF >= 4.4) & (OFF < 6.2)] = ORANGE
    img[OFF < 4.4] = INK
    img[(OFF >= 2.0) & (OFF < 3.3)] = CYAN
    img[OFF < 1.4] = CYAN * 0.6 + WHITE * 0.4
    return finish(img, 33)


def thread_dock():
    img = np.zeros((16, 16, 3)) + DARK
    img[EDGE == 0] = INK
    # two rows of white hatches over a row of orange: what goes, over what came
    for top, colour_ in [(2, WHITE * 0.9), (6, WHITE * 0.9), (11, ORANGE)]:
        row = (ROWS >= top) & (ROWS <= top + 2) & (EDGE >= 2)
        img[row] = colour_
        img[row & ((COLS == 7) | (COLS == 8))] = DARK
    img[(ROWS == 9) & (EDGE >= 1)] = STEEL
    # the arrow of light up its middle, where the cargo leaves
    arrow = (np.abs(COLS - 7.5) < 1) & (ROWS >= 3) & (ROWS <= 8)
    img[arrow] = CYAN * 0.85
    img[(ROWS == 3) & (np.abs(COLS - 7.5) < 2.5) & (EDGE >= 2)] = CYAN * 0.85
    return finish(img, 34)


def thread_dock_top():
    img = np.zeros((16, 16, 3)) + WHITE * 0.88
    img[EDGE == 0] = DARK
    img[EDGE == 1] = STEEL * 0.85
    img[(np.abs(ROWS - 7.5) < 1) | (np.abs(COLS - 7.5) < 1)] = DARK * 1.1
    img[(OFF < 2.2)] = ORANGE
    img[(OFF < 1.0)] = CYAN * 0.7 + WHITE * 0.3
    return finish(img, 35)


def main():
    for name, draw in [
        ("OrbitalAnchor", orbital_anchor),
        ("GroundAnchor", ground_anchor),
        ("GroundAnchorTop", ground_anchor_top),
        ("ThreadDock", thread_dock),
        ("ThreadDockTop", thread_dock_top),
    ]:
        out = BLOCKS / f"{name}.png"
        draw().save(out)
        print("wrote", out)


if __name__ == "__main__":
    main()
