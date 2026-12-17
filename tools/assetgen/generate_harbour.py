"""Draws the textures of the harbour (`docs/rfcs/ship-modules.md`, Harbour), 16x16, in the house
style of the naval modules: granite, teak and tarred timber, black cast iron, brass, red and white
paint. Deterministic.

- the quay: dressed granite ashlar (`QuayStone`), its coping along the water, a granite slab with an
  iron edge on top (`QuayEdgeTop`) and a timber fender bolted to its side (`QuayEdgeSide`);
- the bollard: black cast iron, a cap and a band of it worn bright (`Bollard`), and its icon;
- the mooring buoy: drawn by the game as a float on the water (`crates/client/src/vehicles/harbour.rs`);
  its block texture is the chain in the water, never shown, and its icon the red float with its
  white band and its ring;
- the lighthouse lantern: brass mullions around panes of glass, a lamp glowing inside
  (`LighthouseLantern`);
- the slipway: two greased teak ways along the length of a bed of granite, laid along the
  texture's height, the way a boat slides (`SlipwayTop`), and the timber of its side
  (`SlipwaySide`);
- the mooring line: a coil of tarred rope and its iron eye (`items/MooringLine.png`).

Usage (from the repository root): just assetgen run harbour
"""

from pathlib import Path

import numpy as np
from PIL import Image

TEXTURES = Path(__file__).resolve().parents[2] / "assets" / "graphics" / "base_textures"
BLOCKS = TEXTURES / "blocks"
ITEMS = TEXTURES / "items"
SIZE = 16

GRANITE = np.array([(112, 112, 116), (124, 123, 126), (136, 134, 136), (146, 144, 145)])
MORTAR = (84, 82, 84)
IRON = np.array([(22, 22, 26), (34, 34, 40), (48, 48, 56), (92, 94, 104)])
BRIGHT_IRON = (150, 152, 160)
TEAK = np.array([(120, 80, 42), (140, 96, 52), (162, 114, 64), (176, 124, 70)])
TAR = np.array([(52, 38, 26), (66, 48, 32), (80, 60, 40)])
GREASE = (196, 170, 96)
BRASS = np.array([(150, 112, 40), (196, 152, 66), (226, 190, 100)])
GLASS = (182, 214, 226)
LAMP = np.array([(255, 236, 170), (255, 214, 120), (250, 186, 80)])
RED = np.array([(150, 34, 30), (184, 50, 42), (212, 74, 60)])
WHITE = np.array([(214, 214, 210), (236, 236, 232), (250, 250, 248)])
ROPE = np.array([(118, 92, 58), (150, 120, 78), (178, 148, 100)])
WATER = (40, 70, 110)


def noise(seed):
    """A field of 16x16 numbers from 0 to 1, the same each run for a seed."""
    return np.random.default_rng(seed).random((SIZE, SIZE))


def image():
    return Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))


def put(img, x, y, colour):
    if 0 <= x < SIZE and 0 <= y < SIZE:
        img.putpixel((x, y), tuple(int(c) for c in colour) + (255,))


def shade(palette, t):
    """The colour of a palette from dark to light at `t` from 0 to 1."""
    return palette[min(len(palette) - 1, max(0, int(t * len(palette))))]


def ashlar(seed):
    """Granite blocks in courses of four, their joints staggered."""
    img = image()
    grain = noise(seed)
    for y in range(SIZE):
        course = y // 4
        offset = 4 if course % 2 else 0
        for x in range(SIZE):
            joint = y % 4 == 3 or (x + offset) % 8 == 7
            colour = MORTAR if joint else shade(GRANITE, grain[y, x] * 0.85 + (0.15 if y % 4 == 0 else 0))
            put(img, x, y, colour)
    return img


def quay_edge_top():
    """A granite slab, an iron strip along the water's edge (the top of the texture)."""
    img = image()
    grain = noise(11)
    for y in range(SIZE):
        for x in range(SIZE):
            if y < 2:
                colour = IRON[1] if y == 0 else IRON[2]
                if x % 5 == 2:
                    colour = BRIGHT_IRON
            elif x % 8 == 7:
                colour = MORTAR
            else:
                colour = shade(GRANITE, grain[y, x] * 0.7 + 0.25)
            put(img, x, y, colour)
    return img


def quay_edge_side():
    """Granite, a teak fender along its upper half, bolted."""
    img = ashlar(12)
    grain = noise(13)
    for y in range(2, 9):
        for x in range(SIZE):
            colour = shade(TEAK, grain[y, x] * 0.5 + (0.45 if y in (2, 3) else 0.1))
            if y == 8:
                colour = TAR[0]
            put(img, x, y, colour)
    for x in (3, 12):
        put(img, x, 5, BRIGHT_IRON)
    return img


def bollard():
    """Black cast iron, a cap worn bright at its rim, a band round its waist."""
    img = image()
    grain = noise(21)
    for y in range(SIZE):
        for x in range(SIZE):
            # lit from the left
            t = 0.75 - x / SIZE * 0.6 + grain[y, x] * 0.2
            colour = shade(IRON, t)
            if y < 2:
                colour = BRIGHT_IRON if y == 0 else IRON[3]
            elif y in (8, 9):
                colour = IRON[3] if y == 8 else IRON[2]
            put(img, x, y, colour)
    return img


