"""Builds the voxel models of the ship modules (`docs/rfcs/ship-modules.md`): the big engines, the
tanks, the capsule and the rest of what a ship is made of, each spanning several blocks, at a
sixteenth of a block. White thermal panels, graphite structure, burnt orange, copper pipes, and
the cyan of electricity wherever the current goes. Deterministic.

A model's frame is `ship_modules.voxel`'s: `y` out of the block the module is put against. Its
nodes are read by name by `client/src/vehicles/modules.rs`: `hull` stands still, `bell` follows
the gimbal, `heat` glows with the fire, `live` with the power, `fold*` unfold, `glass` is glass.

Usage (from the repository root): just assetgen run ship_modules
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))

from ship_modules.voxel import Mat, Part, write_glb  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / "assets" / "models" / "ship"
TEXTURES = OUT.parents[1] / "graphics" / "base_textures"

WHITE = Mat("e9e8e2", 0.045, rough=0.62)
PALE = Mat("c9cac8", 0.05, rough=0.66)
GREY = Mat("8b8f96", 0.07, rough=0.6, metal=0.25)
DARK = Mat("3a3e46", 0.09, rough=0.62, metal=0.25, wear=0.22)
INK = Mat("22252b", 0.1, rough=0.75, wear=0.16)
STEEL = Mat("a4a9b0", 0.08, rough=0.38, metal=0.45, wear=0.25)
NICKEL = Mat("6f6a66", 0.1, rough=0.42, metal=0.45, wear=0.22)
ORANGE = Mat("e2621a", 0.06, rough=0.6, wear=0.2)
AMBER = Mat("f2a02c", 0.06, rough=0.6)
COPPER = Mat("c4713a", 0.1, rough=0.4, metal=0.45, wear=0.3)
BRASS = Mat("cda04a", 0.1, rough=0.4, metal=0.45, wear=0.3)
FOIL = Mat("d99a2b", 0.34, rough=0.3, metal=0.4, wear=0.3)
CERAMIC = Mat("4b4440", 0.14, rough=0.9, wear=0.1)
SOLAR = Mat("182a5e", 0.16, rough=0.25, metal=0.2, wear=0.0)
GRID = Mat("b9c4d8", 0.04, rough=0.4, wear=0.0)
GLASS = Mat("16303c", 0.06, rough=0.08, wear=0.1)
CLOTH = Mat("6b2e1a", 0.12, rough=0.95)
CYAN = Mat("5fe4ff", glow=1.0, wear=0)
WARM = Mat("ffc98a", glow=0.9, wear=0)
RED = Mat("ff3b2a", glow=1.0, wear=0)
GREEN = Mat("6dff9a", glow=0.9, wear=0)
# the lining of a bell, from its white throat to its red lip
HEATS = [
    Mat(c, noise=0.2, glow=g, wear=0)
    for c, g in (("ffe9c0", 1), ("ffc172", 0.95), ("ff9340", 0.8), ("f0621c", 0.6), ("c43c10", 0.42), ("8a260c", 0.28))
]
BELL = Mat("57504c", 0.07, rough=0.45, metal=0.35, wear=0.1)
RIB = Mat("6e6661", 0.05, rough=0.4, metal=0.4, wear=0.14)
BURNT = Mat("3c3430", 0.08, rough=0.7, metal=0.2, wear=0.08)

FONT = {
    "R": ("110", "101", "110", "101", "101"),
    "C": ("011", "100", "100", "100", "011"),
    "0": ("111", "101", "101", "101", "111"),
    "1": ("010", "110", "010", "010", "111"),
    "2": ("111", "001", "111", "100", "111"),
    "3": ("111", "001", "011", "001", "111"),
    "7": ("111", "001", "010", "010", "010"),
    "-": ("000", "000", "111", "000", "000"),
}


def lettering(part, text, centre, top, size, mat, depth):
    """`text` painted on the side that faces +z, its letters' tops toward +y."""
    wide = len(text) * 4 - 1
    for k, char in enumerate(text):
        for row, bits in enumerate(FONT[char]):
            for col, bit in enumerate(bits):
                if bit == "1":
                    x0 = centre + (k * 4 + col - wide / 2) * size
                    y1 = top - row * size
                    part.paint(part.box(x0, x0 + size, y1 - size, y1, depth, 999), mat)


def flange(part, y0, y1, r, bolts):
    """A dark ring of bolts where two modules meet."""
    part.put(part.ring(y0, y1, r - 5, r), DARK)
    mid = (y0 + y1) / 2
    part.put(part.ring(mid - 1, mid + 1, r - 1, r + 1) & part.sector(bolts, 2.2), STEEL)


