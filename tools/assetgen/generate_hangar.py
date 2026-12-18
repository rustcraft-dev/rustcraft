"""Draws the textures of the hangar doors of the stations (`docs/rfcs/orbital-stations.md`, 9,
L6), 16x16, in the look of the ship modules (`generate_ship_modules.py`, `generate_orbital_core.py`):
white panels in graphite, burnt orange marks, the cyan of electricity.

- `HangarPanel`: a white shutter of three slats in a graphite frame, an orange mark on each side.
- `HangarPanelOpen`: the panel retracted, its slim frame only, orange at the corners; the rest
  clear.
- `HangarCurtain`: the curtain without power: its graphite frame with an emitter, dark, at the
  middle of each side; the rest clear. Also the icon of its item.
- `HangarCurtainLive`: the curtain fed: the emitters lit, and lines of cyan light running up
  across the clear middle, 4 frames (`HangarCurtainLive.anim.ron`), a faint sheet of air.

Pixel Perfection has nothing like them. Deterministic.

Usage (from the repository root): just assetgen run hangar
"""

from pathlib import Path

import numpy as np
from PIL import Image

BLOCKS = Path(__file__).resolve().parents[2] / "assets/graphics/base_textures/blocks"

ANIMATION = """// Drawn by tools/assetgen/generate_hangar.py: the lines of light a row further up each frame
(frame_time: 5, interpolate: false)
"""


def colour(code):
    return np.array([int(code[i:i + 2], 16) for i in (0, 2, 4)]) / 255.0


# the colours of the ship modules
WHITE, DARK, INK = colour("e9e8e2"), colour("3a3e46"), colour("22252b")
ORANGE, STEEL, CYAN = colour("e2621a"), colour("a4a9b0"), colour("5fe4ff")

ROWS, COLS = np.indices((16, 16))
EDGE = np.minimum.reduce([ROWS, 15 - ROWS, COLS, 15 - COLS])
CORNER = np.minimum(ROWS, 15 - ROWS) + np.minimum(COLS, 15 - COLS)
# the middle of each side, where a curtain's emitters are
EMITTER = (EDGE == 0) & ((np.abs(ROWS - 7.5) < 2) | (np.abs(COLS - 7.5) < 2))


def image(rgb, alpha):
    rgba = np.dstack([rgb.clip(0, 1), alpha.clip(0, 1)])
    return Image.fromarray((rgba * 255).round().astype(np.uint8), "RGBA")


def panel():
    rng = np.random.default_rng(23)
    img = np.zeros((16, 16, 3)) + WHITE * 0.9
    # three slats, a seam between them
    img[(ROWS % 5 == 0) & (EDGE >= 1)] = STEEL * 0.7
    img[(ROWS % 5 == 1) & (EDGE >= 1)] = WHITE
    img[EDGE == 0] = DARK
    # an orange mark on each side, at mid height
    img[(EDGE == 1) & (np.abs(ROWS - 7.5) < 2) & ((COLS == 1) | (COLS == 14))] = ORANGE
    img *= 1 + rng.uniform(-0.035, 0.035, (16, 16, 1))
    return image(img, np.ones((16, 16)))


def panel_open():
    img = np.zeros((16, 16, 3)) + DARK
    img[CORNER <= 3] = ORANGE
    return image(img, (EDGE == 0).astype(float))


def curtain(lit, frame=0):
    img = np.zeros((16, 16, 3)) + DARK
    img[EMITTER] = CYAN if lit else INK
    alpha = (EDGE == 0).astype(float)
    if lit:
        # lines of light every fourth row, a row further up each frame, with a fainter one
        # under each
        inside = EDGE >= 1
        line = inside & ((ROWS + frame) % 4 == 0)
        trail = inside & ((ROWS + frame) % 4 == 1)
        img[line] = CYAN
        img[trail] = CYAN * 0.75 + WHITE * 0.25
        alpha = np.where(line, 0.75, np.where(trail, 0.4, alpha))
    return image(img, alpha)


def main():
    BLOCKS.mkdir(parents=True, exist_ok=True)
    panel().save(BLOCKS / "HangarPanel.png")
    panel_open().save(BLOCKS / "HangarPanelOpen.png")
    curtain(False).save(BLOCKS / "HangarCurtain.png")
    strip = Image.new("RGBA", (16, 64))
    for frame in range(4):
        strip.paste(curtain(True, frame), (0, 16 * frame))
    strip.save(BLOCKS / "HangarCurtainLive.png")
    (BLOCKS / "HangarCurtainLive.anim.ron").write_text(ANIMATION)
    print("wrote", BLOCKS, "Hangar*")


if __name__ == "__main__":
    main()
