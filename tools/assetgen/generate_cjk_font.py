"""Writes rustcraft cjk, the font of the Chinese, Japanese and Korean texts: the glyphs of Fusion
Pixel Font (12 px, proportional, by TakWolf, SIL Open Font License 1.1) for the characters the
texts of rustcraft use, and no others.

The full font is some 38 000 glyphs and a megabyte; the game, the launcher and the sites need only
the characters of their texts. So this reads them (the game's lang files and Codex guides, the
launcher's lang files, the sites' dictionaries, the names and summaries of the packs), keeps the
characters of the Han, kana, Hangul and CJK punctuation blocks found there, adds ASCII and the
common CJK punctuation, and cuts the font down to them. Run it again after a translation adds
characters (`just assetgen run cjk_font`); with no CJK text yet, it writes a small font that
holds the punctuation and ASCII only.

The source is never committed: the release archive is fetched from GitHub once, checked against
its pinned sha256, and kept in ~/.cache/rustcraft/assetgen/ (or $RUSTCRAFT_ASSETGEN_CACHE). A
new release of the font is a new URL and sha256 here.

The scale: Fusion Pixel draws a pixel as 100 units, as rustcraft regular and rustcraft accents
do, on an em of 12 pixels. Its em is made 1000 units here, the em of our fonts, without touching
the outlines: a pixel of a CJK glyph is then a pixel of the Latin letters beside it, on the same
grid, sharp at every whole scale. A CJK glyph is 11 pixels high against 7 for a capital, as CJK
glyphs fill the em where Latin letters do not; its pixels are never resampled to 0.83 of ours.

Of the regional forms of the Han characters, this takes the Simplified Chinese one (one font
serves the four languages, the text engine falls back by script and not by language): `VARIANT`.

Needs fontTools and brotli (the project's Python).
"""

import hashlib
import io
import os
import sys
import tempfile
import urllib.request
import zipfile
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[2]
RELEASE = "2026.11.10"
ARCHIVE = f"fusion-pixel-font-12px-proportional-ttf.woff2-v{RELEASE}.zip"
URL = f"https://github.com/TakWolf/fusion-pixel-font/releases/download/{RELEASE}/{ARCHIVE}"
SHA256 = "5dec211c35db7d5aecfe7c482c672313fa122df98510261fea1894c82088d0b3"
VARIANT = "zh_hans"
MEMBER = f"fusion-pixel-12px-proportional-{VARIANT}.ttf.woff2"
LICENCES = ["OFL.txt", "LICENSES/ark-pixel/OFL.txt", "LICENSES/cubic-11/OFL.txt", "LICENSES/galmuri/LICENSE.txt"]

FAMILY = "rustcraft cjk"
OUTPUTS = [ROOT / "assets/fonts/rustcraft-cjk.ttf", ROOT / "apps/launcher/assets/fonts/rustcraft-cjk.ttf"]
WEB = ROOT / "apps/web/ui/assets/fonts/rustcraft-cjk.woff2"
# Their licences, beside each copy of the font
LICENCE_OUTPUTS = [path.with_name("rustcraft-cjk-OFL.txt") for path in [*OUTPUTS, WEB]]

# The texts whose characters the font keeps, from the root
TEXTS = [
    "assets/lang/*.ron",
    "assets/codex/guides/*.md",
    "apps/launcher/lang/*.ron",
    "apps/web/ui/i18n/*.json",
    "games/*/pack.toml",
]

# The blocks of CJK characters: Hangul Jamo, the CJK radicals to the Hangul syllables, the
# compatibility ideographs, the vertical and small forms, the halfwidth and fullwidth forms, and
# the ideographs beyond the first plane.
CJK = [
    (0x1100, 0x11FF),
    (0x2E80, 0x2FDF),
    (0x2FF0, 0x9FFF),
    (0xA960, 0xA97F),
    (0xAC00, 0xD7FF),
    (0xF900, 0xFAFF),
    (0xFE10, 0xFE1F),
    (0xFE30, 0xFE6F),
    (0xFF00, 0xFFEF),
    (0x20000, 0x3FFFF),
]

# Kept whatever the texts say: the punctuation a translator writes first, the ideographic space,
# and the long sound mark of Japanese.
COMMON = "　、。〃々〆〇〈〉《》「」『』【】〔〕〖〗〘〙〜・ー！＂＃％＆＇（）＊＋，－．／：；＜＝＞？＠［＼］＾＿｀｛｜｝～￥"
ASCII = "".join(chr(c) for c in range(0x20, 0x7F))


