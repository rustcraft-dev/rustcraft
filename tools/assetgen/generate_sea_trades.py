#!/usr/bin/env python3
"""Makes the pictures of the trades of the sea (`docs/rfcs/ship-modules.md`, Trades of the sea),
16x16: the sea fish from Pixel Perfection CE (CC BY-SA 4.0,
https://github.com/Athemis/PixelPerfectionCE), its cod recoloured into a cod and a mackerel; the harbour office from its cartography table; the cargo crate from its scaffolding
over its oak planks; and, drawn here from pixel art of our own where the pack has nothing near,
the crab, the lobster, the crab pot and its buoy.

Requirements: curl and ImageMagick (`magick`).
Usage: python3 tools/assetgen/generate_sea_trades.py
"""

import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ITEMS = ROOT / "assets" / "graphics" / "base_textures" / "items"
BLOCKS = ROOT / "assets" / "graphics" / "base_textures" / "blocks"
PACK = "https://raw.githubusercontent.com/Athemis/PixelPerfectionCE/master/assets/minecraft/textures/"

# (our picture, its folder, the pack's picture, ImageMagick's recolouring)
TAKEN = [
    # the cod olive brown, the mackerel blue-green, from the pack's cod, and both grilled
    ("RawCod", ITEMS, "item/cod", ["-modulate", "100,45,10"]),
    ("GrilledCod", ITEMS, "item/cooked_cod", ["-modulate", "106,80,103"]),
    ("RawMackerel", ITEMS, "item/cod", ["-modulate", "95,100,85"]),
    ("GrilledMackerel", ITEMS, "item/cooked_cod", ["-modulate", "84,112,98"]),
    # the harbour office: a desk of charts and letters
    ("TradePost", BLOCKS, "block/cartography_table_side2", []),
    ("TradePostSide", BLOCKS, "block/cartography_table_side1", []),
    ("TradePostTop", BLOCKS, "block/cartography_table_top", []),
]

# A crab seen from above: its claws forward, its legs on the sides. `s` its shell, `d` its shade,
# `l` its light, `e` its eyes
CRAB = """
................
..ss........ss..
.sls........sls.
.sss.d....d.sss.
..ds..d..d..sd..
....ssssssss....
.d.slllllllsss.d
..dsllssslssssd.
.d.sssssssssdd.d
..dssssssssddd..
.d.dsssssssdd..d
....dddddddd....
...d..d..d..d...
..d...d..d...d..
................
................
"""
# A lobster from above: its claws forward, its tail behind
LOBSTER = """
..ll......ll....
.lsss....sssl...
.sssd....dsss...
..sd......ds....
...d..ee..d.....
....dssssd......
...d.slsss.d....
..d..slsss..d...
...d.slssd.d....
.....sssd.......
......ssd.......
......sld.......
......ssd.......
.....dssdd......
....dsssssd.....
.....d.d.d......
"""
CRAB_RAW = {"s": "#8a3a2a", "d": "#5a2419", "l": "#b5634a", "e": "#111111"}
CRAB_BOILED = {"s": "#d9542e", "d": "#9c3116", "l": "#f39a6b", "e": "#111111"}
LOBSTER_RAW = {"s": "#2d4a6a", "d": "#1b2d44", "l": "#4d7398", "e": "#111111"}
LOBSTER_BOILED = {"s": "#cf3a24", "d": "#8e2312", "l": "#f07a55", "e": "#111111"}

