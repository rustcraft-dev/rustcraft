#!/usr/bin/env python3
"""The textures of the trains (docs/rfcs/trains.md): the ballast, the parts of a car, the crates a
ready car comes in, and the track layer.

    uv run --project tools/assetgen python tools/assetgen/generate_trains.py
"""

import random
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
BLOCKS = ROOT / "assets/graphics/base_textures/blocks"
ITEMS = ROOT / "assets/graphics/base_textures/items"

IRON = [(38, 39, 43), (52, 53, 58), (66, 68, 74), (84, 86, 93)]
STEEL = [(96, 98, 104), (124, 126, 132), (152, 154, 160)]
BRASS = [(122, 84, 30), (176, 128, 48), (222, 180, 88)]
RED = [(92, 26, 24), (128, 38, 33), (158, 54, 44)]
WOOD = [(70, 46, 27), (98, 66, 38), (122, 84, 50), (142, 101, 62)]
FIRE = [(168, 52, 18), (232, 116, 28), (255, 196, 74)]


def canvas(colour=(0, 0, 0, 0)):
    return Image.new("RGBA", (16, 16), colour)


def put(image, x, y, colour):
    if 0 <= x < 16 and 0 <= y < 16:
        image.putpixel((x, y), (*colour, 255))


def box(image, x0, y0, x1, y1, colour):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(image, x, y, colour)


def plate(seed, shades, base=1):
    """A sheet of metal: a lit top edge, a dark bottom one, and a little wear."""
    rng = random.Random(seed)
    image = canvas()
    for y in range(16):
        for x in range(16):
            shade = base + (rng.random() < 0.10) - (rng.random() < 0.08)
            put(image, x, y, shades[max(0, min(len(shades) - 1, shade))])
    for x in range(16):
        put(image, x, 0, shades[min(base + 1, len(shades) - 1)])
        put(image, x, 15, shades[max(base - 1, 0)])
    return image


def ballast():
    """Broken grey stone, packed: no two neighbours the same."""
    rng = random.Random(7)
    shades = [(84, 82, 80), (104, 101, 98), (124, 121, 117), (143, 140, 135), (116, 106, 94)]
    stones = [(rng.random() * 16, rng.random() * 16, rng.choice(shades)) for _ in range(44)]
    image = canvas()
    for y in range(16):
        for x in range(16):
            near = []
            for sx, sy, colour in stones:
                dx = min(abs(x - sx), 16 - abs(x - sx))
                dy = min(abs(y - sy), 16 - abs(y - sy))
                near.append((dx * dx + dy * dy, colour, y - sy))
            near.sort(key=lambda stone: stone[0])
            (first, colour, below), (second, *_) = near[0], near[1]
            if second - first < 1.2:
                colour = (66, 64, 62)
            elif below < -0.6:
                colour = tuple(min(255, c + 14) for c in colour)
            put(image, x, y, colour)
    return image


def wheel(image, cx, cy, radius):
    for y in range(16):
        for x in range(16):
            apart = ((x - cx) ** 2 + (y - cy) ** 2) ** 0.5
            if apart <= radius:
                shade = STEEL[2] if apart > radius - 1 else IRON[2]
                put(image, x, y, BRASS[1] if apart < 1 else shade)


def bogie():
    image = plate(11, IRON)
    box(image, 0, 3, 15, 6, RED[1])
    box(image, 0, 3, 15, 3, RED[2])
    for x in (3, 12):
        wheel(image, x, 10, 4)
    return image


def bogie_top():
    image = plate(12, IRON)
    box(image, 0, 6, 15, 9, RED[1])
    box(image, 6, 0, 9, 15, RED[1])
    box(image, 6, 6, 9, 9, STEEL[1])
    return image


def coupler():
    image = plate(13, IRON, 2)
    box(image, 3, 5, 12, 10, STEEL[1])
    box(image, 5, 6, 10, 9, IRON[0])
    box(image, 3, 5, 12, 5, STEEL[2])
    return image


def boiler():
    image = plate(14, IRON, 1)
    for x in (2, 13):
        box(image, x, 0, x, 15, BRASS[1])
        for y in range(1, 16, 4):
            put(image, x, y, BRASS[2])
    return image