def engine(cells, long, throat, exit_r, chamber, pumps, ribs, panels, name):
    """A rocket engine: its mount, its turbopumps driven by electric motors, its chamber and its
    bell. `throat` = (y, r), `chamber` = (y0, y1, r), `pumps` = (how many, how far out, r)."""
    side, length = cells * 16, long * 16
    h = Part((side, length, side))
    half = side / 2
    ty, tr = throat
    c0, c1, cr = chamber
    # the mount: a plate, its ring of hazard stripes, its bolts
    h.put(h.ring(0, 4, 0, half - 2), DARK)
    h.put(h.ring(4, 6, half * 0.5, half - 3), INK)
    h.paint(h.ring(0, 4, half - 5, half) & h.angular(cells * 4, 0.5), AMBER)
    h.put(h.ring(4, 7, half - 9, half - 6) & h.sector(cells * 3, 2.2), STEEL)
    # the thrust frame: rods from the plate to the head of the chamber
    n = 8 if cells > 3 else 6
    for k in range(n):
        a = 2 * np.pi * (k + 0.5) / n
        foot = ((half - 7) * np.cos(a), 4, (half - 7) * np.sin(a))
        head = ((cr + 1) * np.cos(a), c0 + 3, (cr + 1) * np.sin(a))
        h.put(h.tube(foot, head, half * 0.045 + 0.4), GREY)
        h.put(h.ball(foot, half * 0.07 + 0.8), DARK)
    # the head and the chamber, wound in copper
    h.put(h.ball((0, c0, 0), cr + 1.5, 0.8), STEEL)
    h.put(h.ring(c0, c1, 0, cr), NICKEL)
    for y in np.arange(c0 + 2, c1, 3.0):
        h.put(h.ring(y, y + 1.2, cr - 1, cr + 1), COPPER)
    h.put(h.ring(c0 - 2, c0 + 1, 0, cr + 3), DARK)
    h.put(h.ring(c0 - 1, c0 + 1, cr + 2, cr + 4) & h.sector(12, 2), BRASS)
    count, far, pr = pumps
    for k in range(count):
        a = 2 * np.pi * k / count + np.pi / 4 * (count == 4)
        cx, cz = far * np.cos(a), far * np.sin(a)
        d = np.hypot(h.x - cx, h.z - cz)
        top, end = 8, c1 - pr * 0.3
        # the electric motor on top: a coil between two caps, with its cyan light
        mid = top + (end - top) * 0.52
        h.put((d < pr) & (h.y > top) & (h.y < mid), DARK)
        h.put((d < pr + 1) & (h.y > top + 3) & (h.y < mid - 3) & ((h.y // 1.0) % 2 == 0), COPPER)
        h.put((d < pr + 1) & (h.y > top) & (h.y < top + 2), STEEL)
        h.put((d < pr + 1.4) & (h.y > mid - 3) & (h.y < mid), STEEL)
        # the pump and its scroll
        h.put((d < pr * 0.8) & (h.y > mid) & (h.y < end), STEEL)
        scroll = np.hypot(d - pr * 0.85, h.y - (mid + (end - mid) * 0.45)) < pr * 0.48
        h.put(scroll, BRASS if k % 2 else COPPER)
        h.put(h.ball((cx, end, cz), pr * 0.8), NICKEL)
        # its pipes: to the head of the chamber, and down to the bell
        ux, uz = np.cos(a), np.sin(a)
        pipe = pr * 0.3 + 0.4
        yy = mid + (end - mid) * 0.45
        bend = a + 0.62
        h.put(
            h.path(
                [
                    (cx * 1.0, yy, cz * 1.0),
                    (far * np.cos(bend), yy + 2, far * np.sin(bend)),
                    (far * 0.86 * np.cos(bend), c0 - 1, far * 0.86 * np.sin(bend)),
                    (cr * np.cos(bend), c0 + 1, cr * np.sin(bend)),
                ],
                pipe,
            ),
            COPPER,
        )
        out = tr + (exit_r - tr) * 0.42
        h.put(
            h.path(
                [
                    (cx, end, cz),
                    (far * 1.02 * np.cos(a - 0.4), end + pr, far * 1.02 * np.sin(a - 0.4)),
                    (out * np.cos(a - 0.4), ty + (length - ty) * 0.15, out * np.sin(a - 0.4)),
                ],
                pipe * 0.85,
            ),
            STEEL,
        )
        # the cables from the plate to the motor
        for s in (-0.22, 0.22):
            h.put(
                h.path(
                    [
                        ((half - 8) * np.cos(a + s), 4, (half - 8) * np.sin(a + s)),
                        ((far + pr) * np.cos(a + s * 0.6), top + 5, (far + pr) * np.sin(a + s * 0.6)),
                        (cx + ux * pr, top + 6, cz + uz * pr),
                    ],
                    1.1 if cells > 3 else 0.8,
                ),
                INK,
            )
    # what glows with the power: a ring on each motor, and the box of the controls
    live = Part((side, length, side))
    for k in range(count):
        a = 2 * np.pi * k / count + np.pi / 4 * (count == 4)
        d = np.hypot(live.x - far * np.cos(a), live.z - far * np.sin(a))
        mid = 8 + (c1 - pr * 0.3 - 8) * 0.52
        live.put((d < pr + 1.6) & (d > pr - 1) & (live.y > mid - 5) & (live.y < mid - 4), CYAN)
        live.put((d < pr + 1.6) & (d > pr - 1) & (live.y > 10) & (live.y < 11), CYAN)
    h.v[live.v > 0] = 0
    # the panels of the cowl, open on the machinery
    skirt = c0 + (c1 - c0) * 0.35
    shell = h.ring(5, skirt, half - 3, half - 1) & h.angular(panels, 0.56, np.pi / panels)
    h.put(shell, WHITE)
    h.paint(h.ring(skirt - 5, skirt - 2, half - 4, half) & (h.v == WHITE.id), ORANGE)
    h.paint(shell & (np.abs(h.y - 11) < 0.6), PALE)
    h.put(h.ring(skirt, skirt + 2, half - 4, half - 1) & h.angular(panels, 0.62, np.pi / panels), DARK)

    # the bell, hung at the throat
    b = Part((side, length, side))
    t = np.clip((b.y - ty) / (length - ty), 0, 1)
    radius = tr + (exit_r - tr) * (1.28 * t**0.62 - 0.28 * t**1.6)
    up = (b.y > c1 - 1) & (b.y <= ty)
    radius = np.where(up, tr + (cr - tr) * ((ty - b.y) / max(ty - c1, 1)) ** 1.4, radius)
    inside = b.y > c1 - 1
    wall = 2.2
    tubes = 0.5 + 0.5 * np.cos(b.a * ribs)
    b.put(inside & (b.r < radius) & (b.r > radius - wall), BELL)
    b.put(inside & (tubes > 0.6) & (t > 0.1) & (b.r < radius + 1.1) & (b.r > radius - 1), RIB)
    b.paint(inside & (t > 0.74), BURNT)
    for share, thick in ((0.1, 2.4), (0.3, 1.8), (0.52, 2.6), (0.74, 1.8)):
        y = ty + (length - ty) * share
        b.put((np.abs(b.y - y) < thick / 2 + 0.5) & (b.r < radius + 2.6) & (b.r > radius - 1), DARK)
        if share in (0.1, 0.52):
            b.put(
                (np.abs(b.y - y) < 1) & (b.r < radius + 3.4) & (b.r > radius) & b.sector(cells * 3, 2),
                BRASS,
            )
    b.put((b.y > length - 3) & (b.r < radius + 1.6) & (b.r > radius - wall), STEEL)
    # the manifold that feeds its tubes
    my = ty + (length - ty) * 0.2
    mr = float(tr + (exit_r - tr) * (1.28 * 0.2**0.62 - 0.28 * 0.2**1.6)) + 2.5
    b.put(b.torus(my, mr, 1.5 + cells * 0.35), COPPER)
    # the jacks that turn it
    for k in range(2):
        a = np.pi / 2 * k + np.pi / 4 * (count != 4)
        u = np.array([np.cos(a), np.sin(a)])
        y0, y1 = c0 + 2, ty + (length - ty) * 0.28
        r1 = float(tr + (exit_r - tr) * (1.28 * 0.28**0.62 - 0.28 * 0.28**1.6)) + 1
        top, low = u * (half * 0.6), u * r1
        h.put(h.tube((top[0], 4, top[1]), (top[0], y0 + 6, top[1]), 1.8 + cells * 0.15), ORANGE)
        b.put(b.tube((top[0], y0 + 5, top[1]), (low[0], y1, low[1]), 1.0 + cells * 0.1), STEEL)

    # the inside of the bell, which glows with the fire
    g = Part((side, length, side))
    lining = (g.y > ty - 2) & (b.r < radius - wall + 0.4) & (b.r > radius - wall - 1.2)
    g.put((g.y > ty - 3) & (g.y < ty - 1) & (g.r < tr), HEATS[0])
    down = np.clip((g.y - ty) / (length - ty), 0, 0.999) ** 0.8 * len(HEATS)
    for k, heat in enumerate(HEATS):
        g.put(lining & (down >= k) & (down < k + 1), heat)
    g.cut(b.v > 0)
    pivot = (0, float(c0), 0)
    return name, {"hull": h, "live": live, "bell": (b, pivot), "heat": (g, pivot)}


def ion_drive():
    """The ion drive: rings of copper round a grid that glows, in a square frame of radiators."""
    s, n = 48, 48
    h, live, heat = Part((s, n, s)), Part((s, n, s)), Part((s, n, s))
    sq = np.maximum(np.abs(h.x), np.abs(h.z))
    corner = np.abs(h.x) + np.abs(h.z)
    h.put((h.y < 4) & (sq < 22) & (corner < 36), DARK)
    h.paint((h.y < 4) & (sq > 19) & ((h.x + h.z + h.y) % 8 < 4), AMBER)
    h.put((h.r < 17) & (h.y < 38), NICKEL)
    h.put((h.r < 15.5) & (h.y < 42), INK)
    for y in range(8, 34, 6):
        h.put(h.ring(y, y + 4, 14, 19), COPPER)
        h.paint(h.ring(y, y + 4, 18, 19) & ((h.a * 20) % 1.0 < 0.3), BRASS)
    for y in range(6, 38, 3):
        fin = (h.y > y) & (h.y < y + 1) & (corner < 38) & (sq < 23)
        h.put(fin & (h.r > 18) & (np.abs(np.abs(h.x) - np.abs(h.z)) < 13), PALE)
    for sx in (-1, 1):
        for sz in (-1, 1):
            h.put(h.box(*sorted((sx * 15, sx * 20)), 4, 42, *sorted((sz * 15, sz * 20))), WHITE)
            h.paint(h.box(*sorted((sx * 15, sx * 20)), 34, 38, *sorted((sz * 15, sz * 20))), ORANGE)
    h.put((h.y > 38) & (h.y < 46) & (h.r > 18) & (h.r < 22.5), WHITE)
    h.put((h.y > 44) & (h.y < 47) & (h.r > 17) & (h.r < 21.5), DARK)
    h.cut((h.y > 40) & (h.r < 17.5))
    for y, r in ((40, 17), (43, 17)):
        lattice = ((h.x % 4 < 1) | (h.z % 4 < 1)) & (h.r < r + 1)
        h.put((h.y > y) & (h.y < y + 1) & lattice, GREY)
    heat.put((heat.y > 38) & (heat.y < 39) & (heat.r < 15), CYAN)
    h.cut(heat.v > 0)
    for y in (12, 18, 24, 30):
        live.put(live.ring(y, y + 1, 17.5, 19.6) & live.angular(4, 0.22, 0), CYAN)
    h.cut(live.v > 0)
    return "ion_drive", {"hull": h, "live": live, "heat": heat}


def round_hull(side, length, r, seams, stripe=None, raceway=True, number=None):
    """A round section: white panels between two flanges, with the raceway of its cables, whose
    light goes with the power, and its pipe."""
    h, live = Part((side, length, side)), Part((side, length, side))
    h.put(h.ring(0, length, r - 4, r), WHITE)
    for y in seams:
        h.cut(h.ring(y, y + 1, r - 1, r + 1))
    h.cut(h.ring(5, length - 5, r - 1, r + 1) & h.sector(8, 1.2, np.pi / 8))
    h.paint((h.r < r - 1), PALE)
    if stripe:
        y0, y1 = stripe
        h.paint(h.ring(y0, y1, r - 2, r + 1), ORANGE)
        h.paint(h.ring(y1 + 1, y1 + 2, r - 2, r + 1), ORANGE)
    bolts = int(r * 0.6) // 4 * 4
    flange(h, 0, 4, r + 0.6, bolts)
    flange(h, length - 4, length, r + 0.6, bolts)
    if raceway:
        # the cables, on the sides ±x
        for s in (-1, 1):
            x0, x1 = sorted((s * (r - 2), s * (r + 2.4)))
            h.put(h.box(x0, x1, 4, length - 4, -5, 5) & (np.abs(h.x) < side / 2), DARK)
            h.paint(h.box(x0, x1, 4, length - 4, -5, 5) & ((h.y % 16) < 1.5), STEEL)
            x0, x1 = sorted((s * (r + 1), s * (r + 2.4)))
            for z0 in (-3, 2):
                live.put(live.box(x0, x1, 5, length - 5, z0, z0 + 1) & ((live.y % 16) > 2), CYAN)
        h.cut(live.v > 0)
        # a copper pipe on the back
        h.put(h.tube((7, 4, -r - 0.5), (7, length - 4, -r - 0.5), 1.7), COPPER)
        for y in np.arange(10, length - 6, 14.0):
            h.put(h.tube((4, y, -r), (10, y, -r), 1.6) & (np.abs(h.y - y) < 1), DARK)
    if number:
        text, top, size = number
        lettering(h, text, 0, top, size, INK, r - 8)
    return h, live


def tank():
    h, live = round_hull(80, 64, 37.5, (20, 43), (47, 53), number=("RC-07", 38, 2))
    # the caps of the ends close the hull
    h.put(h.ring(0, 2, 0, 34), DARK)
    h.put(h.ring(62, 64, 0, 34), DARK)
    return "tank_section", {"hull": h, "live": live}


def slim_tank():
    h, live = round_hull(48, 64, 22, (21, 42), (46, 50))
    h.put(h.ring(0, 2, 0, 20), DARK)
    h.put(h.ring(62, 64, 0, 20), DARK)
    return "slim_tank", {"hull": h, "live": live}


def service():
    """The service section: foil and batteries in open bays, radiators, and the thrusters that
    turn the ship, four at each corner."""
    side, n, r = 80, 48, 37.5
    h, live = Part((side, n, side)), Part((side, n, side))
    h.put(h.ring(0, n, 24, 29), FOIL)
    h.put(h.ring(0, n, 28, r) & h.angular(8, 0.28, np.pi / 8), WHITE)
    flange(h, 0, 5, r + 0.6, 20)
    flange(h, n - 5, n, r + 0.6, 20)
    h.put(h.ring(0, 3, 0, 34), DARK)
    h.put(h.ring(n - 3, n, 0, 34), DARK)
    for k in range(8):
        a = np.pi / 4 * k
        u, v = h.x * np.cos(a) + h.z * np.sin(a), -h.x * np.sin(a) + h.z * np.cos(a)
        lu, lv = live.x * np.cos(a) + live.z * np.sin(a), -live.x * np.sin(a) + live.z * np.cos(a)
        if k % 2 == 0:
            # three batteries a bay, with their bars
            for j, y in enumerate((7, 19, 31)):
                box = (u > 26) & (u < 35) & (np.abs(v) < 9) & (h.y > y) & (h.y < y + 10)
                h.put(box, DARK)
                h.paint(box & (np.abs(v) > 7), ORANGE)
                for bar in range(4):
                    live.put(
                        (lu > 34) & (lu < 36) & (np.abs(lv - (bar * 3 - 4.5)) < 1)
                        & (live.y > y + 3) & (live.y < y + 7),
                        CYAN,
                    )
        else:
            # a radiator, ribbed
            plate = (u > 33) & (u < 36) & (np.abs(v) < 8) & (h.y > 8) & (h.y < n - 8)
            h.put(plate, PALE)
            h.put((u > 35) & (u < 37) & (np.abs(v) < 8) & (h.y > 8) & (h.y < n - 8) & (v % 4 < 1.5), WHITE)
    for k in range(4):
        a = np.pi / 4 + np.pi / 2 * k + np.pi / 8
        c = np.array([np.cos(a), np.sin(a)])
        at = (c[0] * (r - 1), n / 2, c[1] * (r - 1))
        h.put(h.ball(at, 5.2), DARK)
        along = np.array([-c[1], 0, c[0]])
        for d in (np.array([0, 1, 0]), np.array([0, -1, 0]), along, -along):
            tip = np.array(at) + d * 9
            h.put(h.tube(at, tip, 1.5, 3.2), STEEL)
            h.cut(h.tube(np.array(at) + d * 6.5, tip + d, 0.5, 2.2))
    h.cut(live.v > 0)
    return "service_section", {"hull": h, "live": live}


def capsule():
    """The capsule: a cone with a hollow for its pilot, four windows and a docking collar."""
    side, n = 80, 80
    h, live, glass = Part((side, n, side)), Part((side, n, side)), Part((side, n, side))
    t = np.clip(h.y / 58, 0, 1)
    r = 37.5 - 22.5 * t**1.18
    body = h.y < 58
    h.put(body & (h.r < r) & (h.r > r - 4), WHITE)
    h.paint(body & (h.r < r - 2), PALE)
    for y in (16, 40):
        h.cut((np.abs(h.y - y - 0.5) < 0.6) & (h.r > r - 1.2))
    h.cut((h.y > 4) & (h.y < 40) & (h.r > r - 1.2) & h.sector(4, 1.2, 0))
    # the heat shield
    h.put(h.ring(0, 5, 20, 38.5), CERAMIC)
    h.put(h.ring(0, 2, 0, 34), DARK)
    h.put(h.ring(4, 6, 34, 38.3), ORANGE)
    h.paint(body & (h.y > 43) & (h.y < 49) & (h.r > r - 2), ORANGE)
    h.paint(body & (h.y > 50) & (h.y < 51.5) & (h.r > r - 2), ORANGE)
    # the windows: one wide ahead (+z), one aside each, one behind
    for k, (wide, y0, y1) in enumerate(((13, 18, 36), (7, 21, 33), (7, 21, 33), (5, 23, 31))):
        a = (np.pi / 2, 0.0, np.pi, -np.pi / 2)[k]
        for part in (h, glass):
            u = part.x * np.cos(a) + part.z * np.sin(a)
            v = -part.x * np.sin(a) + part.z * np.cos(a)
            pane = (u > 8) & (np.abs(v) < wide - (part.y - y0) * 0.16) & (part.y > y0) & (part.y < y1)
            rim = (
                (u > 8) & (np.abs(v) < wide + 2 - (part.y - y0) * 0.16)
                & (part.y > y0 - 2) & (part.y < y1 + 2)
            )
            rp = 37.5 - 22.5 * np.clip(part.y / 58, 0, 1) ** 1.18
            if part is h:
                h.put(rim & (h.r < rp + 1.2) & (h.r > rp - 4), DARK)
                h.cut(pane)
            else:
                bars = (wide > 10) & (np.abs(np.abs(v) - 4.5) < 0.8)
                h.put(pane & bars & (h.r < rp + 0.6) & (h.r > rp - 3), DARK)
                glass.put(pane & ~bars & (glass.r < rp - 1) & (glass.r > rp - 2.2), GLASS)
    # the collar it docks with, its lights, and an antenna
    h.put(h.ring(56, 66, 9, 15.5), DARK)
    h.put(h.ring(64, 68, 8, 13.5), STEEL)
    h.put(h.ring(57, 58, 0, 15), INK)
    h.paint(h.ring(60, 62, 14, 16), AMBER)
    for k in range(3):
        a = 2 * np.pi * k / 3 + np.pi / 6
        h.put(h.tube((11 * np.cos(a), 66, 11 * np.sin(a)), (8 * np.cos(a), 74, 8 * np.sin(a)), 1.6), GREY)
    h.put(h.tube((0, 54, -13), (0, 79, -13), 0.8), STEEL)
    live.put(live.box(-1, 1, 78, 80, -14, -12), RED)
    # its thrusters, in pairs
    for k in range(4):
        a = np.pi / 4 + np.pi / 2 * k
        rr = 37.5 - 22.5 * (46 / 58) ** 1.18 - 1
        at = np.array([rr * np.cos(a), 46, rr * np.sin(a)])
        h.put(h.ball(at, 4), DARK)
        for s in (-1, 1):
            d = np.array([-np.sin(a) * s, 0, np.cos(a) * s])
            h.put(h.tube(at, at + d * 6, 1.2, 2.4), STEEL)
            h.cut(h.tube(at + d * 4.5, at + d * 7, 0.6, 1.5))
    # the line of the power, and the light of the cabin: a console before the pilot
    ring = (live.y > 7) & (live.y < 8)
    live.put(ring & (live.r < 38) & (live.r > 34) & live.angular(8, 0.6), CYAN)
    h.put(h.box(-14, 14, 2, 13, 20, 28), DARK)
    h.put(h.box(-14, 14, 12, 16, 22, 28), INK)
    for where, mat in gauges(live, live.y - 13, 3):
        live.put(where & live.box(-12, 12, 13, 15.9, 21, 22), mat)
    h.put(h.box(-6, 6, 2, 6, -8, 6), CLOTH)
    h.put(h.box(-6, 6, 2, 22, -12, -8), CLOTH)
    live.put((live.y > 52) & (live.y < 53) & (live.r > 9) & (live.r < 12), WARM)
    h.cut(live.v > 0)
    h.cut(glass.v > 0)
    return "capsule", {"hull": h, "live": live, "glass": glass}


def gauges(live, up, high):
    """What the screens of a console show, `high` pixels high: lines of text, bars, lamps."""
    x, row = np.floor(live.x), np.floor(up)
    text = (x >= -11) & (x < -3) & (row % 2 == 0) & ((x * 3 + row * 5) % 7 > 1)
    bars = (x >= -1) & (x < 5) & (x % 2 == 0) & (row < 1 + (x * 5 + 3) % high)
    lamps = (x >= 7) & (x < 11) & (x % 2 == 1) & (row % 2 == 0)
    return [(text, CYAN), (bars, WARM), (lamps, GREEN)]


def nose_cone():
    side, n = 48, 48
    h = Part((side, n, side))
    t = np.clip(h.y / 45, 0, 1)
    r = 22.3 * np.sqrt(np.clip(1 - t**1.9, 0, 1))
    h.put((h.y < 45) & (h.r < r), WHITE)
    h.paint(h.y > 30, ORANGE)
    h.paint((h.y > 27) & (h.y < 28.5), ORANGE)
    h.cut((np.abs(h.y - 14.5) < 0.6) & (h.r > r - 1))
    h.cut((h.y > 5) & (h.y < 28) & (h.r > r - 1) & h.sector(6, 1.1))
    h.put(h.tube((0, 40, 0), (0, 47, 0), 1.2), STEEL)
    flange(h, 0, 4, 22.6, 12)
    return "nose_cone", {"hull": h}


def cockpit_nose():
    """The nose of a ship that flies flat: a pointed hull with a canopy over its pilot. `z` is up."""
    sx, n = 48, 96
    h, live, glass = Part((sx, n, 48)), Part((sx, n, 48)), Part((sx, n, 48))

    def skin(p):
        t = np.clip(p.y / 94, 0, 1)
        w = 22 * (1 - t**2.2) ** 0.75
        low = 19 * (1 - t**2.0) ** 0.8
        high = 20 * (1 - t**1.5) ** 0.95
        tall = np.where(p.z > 0, high, low)
        return (np.abs(p.x) / np.maximum(w, 0.01)) ** 2.5 + (np.abs(p.z) / np.maximum(tall, 0.01)) ** 2.5

    f = skin(h)
    h.put((f < 1) & (h.y < 94), WHITE)
    hollow = ((h.x / 17.5) ** 2 + ((h.z - 2) / 17) ** 2 < 1) & (h.y > 3) & (h.y < 52)
    h.cut(hollow & (f < 0.72))
    h.paint((f > 0.6) & (h.z < -8), INK)
    h.paint((f > 0.5) & (np.abs(h.z + 7) < 1.4), ORANGE)
    h.paint((h.y > 80), DARK)
    h.paint((h.y > 77) & (h.y < 79), ORANGE)
    for y in (24, 60):
        h.cut((np.abs(h.y - y - 0.5) < 0.6) & (f > 0.9) & (h.z < 8))
    # the canopy
    canopy = (glass.y > 10) & (glass.y < 56) & (glass.z > 3.5)
    fg = skin(glass)
    frame = (np.abs(glass.y - 12) < 1.6) | (np.abs(glass.y - 33) < 1.2) | (glass.y > 53.5) | (glass.z < 5)
    h.cut(canopy & (f < 1.0) & (f > 0.6))
    h.put(canopy & frame & (f < 1.04) & (f > 0.8), DARK)
    glass.put(canopy & ~frame & (fg < 0.96) & (fg > 0.8), GLASS)
    flange(h, 0, 4, 22.6, 12)
    h.cut((h.r < 14) & (h.y < 2))
    h.put((h.y < 1) & (h.r < 18), DARK)
    # the console and the seat
    h.put(h.box(-13, 13, 40, 50, -14, -1), DARK)
    for where, mat in gauges(live, live.z + 8, 5):
        live.put(where & live.box(-12, 12, 39, 40, -8, -3), mat)
    h.put(h.box(-6, 6, 3, 6, -14, 6), CLOTH)
    for s in (-1, 1):
        x0, x1 = sorted((s * 18, s * 24))
        band = (fg > 0.86) & (fg < 1.0) & (np.abs(live.z + 4) < 0.6) & (live.x * s > 0)
        live.put(band & (live.y > 6) & (live.y < 70), CYAN)
        # a thruster of manoeuvre at the tip
        h.put(h.tube((s * 9, 74, 0), (s * 17, 72, 0), 2.2, 3.4), STEEL)
        h.cut(h.tube((s * 14, 72.8, 0), (s * 18, 72, 0), 1.0, 2.2))
    h.cut(live.v > 0)
    h.cut(glass.v > 0)
    return "cockpit_nose", {"hull": h, "live": live, "glass": glass}


def wing():
    """A swept wing, out of the side of a ship; `z` is up, and it is swept toward -x."""
    sx, n = 96, 96
    h, live = Part((sx, n, 16)), Part((sx, n, 16))
    t = h.y / n
    lead, trail = 40 - 46 * t, -44 + 12 * t
    thick = 5.4 - 3.4 * t
    chord = (h.x < lead) & (h.x > trail)
    taper = np.clip(np.minimum(lead - h.x, (h.x - trail) * 0.6) / 8, 0.25, 1)
    solid = chord & (np.abs(h.z) < thick * taper)
    h.put(solid, WHITE)
    h.paint(solid & (h.z < 0), PALE)
    h.paint(solid & (lead - h.x < 5), DARK)
    h.paint(solid & (np.abs(lead - h.x - 8) < 1.4), ORANGE)
    h.paint(solid & (h.y > 74) & (h.y < 80), ORANGE)
    for y in (24, 48):
        h.cut(solid & (np.abs(h.y - y) < 0.6) & (np.abs(h.z) > thick * taper - 1))
    h.cut(solid & (np.abs(h.x - trail - 13) < 0.6) & (h.y > 14) & (h.y < 84) & (np.abs(h.z) > 1))
    h.put(h.box(-46, 42, 0, 5, -6.5, 6.5) & (np.abs(h.z) < 6.5), DARK)
    # a winglet and its light
    h.put((h.y > 90) & (h.x < lead + 6) & (h.x > trail - 4) & (np.abs(h.z) < 7), DARK)
    h.paint((h.y > 90) & (np.abs(h.z) < 1.2), ORANGE)
    live.put(live.box(-4, 0, 94, 96, -2, 2), RED)
    live.put((live.y > 8) & (live.y < 88) & (np.abs(lead - live.x - 14) < 0.6) & (np.abs(live.z) < 6), CYAN)
    live.v[(live.v == CYAN.id) & ~(solid & (np.abs(h.z) > thick * taper - 1))] = 0
    h.cut(live.v > 0)
    return "swept_wing", {"hull": h, "live": live}


def leg():
    """A landing leg, down and out of the side of a ship; `z` is up. It folds about its hinge."""
    sx, n, sz = 32, 80, 112
    hinge = (0, 5, 0)
    origin = (sx / 2, 0, 96)
    base, fold = Part((sx, n, sz), origin), Part((sx, n, sz), origin)
    base.put(base.box(-9, 9, 0, 4, -14, 12), DARK)
    base.paint(base.box(-9, 9, 0, 4, 8, 12) & ((base.x + base.z) % 6 < 3), AMBER)
    for s in (-1, 1):
        x0, x1 = sorted((s * 6, s * 9))
        base.put(base.box(x0, x1, 3, 9, -5, 5), GREY)
    f = fold
    foot = (0, 62, -86)
    f.put(f.tube(hinge, (0, 36, -44), 5.2, 4.4), WHITE)
    f.paint(f.tube((0, 22, -24.5), (0, 27, -31), 6), ORANGE)
    f.put(f.tube((0, 34, -41), (0, 38, -47), 5.6), DARK)
    f.put(f.tube((0, 36, -44), foot, 2.6), STEEL)
    for s in (-1, 1):
        f.put(f.tube((s * 7, 5, -2), (s * 1.5, 46, -60), 1.5), GREY)
    f.put(f.ball(hinge, 5.6), DARK)
    f.put(f.tube((-6, 5, 0), (6, 5, 0), 2.4), STEEL)
    pad = np.hypot(f.x, f.y - foot[1])
    f.put((pad < 14) & (f.z > -95) & (f.z < -91), DARK)
    f.put((pad < 11) & (f.z > -91) & (f.z < -89), GREY)
    f.paint((pad > 11.5) & (pad < 14) & (f.z > -94) & (f.z < -91), AMBER)
    f.put(f.ball((0, foot[1], -87), 4.6), STEEL)
    return "landing_leg", {"hull": base, "fold": (fold, hinge)}


def solar_wing():
    """A solar wing: a boom and three panels that slide out of one another; `z` is up."""
    sx, n = 64, 112
    parts = {}
    h = Part((sx, n, 16))
    h.put(h.box(-8, 8, 0, 10, -5, 5), DARK)
    h.paint(h.box(-8, 8, 6, 8, -6, 6), ORANGE)
    h.put(h.cyl((0, 8, 0), (0, 14, 0), 4), STEEL)
    live = Part((sx, n, 16))
    live.put(live.box(-5, 5, 2, 4, 4, 6), CYAN)
    h.cut(live.v > 0)
    parts["hull"], parts["live"] = h, live
    for k in range(3):
        p = Part((sx, n, 16))
        y0 = 14 + k * 32
        y1 = y0 + 31
        z = 0
        p.put(p.box(-30, 30, y0, y1, z - 1, z + 1), WHITE)
        p.put(p.box(-28, 28, y0 + 2, y1 - 2, z, z + 1.2), SOLAR)
        cell = ((p.x + 28) % 7 < 1) | ((p.y - y0 - 2) % 9 < 1)
        p.paint(p.box(-28, 28, y0 + 2, y1 - 2, z, 9) & cell, GRID)
        p.put(p.box(-1.5, 1.5, y0, y1, z - 3, z - 1), STEEL)
        p.put(p.box(-30, 30, y0, y0 + 1.5, z - 2, z + 2), DARK)
        p.paint(p.box(-30, -27, y0, y1, -9, 9) | p.box(27, 30, y0, y1, -9, 9), AMBER if k == 2 else WHITE)
        parts[f"fold{k}"] = (p, (0, 14, 0))
    return "solar_wing", parts


def small_bell(part, throat, exit_r, end, throat_r):
    """The bell of a small engine, and the glow inside it."""
    t = np.clip((part.y - throat) / (end - throat), 0, 1)
    radius = throat_r + (exit_r - throat_r) * t**0.6
    inside = (part.y > throat) & (part.y < end)
    part.put(inside & (part.r < radius) & (part.r > radius - 1.3), BELL)
    part.paint(inside & (np.abs(t - 0.5) < 0.09), BURNT)
    part.put(inside & (part.y > end - 1.1) & (part.r < radius + 0.5) & (part.r > radius - 1.2), STEEL)
    heat = Part(part.size)
    heat.put(inside & (part.r < radius - 1.2) & (part.r > radius - 2.3), HEATS[1])
    heat.put((heat.y > throat) & (heat.y < throat + 1) & (heat.r < throat_r), HEATS[0])
    heat.cut(part.v > 0)
    return heat


def nozzle():
    """The rocket nozzle of one block."""
    h, b = Part((16, 16, 16)), Part((16, 16, 16))
    h.put((h.y < 2) & (h.r < 7.9), DARK)
    h.paint((h.y < 2) & (h.r > 6.6) & h.angular(8, 0.5), AMBER)
    h.put(h.ring(2, 6, 0, 3.4), NICKEL)
    h.put(h.ring(3, 4, 0, 4.4) | h.ring(5, 6, 0, 4.4), COPPER)
    for k in range(4):
        a = np.pi / 2 * k + np.pi / 4
        c, s = np.cos(a), np.sin(a)
        h.put(h.tube((6 * c, 1, 6 * s), (3.4 * c, 6, 3.4 * s), 0.9), STEEL)
    h.put(h.tube((5.5, 2, 0), (5.5, 7, 0), 1.5), BRASS)
    h.put(h.tube((-5.5, 2, 0), (-5.5, 7, 0), 1.5), ORANGE)
    b.put(b.ring(5.5, 7.5, 0, 2.6), NICKEL)
    heat = small_bell(b, 7, 7.7, 16, 2.6)
    b.put(b.torus(9.6, 5.6, 0.9), COPPER)
    h.cut(b.v > 0)
    return "nozzle", {"hull": h, "bell": (b, (0, 5, 0)), "heat": (heat, (0, 5, 0))}


def maneuvering():
    """The maneuvering thruster: a small bell in a white shoe."""
    h = Part((16, 16, 16))
    side = np.maximum(np.abs(h.x), np.abs(h.z))
    h.put((h.y < 1.2) & (side < 7), DARK)
    h.put((h.y < 7) & (side < 6.4 - h.y * 0.35), WHITE)
    h.paint((h.y > 2) & (h.y < 3.2) & (side < 7), ORANGE)
    for s in (-1, 1):
        h.put(h.tube((s * 5, 1, 0), (s * 3.6, 7, 0), 0.9), COPPER)
    heat = small_bell(h, 6, 4.6, 12, 1.8)
    return "maneuvering", {"hull": h, "heat": heat}


def small_tank():
    """The ergol tank of one block: a ball of foil in a frame."""
    h = Part((16, 16, 16))
    h.put(h.ball((0, 8, 0), 7.9), FOIL)
    h.paint(np.abs(h.y - 8) < 1.1, WHITE)
    h.paint(np.abs(h.y - 8) < 0.1, ORANGE)
    ax, ay, az = np.abs(h.x), np.abs(h.y - 8), np.abs(h.z)
    edge = ((ax > 6.6).astype(int) + (ay > 6.6) + (az > 6.6)) >= 2
    h.put(edge, GREY)
    h.put((ax > 5.4) & (ay > 5.4) & (az > 5.4), DARK)
    h.put((np.hypot(h.x, h.z) < 2) & (ay > 6.8), STEEL)
    return "ergol_tank", {"hull": h}


def gear():
    """The landing gear: a shock absorber and a magnetic shoe."""
    h, live = Part((16, 16, 16)), Part((16, 16, 16))
    h.put((h.y < 3) & (h.r < 6.5), WHITE)
    h.paint((h.y > 1.6) & (h.y < 3) & (h.r < 7), ORANGE)
    h.put((h.y < 8) & (h.r < 3.6), DARK)
    h.put((h.y > 7) & (h.y < 13) & (h.r < 2), STEEL)
    for k in range(3):
        a = 2 * np.pi * k / 3
        c, s = np.cos(a), np.sin(a)
        h.put(h.tube((5.2 * c, 2, 5.2 * s), (5.4 * c, 13, 5.4 * s), 0.9), GREY)
    h.put((h.y > 12.5) & (h.y < 16) & (h.r < 7.9), DARK)
    h.paint((h.y > 15) & (h.r > 5) & h.angular(8, 0.5), AMBER)
    live.put(live.ring(13.6, 14.6, 7, 7.9), CYAN)
    h.cut(live.v > 0)
    return "landing_gear", {"hull": h, "live": live}


def small_ion():
    """The ion thruster of one block."""
    h, live, heat = Part((16, 16, 16)), Part((16, 16, 16)), Part((16, 16, 16))
    side = np.maximum(np.abs(h.x), np.abs(h.z))
    h.put((h.y < 2) & (side < 7.5), DARK)
    h.put((h.y < 13) & (h.r < 5), NICKEL)
    for y in (3, 6, 9):
        h.put(h.ring(y, y + 2, 4, 6.4), COPPER)
        live.put(live.ring(y + 2, y + 3, 4, 5.6), CYAN)
    corner = (np.abs(h.x) > 5) & (np.abs(h.z) > 5) & (side < 7.6)
    h.put(corner & (h.y < 14), WHITE)
    h.paint(corner & (h.y > 10) & (h.y < 12), ORANGE)
    h.put(h.ring(12, 15.5, 5.6, 7.7), WHITE)
    h.cut((h.y > 12) & (h.r < 5.6))
    heat.put((heat.y > 12) & (heat.y < 13) & (heat.r < 5.6), CYAN)
    h.put((h.y > 13.4) & (h.y < 14.4) & (h.r < 6) & ((h.x % 3 < 1) | (h.z % 3 < 1)), GREY)
    h.cut(live.v > 0)
    return "ion_thruster", {"hull": h, "live": live, "heat": heat}


# the engines and the parts of one block: their items have their pictures already
SMALL = [nozzle, maneuvering, small_tank, gear, small_ion]

MODELS = [
    lambda: engine(5, 7, (46, 8), 37.5, (20, 42, 12), (4, 25, 7.5), 32, 4, "heavy_engine"),
    lambda: engine(3, 4, (27, 5), 22.0, (12, 24, 7.5), (2, 15, 4.6), 20, 3, "main_engine"),
    ion_drive, tank, slim_tank, service, capsule, nose_cone, cockpit_nose, wing, leg, solar_wing,
]


def icon(parts, flat, down):
    """The icon of a model: seen from the side (from above when `flat`), its foot up when `down`."""
    grids = []
    for part in parts.values():
        part = part[0] if isinstance(part, tuple) else part
        grids.append(part.v)
    size = np.max([g.shape for g in grids], axis=0)
    whole = np.zeros(size, np.uint8)
    for g in grids:
        o = (size - np.array(g.shape)) // 2 * np.array([1, 0, 1])
        w = whole[o[0] : o[0] + g.shape[0], : g.shape[1], o[2] : o[2] + g.shape[2]]
        w[g > 0] = g[g > 0]
    # the voxel nearest the eye of each column, shaded by how deep it is
    if not flat:
        whole = whole[:, :, ::-1]
    first = (whole > 0).argmax(axis=2)
    seen = np.take_along_axis(whole, first[..., None], 2)[..., 0]
    colours = np.array([[0, 0, 0]] + [m.colour for m in Mat.all])
    shade = 1.08 - 0.5 * first / max(whole.shape[2], 1)
    picture = np.dstack([colours[seen] * shade[..., None], seen > 0]).clip(0, 1)
    picture = picture.transpose(1, 0, 2)[:: 1 if down else -1]
    rows, cols = np.where(picture[..., 3] > 0)
    picture = picture[rows.min() : rows.max() + 1, cols.min() : cols.max() + 1]
    side = max(picture.shape[:2])
    square = np.zeros((side, side, 4))
    y, x = (side - picture.shape[0]) // 2, (side - picture.shape[1]) // 2
    square[y : y + picture.shape[0], x : x + picture.shape[1]] = picture
    square[..., :3] *= square[..., 3:]
    small = np.asarray(
        [
            np.asarray(Image.fromarray(square[..., k].astype(np.float32)).resize((16, 16), Image.BOX))
            for k in range(4)
        ]
    )
    alpha = small[3]
    rgb = small[:3] / np.maximum(alpha, 1e-3)
    out = np.dstack([*rgb, alpha > 0.42]).clip(0, 1)
    return Image.fromarray((out * 255).astype(np.uint8), "RGBA")


def crate():
    """The crate a module is carried in: what its block looks like on the ground."""
    rng = np.random.default_rng(7)
    img = np.zeros((16, 16, 3)) + WHITE.colour * 0.93
    img[[0, 15], :] = img[:, [0, 15]] = DARK.colour
    img[[1, 14], 1:15] = img[1:15, [1, 14]] = WHITE.colour * 0.75
    for i in range(16):
        for j in range(16):
            if 6 <= j <= 9 and 1 <= i <= 14:
                img[i, j] = ORANGE.colour if 2 <= i <= 13 else DARK.colour
            corner = min(i, 15 - i) + min(j, 15 - j)
            if corner <= 4 and corner > 0:
                img[i, j] = DARK.colour * 1.2
    img[7:9, 7:9] = CYAN.colour
    img *= 1 + rng.uniform(-0.05, 0.05, (16, 16, 1))
    return Image.fromarray((img.clip(0, 1) * 255).astype(np.uint8), "RGB")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    crate().save(TEXTURES / "blocks/ShipCrate.png")
    only = set(sys.argv[1:])
    for i, make in enumerate(MODELS + SMALL):
        name, parts = make()
        if only and name not in only:
            continue
        pascal = "".join(word.capitalize() for word in name.split("_"))
        down = name in ("heavy_engine", "main_engine", "ion_drive")
        if i < len(MODELS):
            icon(parts, name == "landing_leg", down).save(TEXTURES / f"items/{pascal}.png")
        triangles, atlas = write_glb(OUT / f"{name}.glb", parts, i + 1)
        size = (OUT / f"{name}.glb").stat().st_size // 1024
        print(f"{name}: {triangles} triangles, atlas {atlas}, {size} KiB")


if __name__ == "__main__":
    main()