# The crab pot, as an item: a cage of withies and netting on a wooden base, its rope on top
POT = """
.......rr.......
......r..r......
.....wwrrww.....
...wwnwnnwnww...
..wnn.n..n.nnw..
..w.n.n..n.n.w..
..wnnnnnnnnnnw..
..w.n.n..n.n.w..
..wnn.n..n.nnw..
..w.n.n..n.n.w..
..wnnnnnnnnnnw..
..w.n.n..n.n.w..
..bbbbbbbbbbbb..
..bBBBBBBBBBBb..
..bbbbbbbbbbbb..
................
"""
POT_PALETTE = {"w": "#8a6234", "n": "#c9b27a", "r": "#d8c08a", "b": "#6e4a26", "B": "#57391c"}
# Its side as a block: withy hoops and netting, the water seen through it
POT_SIDE = """
wwwwwwwwwwwwwwww
wn.n.n..n.n.n.nw
w.n.n.nn.n.n.n.w
wn.n.n..n.n.n.nw
w.n.n.nn.n.n.n.w
wwwwwwwwwwwwwwww
wn.n.n..n.n.n.nw
w.n.n.nn.n.n.n.w
wn.n.n..n.n.n.nw
w.n.n.nn.n.n.n.w
wwwwwwwwwwwwwwww
wn.n.n..n.n.n.nw
w.n.n.nn.n.n.n.w
bbbbbbbbbbbbbbbb
bBBBBBBBBBBBBBBb
bbbbbbbbbbbbbbbb
"""
# Its top: the netting gathered at the neck, where the bait goes in
POT_TOP = """
wwwwwwwwwwwwwwww
wn.n.n.nn.n.n.nw
w.n.n.n..n.n.n.w
wn.n.nnnnnn.n.nw
w.n.nn....nn.n.w
wn.nn......nn.nw
w.nn...rr...nn.w
wnn...r..r...nnw
wnn...r..r...nnw
w.nn...rr...nn.w
wn.nn......nn.nw
w.n.nn....nn.n.w
wn.n.nnnnnn.n.nw
w.n.n.n..n.n.n.w
wn.n.n.nn.n.n.nw
wwwwwwwwwwwwwwww
"""
# The buoy: orange with a white band, its staff and flag on the top
BUOY_SIDE = """
................
................
................
................
................
oooooooooooooooo
oOoooooooooooooo
oOoooooooooooooo
wwwwwwwwwwwwwwww
WWWWWWWWWWWWWWWW
oooooooooooooooo
oOoooooooooooooo
oooooooooooooooo
dddddddddddddddd
dddddddddddddddd
dddddddddddddddd
"""
BUOY_TOP = """
................
................
................
....oooooooo....
...oOOoooooooo..
..oOoooooooooo..
..oOoooooooooo..
..ooooo..ooooo..
..ooooo..ooooo..
..oooooooooooo..
..oooooooooooo..
...oooooooooo...
....oooooooo....
................
................
................
"""
BUOY_PALETTE = {"o": "#f2641c", "O": "#ff9a52", "w": "#f2efe6", "W": "#cfcabc", "d": "#a8410f"}


def magick(*args):
    subprocess.run(["magick", *map(str, args)], check=True)


def fetch(name, into):
    path = into / (name.replace("/", "_") + ".png")
    if not path.exists():
        subprocess.run(["curl", "-sfL", "-o", str(path), PACK + name + ".png"], check=True)
    return path


def draw(art, palette, path):
    rows = [row for row in art.strip("\n").split("\n")]
    args = ["-size", "16x16", "xc:none"]
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c in palette:
                args += ["-fill", palette[c], "-draw", f"point {x},{y}"]
    magick(*args, "-strip", path)


def main():
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        for ours, folder, theirs, recolour in TAKEN:
            magick(fetch(theirs, tmp), *recolour, "-strip", folder / f"{ours}.png")
        # the cargo crate: the scaffolding's frame over darker planks, a white waybill on it
        planks = tmp / "planks.png"
        magick(fetch("block/oak_planks", tmp), "-modulate", "80,90,100", planks)
        magick(planks, fetch("block/scaffolding_side", tmp), "-composite",
               "-fill", "#efe9d8", "-draw", "rectangle 6,6 9,8",
               "-fill", "#b8322a", "-draw", "point 7,7", "-strip", ITEMS / "CargoCrate.png")
    draw(CRAB, CRAB_RAW, ITEMS / "Crab.png")
    draw(CRAB, CRAB_BOILED, ITEMS / "BoiledCrab.png")
    draw(LOBSTER, LOBSTER_RAW, ITEMS / "Lobster.png")
    draw(LOBSTER, LOBSTER_BOILED, ITEMS / "BoiledLobster.png")
    draw(POT, POT_PALETTE, ITEMS / "CrabPot.png")
    draw(POT_SIDE, POT_PALETTE, BLOCKS / "CrabPotSide.png")
    draw(POT_TOP, POT_PALETTE, BLOCKS / "CrabPotTop.png")
    draw(BUOY_SIDE, BUOY_PALETTE, BLOCKS / "PotBuoySide.png")
    draw(BUOY_TOP, BUOY_PALETTE, BLOCKS / "PotBuoyTop.png")
    print("wrote", len(TAKEN) + 10, "pictures")


if __name__ == "__main__":
    main()
