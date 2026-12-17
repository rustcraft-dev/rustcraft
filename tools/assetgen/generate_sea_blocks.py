"""Draws the textures of the blocks of the sea (`docs/rfcs/living-sea.md`, lot L10) that the texture
pack lacks, 16x16, in its manner:

- the sea ice: our ice paled toward white, with frozen snow flecks and hairline cracks;
- the shingle: rounded grey, brown and blue-grey pebbles packed edge to edge, with dark gaps;
- the anemone: a pink-violet cushion of tentacles with pale tips, on a short stalk;
- the posidonia: long, flat, deep-green ribbons, taller than the seagrass;
- the seashell: a scallop and a spiral shell lying flat on the ground;
- the black sand of the volcanic islands (lot L16): our sand darkened to the grey of basalt,
  with glints of olivine and glassy grains;
- the sargassum of the sargasso seas (lot L17): a floating mat of golden-brown fronds, seen from
  above, branching, studded with round air bladders, open water between its strands.

Usage: python3 tools/assetgen/generate_sea_blocks.py (needs Pillow)
"""

import random
from pathlib import Path

from PIL import Image

BLOCKS = Path(__file__).resolve().parents[2] / "assets" / "graphics" / "base_textures" / "blocks"


def sea_ice():
    src = Image.open(BLOCKS / "Ice.png").convert("RGBA")
    rng = random.Random(1001)
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            r, g, b, _ = src.getpixel((x, y))
            t = 0.45 + rng.random() * 0.08
            img.putpixel((x, y), (round(r + (255 - r) * t), round(g + (255 - g) * t), round(b + (255 - b) * 0.3 * t + b * 0.0), 255))
    # frozen snow flecks
    for _ in range(14):
        x, y = rng.randrange(16), rng.randrange(16)
        img.putpixel((x, y), (240, 248, 255, 255))
    # hairline cracks, darker blue, wrapping so that the tile repeats
    for start in (3, 11):
        x, y = start, 0
        for _ in range(16):
            r, g, b, _ = img.getpixel((x % 16, y % 16))
            img.putpixel((x % 16, y % 16), (r - 40, g - 30, b - 8, 255))
            y += 1
            x += rng.choice((-1, 0, 0, 1))
    return img


