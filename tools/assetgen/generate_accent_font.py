"""Draws rustcraft accents, the pixel font of the letters the rustcraft pixel font
(assets/fonts/rustcraft-regular.otf) lacks: the accented letters of the Latin alphabets (Latin-1,
Latin Extended-A, the Romanian commas and Vietnamese, its stacked tones included), the Cyrillic
of Russian and Ukrainian, the curly and low quotes, the ellipsis, the degree sign, the
multiplication sign, the dashes, the backquote, the no-break spaces, the numero sign and the crown
of the winner of a Game Night (♛). The client, the launcher and the sites give it as the
fallback of the pixel font, glyph by glyph (crates/client/src/ui/fonts.rs).

Every glyph is drawn here, pixel by pixel, on the grid of the pixel font: a pixel is 100 units of
an em of 1000, the baseline under row 0, capitals 7 pixels high, small letters 5, a column of
space after each glyph. The font is ours, under the MIT license of the project, and does not copy
the outlines of the pixel font.

A letter with a diacritic is not drawn: it is composed from its base (`BASES`, `CYRILLIC`) and its
marks (`MARKS`), in the order of its Unicode decomposition (`unicodedata`), by `compose`:

- small letters take a mark of one row on row 6 (row 5 empty), of two rows on rows 5 and 6;
  capitals, and small letters with an ascender (d, h, l...), keep their full height and take it
  on rows 8 and 9, after an empty row 7. All of it inside the ascent of the line (1000);
- a second mark above (the tones of Vietnamese on â ă ê ô) goes two rows over the first: on
  rows 8 and 9 for a small letter, its first on rows 5 and 6. A capital that takes two marks is
  drawn 5 rows high, as the pixel font draws its own accented capitals (Ä Ñ Ü), so that both fit;
- marks below (cedilla, ogonek, comma, the dot of Vietnamese) hang on rows -1 and -2, inside the
  descent (200);
- the horn of Vietnamese (ơ ư) is a pixel at the top right of the letter;
- the five-pixel marks have a three-pixel form for the narrow letters (i, l, t, I), and those of
  three rows a two-row form for the capitals.

It writes the font for the game (assets/fonts/), a copy for the launcher (apps/launcher/assets/fonts/)
and a WOFF2 one for the sites (apps/web/ui/assets/fonts/).

Needs fontTools and brotli (the project's Python: `just assetgen run accent_font`).
Usage: python3 -I tools/assetgen/generate_accent_font.py [--rust]
  --rust also prints the characters of the font as a Rust string, for ACCENTS_FONT_CHARS in
  crates/client/src/ui/fonts.rs.
"""

import sys
import unicodedata
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets" / "fonts" / "rustcraft-accents.ttf"
# The copies the launcher embeds and the sites serve
LAUNCHER_OUT = ROOT / "apps" / "launcher" / "assets" / "fonts" / "rustcraft-accents.ttf"
WEB_OUT = ROOT / "apps" / "web" / "ui" / "assets" / "fonts" / "rustcraft-accents.woff2"
REGULAR = ROOT / "assets" / "fonts" / "rustcraft-regular.otf"
PIXEL = 100


class Glyph:
    """Rows of pixels, top row first, `#` for ink, and the row of the bottom one (0 sits on the
    baseline, -1 under it)."""

    def __init__(self, rows, bottom=0, advance=None):
        width = max((len(r) for r in rows), default=0)
        self.rows = [r.ljust(width, ".") for r in rows]
        self.bottom = bottom
        self.advance = advance

    @property
    def width(self):
        return max((len(r) for r in self.rows), default=0)

    @property
    def top(self):
        return self.bottom + len(self.rows) - 1

    def at(self, row):
        """The pixels of `row` (counted from the baseline), empty outside the glyph."""
        index = self.top - row
        if 0 <= index < len(self.rows):
            return self.rows[index]
        return "." * self.width

    def paint(self, mark, bottom, left):
        """This glyph with `mark` (rows, top first) laid with its bottom row on `bottom` and its
        left column on `left`, the glyph grown to hold it."""
        top = max(self.top, bottom + len(mark) - 1)
        low = min(self.bottom, bottom)
        width = max(self.width, left + max(len(r) for r in mark))
        rows = []
        for row in range(top, low - 1, -1):
            line = list(self.at(row).ljust(width, "."))
            index = bottom + len(mark) - 1 - row
            if 0 <= index < len(mark):
                for x, pixel in enumerate(mark[index]):
                    if pixel == "#":
                        line[left + x] = "#"
            rows.append("".join(line))
        return Glyph(rows, low, self.advance)


