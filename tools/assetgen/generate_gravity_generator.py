"""Draws the textures of the gravity generator (assets/content/space, `docs/rfcs/orbital-stations.md`,
9), 16x16, in the look of the ship modules (`generate_ship_modules.py`) and of the orbital core
(`generate_orbital_core.py`): its sides a white thermal panel in a graphite frame with burnt orange
corners and a band of graphite vents; its front a graphite face with a plumb arrow pointing down,
in three rings, out (`GravityGeneratorFront`) and lit amber while it is fed
(`GravityGeneratorFrontLive`, which the game draws glowing: its other pixels are dark). Pixel
Perfection has nothing like it. Deterministic.

Usage (from the repository root): just assetgen run gravity_generator
"""

from pathlib import Path

import numpy as np
from PIL import Image

BLOCKS = Path(__file__).resolve().parents[2] / "assets/graphics/base_textures/blocks"


def colour(code):
    return np.array([int(code[i:i + 2], 16) for i in (0, 2, 4)]) / 255.0


# the colours of the ship modules, and the amber of a fed generator
WHITE, DARK, INK = colour("e9e8e2"), colour("3a3e46"), colour("22252b")
ORANGE, STEEL = colour("e2621a"), colour("a4a9b0")
AMBER, EMBER = colour("ffb347"), colour("7a3a12")


def save(img, name):
    path = BLOCKS / f"{name}.png"
    Image.fromarray((img.clip(0, 1) * 255).astype(np.uint8), "RGB").save(path)
    print("wrote", path)


def side():
    rng = np.random.default_rng(23)
    img = np.zeros((16, 16, 3)) + WHITE * 0.92
    rows, cols = np.indices((16, 16))
    edge = np.minimum.reduce([rows, 15 - rows, cols, 15 - cols])
    img[edge == 0] = DARK
    img[edge == 1] = STEEL * 0.85
    corner = np.minimum(rows, 15 - rows) + np.minimum(cols, 15 - cols)
    img[(edge >= 1) & (corner <= 4)] = ORANGE
    # a band of vents across the middle
    band = (rows >= 6) & (rows <= 9) & (edge >= 2)
    img[band] = DARK
    img[band & (cols % 3 == 0)] = INK
    img *= 1 + rng.uniform(-0.04, 0.04, (16, 16, 1))
    return img


def plumb():
    """The cells of the arrow pointing down and of the three rings around it."""
    rows, cols = np.indices((16, 16))
    off = np.hypot(rows - 7.5, cols - 7.5)
    rings = (off >= 5.2) & (off < 6.2)
    rings |= (off >= 3.2) & (off < 3.9) & (rows >= 8)
    shaft = (cols >= 7) & (cols <= 8) & (rows >= 3) & (rows <= 10)
    head = (rows >= 9) & (rows <= 12) & (np.abs(cols - 7.5) <= 12.5 - rows)
    return rings, shaft | head


def front(lit):
    rng = np.random.default_rng(29)
    rows, cols = np.indices((16, 16))
    edge = np.minimum.reduce([rows, 15 - rows, cols, 15 - cols])
    img = np.zeros((16, 16, 3)) + INK
    img[edge == 0] = DARK * 0.8
    rings, arrow = plumb()
    if lit:
        img[rings] = AMBER * 0.85
        img[arrow] = AMBER
    else:
        img[rings] = EMBER * 0.7
        img[arrow] = EMBER
    img *= 1 + rng.uniform(-0.03, 0.03, (16, 16, 1))
    return img


def main():
    save(side(), "GravityGenerator")
    save(front(False), "GravityGeneratorFront")
    save(front(True), "GravityGeneratorFrontLive")


if __name__ == "__main__":
    main()
