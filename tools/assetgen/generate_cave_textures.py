"""Draws the 16x16 textures of the blocks of the caves: the rock, the moss and the plants, the
crystals of three colours and the glowing mushrooms. Those Pixel Perfection CE has are taken from
it, as they are or coloured along a ramp of ours; the others are drawn here.

Usage: python3 tools/assetgen/generate_cave_textures.py PATH
PATH is the folder `assets/minecraft/textures/block` of the pack.
"""

import math
import random
import sys
from pathlib import Path

from PIL import Image

BLOCKS = Path(__file__).resolve().parents[2] / "assets" / "graphics" / "base_textures" / "blocks"
SIZE = 16

# The ramps of the crystals, from their dark base to their bright edges
VIOLET = ["3a1a6e", "5a2fa3", "7d4bd0", "a173ea", "c9a6fb", "f3e6ff"]
AZURE = ["0b3566", "14589a", "1f86c9", "47b4e8", "92dcfa", "e6fbff"]
ROSE = ["6b1440", "9c2260", "cf3f84", "ef72a8", "fdacc9", "ffeaf2"]
TEAL = ["073f45", "0d6a6c", "17988f", "3cc7b4", "8eeeda", "eafffa"]
AMBER = ["6b3405", "9c520a", "d27a14", "f2a637", "ffd27c", "fff3d4"]
DEEP_VIOLET = ["2c1450", "45217c", "6636ad", "8f5cd4", "bd92f0", "f0e2ff"]
GEODE = ["5d5570", "6f6684", "827996", "948ba8", "a69dba", "b8b0ca"]


def colour(code):
    return tuple(bytes.fromhex(code))


def along(ramp, share):
    """The colour a `share` of the way along `ramp`, mixed between its two nearest."""
    at = max(0.0, min(1.0, share)) * (len(ramp) - 1)
    low = min(int(at), len(ramp) - 2)
    a, b = colour(ramp[low]), colour(ramp[low + 1])
    return tuple(round(x + (y - x) * (at - low)) for x, y in zip(a, b))


def luminance(pixel):
    return 0.3 * pixel[0] + 0.59 * pixel[1] + 0.11 * pixel[2]


def recoloured(image, ramp, low=0.0, high=1.0):
    """`image` with each pixel coloured along `ramp` by how bright it is among the others."""
    image = image.convert("RGBA")
    lights = [luminance(p) for p in image.getdata() if p[3] > 0]
    darkest, brightest = min(lights), max(lights)
    out = Image.new("RGBA", image.size)
    out.putdata([
        (0, 0, 0, 0) if p[3] == 0 else
        along(ramp, low + (high - low) * (luminance(p) - darkest) / (brightest - darkest)) + (255,)
        for p in image.getdata()
    ])
    return out


def facets(ramp, seed):
    """The four sides of a prism of crystal beside each other (`Shape::Crystals`), each of its
    own shade, dark at its foot and bright at its tip, with a bright edge and a few streaks."""
    rng = random.Random(seed)
    image = Image.new("RGBA", (SIZE, SIZE))
    for side, shade in enumerate((0.30, 0.10, -0.12, 0.02)):
        streak = rng.randrange(1, 4)
        for column in range(4):
            x = side * 4 + column
            for y in range(SIZE):
                light = 0.42 + shade + 0.34 * (1 - y / 15) ** 1.4
                if column == 0:
                    light += 0.16
                if column == streak and (y + side * 5) % 9 < 5:
                    light += 0.09
                light += rng.uniform(-0.03, 0.03)
                image.putpixel((x, y), along(ramp, light) + (255,))
    return image


def lumecap_cap():
    """The skin of a giant lumecap: deep teal, with pale round spots that shine."""
    rng = random.Random(0x61)
    skin = ["0a3b42", "0e4c52", "125d61", "187071"]
    image = Image.new("RGBA", (SIZE, SIZE))
    for y in range(SIZE):
        for x in range(SIZE):
            image.putpixel((x, y), along(skin, rng.uniform(0.1, 0.9)) + (255,))
    for cx, cy, r in ((3, 3, 2.2), (11, 5, 1.6), (6, 10, 1.3), (13, 12, 2.1), (1, 13, 1.2)):
        for y in range(-4, 5):
            for x in range(-4, 5):
                away = math.hypot(x, y)
                if away <= r + 0.5:
                    tone = 1 - 0.45 * away / (r + 0.5)
                    image.putpixel(((cx + x) % SIZE, (cy + y) % SIZE), along(TEAL, tone) + (255,))
    return image