def bollard_icon():
    """A bollard as seen: a squat post, its head flared."""
    img = image()
    for y in range(3, 15):
        half = 4 if y < 5 else 3
        for x in range(8 - half, 8 + half):
            t = 0.85 - (x - 8 + half) / (2 * half) * 0.7
            colour = BRIGHT_IRON if y == 3 else shade(IRON, t)
            put(img, x, y, colour)
    for x in range(3, 13):
        put(img, x, 14, IRON[0])
    return img


def buoy_block():
    """A chain in the water (never drawn: the game draws the float)."""
    img = image()
    for y in range(SIZE):
        put(img, 7, y, IRON[2] if y % 3 else IRON[3])
    return img


def buoy_icon():
    """The float: red, a white band, an iron ring on top, the water at its foot."""
    img = image()
    for y in range(2, 14):
        half = 2 if y < 4 else 5 if y < 12 else 4
        for x in range(8 - half, 8 + half):
            t = 0.9 - (x - 8 + half) / (2 * half) * 0.7
            if y < 4:
                colour = BRIGHT_IRON
            elif y in (7, 8):
                colour = shade(WHITE, t)
            else:
                colour = shade(RED, t)
            put(img, x, y, colour)
    for x in range(1, 15):
        put(img, x, 13, WATER)
        put(img, x, 14, WATER)
    return img


def lantern():
    """Brass mullions around panes of glass, the lamp glowing within."""
    img = image()
    for y in range(SIZE):
        for x in range(SIZE):
            if x in (0, 15) or y in (0, 15) or x in (5, 10):
                colour = shade(BRASS, 0.9 if y < 8 else 0.4)
            elif 5 < y < 12 and 6 <= x <= 9:
                colour = shade(LAMP, abs(y - 8.5) / 3.5)
            else:
                colour = GLASS
            put(img, x, y, colour)
    return img


def slipway_top():
    """Two greased teak ways along the texture's height on granite."""
    img = image()
    grain = noise(41)
    for y in range(SIZE):
        for x in range(SIZE):
            way = x in (2, 3, 4) or x in (11, 12, 13)
            if way:
                colour = shade(TEAK, grain[y, x] * 0.6 + 0.2)
                if x in (3, 12) and grain[y, x] > 0.45:
                    colour = GREASE
                if y % 8 == 0:
                    colour = TAR[1]
            elif x in (1, 5, 10, 14):
                colour = TAR[0]
            else:
                colour = shade(GRANITE, grain[y, x] * 0.6)
                if y % 4 == 3:
                    colour = MORTAR
            put(img, x, y, colour)
    return img


def slipway_side():
    """The baulks of the slipway: teak in courses, tarred between."""
    img = image()
    grain = noise(42)
    for y in range(SIZE):
        for x in range(SIZE):
            colour = TAR[1] if y % 4 == 3 else shade(TEAK, grain[y, x] * 0.5 + 0.15)
            put(img, x, y, colour)
    return img


def mooring_line():
    """A coil of rope, its end spliced round an iron eye."""
    img = image()
    centre = np.array([7.0, 8.5])
    for y in range(SIZE):
        for x in range(SIZE):
            d = np.linalg.norm(np.array([x, y]) - centre)
            if 2.5 <= d <= 6.2:
                strand = (d * 1.6 + np.arctan2(y - centre[1], x - centre[0]) * 1.2) % 2
                put(img, x, y, shade(ROPE, 0.9 if strand < 0.8 else 0.35 if strand < 1.4 else 0.0))
    # the eye, at the top right
    for x, y in [(12, 1), (13, 1), (14, 2), (14, 3), (13, 4), (12, 4), (11, 3), (11, 2)]:
        put(img, x, y, BRIGHT_IRON)
    for x, y in [(10, 4), (10, 5), (9, 5)]:
        put(img, x, y, ROPE[1])
    return img


def main():
    ashlar(10).save(BLOCKS / "QuayStone.png")
    quay_edge_top().save(BLOCKS / "QuayEdgeTop.png")
    quay_edge_side().save(BLOCKS / "QuayEdgeSide.png")
    # the textures named after the blocks, which what does not read their faces shows
    quay_edge_side().save(BLOCKS / "QuayEdge.png")
    slipway_top().save(BLOCKS / "Slipway.png")
    bollard().save(BLOCKS / "Bollard.png")
    bollard_icon().save(ITEMS / "Bollard.png")
    buoy_block().save(BLOCKS / "MooringBuoy.png")
    buoy_icon().save(ITEMS / "MooringBuoy.png")
    lantern().save(BLOCKS / "LighthouseLantern.png")
    slipway_top().save(BLOCKS / "SlipwayTop.png")
    slipway_side().save(BLOCKS / "SlipwaySide.png")
    mooring_line().save(ITEMS / "MooringLine.png")


if __name__ == "__main__":
    main()
