"""Draws the texture of the orbital core (assets/content/space, `docs/rfcs/orbital-stations.md`),
16x16, in the look of the ship modules (`generate_ship_modules.py`): a white thermal panel in a
graphite frame, burnt orange corners, and the cyan of electricity in a ring around a dark heart.
Pixel Perfection has nothing like it. Deterministic.

Usage (from the repository root): just assetgen run orbital_core
"""

from pathlib import Path

import numpy as np
from PIL import Image

from generate_hangar import CYAN, DARK, INK, ORANGE, STEEL, WHITE

OUT = Path(__file__).resolve().parents[2] / "assets/graphics/base_textures/blocks/OrbitalCore.png"


def core():
    rng = np.random.default_rng(17)
    img = np.zeros((16, 16, 3)) + WHITE * 0.92
    rows, cols = np.indices((16, 16))
    edge = np.minimum.reduce([rows, 15 - rows, cols, 15 - cols])
    img[edge == 0] = DARK
    img[edge == 1] = STEEL * 0.85
    # the burnt orange of the corners
    corner = np.minimum(rows, 15 - rows) + np.minimum(cols, 15 - cols)
    img[(edge >= 1) & (corner <= 4)] = ORANGE
    # a ring of light around a dark heart
    off = np.hypot(rows - 7.5, cols - 7.5)
    img[off < 4.6] = INK
    img[(off >= 2.6) & (off < 3.9)] = CYAN
    img[off < 1.5] = CYAN * 0.55 + INK * 0.45
    img *= 1 + rng.uniform(-0.04, 0.04, (16, 16, 1))
    return Image.fromarray((img.clip(0, 1) * 255).astype(np.uint8), "RGB")


def main():
    core().save(OUT)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
