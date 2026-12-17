#!/usr/bin/env python3
"""Draws the social preview of the repository, `docs/screenshots/social-preview.png`: the picture
GitHub shows for a link to it (Settings > Social preview, uploaded by hand), 1280x640 as GitHub
asks, under 1 MB.

A shot of the game in the back (`docs/screenshots/terrain.webp`), dimmed so that what is on it
reads at a small size; on it, the brazier block of the icon (`generate_app_icon.py`, its SVG) beside
the title of the menu (`generate_title.py`, scaled by a whole number, to the nearest pixel), and one
line under them in the font of the game.

    python3 tools/assetgen/generate_social_preview.py   # needs rsvg-convert and ImageMagick
"""

import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs/screenshots/social-preview.png"
SHOT = ROOT / "docs/screenshots/terrain.webp"
ICON = ROOT / "assets/icons/hicolor/scalable/apps/rustcraft.svg"
TITLE = ROOT / "assets/graphics/title.png"
FONT = ROOT / "assets/fonts/rustcraft-regular.otf"
LINE = "free and open-source voxel sandbox game"

W, H = 1280, 640
ICON_SIZE = 200
TITLE_SCALE = 4  # the title is pixel art: a whole number of pixels a pixel
GAP = 36
CREAM = "#f6eee0"  # the daylight of the title
SHADE = "#140c08"  # the dark brown of the title's outline


def magick(*args):
    subprocess.run(["magick", *map(str, args)], check=True)


def main():
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        icon = tmp / "icon.png"
        subprocess.run(["rsvg-convert", "-w", str(ICON_SIZE), "-h", str(ICON_SIZE), "-o", icon, ICON],
                       check=True)
        title = tmp / "title.png"
        magick(TITLE, "-filter", "point", "-resize", f"{TITLE_SCALE * 100}%", title)
        # the icon and the title side by side, centred on each other
        mark = tmp / "mark.png"
        magick("-background", "none", icon, "(", "-size", f"{GAP}x1", "xc:none", ")", title,
               "-gravity", "center", "+append", mark)

        magick(
            SHOT, "-resize", f"{W}x{H}^", "-gravity", "center", "-extent", f"{W}x{H}",
            # dimmed all over, and more at the edges
            "(", "-size", f"{W}x{H}", f"xc:{SHADE}", "-alpha", "set", "-channel", "A",
            "-evaluate", "set", "40%", "+channel", ")", "-compose", "over", "-composite",
            "(", "-size", f"{W}x{H}", "radial-gradient:none-" + SHADE, ")", "-compose", "over",
            "-composite",
            mark, "-gravity", "center", "-geometry", "+0-50", "-compose", "over", "-composite",
            "-font", FONT, "-pointsize", "44", "-fill", SHADE, "-gravity", "center",
            "-annotate", "+3+113", LINE,
            "-fill", CREAM, "-annotate", "+0+110", LINE,
            "-strip", "-define", "png:compression-level=9", "PNG24:" + str(OUT),
        )
    print(f"{OUT}: {W}x{H}, {OUT.stat().st_size // 1024} KiB")


if __name__ == "__main__":
    main()