def boiler_front():
    image = plate(15, IRON, 1)
    box(image, 2, 7, 13, 14, IRON[3])
    box(image, 3, 8, 12, 13, (20, 16, 16))
    rng = random.Random(3)
    for x in range(4, 12):
        for y in range(13 - rng.randint(1, 4), 14):
            put(image, x, y, FIRE[min(2, 13 - y)])
    # the gauge
    for y in range(1, 6):
        for x in range(5, 11):
            if (x - 7.5) ** 2 + (y - 3) ** 2 <= 7:
                put(image, x, y, (224, 220, 204))
    put(image, 8, 2, RED[2])
    put(image, 7, 3, RED[2])
    return image


def boiler_top():
    image = plate(16, IRON, 1)
    for y in range(16):
        for x in range(16):
            apart = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5
            if apart < 4:
                put(image, x, y, (18, 18, 20))
            elif apart < 5.2:
                put(image, x, y, BRASS[1])
    return image


def crate():
    rng = random.Random(21)
    image = canvas()
    for y in range(16):
        for x in range(16):
            put(image, x, y, WOOD[2 if rng.random() < 0.8 else 1])
        if y % 5 == 4:
            box(image, 0, y, 15, y, WOOD[0])
    for side in (0, 14):
        box(image, side, 0, side + 1, 15, WOOD[3])
        box(image, 0, side, 15, side + 1, WOOD[3])
    for x in (0, 15):
        for y in (0, 15):
            put(image, x, y, STEEL[1])
    return image


# the side of each ready car, 12 by 7: body, windows, wheels
PICTURES = {
    "LocomotiveCrate": [
        "..........WW",
        ".g.b......Wg",
        ".g.b..bbbbWg",
        ".rrrrrrrrrrr",
        ".rrrrrrrrrrr",
        "rrrrrrrrrrrr",
        ".o.o.o..oo..",
    ],
    "CoachCrate": [
        "............",
        "wwwwwwwwwwww",
        "wywywywywyww",
        "wywywywywyww",
        "rrrrrrrrrrrr",
        "rrrrrrrrrrrr",
        ".oo......oo.",
    ],
    "SleepingCarCrate": [
        "............",
        "nnnnnnnnnnnn",
        "nnynnyynnynn",
        "nnnnnnnnnnnn",
        "nnnnnnnnnnnn",
        "bbbbbbbbbbbb",
        ".oo......oo.",
    ],
    "FreightCarCrate": [
        "............",
        "wwwwwwwwwwww",
        "wwwwggggwwww",
        "wwwwggggwwww",
        "wwwwggggwwww",
        "gggggggggggg",
        ".oo......oo.",
    ],
}
INKS = {
    "r": RED[2],
    "W": WOOD[0],
    "w": (150, 112, 66),
    "g": IRON[2],
    "b": BRASS[1],
    "y": (250, 222, 140),
    "n": (38, 56, 96),
    "o": (26, 26, 28),
}


def crate_front(picture):
    image = crate()
    box(image, 2, 3, 13, 12, (214, 198, 164))
    for y, row in enumerate(picture):
        for x, ink in enumerate(row):
            if ink != ".":
                put(image, x + 2, y + 5, INKS[ink])
    return image


def track_layer():
    """A length of track going off to the upper right, with the red grip that lays it."""
    image = canvas()
    for y in range(16):
        for x in range(16):
            along, aside = x + 15 - y, x + y - 15
            if not 4 <= along <= 28:
                continue
            if abs(aside) in (3, 4):
                put(image, x, y, STEEL[2] if aside in (-4, 3) else IRON[2])
            elif abs(aside) <= 6 and along % 8 < 4:
                put(image, x, y, WOOD[2] if along % 8 < 2 else WOOD[0])
    box(image, 0, 13, 4, 14, RED[2])
    box(image, 1, 15, 3, 15, RED[0])
    return image


def main():
    blocks = {
        "Ballast": ballast(),
        "Bogie": bogie(),
        "BogieTop": bogie_top(),
        "Coupler": coupler(),
        "SteamBoiler": boiler(),
        "SteamBoilerFront": boiler_front(),
        "SteamBoilerTop": boiler_top(),
        "TrainCrate": crate(),
        **{name: crate_front(picture) for name, picture in PICTURES.items()},
    }
    for name, image in blocks.items():
        image.save(BLOCKS / f"{name}.png")
    track_layer().save(ITEMS / "TrackLayer.png")


if __name__ == "__main__":
    main()