def g(*rows, bottom=0, advance=None):
    return Glyph(list(rows), bottom, advance)


# The bases: the Latin letters the marks go on, drawn as the pixel font draws them. The bottom row
# sits on the baseline unless `bottom` says otherwise.
A_SMALL = [".###.", "....#", ".####", "#...#", ".####"]
O_SMALL = [".###.", "#...#", "#...#", "#...#", ".###."]
E_SMALL = [".###.", "#...#", "#####", "#....", ".####"]
I_SMALL = [".#", ".#", ".#", ".#", ".#"]
A_CAP = [".###.", "#...#", "#####", "#...#", "#...#", "#...#", "#...#"]
E_CAP = ["#####", "#....", "###..", "#....", "#....", "#....", "#####"]
I_CAP = ["###", ".#.", ".#.", ".#.", ".#.", ".#.", "###"]
O_CAP = [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."]
U_CAP = ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."]
Y_CAP = ["#...#", ".#.#.", "..#..", "..#..", "..#..", "..#..", "..#.."]

BASES = {
    "a": g(*A_SMALL),
    "c": g(".###.", "#...#", "#....", "#...#", ".###."),
    "d": g("....#", "....#", ".##.#", "#..##", "#...#", "#...#", ".####"),
    "e": g(*E_SMALL),
    "g": g(".####", "#...#", "#...#", ".####", "....#", "####.", bottom=-1),
    "h": g("#....", "#....", "#.##.", "##..#", "#...#", "#...#", "#...#"),
    # the dotless i and j, which take the marks of i and j
    "i": g(".#.", "...", ".#.", ".#.", ".#.", ".#.", ".#."),
    "ı": g(".#.", ".#.", ".#.", ".#.", ".#."),
    "ȷ": g("....#", "....#", "....#", "#...#", ".###.", bottom=-1),
    "k": g("#....", "#....", "#..#.", "#.#..", "##...", "#.#..", "#..#."),
    "l": g("#..", "#..", "#..", "#..", "#..", "#..", ".#."),
    "n": g("####.", "#...#", "#...#", "#...#", "#...#"),
    "o": g(*O_SMALL),
    "r": g("#.##.", "##..#", "#....", "#....", "#...."),
    "s": g(".####", "#....", ".###.", "....#", "####."),
    "t": g(".#..", ".#..", "###.", ".#..", ".#..", ".#..", "..#."),
    "u": g("#...#", "#...#", "#...#", "#...#", ".####"),
    "w": g("#...#", "#...#", "#.#.#", "#.#.#", ".####"),
    "y": g("#...#", "#...#", "#...#", ".####", "....#", "####.", bottom=-1),
    "z": g("#####", "...#.", "..#..", ".#...", "#####"),
    "A": g(*A_CAP),
    "C": g(".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."),
    "D": g("####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."),
    "E": g(*E_CAP),
    "G": g(".####", "#....", "#..##", "#...#", "#...#", "#...#", ".###."),
    "H": g("#...#", "#...#", "#####", "#...#", "#...#", "#...#", "#...#"),
    "I": g(*I_CAP),
    "J": g("....#", "....#", "....#", "....#", "....#", "#...#", ".###."),
    "K": g("#...#", "#..#.", "###..", "#..#.", "#...#", "#...#", "#...#"),
    "L": g("#....", "#....", "#....", "#....", "#....", "#....", "#####"),
    "N": g("#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#"),
    "O": g(*O_CAP),
    "R": g("####.", "#...#", "####.", "#...#", "#...#", "#...#", "#...#"),
    "S": g(".####", "#....", ".###.", "....#", "....#", "#...#", ".###."),
    "T": g("#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."),
    "U": g(*U_CAP),
    "W": g("#...#", "#...#", "#...#", "#...#", "#.#.#", "##.##", "#...#"),
    "Y": g(*Y_CAP),
    "Z": g("#####", "....#", "...#.", "..#..", ".#...", "#....", "#####"),
}

# The capitals that take two marks, five rows high as the accented capitals of the pixel font.
SHORT_CAPITALS = {
    "A": g(".###.", "#...#", "#####", "#...#", "#...#"),
    "E": g("#####", "#....", "###..", "#....", "#####"),
    "O": g(".###.", "#...#", "#...#", "#...#", ".###."),
}

# Cyrillic, for Russian and Ukrainian (and the Belarusian ў). The letters shaped as Latin ones
# are drawn as those.
CYRILLIC = {
    "А": BASES["A"],
    "Б": g("#####", "#....", "#....", "####.", "#...#", "#...#", "####."),
    "В": g("####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."),
    "Г": g("#####", "#....", "#....", "#....", "#....", "#....", "#...."),
    "Ґ": g("....#", "#####", "#....", "#....", "#....", "#....", "#....", "#...."),
    "Д": g("..###", ".#..#", ".#..#", ".#..#", ".#..#", ".#..#", "#####", "#...#", bottom=-1),
    "Е": BASES["E"],
    "Є": g(".###.", "#...#", "#....", "####.", "#....", "#...#", ".###."),
    "Ж": g("#.#.#", "#.#.#", ".###.", "..#..", ".###.", "#.#.#", "#.#.#"),
    "З": g(".###.", "#...#", "....#", "..##.", "....#", "#...#", ".###."),
    "И": g("#...#", "#...#", "#..##", "#.#.#", "##..#", "#...#", "#...#"),
    "І": BASES["I"],
    "К": g("#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"),
    "Л": g("..###", ".#..#", ".#..#", ".#..#", ".#..#", ".#..#", "#...#"),
    "М": g("#...#", "##.##", "#.#.#", "#...#", "#...#", "#...#", "#...#"),
    "Н": BASES["H"],
    "О": BASES["O"],
    "П": g("#####", "#...#", "#...#", "#...#", "#...#", "#...#", "#...#"),
    "Р": g("####.", "#...#", "#...#", "####.", "#....", "#....", "#...."),
    "С": BASES["C"],
    "Т": BASES["T"],
    "У": g("#...#", "#...#", "#...#", ".####", "....#", "#...#", ".###."),
    "Ф": g("..#..", ".###.", "#.#.#", "#.#.#", "#.#.#", ".###.", "..#.."),
    "Х": g("#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#"),
    "Ц": g("#..#.", "#..#.", "#..#.", "#..#.", "#..#.", "#..#.", "#####", "....#", bottom=-1),
    "Ч": g("#...#", "#...#", "#...#", ".####", "....#", "....#", "....#"),
    "Ш": g("#.#.#", "#.#.#", "#.#.#", "#.#.#", "#.#.#", "#.#.#", "#####"),
    "Щ": g(
        "#.#.#.", "#.#.#.", "#.#.#.", "#.#.#.", "#.#.#.", "#.#.#.", "######", ".....#", bottom=-1
    ),
    "Ъ": g("##...", ".#...", ".#...", ".###.", ".#..#", ".#..#", ".###."),
    "Ы": g("#...#", "#...#", "#...#", "###.#", "#.#.#", "#.#.#", "###.#"),
    "Ь": g("#....", "#....", "#....", "####.", "#...#", "#...#", "####."),
    "Э": g(".###.", "#...#", "....#", ".####", "....#", "#...#", ".###."),
    "Ю": g("#..##.", "#.#..#", "#.#..#", "###..#", "#.#..#", "#.#..#", "#..##."),
    "Я": g(".####", "#...#", "#...#", ".####", "..#.#", ".#..#", "#...#"),
    "Ѕ": BASES["S"],
    "Ј": BASES["J"],
    "а": BASES["a"],
    "б": g(".####", "#....", "####.", "#...#", "#...#", "#...#", ".###."),
    "в": g("####.", "#...#", "####.", "#...#", "####."),
    "г": g("#####", "#....", "#....", "#....", "#...."),
    "ґ": g("....#", "#####", "#....", "#....", "#....", "#...."),
    "д": g("..###", ".#..#", ".#..#", ".#..#", "#####", "#...#", bottom=-1),
    "е": BASES["e"],
    "є": g(".###.", "#...#", "###..", "#...#", ".###."),
    "ж": g("#.#.#", "#.#.#", ".###.", "#.#.#", "#.#.#"),
    "з": g(".###.", "#...#", "..##.", "#...#", ".###."),
    "и": g("#...#", "#..##", "#.#.#", "##..#", "#...#"),
    "і": g("#", ".", "#", "#", "#", "#", "#"),
    "к": g("#...#", "#..#.", "###..", "#..#.", "#...#"),
    "л": g("..###", ".#..#", ".#..#", ".#..#", "#...#"),
    "м": g("#...#", "##.##", "#.#.#", "#...#", "#...#"),
    "н": g("#...#", "#...#", "#####", "#...#", "#...#"),
    "о": BASES["o"],
    "п": g("#####", "#...#", "#...#", "#...#", "#...#"),
    "р": g("#.##.", "##..#", "#...#", "####.", "#....", "#....", bottom=-1),
    "с": BASES["c"],
    "т": g("#####", "..#..", "..#..", "..#..", "..#.."),
    "у": BASES["y"],
    "ф": g("..#..", "..#..", ".###.", "#.#.#", "#.#.#", "#.#.#", ".###.", "..#..", bottom=-1),
    "х": g("#...#", ".#.#.", "..#..", ".#.#.", "#...#"),
    "ц": g("#..#.", "#..#.", "#..#.", "#..#.", "#####", "....#", bottom=-1),
    "ч": g("#...#", "#...#", ".####", "....#", "....#"),
    "ш": g("#.#.#", "#.#.#", "#.#.#", "#.#.#", "#####"),
    "щ": g("#.#.#.", "#.#.#.", "#.#.#.", "#.#.#.", "######", ".....#", bottom=-1),
    "ъ": g("##...", ".#...", ".###.", ".#..#", ".###."),
    "ы": g("#...#", "#...#", "###.#", "#.#.#", "###.#"),
    "ь": g("#....", "#....", "####.", "#...#", "####."),
    "э": g(".###.", "#...#", "..###", "#...#", ".###."),
    "ю": g("#..#.", "#.#.#", "###.#", "#.#.#", "#..#."),
    "я": g(".####", "#...#", ".####", ".#..#", "#...#"),
    "ѕ": BASES["s"],
    "ј": g("..#", "...", "..#", "..#", "..#", "#.#", ".#.", bottom=-1),
}

# The marks: (wide form, narrow form for the letters three pixels wide or less), top row first.
# A mark of three rows has a short form of two rows for the capitals (`SHORT_MARKS`).
MARKS = {
    "̀": (["##..."], ["#.."]),  # grave
    "́": (["...##"], ["..#"]),  # acute
    "̂": ([".###.", "#...#"], [".#.", "#.#"]),  # circumflex
    "̃": ([".##..", "#..##"], ["##.", "..#"]),  # tilde
    "̄": ([".###."], ["###"]),  # macron
    "̆": (["#...#", ".###."], ["#.#", ".#."]),  # breve
    "̇": (["..#.."], [".#."]),  # dot above
    "̈": ([".#.#."], ["#.#"]),  # diaeresis
    "̉": (["..##.", "....#", "...#."], [".#.", "..#", ".#."]),  # hook above
    "̊": ([".#.", "#.#", ".#."], [".#.", "#.#", ".#."]),  # ring
    "̋": (["..#.#", ".#.#."], [".##", "##."]),  # double acute
    "̌": (["#...#", ".#.#.", "..#.."], ["#.#", ".#."]),  # caron
}
SHORT_MARKS = {
    "̉": (["..##.", "...#."], [".##", "..#"]),
    "̊": ([".##.", ".##."], ["##", "##"]),
    "̌": ([".#.#.", "..#.."], ["#.#", ".#."]),
}
# The capitals take the diaeresis of the accents font's Ë and Ÿ, wider than that of the small
# letters.
CAPITAL_DIAERESIS = (["#...#"], ["#.#"])

# Marks below: the rows (top first, the top one on row -1) and the column of their left pixel,
# from the left of the letter or, negative, from its right.
BELOW = {
    "̣": (["", "#"], None),  # dot below, centred, on row -2
    "̦": (["#", "#."], None),  # comma below, centred
    "̧": (["..#", ".##"], -3),  # cedilla, under the right of the letter as the pixel font's ç
    "̨": (["#.", ".##"], -2),  # ogonek, from the bottom right
}
HORN = "̛"

# The letters with no decomposition, and those drawn by hand rather than composed.
DRAWN = {
    "ł": g(".#..", ".#..", ".#.#", ".##.", "##..", ".#..", "..#."),
    "Ł": g(".#....", ".#....", ".#.#..", ".##...", "##....", ".#....", ".#####"),
    "đ": g("....#.", "..####", ".##.#.", "#..##.", "#...#.", "#...#.", ".####."),
    "Đ": g(".####.", ".#...#", ".#...#", "####.#", ".#...#", ".#...#", ".####."),
    "Ð": g(".####.", ".#...#", ".#...#", "####.#", ".#...#", ".#...#", ".####."),
    "ð": g(".#.#.", "..#..", ".#.#.", "....#", ".####", "#...#", ".###."),
    "Þ": g("#....", "####.", "#...#", "#...#", "####.", "#....", "#...."),
    "þ": g("#....", "#....", "####.", "#...#", "#...#", "####.", "#....", "#....", bottom=-1),
    "ß": g(".##.", "#..#", "#.#.", "#..#", "#..#", "#..#", "#.#."),
    "ẞ": g(".###.", "#...#", "#..#.", "#.#..", "#..#.", "#...#", "#.##."),
    "ı": BASES["ı"],
    "ħ": g(".#....", "####..", ".#.##.", ".##..#", ".#...#", ".#...#", ".#...#"),
    "Ħ": g(".#...#.", "#######", ".#...#.", ".#####.", ".#...#.", ".#...#.", ".#...#."),
    "ŧ": g(".#..", ".#..", "###.", ".#..", "###.", ".#..", "..#."),
    "Ŧ": g("#####", "..#..", "..#..", ".###.", "..#..", "..#..", "..#.."),
    "ĸ": g("#...#", "#..#.", "###..", "#..#.", "#...#"),
    "ŉ": g(".#....", ".#....", "#.....", "..####", "..#...#", "..#...#", "..#...#"),
    "ŀ": g("#....", "#....", "#....", "#..#.", "#....", "#....", ".#..."),
    "Ŀ": g("#....", "#....", "#....", "#..#.", "#....", "#....", "#####"),
    "ŋ": g("####.", "#...#", "#...#", "#...#", "#...#", "....#", "..##.", bottom=-2),
    "Ŋ": g("#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#", "....#", "..##.", bottom=-2),
    "ſ": g("..##", ".#..", ".#..", ".#..", ".#..", ".#..", ".#.."),
    "ĳ": g("#...#", ".....", "#...#", "#...#", "#...#", "#...#", "#...#", "....#", "#..#.", bottom=-2),
    "Ĳ": g("###..#", ".#...#", ".#...#", ".#...#", ".#...#", ".#.#.#", "###.#."),
    # d, l, t, L with a caron: an apostrophe beside the stem, as they are written
    "ď": g("....#.#", "....#.#", ".##.#..", "#..##..", "#...#..", "#...#..", ".####.."),
    "ľ": g("#.#", "#.#", "#..", "#..", "#..", "#..", ".#."),
    "ť": g(".#.#", ".#.#", "###.", ".#..", ".#..", ".#..", "..#."),
    "Ľ": g("#..#.", "#..#.", "#....", "#....", "#....", "#....", "#####"),
    # the dot of ỵ beside its tail, which fills the row under the line
    "ỵ": g("#...#", "#...#", "#...#", ".####", "....#", "####.", ".....#", bottom=-2),
    "Ỵ": g(*Y_CAP, ".....", "..#.."[:5], bottom=-2),
    # the cedilla of ģ, which hangs no lower than its tail, turned over it
    "ģ": g("..#..", ".#...", ".####", "#...#", "#...#", ".####", "....#", "####.", bottom=-1),
    # the Cyrillic Ukrainian ї, as the accents font's ï
    "ї": g("#.#", "...", ".#.", ".#.", ".#.", ".#.", ".#."),
    # The glyphs drawn before the letters were composed, kept as they were.
    "Ã": g(".##..", "#..##", ".....", *A_CAP),
    "Á": g("...##", ".....", *A_CAP),
    "Í": g("..#", "...", *I_CAP),
    "Ó": g("...##", ".....", *O_CAP),
    "Õ": g(".##..", "#..##", ".....", *O_CAP),
    "Ú": g("...##", ".....", *U_CAP),
    "ã": g(".##..", "#..##", *A_SMALL),
    "õ": g(".##..", "#..##", *O_SMALL),
    "é": g("...##", ".....", *E_SMALL),
    "è": g("##...", ".....", *E_SMALL),
    "ï": g("#.#", "...", ".#.", ".#.", ".#.", ".#.", ".#."),
    "œ": g(".##.##.", "#..#..#", "#..####", "#..#...", ".##.###"),
    "Œ": g(".######", "#..#...", "#..#...", "#..####", "#..#...", "#..#...", ".######"),
    "À": g("##...", ".....", *A_CAP),
    "Â": g(".###.", "#...#", ".....", *A_CAP),
    "É": g("...##", ".....", *E_CAP),
    "È": g("##...", ".....", *E_CAP),
    "Ê": g(".###.", "#...#", ".....", *E_CAP),
    "Ë": g("#...#", ".....", *E_CAP),
    "Î": g(".#.", "#.#", "...", *I_CAP),
    "Ï": g("#.#", "...", *I_CAP),
    "Ô": g(".###.", "#...#", ".....", *O_CAP),
    "Ù": g("##...", ".....", *U_CAP),
    "Û": g(".###.", "#...#", ".....", *U_CAP),
    "Ÿ": g("#...#", ".....", *Y_CAP),
}

PUNCTUATION = {
    "’": g(".#", ".#", "#.", bottom=4),
    "‘": g(".#", "#.", "#.", bottom=4),
    "”": g(".#.#", ".#.#", "#.#.", bottom=4),
    "“": g(".#.#", "#.#.", "#.#.", bottom=4),
    # the low quotes of German, Polish, Czech and Hungarian, on the line as the comma
    "„": g(".#.#", ".#.#", "#.#.", bottom=-1),
    "‚": g(".#", ".#", "#.", bottom=-1),
    "‹": g("..#", ".#.", "#..", ".#.", "..#"),
    "›": g("#..", ".#.", "..#", ".#.", "#.."),
    "…": g("#.#.#"),
    "°": g(".#.", "#.#", ".#.", bottom=4),
    # the ordinals of Spanish, Italian and Portuguese (1.º, 2.ª), and the small figures of units
    "º": g(".#.", "#.#", ".#.", "...", "###", bottom=2),
    "ª": g(".##", "#.#", ".##", "...", "###", bottom=2),
    "¹": g(".#", "##", ".#", ".#", bottom=3),
    "²": g("##.", "..#", ".#.", "###", bottom=3),
    "³": g("##.", "..#", ".#.", "..#", "##.", bottom=3),
    "×": g("#...#", ".#.#.", "..#..", ".#.#.", "#...#"),
    # the hyphens and the minus, as the hyphen of the pixel font, and the en dash between two
    # parts of a line
    "‐": g("#####", bottom=3),
    "‑": g("#####", bottom=3),
    "−": g("#####", bottom=3),
    "–": g("#####", bottom=3),
    "№": g("#...#....", "##..#....", "#.#.#.##.", "#..##.##.", "#...#....", "#...#.##.", "#...#...."),
    "`": g("#.", ".#", bottom=5),
    # the crown of the winner of a Game Night, before its name
    "♛": g("#..#..#", "#..#..#", "##.#.##", "#######", "#.#.#.#", "#######"),
    " ": g(advance=4),
    " ": g(advance=2),
}


def mark_rows(mark, base, capital, short):
    """The rows of `mark` for `base`: narrow on a narrow letter, short on a capital."""
    wide, narrow = (SHORT_MARKS if short else MARKS).get(mark, MARKS[mark])
    if mark == "̈" and capital:
        wide, narrow = CAPITAL_DIAERESIS
    return narrow if base.width <= 3 else wide


def compose(char):
    """The glyph of `char` from its base and its marks, or None when it has no base here."""
    parts = unicodedata.normalize("NFD", char)
    base_char, marks = parts[0], parts[1:]
    above = [m for m in marks if m in MARKS]
    below = [m for m in marks if m in BELOW]
    if len(above) + len(below) + (HORN in marks) != len(marks):
        return None
    if base_char in "ij" and above:
        base_char = {"i": "ı", "j": "ȷ"}[base_char]
    capital = base_char.isupper()
    if capital and len(above) == 2:
        glyph = SHORT_CAPITALS.get(base_char)
    else:
        glyph = BASES.get(base_char) or CYRILLIC.get(base_char)
    if glyph is None:
        return None
    tall = glyph.top >= 5
    body_width = glyph.width
    if HORN in marks:
        # beside the top of the o, above the stem of the u
        glyph = glyph.paint(["#"], glyph.top + (base_char in "Uu"), body_width)
    top = glyph.top if HORN not in marks or base_char not in "Uu" else glyph.top - 1
    for index, mark in enumerate(above):
        short = (tall and not (capital and len(above) == 2)) or index > 0
        rows = mark_rows(mark, glyph if body_width > 3 else Glyph(["..."]), capital, short)
        if index == 0 and not tall:
            bottom = max(top + 1, 7 - len(rows))
        else:
            bottom = top + 2
        width = max(len(r) for r in rows)
        left = max(0, (body_width - width + 1) // 2)
        glyph = glyph.paint(rows, bottom, left)
        top = bottom + len(rows) - 1
    for mark in below:
        rows, column = BELOW[mark]
        width = max(len(r) for r in rows)
        if column is None:
            left = (body_width - width) // 2
        elif column < 0:
            left = max(0, body_width + column)
        else:
            left = column
        bottom = min(glyph.bottom, 0) - len(rows)
        glyph = glyph.paint([r or "." for r in rows], bottom, left)
    return glyph


def wanted():
    """The characters of the font: the letters of Latin-1, Latin Extended-A, Romanian, Vietnamese
    and the Cyrillic of Russian and Ukrainian, then the punctuation."""
    letters = [chr(c) for c in range(0xC0, 0x180)]
    letters += ["Ș", "ș", "Ț", "ț", "Ơ", "ơ", "Ư", "ư", "ẞ"]
    letters += [chr(c) for c in range(0x1EA0, 0x1EFA)]
    letters += [chr(c) for c in range(0x410, 0x450)]
    letters += ["Ё", "ё", "Є", "є", "І", "і", "Ї", "ї", "Ґ", "ґ", "Ў", "ў", "Ѕ", "ѕ", "Ј", "ј", "Й", "й"]
    return letters


def glyphs():
    """Every glyph of the font, by character, but those the pixel font draws itself."""
    regular = set(TTFont(REGULAR).getBestCmap())
    out = {}
    for char in wanted():
        if ord(char) in regular or char in out or not unicodedata.category(char).startswith("L"):
            continue
        glyph = DRAWN.get(char) or CYRILLIC.get(char) or compose(char)
        if glyph is not None:
            out[char] = glyph
    for char, glyph in PUNCTUATION.items():
        out[char] = glyph
    return out


def draw(glyph):
    """The outline of `glyph`: a rectangle per run of ink in a row."""
    pen = TTGlyphPen(None)
    for index, row in enumerate(glyph.rows):
        y = (glyph.top - index) * PIXEL
        x = 0
        while x < len(row):
            if row[x] != "#":
                x += 1
                continue
            end = x
            while end < len(row) and row[end] == "#":
                end += 1
            pen.moveTo((x * PIXEL, y))
            pen.lineTo((x * PIXEL, y + PIXEL))
            pen.lineTo((end * PIXEL, y + PIXEL))
            pen.lineTo((end * PIXEL, y))
            pen.closePath()
            x = end
    return pen.glyph()


def main():
    table = glyphs()
    missing = [c for c in wanted() if c not in table and ord(c) not in set(TTFont(REGULAR).getBestCmap())]
    missing = [c for c in missing if unicodedata.category(c).startswith("L")]
    if missing:
        sys.exit(f"no glyph for {''.join(missing)}")
    for char, glyph in table.items():
        if glyph.top > 9 or glyph.bottom < -2:
            sys.exit(f"{char} goes out of the line: rows {glyph.bottom} to {glyph.top}")
    order = [".notdef"] + [f"uni{ord(c):04X}" for c in table]
    builder = FontBuilder(1000, isTTF=True)
    builder.setupGlyphOrder(order)
    builder.setupCharacterMap({ord(c): f"uni{ord(c):04X}" for c in table})
    outlines = {".notdef": draw(Glyph([]))}
    metrics = {".notdef": (400, 0)}
    for char, glyph in table.items():
        name = f"uni{ord(char):04X}"
        outlines[name] = draw(glyph)
        width = glyph.advance if glyph.advance is not None else glyph.width + 1
        metrics[name] = (width * PIXEL, 0)
    builder.setupGlyf(outlines)
    builder.setupHorizontalMetrics(metrics)
    builder.setupHorizontalHeader(ascent=1000, descent=-200)
    builder.setupNameTable(
        {
            "familyName": "rustcraft accents",
            "styleName": "Regular",
            "uniqueFontIdentifier": "rustcraft-accents-regular",
            "fullName": "rustcraft accents Regular",
            "psName": "rustcraft-accents-regular",
            "version": "Version 2.000",
            "licenseDescription": "MIT License, as the code of rustcraft",
        }
    )
    builder.setupOS2(
        sTypoAscender=800,
        sTypoDescender=-200,
        sTypoLineGap=0,
        usWinAscent=1000,
        usWinDescent=200,
        sxHeight=500,
        sCapHeight=700,
    )
    builder.setupPost(underlinePosition=-75, underlineThickness=50)
    builder.save(OUT)
    LAUNCHER_OUT.write_bytes(OUT.read_bytes())
    web = TTFont(OUT)
    web.flavor = "woff2"
    web.save(WEB_OUT)
    print(f"Wrote {OUT}, its copies for the launcher and the sites ({len(table)} glyphs)")
    if "--rust" in sys.argv:
        escaped = "".join(
            c if c.isprintable() and c not in '"\\' and not c.isspace() else f"\\u{{{ord(c):x}}}"
            for c in sorted(table)
        )
        print(f'"{escaped}"')


if __name__ == "__main__":
    main()
