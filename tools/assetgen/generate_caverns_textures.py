"""Draws the 16x16 textures of two items that Pixel Perfection CE has none of: the crystal shard
and the treasure map. The same seeds draw them again. The blocks of the caves are drawn by
`generate_cave_textures.py`.

Usage: python3 tools/assetgen/generate_caverns_textures.py
"""

import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / "assets" / "graphics" / "base_textures"
SIZE = 16


class Random:
    """A small linear congruential generator, so that the textures do not change with Python."""

    def __init__(self, seed):
        self.state = seed

    def next(self):
        self.state = (self.state * 1103515245 + 12345) & 0x7FFFFFFF
        return self.state

    def below(self, count):
        return (self.next() >> 8) % count


def rgba(colour, alpha=255):
    return bytes.fromhex(colour) + bytes([alpha])


CLEAR = bytes(4)


def png(pixels):
    """`pixels`, 16 rows of 16 RGBA quadruples, as a PNG."""
    raw = b"".join(b"\0" + b"".join(row) for row in pixels)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def crystal_shard():
    pixels = [[CLEAR] * SIZE for _ in range(SIZE)]
    for i in range(9):
        x, y = 4 + i, 12 - i
        for d, shade in ((-1, "6d48b8"), (0, "b99af0"), (1, "dcc8fb")):
            if 0 <= y + d < SIZE and i not in (0, 8):
                pixels[y + d][x] = rgba(shade)
        pixels[y][x] = rgba("9b77e0")
    pixels[4][12] = rgba("f2eaff")
    return pixels


def treasure_map():
    """A worn sheet of parchment, a dotted path and a red cross."""
    pixels = [[CLEAR] * SIZE for _ in range(SIZE)]
    random = Random(0x7105)
    for y in range(2, 14):
        for x in range(2, 14):
            edge = x in (2, 13) or y in (2, 13)
            shade = "b08a52" if edge else ("e2c68e" if random.below(4) else "d4b47a")
            pixels[y][x] = rgba(shade)
    for (x, y) in ((4, 11), (5, 10), (6, 10), (7, 9), (8, 8), (8, 7), (9, 6)):
        pixels[y][x] = rgba("6b4a2a")
    for d in range(-1, 2):
        pixels[5 + d][10 + d] = rgba("c0281e")
        pixels[5 - d][10 + d] = rgba("c0281e")
    return pixels


ITEMS = {"CrystalShard": crystal_shard, "TreasureMap": treasure_map}

for name, draw in ITEMS.items():
    (ROOT / "items" / f"{name}.png").write_bytes(png(draw()))
