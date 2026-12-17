"""Writes the glyphs of the game's pixel font as bitmaps, for the pictures of the sites' link
previews (apps/web/ui/og/), which are drawn at the build in TypeScript with no font engine.

The pixel font (assets/fonts/rustcraft-regular.otf) and its accents (rustcraft-accents.ttf) are
drawn on a grid of 100 units: each glyph's outline is sampled at the centre of every cell of
that grid, from 2 cells under the baseline to 10 above it. A glyph is its advance in cells and
its rows, top first, `#` for ink. The accents fill what the regular font lacks.

Needs fontTools (the project's Python: `just assetgen run web_glyphs`).
"""

import json
from pathlib import Path

from fontTools.pens.pointInsidePen import PointInsidePen
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[2]
FONTS = [ROOT / "assets/fonts/rustcraft-regular.otf", ROOT / "assets/fonts/rustcraft-accents.ttf"]
OUT = ROOT / "apps/web/ui/og/glyphs.json"
CELL = 100
TOP, BOTTOM = 10, -2  # rows of cells, the baseline between row 0 and row -1


def bitmap(glyphs, name):
    glyph = glyphs[name]
    rows = []
    columns = max(1, round(glyph.width / CELL))
    for row in range(TOP - 1, BOTTOM - 1, -1):
        line = ""
        for column in range(columns):
            pen = PointInsidePen(glyphs, ((column + 0.5) * CELL, (row + 0.5) * CELL))
            glyph.draw(pen)
            line += "#" if pen.getResult() else "."
        rows.append(line)
    return {"advance": columns, "rows": rows}


def main():
    out = {}
    for path in FONTS:
        font = TTFont(path)
        glyphs = font.getGlyphSet()
        for code, name in sorted(font.getBestCmap().items()):
            # Latin, Cyrillic, Vietnamese and the punctuation the names of the game use; nothing
            # a name never has
            if code > 0x24F and not (
                0x400 <= code <= 0x52F or 0x1E00 <= code <= 0x1EFF or 0x2010 <= code <= 0x203A
            ):
                continue
            out.setdefault(chr(code), bitmap(glyphs, name))
    data = {"top": TOP, "bottom": BOTTOM, "glyphs": out}
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(data, ensure_ascii=False, separators=(",", ":")) + "\n")
    print(f"{len(out)} glyphs written to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