def lumecap_gills():
    """The underside of the cap: pale gills, the light the mushroom gives."""
    image = Image.new("RGBA", (SIZE, SIZE))
    for y in range(SIZE):
        for x in range(SIZE):
            tone = (0.95, 0.72, 0.86, 0.6)[(x + (y // 6)) % 4]
            image.putpixel((x, y), along(TEAL, tone) + (255,))
    return image


def lumecap_stem():
    ramp = ["7d9a94", "94b0a8", "adc6bc", "c6dad0"]
    rng = random.Random(0x62)
    image = Image.new("RGBA", (SIZE, SIZE))
    columns = [rng.uniform(0.2, 0.9) for _ in range(SIZE)]
    for y in range(SIZE):
        for x in range(SIZE):
            image.putpixel((x, y), along(ramp, columns[x] + rng.uniform(-0.16, 0.16)) + (255,))
    return image


def lumecap():
    """Three small lumecaps, one taller, as a plant."""
    image = Image.new("RGBA", (SIZE, SIZE))
    for x, height, half in ((8, 9, 3), (3, 5, 2), (12, 4, 2)):
        for y in range(height):
            image.putpixel((x, 15 - y), colour("b9d2c7") + (255,))
            if half == 3:
                image.putpixel((x - 1, 15 - y), colour("94b0a8") + (255,))
        top = 15 - height
        for dx in range(-half, half + 1):
            image.putpixel((x + dx, top + 1), along(TEAL, 0.95) + (255,))
            image.putpixel((x + dx, top), along(TEAL, 0.5 - 0.06 * dx) + (255,))
            if abs(dx) < half:
                image.putpixel((x + dx, top - 1), along(TEAL, 0.66 - 0.07 * dx) + (255,))
            if abs(dx) < half - 1:
                image.putpixel((x + dx, top - 2), along(TEAL, 0.82) + (255,))
    return image


def glow_thread():
    """The silk of the glow-worms: two fine dim threads, with a few drops of light on them."""
    image = Image.new("RGBA", (SIZE, SIZE))
    for x, drops in ((3, (4, 12)), (10, (1, 8))):
        for y in range(SIZE):
            near = min(min(abs(y - drop), SIZE - abs(y - drop)) for drop in drops)
            tone = {0: 0.97, 1: 0.45}.get(near, 0.06)
            image.putpixel((x, y), along(AZURE, tone) + (255,))
    return image


def crystal_block(ramp, seed):
    """The face of a block of crystal: tall shards packed side by side, each of its own shade,
    lit along its left edge. It tiles."""
    rng = random.Random(seed)
    shards = [(rng.uniform(0, SIZE), rng.uniform(0, SIZE), rng.uniform(0.3, 0.6)) for _ in range(9)]

    def wrapped(d):
        return (d + SIZE / 2) % SIZE - SIZE / 2

    def nearest(x, y):
        # leaning, and three times as tall as wide
        def distance(shard):
            dy = wrapped(y - shard[1])
            dx = wrapped(x - shard[0] + dy * 0.25)
            return abs(dx) + abs(dy) / 3
        return min(range(len(shards)), key=lambda i: distance(shards[i]))

    image = Image.new("RGBA", (SIZE, SIZE))
    for y in range(SIZE):
        for x in range(SIZE):
            at = nearest(x, y)
            px, py, shade = shards[at]
            light = shade - 0.018 * wrapped(x - px) - 0.012 * wrapped(y - py)
            if nearest((x - 1) % SIZE, y) != at:
                light += 0.2
            elif nearest(x, (y - 1) % SIZE) != at:
                light += 0.1
            elif nearest((x + 1) % SIZE, y) != at:
                light -= 0.1
            image.putpixel((x, y), along(ramp, light) + (255,))
    return image


def main():
    pack = Path(sys.argv[1])

    def of(name):
        return Image.open(pack / f"{name}.png").convert("RGBA")

    cluster = of("amethyst_cluster")
    textures = {
        "Moss": of("moss_block"),
        "CaveVine": of("cave_vines_plant"),
        "LanternVine": of("cave_vines_plant_lit"),
        "RootFringe": of("hanging_roots"),
        # it grows on the ground in the pack: here it hangs
        "CaveBlossom": of("spore_blossom").transpose(Image.Transpose.FLIP_TOP_BOTTOM),
        "GlowSprouts": of("nether_sprouts"),
        "BlossomBush": of("flowering_azalea_leaves"),
        "Magma": of("magma"),
        "Geodestone": recoloured(of("calcite"), GEODE),
        "Glowcrystal": crystal_block(VIOLET, 11),
        "AzureCrystal": crystal_block(AZURE, 12),
        "RoseCrystal": crystal_block(ROSE, 13),
        "CrystalCluster": recoloured(cluster, VIOLET, 0.15, 1.0),
        "AzureCluster": recoloured(cluster, AZURE, 0.15, 1.0),
        "RoseCluster": recoloured(cluster, ROSE, 0.15, 1.0),
        "CrystalFacets": facets(VIOLET, 1),
        "AzureFacets": facets(AZURE, 2),
        "RoseFacets": facets(ROSE, 3),
        "AbyssFacetsTeal": facets(TEAL, 4),
        "AbyssFacetsAmber": facets(AMBER, 5),
        "AbyssFacetsViolet": facets(DEEP_VIOLET, 6),
        "Lumecap": lumecap(),
        "LumecapCap": lumecap_cap(),
        "LumecapGills": lumecap_gills(),
        "LumecapStem": lumecap_stem(),
        "GlowThread": glow_thread(),
    }
    for name, image in textures.items():
        image.save(BLOCKS / f"{name}.png", optimize=True)


main()
