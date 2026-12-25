"""Draws the 16x16 icons of the trades: the coin, a square bronze piece with a hole stamped with
four rays, and the directions a cartographer sells, a strip of parchment with a dotted way.

Usage: python3 tools/assetgen/generate_trade_icons.py
"""

from pathlib import Path

from generate_armour import write

GRAPHICS = Path(__file__).resolve().parents[2] / "assets" / "graphics"
COLOURS = {
    ".": "00000000", "o": "5a2f14ff", "d": "8f5423ff", "m": "c0782fff", "l": "e09c48ff", "h": "f6cf86ff",
    "p": "d9c496ff", "q": "b89b66ff", "w": "efe2bdff", "e": "6b5230ff", "r": "a8342aff", "b": "2f5f7aff",
}
COIN = """
................
................
....oooooooo....
...ohhhhhhhlo...
..ohlllllllmdo..
..ohlmmhhmmmdo..
..ohlmooooomdo..
..ohlho..odhdo..
..ohlho..odhdo..
..ohlmoooodmdo..
..ohlmmddmmmdo..
..olmmmmmmmmdo..
...oddddddddo...
....oooooooo....
................
................
"""
DIRECTIONS = """
................
..eeee..........
.eqpwweeeeeeee..
.eqpwwwwwwwwwpe.
.eqpwwwwwwwrwre.
..eewwwwwwwwrwe.
...ewwwwwwwrwre.
...ewwwwwbwwwwe.
...ewwwwwwwwwpe.
...ewwwbbwwwwpe.
...ewwwwwwwwwpe.
...ewbwwwwwwwpe.
...ewwwwwwwwppe.
...eppppppppqqee
....eeeeeeeeeqqe
............eee.
"""


def pixels(art):
    rows = art.split()
    assert len(rows) == 16 and all(len(row) == 16 for row in rows), rows
    return [bytes.fromhex(COLOURS[c]) for row in rows for c in row]


write(GRAPHICS / "base_textures" / "items" / "Coin.png", 16, pixels(COIN))
write(GRAPHICS / "hud" / "directions.png", 16, pixels(DIRECTIONS))