def shingle():
    rng = random.Random(2002)
    palette = [(112, 110, 106), (132, 126, 118), (96, 98, 102), (140, 120, 98), (110, 118, 128), (154, 150, 142)]
    img = Image.new("RGBA", (16, 16), (52, 50, 50, 255))
    # pebbles: ellipses on a jittered grid, each shaded lighter on its upper left
    for cy in range(0, 16, 4):
        for cx in range(0, 16, 4):
            ox = cx + rng.randrange(-1, 2) + (2 if (cy // 4) % 2 else 0)
            oy = cy + 2 + rng.randrange(-1, 1)
            base = rng.choice(palette)
            rx, ry = rng.choice((2, 2, 3)), 2
            for dy in range(-ry, ry + 1):
                for dx in range(-rx, rx + 1):
                    if (dx / (rx + 0.4)) ** 2 + (dy / (ry + 0.4)) ** 2 > 1:
                        continue
                    k = 14 if dx + dy < 0 else (-16 if dx + dy > 1 else 0)
                    px, py = (ox + dx) % 16, (oy + dy) % 16
                    img.putpixel((px, py), tuple(max(0, min(255, c + k)) for c in base) + (255,))
    return img


def black_sand():
    src = Image.open(BLOCKS / "Sand.png").convert("RGBA")
    rng = random.Random(3003)
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            r, g, b, _ = src.getpixel((x, y))
            # the grain of our sand kept as light and shade around a dark grey
            light = (r + g + b) / 3
            v = round(58 + (light - 173) * 1.3 + rng.randrange(-4, 5))
            img.putpixel((x, y), (max(12, v), max(12, v + 1), max(14, v + 4), 255))
    # glints: green olivine and glassy grains catching the light
    for colour, count in (((74, 92, 52), 5), ((120, 124, 132), 7)):
        for _ in range(count):
            img.putpixel((rng.randrange(16), rng.randrange(16)), colour + (255,))
    return img


def painted(rows, palette):
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch in palette:
                img.putpixel((x, y), palette[ch] + (255,))
    return img


ANEMONE = {"a": (150, 52, 110), "b": (192, 84, 150), "c": (226, 128, 186), "d": (250, 200, 226),
           "s": (122, 84, 100), "t": (92, 62, 78)}
ANEMONE_ROWS = [
    "................",
    "................",
    "................",
    "....d..d.d..d...",
    "...dc.dcdcd.cd..",
    "..dcb.cbcbc.bcd.",
    "..cb.dcbbbcd.bc.",
    ".dcb.cbabbbc.bcd",
    ".cba.cbaaabc.abc",
    ".cbaabbaaabbaabc",
    "..cbaabaaabaabc.",
    "...bbaaasaaabb..",
    "....aatsssta....",
    ".....ttsstt.....",
    "......tsst......",
    ".....tttttt.....",
]

POSIDONIA = {"a": (28, 78, 48), "b": (40, 104, 58), "c": (58, 132, 70), "d": (92, 160, 84)}
POSIDONIA_ROWS = [
    "...d......d.....",
    "...c.d....cd....",
    "..dc.cd...c.d...",
    "..c..cd..dc.c...",
    "..cd.c...c..cd..",
    ".dc..cb..cb..c..",
    ".c..dcb..cb..cd.",
    ".cb.cb...bc..bc.",
    ".cb.cb..dbc..bc.",
    ".bb.bb..cb..cb..",
    ".ba.bb..cb..cb..",
    ".ba.ba..ba..ba..",
    "ba..ba.bba..ba..",
    "ba.bba.ba..bba..",
    "bab.ba.ba..ba...",
    "aab.aaabaa.aab..",
]

SHELL = {"a": (160, 120, 96), "b": (214, 170, 140), "c": (244, 220, 196), "d": (252, 244, 232),
         "p": (226, 150, 160), "q": (150, 96, 100)}
SHELL_ROWS = [
    "................",
    "................",
    "................",
    "................",
    "....abbba.......",
    "...abcdcba......",
    "..abcdpdcba.....",
    "..abcbpbcba.....",
    "..aabcbcbaa..aa.",
    "...aa.a.aa..abba",
    "............bcqb",
    "......aa....bdqb",
    ".....abba...abba",
    "......aa.....aa.",
    "................",
    "................",
]

def sargassum():
    rng = random.Random(4004)
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    under = [(92, 66, 22), (108, 78, 26)]
    fronds = [(150, 106, 36), (170, 122, 42), (138, 96, 32), (188, 140, 54)]
    # tangled strands wandering every way, wrapping so that the tile repeats: the deeper ones
    # darker, under the lit ones
    for layer, palette, count in ((0, under, 7), (1, fronds, 9)):
        for _ in range(count):
            x, y = rng.randrange(16), rng.randrange(16)
            dx, dy = rng.choice(((1, 0), (0, 1), (1, 1), (1, -1)))
            for _ in range(rng.randrange(7, 13)):
                img.putpixel((x % 16, y % 16), rng.choice(palette) + (255,))
                # leaves on both sides of the stem
                if rng.random() < 0.55:
                    side = (-dy, dx) if rng.random() < 0.5 else (dy, -dx)
                    img.putpixel(((x + side[0]) % 16, (y + side[1]) % 16), rng.choice(palette) + (255,))
                x += dx + rng.choice((-1, 0, 0, 1)) * (dx == 0)
                y += dy + rng.choice((-1, 0, 0, 1)) * (dy == 0)
    # the air bladders: small round berries, lit on their upper left
    for _ in range(9):
        x, y = rng.randrange(16), rng.randrange(16)
        if img.getpixel((x, y))[3] == 0:
            continue
        img.putpixel((x, y), (222, 178, 78, 255))
        img.putpixel(((x + 1) % 16, (y + 1) % 16), (96, 64, 20, 255))
    return img


if __name__ == "__main__":
    sea_ice().save(BLOCKS / "SeaIce.png")
    shingle().save(BLOCKS / "Shingle.png")
    painted(ANEMONE_ROWS, ANEMONE).save(BLOCKS / "Anemone.png")
    painted(POSIDONIA_ROWS, POSIDONIA).save(BLOCKS / "Posidonia.png")
    painted(SHELL_ROWS, SHELL).save(BLOCKS / "Seashell.png")
    black_sand().save(BLOCKS / "BlackSand.png")
    sargassum().save(BLOCKS / "Sargassum.png")
