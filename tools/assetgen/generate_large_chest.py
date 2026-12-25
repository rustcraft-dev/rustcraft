"""Cuts the faces of a large chest out of those of the chest (blocks/Chest.png and ChestTop.png,
from Pixel Perfection CE), so that two chests side by side are drawn as one:

- ChestLeft and ChestRight, the two halves of its long side: the front of the chest stretched
  to two blocks, its latch in the middle, astride the two;
- ChestSide, its short side: the front of the chest without its latch;
- ChestBackLeft and ChestBackRight, the two halves of its back: its short side stretched to two
  blocks, without a latch;
- ChestTopOpenLeft and ChestTopOpenRight, the top of a half: the top of the chest without its
  rim on the side of the other half.

Usage: python3 tools/assetgen/generate_large_chest.py (the standard library only)
"""

from pathlib import Path

from generate_village_textures import read, write

BLOCKS = Path(__file__).resolve().parents[2] / "assets" / "graphics" / "base_textures" / "blocks"


def load(name):
    """The rows of pixels (RGBA tuples) of an 8-bit RGBA PNG: the block texture `name`, or the
    file at the path `name`."""
    path = name if isinstance(name, Path) else BLOCKS / f"{name}.png"
    return read(path)


def save(name, rows):
    write(BLOCKS / f"{name}.png", rows)


def columns(rows, picked):
    """The image made of the columns `picked` of `rows`, in that order."""
    return [[row[x] for x in picked] for row in rows]


def main():
    front, top = load("Chest"), load("ChestTop")
    # the latch is in columns 6 to 9; the planks either side of it, 4 and 5, 10 and 11
    side = columns(front, [*range(6), 4, 5, 10, 11, *range(10, 16)])
    save("ChestSide", side)
    # the back: the side stretched to two blocks, without a latch
    save("ChestBackLeft", columns(side, [*range(6), *[4, 5] * 5]))
    save("ChestBackRight", columns(side, [*[10, 11] * 5, *range(10, 16)]))
    save("ChestLeft", columns(front, [*range(6), *[4, 5] * 4, 6, 7]))
    save("ChestRight", columns(front, [8, 9, *[10, 11] * 4, *range(10, 16)]))
    # the rim of the top is three columns on the left and on the right
    save("ChestTopOpenLeft", columns(top, [3, 4, 5, *range(3, 16)]))
    save("ChestTopOpenRight", columns(top, [*range(13), 10, 11, 12]))


if __name__ == "__main__":
    main()
