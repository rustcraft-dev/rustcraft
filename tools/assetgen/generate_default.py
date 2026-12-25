#!/usr/bin/env python3
"""Draws `_Default.png`, shown in place of a missing texture: a framed question mark."""

from pathlib import Path

from generate_village_textures import write

ROOT = Path(__file__).resolve().parents[2] / "assets/graphics"
TARGETS = [
    "base_textures/blocks/_Default.png",
    "custom_textures/blocks/_Default.png",
    "custom_textures/items/_Default.png",
]
BACK, FRAME, MARK = (46, 52, 64, 255), (236, 150, 60, 255), (242, 236, 220, 255)
GLYPH = [
    "..####..",
    ".##..##.",
    ".....##.",
    "....##..",
    "...##...",
    "...##...",
    "........",
    "...##...",
    "...##...",
]


def pixel(x, y):
    if x in (0, 15) or y in (0, 15):
        return FRAME
    column, row = x - 4, y - 4
    if 0 <= row < len(GLYPH) and 0 <= column < 8 and GLYPH[row][column] == "#":
        return MARK
    return BACK


for target in TARGETS:
    write(ROOT / target, [[pixel(x, y) for x in range(16)] for y in range(16)])
