#!/usr/bin/env python3
"""Draws the files dumped by `crates/server/examples/worldgen_dump.rs`, to judge the world generation.

    worldgen_preview.py map   <dump> <out.png>   top view: shaded relief coloured by top block
    worldgen_preview.py biome <dump> <out.png>   top view coloured by biome
    worldgen_preview.py height <dump> <out.png>  top view coloured by height, sea in blue
    worldgen_preview.py view  <dump> <out.png>   oblique view of the map, from the south
    worldgen_preview.py climate <dump> <out.png> the five climate parameters, then the biomes
    worldgen_preview.py atlas <dump> <out.png>   the biomes of a climate dump alone, two pixels
                                                 a point, and the share of each, largest first
    worldgen_preview.py slice <dump> <out.png>   vertical slice, one pixel per block
    worldgen_preview.py layer <dump> <out.png>   horizontal layer, one pixel per block
    worldgen_preview.py depth <dump> <out.png>   the height of a `shapes` dump: the land shaded
                                                 by height, the sea by its depth, a contour
                                                 every 20 blocks; prints the depths of the sea

`map` and `biome` also print the height statistics and the share of each biome, `climate`
the share of each biome. The biomes, their names and colours are read from `<dump>.biomes`, the
names of the blocks from `<dump>.blocks`.
Needs Pillow and NumPy.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

TEXTURES = Path(__file__).resolve().parents[2] / "assets/graphics/base_textures/blocks"

# The colours of the blocks whose texture does not tell them: tinted by the biome, seen from their
# side, or told apart better this way. The others have the mean colour of their texture.
COLOURS = {
    "Dirt": (134, 96, 67),
    "Debug": (255, 0, 255),
    "Grass": (95, 159, 53),
    "Stone": (125, 125, 125),
    "OakLog": (102, 81, 50),
    "OakPlanks": (162, 130, 78),
    "OakLeaves": (48, 105, 30),
    "Sand": (219, 207, 163),
    "Cactus": (88, 140, 45),
    "Ice": (160, 190, 245),
    "Glass": (200, 230, 240),
    "Bedrock": (40, 40, 40),
    "Dandelion": (95, 159, 53),
    "Poppy": (95, 159, 53),
    "TallGrass": (95, 159, 53),
    "Cobblestone": (110, 110, 110),
    "Snow": (245, 250, 252),
    "SpruceLeaves": (40, 80, 50),
    "SpruceLog": (70, 50, 30),
    "Water": (52, 92, 196),
    "CraftingTable": (150, 100, 60),
    "SprucePlanks": (110, 80, 50),
    "Furnace": (90, 90, 90),
    "Chest": (160, 110, 40),
    "CoalOre": (20, 20, 20),
    "IronOre": (216, 160, 120),
    "GoldOre": (250, 210, 40),
    "Gravel": (176, 146, 120),
    "Torch": (255, 214, 102),
    "JungleLog": (89, 56, 41),
    "JunglePlanks": (121, 81, 57),
    "JungleLeaves": (32, 109, 23),
    "Fern": (95, 159, 53),
    "Vine": (88, 168, 48),
    "Cocoa": (131, 46, 37),
    "LitFurnace": (90, 90, 90),
    "DiamondOre": (90, 230, 230),
    "IronBlock": (220, 220, 220),
    "GoldBlock": (255, 230, 90),
    "DiamondBlock": (100, 235, 225),
    "WillowLeaves": (86, 122, 58),
    "AcaciaLeaves": (112, 140, 52),
}
AIR = 0xFFFF
WATER = 19
ICE = 9
SEA_LEVEL = 62

CLIMATE = ["temperature", "humidity", "continentalness", "erosion", "weirdness"]


def read_biomes(path):
    """The (name, colour) of each biome of the dump `path`, by id, from `<path>.biomes`."""
    biomes = []
    with open(path + ".biomes", encoding="utf-8") as lines:
        for line in lines:
            _key, name, colour = line.rstrip("\n").split("\t")
            biomes.append((name, tuple(int(c) for c in colour.split(","))))
    return biomes


def palette(table):
    return np.array([colour for _, colour in table], np.float32)


def read_blocks(path):
    """The name of each block of the dump `path`, by number, from `<path>.blocks`."""
    return Path(path + ".blocks").read_text(encoding="utf-8").split()


def block_colour(name):
    """The colour of the block `name`, magenta when nothing tells it."""
    if name in COLOURS:
        return COLOURS[name]
    for face in ("", "Top", "Side", "Front"):
        texture = TEXTURES / f"{name}{face}.png"
        if texture.is_file():
            pixels = np.asarray(Image.open(texture).convert("RGBA"), np.float32).reshape(-1, 4)
            seen = pixels[pixels[:, 3] > 0]
            if len(seen):
                return tuple(seen[:, :3].mean(axis=0))
    return COLOURS["Debug"]


def block_palette(names, cells, air):
    """The colour of each number of the blocks of `cells`, `air` for the air."""
    colours = np.zeros((AIR + 1, 3), np.float32)
    for i in np.unique(cells):
        colours[i] = air if i == AIR else block_colour(names[i])
    return colours


def read(path):
    raw = np.fromfile(path, np.uint8)
    width, height = raw[:8].view("<u4")
    return int(width), int(height), raw[8:]


def read_map(path):
    width, height, data = read(path)
    record = np.dtype([("top", "<i2"), ("block", "<u2"), ("floor", "<i2"), ("biome", "<u2")])
    columns = data.view(record).reshape(height, width)
    return columns["top"].astype(np.float32), columns["block"], columns["floor"].astype(np.float32), columns["biome"]


def relief(heights):
    """Light from the north-west: slopes facing it are brighter."""
    dz, dx = np.gradient(heights)
    shade = 1.0 + 0.12 * (-dx - dz)
    return np.clip(shade, 0.45, 1.35)


# Height bands of the `height` view: (from height, colour)
HEIGHT_BANDS = [
    (0, (60, 110, 60)), (70, (110, 150, 70)), (84, (170, 170, 90)), (100, (160, 120, 80)),
    (120, (130, 110, 110)), (140, (235, 235, 240)),
]


def height_map(block, floor):
    colours = np.zeros(floor.shape + (3,), np.float32)
    for start, colour in HEIGHT_BANDS:
        colours[floor >= start] = colour
    colours[block == WATER] = (52, 92, 196)
    colours *= relief(floor)[..., None]
    return np.clip(colours, 0, 255).astype(np.uint8)


def coloured_map(top, block, floor, names):
    colours = block_palette(names, block, (0, 0, 0))[block]
    water = block == WATER
    depth = np.clip((top - floor) / 12.0, 0, 1)[..., None]
    colours = np.where(water[..., None], colours * (1.15 - 0.55 * depth), colours)
    colours *= relief(np.where(water, top, floor))[..., None]
    # brighter with altitude, so that the plains and the peaks read apart
    colours *= (0.85 + 0.3 * np.clip((floor - 40) / 120, 0, 1))[..., None]
    return np.clip(colours, 0, 255).astype(np.uint8)


def read_climate(path):
    width, height, data = read(path)
    record = np.dtype([(name, "i1") for name in CLIMATE] + [("biome", "<u2")])
    samples = data.view(record).reshape(height, width)
    parameters = [samples[name].astype(np.float32) / 127.0 for name in CLIMATE]
    return parameters, samples["biome"]


def diverging(values):
    """-1 in blue, 0 in white, 1 in red."""
    t = values[..., None]
    blue, white, red = np.array((40, 80, 200)), np.array((245, 245, 245)), np.array((200, 50, 40))
    colours = np.where(t < 0, white + (blue - white) * -t, white + (red - white) * t)
    return colours.clip(0, 255).astype(np.uint8)


def climate_mosaic(parameters, biome, biomes):
    """The parameters and the biomes side by side, three by two, a gap between them."""
    panels = [diverging(p) for p in parameters]
    panels.append(palette(biomes)[biome].astype(np.uint8))
    height, width = biome.shape
    gap = 4
    image = np.full((2 * height + gap, 3 * width + 2 * gap, 3), 30, np.uint8)
    for i, panel in enumerate(panels):
        y, x = (i // 3) * (height + gap), (i % 3) * (width + gap)
        image[y:y + height, x:x + width] = panel
    return image


def biome_shares(biome, biomes):
    return ", ".join(f"{name} {100 * (biome == i).mean():.1f}%"
                     for i, (name, _) in enumerate(biomes) if (biome == i).any())


def stats(top, block, floor, biome, biomes):
    land = (block != WATER) & (block != ICE)
    print(f"floor height: min {floor.min():.0f}, p10 {np.percentile(floor, 10):.0f}, "
          f"median {np.median(floor):.0f}, p90 {np.percentile(floor, 90):.0f}, "
          f"p99 {np.percentile(floor, 99):.0f}, max {floor.max():.0f}")
    print(f"water {100 * (~land).mean():.1f}% (frozen {100 * (block == ICE).mean():.1f}%), snow {100 * (block == 16).mean():.1f}%, "
          f"bare stone {100 * (block == 3).mean():.1f}%")
    steps = np.abs(np.diff(floor, axis=1))
    print(f"steps between neighbours: >2 {100 * (steps > 2).mean():.2f}%, "
          f">4 {100 * (steps > 4).mean():.2f}%, max {steps.max():.0f}")
    print(f"biomes: {biome_shares(biome, biomes)}")
    # the width of the biome a column stands in, along x, averaged over the columns: thin
    # bands between two biomes weigh as little as the area they cover
    runs = []
    for row in biome:
        edges = np.flatnonzero(np.diff(row.astype(np.int16))) + 1
        runs.extend(np.diff(np.concatenate(([0], edges, [row.size]))))
    runs = np.array(runs, np.float64)
    print(f"biome width seen from a column, along x: {(runs ** 2).sum() / runs.sum():.0f} blocks")


def read_shapes(path):
    width, height, data = read(path)
    record = np.dtype([("height", "<i2"), ("biome", "<u2")])
    shapes = data.view(record).reshape(height, width)
    return shapes["height"].astype(np.float32), shapes["biome"]


# Depth bands of the `depth` view: (from depth, colour), the shallows turquoise, the deep navy
DEPTH_BANDS = [
    (0, (120, 210, 215)), (8, (70, 170, 200)), (20, (40, 120, 190)), (40, (30, 80, 160)),
    (70, (20, 45, 115)), (90, (35, 20, 80)),
]


def depth_map(heights):
    sea = heights < SEA_LEVEL
    depth = SEA_LEVEL - heights
    colours = np.zeros(heights.shape + (3,), np.float32)
    for start, colour in HEIGHT_BANDS:
        colours[heights >= start] = colour
    for start, colour in DEPTH_BANDS:
        colours[sea & (depth >= start)] = colour
    colours *= relief(heights)[..., None]
    # a contour every 20 blocks of height
    band = np.floor(heights / 20.0)
    contour = np.zeros(heights.shape, bool)
    contour[:, 1:] |= band[:, 1:] != band[:, :-1]
    contour[1:, :] |= band[1:, :] != band[:-1, :]
    colours[contour] *= 0.7
    return np.clip(colours, 0, 255).astype(np.uint8)


def depth_stats(heights):
    sea = heights < SEA_LEVEL
    depth = (SEA_LEVEL - heights)[sea]
    print(f"sea {100 * sea.mean():.1f}% of the columns; floor y: min {heights[sea].min():.0f}, "
          f"p10 {np.percentile(heights[sea], 10):.0f}, median {np.median(heights[sea]):.0f}, "
          f"p90 {np.percentile(heights[sea], 90):.0f}")
    bands = [0, 10, 20, 30, 50, 70, 90, 110, 1000]
    shares = ", ".join(f"{a}-{b}: {100 * ((depth >= a) & (depth < b)).mean():.1f}%"
                       for a, b in zip(bands, bands[1:]) if ((depth >= a) & (depth < b)).any())
    print(f"depth of the sea's columns: {shares}")


def oblique(top, block, floor, names, scale=1.0):
    """The map seen from the south, 30 degrees up: one column of pixels per x, painted from
    the nearest row of the map to the farthest."""
    colours = coloured_map(top, block, floor, names).astype(np.float32)
    height, width = top.shape
    lift = 1.2 * scale
    depth = 0.5
    image_height = int(height * depth + 200 * lift) + 10
    image = np.zeros((image_height, width, 3), np.uint8)
    image[:] = (180, 205, 230)
    ybuffer = np.full(width, image_height, np.int32)
    base = image_height - 5
    for z in range(height - 1, -1, -1):
        screen = (base - (height - 1 - z) * depth - top[z] * lift).astype(np.int32)
        screen = np.clip(screen, 0, image_height)
        for x in np.nonzero(screen < ybuffer)[0]:
            image[screen[x]:ybuffer[x], x] = colours[z, x]
            ybuffer[x] = screen[x]
    return image


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    mode, path, out = sys.argv[1:]
    if mode in ("map", "biome", "view", "height"):
        top, block, floor, biome = read_map(path)
        biomes = read_biomes(path)
        if mode == "map":
            image = coloured_map(top, block, floor, read_blocks(path))
        elif mode == "height":
            image = height_map(block, floor)
        elif mode == "biome":
            image = (palette(biomes)[biome] * relief(floor)[..., None]).clip(0, 255).astype(np.uint8)
        else:
            image = oblique(top, block, floor, read_blocks(path))
        if mode != "view":
            stats(top, block, floor, biome, biomes)
    elif mode == "atlas":
        _parameters, biome = read_climate(path)
        biomes = read_biomes(path)
        image = palette(biomes)[biome].astype(np.uint8).repeat(2, axis=0).repeat(2, axis=1)
        shares = sorted(((100 * (biome == i).mean(), name) for i, (name, _) in enumerate(biomes)),
                        reverse=True)
        print(f"{sum(share > 0 for share, _ in shares)} of {len(biomes)} biomes on the map")
        for share, name in shares:
            if share > 0:
                print(f"  {share:5.1f}%  {name}")
    elif mode == "climate":
        parameters, biome = read_climate(path)
        biomes = read_biomes(path)
        image = climate_mosaic(parameters, biome, biomes)
        print("panels: " + ", ".join(CLIMATE) + ", biomes")
        print(f"biomes: {biome_shares(biome, biomes)}")
    elif mode == "depth":
        heights, _biome = read_shapes(path)
        image = depth_map(heights)
        depth_stats(heights)
    elif mode in ("slice", "layer"):
        width, height, data = read(path)
        cells = data.view("<u2").reshape(height, width)
        names = read_blocks(path)
        colours = block_palette(names, cells, (15, 15, 22) if mode == "slice" else (70, 110, 170))
        image = colours[cells].astype(np.uint8)
        found = {names[i]: int((cells == i).sum()) for i in (24, 25, 26)}
        print(f"air {100 * (cells == AIR).mean():.1f}%, ores {found}")
    else:
        sys.exit(__doc__)
    Image.fromarray(image).save(out)


if __name__ == "__main__":
    main()