def cache_dir() -> Path:
    folder = os.environ.get("RUSTCRAFT_ASSETGEN_CACHE")
    return Path(folder) if folder else Path.home() / ".cache/rustcraft/assetgen"


def archive() -> bytes:
    """The release archive, from the cache, or fetched from GitHub and checked first."""
    path = cache_dir() / ARCHIVE
    if path.exists():
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() == SHA256:
            return data
        print(f"{path}: not the pinned archive, fetched again", file=sys.stderr)
    print(f"fetching {URL}", file=sys.stderr)
    with urllib.request.urlopen(URL, timeout=120) as response:
        data = response.read()
    digest = hashlib.sha256(data).hexdigest()
    if digest != SHA256:
        sys.exit(f"{URL}: sha256 {digest}, expected {SHA256}")
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as out:
        out.write(data)
    Path(out.name).replace(path)
    return data


def is_cjk(c: str) -> bool:
    code = ord(c)
    return any(start <= code <= end for start, end in CJK)


def wanted() -> set[str]:
    chars = set(COMMON) | set(ASCII)
    for pattern in TEXTS:
        for path in sorted(ROOT.glob(pattern)):
            chars.update(c for c in path.read_text(encoding="utf-8") if is_cjk(c))
    return chars


def main():
    with zipfile.ZipFile(io.BytesIO(archive())) as zipped:
        font = TTFont(io.BytesIO(zipped.read(MEMBER)))
        licences = [zipped.read(name).decode("utf-8") for name in LICENCES]
    font.flavor = None

    chars = wanted()
    cmap = font.getBestCmap()
    kept = sorted(ord(c) for c in chars if ord(c) in cmap)
    lacking = sorted(c for c in chars if ord(c) not in cmap and is_cjk(c))
    if lacking:
        print(f"Fusion Pixel draws none of {''.join(lacking)}", file=sys.stderr)

    options = subset.Options()
    options.name_IDs = []
    options.notdef_outline = True
    options.layout_features = ["*"]
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=kept)
    subsetter.subset(font)

    # The em of our fonts, the outlines as they are: a pixel stays 100 units (see above)
    font["head"].unitsPerEm = 1000
    hhea, os2 = font["hhea"], font["OS/2"]
    hhea.ascent, hhea.descent, hhea.lineGap = 1000, -200, 0
    os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap = 1000, -200, 0
    os2.usWinAscent, os2.usWinDescent = 1000, 200

    names = font["name"]
    names.names = []
    notice = "Derived from Fusion Pixel Font by TakWolf, under the SIL Open Font License 1.1"
    for name_id, text in [(0, notice), (1, FAMILY), (2, "Regular"), (3, f"{FAMILY} {RELEASE}"), (4, FAMILY), (5, f"Version {RELEASE}"), (6, "rustcraft-cjk"), (13, "SIL Open Font License 1.1"), (14, "https://openfontlicense.org")]:
        names.setName(text, name_id, 3, 1, 0x409)

    for path in OUTPUTS:
        path.parent.mkdir(parents=True, exist_ok=True)
        font.save(path)
    font.flavor = "woff2"
    WEB.parent.mkdir(parents=True, exist_ok=True)
    font.save(WEB)

    licence = (
        "rustcraft cjk (rustcraft-cjk.ttf, rustcraft-cjk.woff2) is the part of Fusion Pixel Font\n"
        f"(12 px, proportional, {VARIANT}, release {RELEASE}) that the texts of rustcraft use, cut down by\n"
        "tools/assetgen/generate_cjk_font.py. It stays under the SIL Open Font License 1.1, as the\n"
        "fonts it is made of, whose licences follow.\n\n"
        + "\n\n".join(text.strip() + "\n" for text in licences)
    )
    for path in LICENCE_OUTPUTS:
        path.write_text(licence, encoding="utf-8")
    cjk = sum(1 for c in kept if is_cjk(chr(c)))
    print(f"{FAMILY}: {len(kept)} characters, {cjk} of them CJK; {', '.join(str(p.relative_to(ROOT)) for p in [*OUTPUTS, WEB])}")


if __name__ == "__main__":
    main()
