"""Builds the voxel models of the ship modules (`docs/rfcs/ship-modules.md`): the big engines, the
tanks, the capsule and the rest of what a ship is made of, each spanning several blocks, at a
sixteenth of a block. White thermal panels, graphite structure, burnt orange, copper pipes, and
the cyan of electricity wherever the current goes. Deterministic.

A model's frame is `ship_modules.voxel`'s: `y` out of the block the module is put against. Its
nodes are read by name by `crates/client/src/vehicles/modules.rs`: `hull` stands still, `bell` follows
the gimbal, `heat` glows with the fire, `live` with the power, `fold*` unfold, `glass` is glass,
`curtain` is of the air a field holds.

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
ATOM = Mat("4dffb8", glow=1.0, wear=0)
PINK = Mat("ff8ae0", glow=0.8, wear=0)
LEAF = Mat("4f9a3c", 0.25, wear=0.1)
GREEN = Mat("6dff9a", glow=0.9, wear=0)
AMBER_LIT = Mat("ffb040", glow=0.9, wear=0)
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


def lettering(part, text, centre, top, size, mat, depth, hung=False):
    """`text` painted on the side that faces +z, its letters' tops toward +y, or -y when `hung`."""
    wide = len(text) * 4 - 1
    for k, char in enumerate(text):
        for row, bits in enumerate(FONT[char]):
            for col, bit in enumerate(bits):
                if bit == "1":
                    x0 = centre + (k * 4 + col - wide / 2) * size
                    y1 = top - row * size
                    if hung:
                        x0, y1 = 2 * centre - x0 - size, 2 * top - y1 + size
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


# the three screens before a pilot (`crates/client/src/vehicles/cockpit.rs`): how far they are from its
# eye, how far under the horizon, how far apart about it, in degrees, and half their size
EYE, SCREEN_FAR, SCREEN_DOWN, SCREEN_APART, SCREEN = (0, 8, 15.2), 24, 25, 30, (5.2, 3.9)


def before_the_pilot(part):
    """The place of the voxels before each screen: across it, up it, and beyond it."""
    at = np.stack([part.x - EYE[0], part.y - EYE[1], part.z - EYE[2]], -1)
    for side in (-1, 0, 1):
        turn, down = np.radians(side * SCREEN_APART), np.radians(SCREEN_DOWN)
        ahead = np.array([np.sin(turn), np.cos(turn), 0])
        right = np.array([np.cos(turn), -np.sin(turn), 0])
        out = ahead * np.cos(down) - np.array([0, 0, 1]) * np.sin(down)
        up = np.cross(right, out)
        yield side, at @ right, at @ up, at @ out - SCREEN_FAR


def cockpit_nose():
    """The nose of a ship that flies flat: a pointed hull under a wide canopy on thin pillars, so
    that its pilot sees ahead, aside and above, and the three screens of its dashboard. `z` is up."""
    sx, n = 48, 96
    h, live, glass = Part((sx, n, 48)), Part((sx, n, 48)), Part((sx, n, 48))

    def skin(p):
        t = np.clip(p.y / 94, 0, 1)
        w = 22 * (1 - t**2.2) ** 0.75
        low = 19 * (1 - t**2.0) ** 0.8
        high = 22.5 * (1 - t**1.4) ** 0.95
        tall = np.where(p.z > 0, high, low)
        return (np.abs(p.x) / np.maximum(w, 0.01)) ** 2.5 + (np.abs(p.z) / np.maximum(tall, 0.01)) ** 2.5

    f = skin(h)
    h.put((f < 1) & (h.y < 94), WHITE)
    h.cut((f < 0.74) & (h.y > 3) & (h.y < 66) & (h.z > -13))
    h.paint((f > 0.6) & (h.z < -8), INK)
    h.paint((f > 0.5) & (np.abs(h.z + 7) < 1.4), ORANGE)
    h.paint((h.y > 80), DARK)
    h.paint((h.y > 77) & (h.y < 79), ORANGE)
    for y in (24, 60):
        h.cut((np.abs(h.y - y - 0.5) < 0.6) & (f > 0.9) & (h.z < 2))
    # the canopy: a rail, an arch behind the head, one over it, and two pillars to the nose
    sill = 3
    canopy = (h.y > 3) & (h.y < 70) & (h.z > sill)
    fg = skin(glass)
    pillars = (np.abs(np.abs(h.x) - 1.05 * h.z) < 0.75) & (h.y > 13)
    frame = (h.y < 5.5) | (np.abs(h.y - 13) < 0.7) | (h.z < sill + 1) | (h.y > 68.5) | pillars
    h.cut(canopy & (f < 1.0))
    h.put(canopy & frame & (f < 1.02) & (f > 0.82), DARK)
    glass.put(canopy & ~frame & (fg < 0.97) & (fg > 0.85), GLASS)
    flange(h, 0, 4, 22.6, 12)
    h.cut((h.r < 14) & (h.y < 2))
    h.put((h.y < 1) & (h.r < 18), DARK)
    # the dashboard: a hood of three faces, each around a screen
    wide, tall = SCREEN
    inside = (f < 0.8) | canopy & (f < 0.82)
    for side, right, up, beyond in before_the_pilot(h):
        face = (np.abs(right) < wide + 1.6) & (np.abs(up) < tall + 1.4) & inside
        h.put(face & (beyond > 1.0) & (beyond < 7), DARK)
        h.put(face & (beyond > 1.0) & (beyond < 2.2) & (np.abs(right) < wide) & (np.abs(up) < tall), INK)
        lamps = face & (beyond > 0.2) & (beyond < 1.6) & (up < -tall - 0.2)
        live.put(lamps & (np.abs(right) < wide - 1), CYAN if side else AMBER_LIT)
    h.put(h.box(-7, 7, 30, 36, -13, -2) & inside, DARK)
    # the consoles at its sides, with their lamps
    for s in (-1, 1):
        x0, x1 = sorted((s * 11, s * 19))
        h.put(h.box(x0, x1, 8, 34, -13, -3) & (f < 0.8), DARK)
        x0, x1 = sorted((s * 12, s * 17))
        buttons = live.box(x0, x1, 12, 30, -4, -3) & (np.floor(live.x) % 2 == 0) & (np.floor(live.y) % 3 == 0)
        live.put(buttons & (live.y < 22), WARM)
        live.put(buttons & (live.y > 22), GREEN)
        h.paint(h.box(-19, 19, 8, 34, -5, -4) & (np.abs(h.x) > 10) & (np.abs(h.x) < 12), ORANGE)
    h.put(h.box(-6, 6, 3, 6, -13, 6), CLOTH)
    h.put(h.box(-6, 6, 5, 14, -13, -10), CLOTH)
    for s in (-1, 1):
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


# the rooms: a module one walks through has its core in the middle of its floor, so its axis is two
# blocks over it
AXIS = 32


def room(side, length):
    """A part of a room `side` voxels across, with its distances from the axis: round, square."""
    p = Part((side, length, side), (side / 2, 0, side / 2 - AXIS))
    up = p.z - AXIS
    return p, np.hypot(p.x, up), np.maximum(np.abs(p.x), np.abs(up)), up


def opening(h, round_, square, length, r):
    """The collar of the two ends of a room, where another goes on."""
    for y0, y1 in ((0, 4), (length - 4, length)):
        band = (h.y > y0) & (h.y < y1) & (square > 24)
        h.put(band & (round_ < r + 0.6) & (round_ > r - 6), DARK)
        angle = np.arctan2(h.z - AXIS, h.x)
        bolts = ((angle / (2 * np.pi) * 20) % 1.0) < 0.3
        mid = (y0 + y1) / 2
        h.put((np.abs(h.y - mid) < 1) & (round_ < r + 1.6) & (round_ > r) & bolts, STEEL)


def lining(h, live, square, up, y0, y1, wide=24):
    """The inside of a room between `y0` and `y1`: pale walls, a grating to walk on, two warm
    lights under the ceiling and the line of the power along the floor."""
    along = (h.y > y0) & (h.y < y1)
    wall = along & (square > wide) & (square < wide + 1.5)
    h.paint(wall, PALE)
    h.paint(wall & ((h.y - y0) % 16 < 1), GREY)
    floor = along & (up < -wide) & (up > -wide - 1.5) & (np.abs(h.x) < wide + 1)
    h.paint(floor, DARK)
    h.paint(floor & ((h.x % 4 < 1) | (h.y % 4 < 1)), GREY)
    for s in (-1, 1):
        corner = along & (np.abs(h.x * s - wide + 2.5) < 2.5) & (np.abs(up - wide + 2.5) < 2.5)
        bevel = h.x * s + up > 2 * wide - 4
        h.put(corner & bevel, WHITE)
        lamp = corner & (np.abs(h.x * s + up - 2 * wide + 4.5) < 1) & ((h.y - y0) % 24 > 4)
        live.put(lamp, WARM)
        foot = along & (np.abs(h.x * s - wide + 0.5) < 0.5) & (np.abs(up + wide - 2.5) < 0.5)
        live.put(foot & ((h.y - y0) % 8 > 1), CYAN)


def porthole(h, glass, at, up, round_, r, size, side):
    """A round window through the wall on the `side` (±x) of a room, at `at` along it."""
    away = np.hypot(h.y - at, h.z - AXIS - up)
    there = h.x * side > 8
    h.put(there & (away < size + 3) & (round_ < r + 1.4) & (round_ > r - 2), DARK)
    h.put(there & (np.abs(away - size - 1.5) < 0.6) & (round_ < r + 2) & (round_ > r), STEEL)
    h.cut(there & (away < size))
    glass.put(there & (away < size) & (round_ < r - 1) & (round_ > r - 2.2), GLASS)


def shell(h, round_, square, up, length, r, wide=24):
    """The hull of a room: a white tube, its panels, a stripe at each end and its raceway."""
    h.put((round_ < r) & (square > wide), WHITE)
    for y in range(20, length - 8, 20):
        h.cut((np.abs(h.y - y) < 0.6) & (round_ > r - 1))
    angle = np.arctan2(up, h.x)
    for k in range(6):
        off = np.abs(np.sin(angle - np.pi / 6 - k * np.pi / 3) * round_)
        near = np.cos(angle - np.pi / 6 - k * np.pi / 3) > 0
        h.cut(near & (off < 0.6) & (round_ > r - 1) & (h.y > 8) & (h.y < length - 8))
    h.paint((np.abs(h.y - 8) < 2) & (round_ > r - 1.5), ORANGE)
    h.paint((np.abs(h.y - length + 8) < 2) & (round_ > r - 1.5), ORANGE)


def ridge(h, live, up, length, r):
    """The cables of a room, along its top, and the pipe beside them."""
    top = (h.y > 4) & (h.y < length - 4)
    h.put(top & (np.abs(h.x) < 6) & (up > r - 3) & (up < r + 1), DARK)
    h.paint(top & (np.abs(h.x) < 6) & (up > r - 3) & (h.y % 16 < 1.5), STEEL)
    for x in (-3.5, 3.5):
        live.put(top & (np.abs(h.x - x) < 0.6) & (up > r) & (up < r + 1) & (h.y % 16 > 2), CYAN)
    h.put(top & (np.hypot(h.x - 11, up - r + 2) < 1.8), COPPER)


def corridor():
    """A corridor: portholes on both sides, lights under its ceiling."""
    n, r = 80, 38.6
    h, round_, square, up = room(80, n)
    live, glass = room(80, n)[0], room(80, n)[0]
    shell(h, round_, square, up, n, r)
    opening(h, round_, square, n, r)
    ridge(h, live, up, n, r - 1)
    lining(h, live, square, up, 0, n)
    for s in (-1, 1):
        for at in (26, 54):
            porthole(h, glass, at, 4, round_, r, 7, s)
    h.cut(live.v > 0)
    return "corridor", {"hull": h, "live": live, "glass": glass}


def junction():
    """Where two corridors cross: open on four sides."""
    n, r = 80, 38.6
    h, round_, square, up = room(80, n)
    live, glass = room(80, n)[0], room(80, n)[0]
    cross = np.hypot(h.y - 40, up)
    wide = np.maximum(np.abs(h.y - 40), np.abs(up))
    h.put(((round_ < r) | (cross < r)) & (square > 24) & (wide > 24), WHITE)
    ball = np.sqrt(h.x**2 + (h.y - 40) ** 2 + up**2)
    h.paint((np.abs(np.abs(h.x) - np.abs(h.y - 40)) < 3) & (ball > 40), ORANGE)
    h.cut((np.abs(np.abs(h.x) - np.abs(h.y - 40)) < 0.7) & (ball > 52))
    opening(h, round_, np.maximum(square, 24.1 * (wide > 24)), n, r)
    for s in (-1, 1):
        band = (h.x * s > 36) & (wide > 24) & (cross < r + 0.6) & (cross > r - 6)
        h.put(band, DARK)
        bolts = ((np.arctan2(up, h.y - 40) / (2 * np.pi) * 20) % 1.0) < 0.3
        h.put((np.abs(h.x * s - 38) < 1) & (cross < r + 1.6) & (cross > r) & bolts, STEEL)
    # the floor, the ceiling, and a lamp in its middle
    floor = (up < -24) & (up > -25.5)
    h.paint(floor, DARK)
    h.paint(floor & ((h.x % 4 < 1) | (h.y % 4 < 1)), GREY)
    h.paint((up > 24) & (up < 25.5), PALE)
    h.paint((np.minimum(square, wide) < 25.5) & (np.abs(up) < 24), PALE)
    lamp = np.abs(np.maximum(np.abs(h.x), np.abs(h.y - 40)) - 14) < 1.4
    live.put(lamp & (up > 22.5) & (up < 24), WARM)
    h.put((np.hypot(h.x, h.y - 40) < 11) & (up > 36) & (up < 40), DARK)
    live.put((np.abs(np.hypot(h.x, h.y - 40) - 9) < 1) & (up > 39) & (up < 40), CYAN)
    h.cut(live.v > 0)
    return "junction", {"hull": h, "live": live, "glass": glass}


def curtain(side, length, ys):
    """The fields that hold the air across the openings at `ys`."""
    c, _, square, _ = room(side, length)
    for y in ys:
        c.put((np.abs(c.y - y) < 0.6) & (square < 24), CYAN)
    return c


def door(h, live, square, up, y0, y1):
    """The frame of an opening a curtain of air shuts: hazard stripes, and what throws it."""
    frame = (h.y > y0) & (h.y < y1) & (square > 24) & (square < 29)
    h.put(frame, INK)
    h.paint(frame & ((h.x + up + h.y) % 10 < 5), AMBER)
    live.put((np.abs(h.y - (y0 + y1) / 2) < 1.2) & (square > 23.4) & (square < 25), CYAN)


def airlock():
    """An airlock: a thick room between two curtains of air, striped."""
    n, r = 64, 38.6
    h, round_, square, up = room(80, n)
    live, glass = room(80, n)[0], room(80, n)[0]
    shell(h, round_, square, up, n, r)
    opening(h, round_, square, n, r)
    # four ribs outside, for the pumps between
    angle = np.arctan2(up, h.x)
    for k in range(4):
        a = np.pi / 4 + k * np.pi / 2
        near = (np.cos(angle - a) > 0) & (np.abs(np.sin(angle - a) * round_) < 7)
        h.put(near & (round_ < r + 1.4) & (round_ > r - 3) & (h.y > 12) & (h.y < 52), DARK)
        for y in (22, 42):
            at = (np.cos(a) * (r - 2), y, np.sin(a) * (r - 2) + AXIS)
            h.put(h.ball(at, 5) & (round_ < r + 3), COPPER if k % 2 else STEEL)
    lining(h, live, square, up, 12, 52)
    door(h, live, square, up, 0, 12)
    door(h, live, square, up, 52, 64)
    # its lamps: one at each end, over the opening
    for y0, y1 in ((11, 12), (52, 53)):
        live.put((h.y > y0) & (h.y < y1) & (np.abs(h.x) < 6) & (np.abs(up - 21) < 1.4), GREEN)
    h.cut(live.v > 0)
    return "airlock", {"hull": h, "live": live, "curtain": curtain(80, n, (8, 56))}


def docking_port():
    """The docking port: a collar, its three petals, and the latches between."""
    n, r = 32, 38.6
    h, round_, square, up = room(80, n)
    live = room(80, n)[0]
    h.put((round_ < r) & (square > 24) & (h.y < 18), WHITE)
    opening(h, round_, square, 18, r)
    h.paint((np.abs(h.y - 9) < 2) & (round_ > r - 1.5), ORANGE)
    h.put((round_ < 37) & (square > 24) & (h.y > 14) & (h.y < 28), DARK)
    h.put((round_ < 38) & (round_ > 33) & (h.y > 26), STEEL)
    angle = np.arctan2(up, h.x)
    for k in range(3):
        a = np.pi / 2 + 2 * np.pi * k / 3
        turn = np.cos(angle - a)
        h.put((turn > 0.9) & (round_ < 38) & (round_ > 34) & (h.y > 14) & (h.y < 31), ORANGE)
        h.put((turn < -0.97) & (round_ < 39) & (round_ > 33) & (h.y > 18) & (h.y < 30), AMBER)
    for k in range(12):
        a = np.pi / 12 + np.pi / 6 * k
        at = (np.cos(a) * 36, 24, np.sin(a) * 36 + AXIS)
        h.put(h.ball(at, 2.2), BRASS)
    live.put((np.abs(h.y - 20) < 1) & (round_ < 37.6) & (round_ > 36), CYAN)
    lining(h, live, square, up, 0, 16)
    door(h, live, square, up, 16, 32)
    h.cut(live.v > 0)
    return "docking_port", {"hull": h, "live": live, "curtain": curtain(80, n, (24,))}


def dome():
    """A dome of glass on a collar, to look out."""
    side, n, r = 112, 64, 55.0
    h, round_, square, up = room(side, n)
    live, glass = room(side, n)[0], room(side, n)[0]
    ball = np.hypot(round_, np.maximum(h.y - 10, 0) * 1.03)
    h.put((h.y < 14) & (round_ < r) & (square > 24), WHITE)
    h.put((h.y < 4) & (round_ < 40) & (square > 24), DARK)
    h.paint((h.y > 5) & (h.y < 9) & (round_ > r - 1.5), ORANGE)
    h.put((h.y > 11) & (h.y < 15) & (round_ < r + 0.8) & (round_ > r - 5), DARK)
    # its deck, level with the floor of what it is put on
    deck = (up < -24) & (ball < r - 1)
    h.put(deck, DARK)
    h.paint(deck & (up > -25.5) & ((h.x % 4 < 1) | (h.y % 4 < 1)), GREY)
    h.paint((h.y > 12.5) & (h.y < 14) & (round_ < r - 5), PALE)
    # the ribs and the panes between
    angle = np.arctan2(up, h.x)
    skin = (h.y > 14) & (ball < r) & (ball > r - 3)
    ribs = np.abs(np.sin(angle * 6) / 6 * round_) < 1.2
    for y in (30, 47):
        ribs |= np.abs(h.y - y) < 1.2
    ribs |= round_ < 7
    h.put(skin & ribs, GREY)
    h.put((ball < r + 0.8) & (ball > r - 1) & (h.y > 14) & ribs & (round_ > 7), WHITE)
    glass.put(skin & (ball > r - 2) & ~ribs & (h.v == 0), GLASS)
    live.put((h.y > 14) & (h.y < 15) & (np.abs(round_ - r + 5) < 0.8) & (up > -24), WARM)
    live.put((h.y > 1) & (h.y < 3) & (np.abs(square - 24.4) < 1), CYAN)
    h.cut(live.v > 0)
    h.cut(glass.v > 0)
    return "dome", {"hull": h, "live": live, "glass": glass}


def habitat():
    """The home of a station: a drum seven blocks wide, with its windows, its garden under the
    lamps, its lockers, and the screens of its air."""
    side, n, r = 112, 144, 55.0
    h, round_, square, up = room(side, n)
    live, glass = room(side, n)[0], room(side, n)[0]
    inside = (np.abs(h.x) < 40) & (up > -24) & (up < 40) & (round_ < 51) & (h.y > 16) & (h.y < 128)
    h.put((round_ < r) & (square > 24), WHITE)
    h.put((np.abs(h.y - 72) < 23) & (round_ < r + 0.2) & (round_ > r - 3), PALE)
    for y in (34, 49, 95, 110):
        h.cut((np.abs(h.y - y) < 0.6) & (round_ > r - 1))
    angle = np.arctan2(up, h.x)
    for k in range(8):
        a = np.pi / 8 + k * np.pi / 4
        line = (np.cos(angle - a) > 0) & (np.abs(np.sin(angle - a) * round_) < 0.6)
        h.cut(line & (round_ > r - 1) & (h.y > 6) & (h.y < 138))
    for y0, y1 in ((0, 6), (138, 144)):
        band = (h.y > y0) & (h.y < y1)
        h.put(band & (round_ < r + 0.8) & (round_ > r - 6), DARK)
        h.put(band & (square > 24) & (round_ < 39), DARK)
        bolts = ((angle / (2 * np.pi) * 28) % 1.0) < 0.3
        h.put((np.abs(h.y - (y0 + y1) / 2) < 1) & (round_ < 56) & (round_ > r) & bolts, STEEL)
    for y in (12, 132):
        h.paint((np.abs(h.y - y) < 2.5) & (round_ > r - 1.5), ORANGE)
    # blankets of foil under it, the cables over it
    h.paint((up < -38) & (round_ > r - 1.5) & (h.y > 18) & (h.y < 126), FOIL)
    top = (h.y > 8) & (h.y < 136)
    h.put(top & (np.abs(h.x) < 8) & (up > r - 4) & (up < r + 0.9), DARK)
    for x in (-5, 5):
        live.put(top & (np.abs(h.x - x) < 0.6) & (up > r) & (up < r + 0.9) & (h.y % 16 > 2), CYAN)
    h.cut(inside)
    # the walls, the floor, the ceiling
    near = np.zeros_like(inside)
    for axis in range(3):
        for step in (-1, 1):
            near |= np.roll(inside, step, axis)
    h.paint(near, PALE)
    h.paint(near & (np.abs(h.x) > 39) & (np.abs(up + 8) < 1.5), ORANGE)
    floor = near & (up < -24) & (up > -25.5)
    h.paint(floor, DARK)
    h.paint(floor & ((h.x % 4 < 1) | (h.y % 4 < 1)), GREY)
    # the windows: two wide ones a side
    for s in (-1, 1):
        for at in (46, 98):
            across, over = np.abs(h.y - at), np.abs(up - 6)
            there = h.x * s > 30
            frame = there & (across < 17) & (over < 13) & (across + over < 25)
            pane = there & (across < 14) & (over < 10) & (across + over < 20)
            h.put(frame & (round_ < r + 1) & (round_ > r - 4), DARK)
            h.cut(pane)
            bar = np.abs(across) < 0.9
            h.put(pane & bar & (round_ < r) & (round_ > r - 3), DARK)
            glass.put(pane & ~bar & (round_ < r - 1) & (round_ > r - 2.2), GLASS)
    # the garden, against the end wall: shelves of green under their lamps
    for s in (-1, 1):
        for shelf in (-20, -6):
            tray = (h.y > 16) & (h.y < 23) & (h.x * s > 26) & (h.x * s < 39)
            h.put(tray & (np.abs(up - shelf) < 1.5), WHITE)
            leaves = tray & (up > shelf + 1.5) & (up < shelf + 5 + 2 * np.sin(h.x * 1.7))
            h.put(leaves & ((h.x * 3 + h.y * 5) % 4 < 2.6), LEAF)
            live.put(tray & (np.abs(up - shelf - 10) < 0.6) & (h.y < 20), PINK)
    # the lockers and the screens at the other end
    for s in (-1, 1):
        locker = (h.y > 121) & (h.y < 128) & (h.x * s > 26) & (h.x * s < 40) & (np.abs(up + 2) < 18)
        h.put(locker & (round_ < 51), WHITE)
        h.paint(locker & (h.y < 122) & ((up + 2) % 12 < 1), DARK)
        h.paint(locker & (h.y < 122) & (np.abs(h.x * s - 37) < 0.6), ORANGE)
    h.put((h.y > 126) & (h.y < 128) & (np.abs(h.x) < 14) & (np.abs(up - 30) < 6), INK)
    for where, mat in gauges(live, up - 26, 6):
        live.put(where & (live.y > 125) & (live.y < 126.1) & (up > 26) & (up < 34), mat)
    # two long lamps on the ceiling
    for x in (-16, 16):
        lamp = (np.abs(h.x - x) < 3) & (up > 38) & (up < 40) & (h.y > 24) & (h.y < 120)
        live.put(lamp & (h.y % 32 > 3), WARM)
    h.cut(live.v > 0)
    h.cut(glass.v > 0)
    return "habitat", {"hull": h, "live": live, "glass": glass}


def truss():
    """A beam of a station: four rails and what braces them, a tray of cables inside."""
    h, live = Part((48, 96, 48)), Part((48, 96, 48))
    sq = np.maximum(np.abs(h.x), np.abs(h.z))
    for y0, y1 in ((0, 5), (91, 96)):
        h.put((h.y > y0) & (h.y < y1) & (sq < 23) & (sq > 14), DARK)
        h.put((h.y > y0 + 1) & (h.y < y1 - 1) & (sq < 15), GREY)
    for sx in (-1, 1):
        for sz in (-1, 1):
            h.put((np.abs(h.x - sx * 19.5) < 3) & (np.abs(h.z - sz * 19.5) < 3), WHITE)
            for y in (24, 48, 72):
                h.put(h.ball((sx * 19.5, y, sz * 19.5), 4.6), ORANGE)
    for k in range(4):
        y0, y1 = k * 24, k * 24 + 24
        s = 1 if k % 2 else -1
        for side in (-1, 1):
            h.put(h.tube((-19 * s, y0, side * 19.5), (19 * s, y1, side * 19.5), 1.5), STEEL)
            h.put(h.tube((side * 19.5, y0, 19 * s), (side * 19.5, y1, -19 * s), 1.5), STEEL)
        if k:
            for side in (-1, 1):
                h.put(h.tube((-19, y0, side * 19.5), (19, y0, side * 19.5), 1.5), GREY)
                h.put(h.tube((side * 19.5, y0, -19), (side * 19.5, y0, 19), 1.5), GREY)
    h.put(h.box(-5, 5, 2, 94, -3, 3), DARK)
    h.paint(h.box(-5, 5, 2, 94, -3, 3) & (h.y % 16 < 2), STEEL)
    for s in (-1, 1):
        live.put((np.abs(live.x) < 3) & (np.abs(live.z - s * 2.6) < 0.6) & (live.y > 5) & (live.y < 91), CYAN)
    h.cut(live.v > 0)
    return "truss", {"hull": h, "live": live}


def solar_array():
    """The solar array of a station: a boom, and six wide panels that slide out."""
    sx, n = 80, 224
    parts = {}
    h, live = Part((sx, n, 16)), Part((sx, n, 16))
    h.put(h.box(-8, 8, 0, 8, -7, 7), DARK)
    h.paint(h.box(-8, 8, 5, 7, -8, 8), ORANGE)
    h.put(h.cyl((0, 8, 0), (0, 26, 0), 4), STEEL)
    h.put(h.cyl((0, 14, 0), (0, 19, 0), 6), COPPER)
    h.put(h.box(-38, 38, 26, 32, -5, 5), WHITE)
    h.paint(h.box(-38, 38, 28, 30, -6, 6), ORANGE)
    live.put(live.box(-34, 34, 26.5, 27.5, 4, 6), CYAN)
    h.cut(live.v > 0)
    parts["hull"], parts["live"] = h, live
    for k in range(6):
        p = Part((sx, n, 16))
        y0, y1 = 32 + k * 32, 63 + k * 32
        p.put(p.box(-39, 39, y0, y1, -1, 1), WHITE)
        for s in (-1, 1):
            x0, x1 = sorted((s * 2, s * 37))
            cells = p.box(x0, x1, y0 + 2, y1 - 2, 0, 1.2)
            p.put(cells, SOLAR)
            p.paint(cells & (((p.x * s - 2) % 7 < 1) | ((p.y - y0 - 2) % 9 < 1)), GRID)
        p.put(p.box(-1.5, 1.5, y0, y1, -4, 1.5), STEEL)
        p.put(p.box(-39, 39, y0, y0 + 1.5, -2, 2), DARK)
        if k == 5:
            p.put(p.box(-39, 39, y1 - 2, y1, -2, 2), AMBER)
        parts[f"fold{k}"] = (p, (0, 32, 0))
    return "solar_array", parts


def radiator():
    """A radiator: white fins on two pipes, whose lines glow as the ship gets hot."""
    h, heat = Part((48, 128, 16)), Part((48, 128, 16))
    h.put(h.box(-14, 14, 0, 6, -6, 6), DARK)
    h.paint(h.box(-14, 14, 3, 5, -7, 7), ORANGE)
    for s in (-1, 1):
        h.put(h.cyl((s * 8, 4, 0), (s * 8, 124, 0), 2.6), COPPER)
    for k in range(5):
        y0, y1 = 9 + k * 23.4, 30 + k * 23.4
        h.put(h.box(-23, 23, y0, y1, -1, 1), WHITE)
        h.paint(h.box(-23, 23, y0, y1, -1, 1) & (np.abs(h.x) > 21), PALE)
        for x in (-15, 0, 15):
            heat.put(heat.box(x - 1, x + 1, y0 + 2, y1 - 2, -2, 2), HEATS[3])
    h.put(h.box(-12, 12, 122, 126, -3, 3), STEEL)
    heat.cut((np.abs(heat.z) < 1) | (h.v == COPPER.id))
    return "radiator", {"hull": h, "heat": heat}


def decoupler(side, r, name):
    """A ring that lets go: striped, with its charges and their red eyes."""
    h, live = Part((side, 16, side)), Part((side, 16, side))
    h.put((h.y < 16) & (h.r < r - 3), DARK)
    h.put(h.ring(0, 5, r - 6, r + 0.6), DARK)
    h.put(h.ring(11, 16, r - 6, r + 0.6), DARK)
    h.put(h.ring(5, 11, r - 6, r - 1), INK)
    h.paint(h.ring(5, 11, r - 3, r) & (((h.a * r / 6 + h.y / 6) % 2) < 1), AMBER)
    count = int(r / 5) // 2 * 2
    h.put((np.abs(h.y - 8) < 3.6) & (h.r < r + 1.8) & (h.r > r - 3) & h.sector(count, 5), STEEL)
    eyes = (np.abs(live.y - 8) < 1.2) & (live.r < r + 2.4) & (live.r > r) & live.sector(count, 2.2)
    live.put(eyes, RED)
    h.cut(live.v > 0)
    return name, {"hull": h, "live": live}


def solid_booster():
    """A solid booster, its nose against what it is put on: three segments and a bell."""
    n, r = 144, 22.0
    h, b = Part((48, n, 48)), Part((48, n, 48))
    t = np.clip(h.y / 34, 0, 1)
    nose = 7 + (r - 7) * np.sqrt(np.clip(1 - (1 - t) ** 2, 0, 1))
    body = h.y < 122
    h.put(body & (h.r < nose), WHITE)
    h.paint((h.y < 22) & (h.y > 4), ORANGE)
    h.paint(h.y < 3, DARK)
    for y in (38, 66, 94):
        h.put(h.ring(y - 2, y + 2, r - 3, r + 0.8), DARK)
        h.put(h.ring(y - 1, y + 1, r, r + 1.6) & h.sector(16, 2), STEEL)
    h.paint(h.ring(98, 102, r - 2, r + 1), ORANGE)
    h.paint(h.ring(43, 47, r - 2, r + 1), ORANGE)
    lettering(h, "RC-03", 0, 75, 2, INK, r - 9, hung=True)
    h.put(h.box(-4, 4, 36, 118, -r - 1.8, -r + 2), DARK)
    h.put(h.ring(114, 124, r - 4, r + 0.8), DARK)
    h.paint(h.ring(116, 122, r - 1, r + 1) & h.angular(12, 0.5), AMBER)
    for k in range(4):
        a = np.pi / 4 + np.pi / 2 * k
        at = ((r - 2) * np.cos(a), 112, (r - 2) * np.sin(a))
        h.put(h.tube(at, (at[0] * 0.8, 128, at[2] * 0.8), 2.4), GREY)
    heat = small_bell(b, 118, 17.5, 144, 8)
    heat.cut(heat.y < 124)
    h.cut(b.v > 0)
    h.cut(heat.v > 0)
    pivot = (0, 120, 0)
    return "solid_booster", {"hull": h, "bell": (b, pivot), "heat": (heat, pivot)}


def nuclear_engine():
    """The nuclear engine: a reactor whose core shines between its drums, and a long bell."""
    name, parts = engine(5, 9, (78, 7), 37.5, (26, 70, 15), (3, 28, 6), 40, 3, "nuclear_engine")
    h, live = parts["hull"], parts["live"]
    # the plate that shades the crew, and the drums that hold the fire of the core
    h.put(h.ring(14, 21, 0, 33), INK)
    h.paint(h.ring(16, 19, 31, 34) & h.angular(16, 0.5), AMBER)
    for k in range(8):
        a = np.pi / 4 * k + np.pi / 8
        foot, head = ((19 * np.cos(a), y, 19 * np.sin(a)) for y in (27, 66))
        h.put(h.cyl(foot, head, 4.4), STEEL if k % 2 else DARK)
    for y in (30, 46, 62):
        h.put(h.ring(y, y + 3, 14, 25), DARK)
    core = live.ring(28, 66, 14.5, 16.6)
    live.put(core & (h.v == 0) & ((live.y - 28) % 4 > 1), ATOM)
    h.cut(live.v > 0)
    parts["bell"][0].cut(live.v > 0)
    return name, parts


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


def maneuvering_ring(side, r, name):
    """A maneuvering ring: a graphite collar between two white lips, with a block of thrusters on
    each of its four sides, one mouth out and one to each side, and the light of its current."""
    n, big = 16, side > 60
    h, live, heat = Part((side, n, side)), Part((side, n, side)), Part((side, n, side))
    h.put(h.r < r - 5, DARK)
    h.put(h.ring(0, 4, r - 8, r + 0.4), WHITE)
    h.put(h.ring(12, 16, r - 8, r + 0.4), WHITE)
    h.put(h.ring(4, 12, r - 8, r - 2.4), INK)
    h.put(h.ring(4, 12, r - 3, r - 1) & h.angular(int(r * 0.8) // 4 * 4, 0.45), GREY)
    h.paint(h.ring(3, 4, r - 1, r + 1), ORANGE)
    h.paint(h.ring(12, 13, r - 1, r + 1), ORANGE)
    live.put(live.ring(7.4, 8.6, r - 2.4, r - 0.6), CYAN)
    wide, out, bell = (9, 4.6, 3.0) if big else (6, 3.0, 2.0)
    face = side / 2
    for k in range(4):
        a = np.pi / 2 * k
        c, d = round(np.cos(a)), round(np.sin(a))
        # along the radius, and across it
        far, aside = h.x * c + h.z * d, h.z * c - h.x * d
        block = (far > r - 7) & (far < face - 0.4) & (np.abs(aside) < wide) & (np.abs(h.y - 8) < 7)
        live.cut(block)
        h.put(block, ORANGE)
        h.paint(block & (np.abs(h.y - 8) > 5.4), DARK)
        h.paint(block & (np.abs(aside) > wide - 1.4) & (far > face - 2), DARK)
        # its mouths: out, up and down the hull, and to both sides
        mouths = [
            (np.hypot(aside, h.y - 8), far > face - out, far > face - 1.4),
            (np.hypot(aside, far - (face - 4)), h.y > 16 - out * 0.8, h.y > 14.6),
            (np.hypot(aside, far - (face - 4)), h.y < out * 0.8, h.y < 1.4),
            (np.hypot(h.y - 8, far - (face - 4)), np.abs(aside) > wide - out * 0.8, np.abs(aside) > wide - 1.4),
        ]
        for off, deep, lip in mouths:
            h.put(block & (off < bell + 1.3) & deep, STEEL)
            h.cut(block & (off < bell) & lip)
            h.paint(block & (off < bell) & deep, BURNT)
            heat.put(block & (off < bell - 0.9) & deep & (h.v == BURNT.id), CYAN)
    h.cut(live.v > 0)
    h.cut(heat.v > 0)
    return name, {"hull": h, "live": live, "heat": heat}


def cargo_hold():
    """The cargo hold: a round section whose four sides are doors of orange ribs, with the light of
    its lock on each."""
    h, live = round_hull(80, 64, 37.5, (), raceway=False)
    h.put(h.ring(0, 2, 0, 34), DARK)
    h.put(h.ring(62, 64, 0, 34), DARK)
    h.paint(h.ring(5, 8, 35, 39), ORANGE)
    h.paint(h.ring(56, 59, 35, 39), ORANGE)
    for k in range(4):
        a = np.pi / 2 * k
        c, d = round(np.cos(a)), round(np.sin(a))
        far, aside = h.x * c + h.z * d, h.z * c - h.x * d
        door = (far > 27) & (far < 38.6) & (np.abs(aside) < 17) & (h.y > 10) & (h.y < 54)
        h.put(door, GREY)
        h.paint(door & (far > 37) & (h.y % 8 < 4), PALE)
        edge = (np.abs(aside) > 15) | (h.y < 12) | (h.y > 52)
        h.put(door & edge, DARK)
        h.put((far > 27) & (far < 39.6) & edge & (np.abs(aside) < 17) & (h.y > 10) & (h.y < 54), DARK)
        seam = door & (np.abs(aside) < 0.8)
        h.paint(seam, INK)
        # the handle, its lock, and a light over it
        h.put((far > 37) & (far < 39.8) & (np.abs(np.abs(aside) - 4) < 1) & (h.y > 25) & (h.y < 37), ORANGE)
        live.put((far > 37) & (far < 39.4) & (np.abs(aside) < 6) & (np.abs(h.y - 46.5) < 1), CYAN)
    h.cut(live.v > 0)
    return "cargo_hold", {"hull": h, "live": live}


def connector():
    """The connector: a yellow collar round a dark mouth, its four guides, the sockets of the power
    and of the pipes, and the ring that tells what it does."""
    side, n, r = 48, 16, 22.6
    h, live = Part((side, n, side)), Part((side, n, side))
    h.put((h.y < 4) & (h.r < r), DARK)
    h.put(h.ring(2, 11, r - 5, r), WHITE)
    h.paint(h.ring(5, 8, r - 1, r + 1) & h.angular(16, 0.5), INK)
    h.put(h.ring(9, 13, r - 8, r - 1), AMBER)
    h.paint(h.ring(9, 13, r - 8, r - 1) & h.angular(8, 0.16, np.pi / 8), INK)
    h.put((h.y < 8) & (h.r < r - 7), INK)
    # the guides that centre the one in front
    for k in range(4):
        a = np.pi / 4 + np.pi / 2 * k
        at = (np.cos(a) * 18, 12, np.sin(a) * 18)
        h.put(h.tube(at, (at[0] * 0.94, 16, at[2] * 0.94), 2.6, 1.6), STEEL)
    # a wide pipe for the items, four pins for the power, two valves for the ergol
    h.put(h.ring(6, 11, 5, 8), STEEL)
    h.cut(h.ring(7, 16, 0, 5))
    for k in range(4):
        a = np.pi / 2 * k
        h.put(h.tube((np.cos(a) * 11.5, 6, np.sin(a) * 11.5), (np.cos(a) * 11.5, 12, np.sin(a) * 11.5), 1.5), COPPER)
    live.put(live.ring(12, 13.4, r - 5, r - 3.4), CYAN)
    h.cut(live.v > 0)
    return "connector", {"hull": h, "live": live}


# the engines and the parts of one block: their items have their pictures already
SMALL = [nozzle, maneuvering, small_tank, gear, small_ion]

MODELS = [
    lambda: engine(5, 7, (46, 8), 37.5, (20, 42, 12), (4, 25, 7.5), 32, 4, "heavy_engine"),
    lambda: engine(3, 4, (27, 5), 22.0, (12, 24, 7.5), (2, 15, 4.6), 20, 3, "main_engine"),
    ion_drive, tank, slim_tank, service, capsule, nose_cone, cockpit_nose, wing, leg, solar_wing,
    nuclear_engine, solid_booster,
    lambda: decoupler(80, 37.5, "decoupler"), lambda: decoupler(48, 22.0, "slim_decoupler"),
    corridor, junction, airlock, dome, habitat, docking_port, truss, solar_array, radiator,
    lambda: maneuvering_ring(80, 37.5, "maneuvering_ring"),
    lambda: maneuvering_ring(48, 22.0, "slim_maneuvering_ring"),
    cargo_hold, connector,
]

# how many of them, the last, came after the small ones
ADDED = 4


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


def gantry():
    """The gantry's three textures: its side, its top and its front, where a ship comes out."""
    rng = np.random.default_rng(11)
    side = np.zeros((16, 16, 3)) + DARK.colour
    top, front = side.copy(), side.copy()
    rows, cols = np.indices((16, 16))
    edge = np.minimum.reduce([rows, 15 - rows, cols, 15 - cols])
    for img in (side, top, front):
        img[edge == 0] = STEEL.colour * 0.8
    # a lattice on the sides
    brace = (np.abs(rows - cols) < 1) | (np.abs(rows + cols - 15) < 1)
    side[brace & (edge > 0)] = ORANGE.colour
    side[(edge == 1)] = WHITE.colour * 0.85
    # a plate on the top, with the four feet of a ship
    top[edge == 1] = AMBER.colour
    top[(edge == 1) & ((rows + cols) % 4 < 2)] = INK.colour
    for y, x in ((5, 5), (5, 10), (10, 5), (10, 10)):
        top[y, x] = CYAN.colour
    # a screen with a rocket drawn on it
    front[2:11, 2:14] = INK.colour
    for y, (a, b) in enumerate(((7, 9), (7, 9), (6, 10), (6, 10), (6, 10), (5, 11), (5, 7), (9, 11))):
        front[2 + min(y, 6), a:b] = CYAN.colour if y < 6 else ORANGE.colour
    front[12, 3:13:2] = AMBER.colour
    front[13, 2:14] = WHITE.colour * 0.8
    for name, img in (("", side), ("Top", top), ("Front", front)):
        img *= 1 + rng.uniform(-0.05, 0.05, (16, 16, 1))
        pixels = (img.clip(0, 1) * 255).astype(np.uint8)
        Image.fromarray(pixels, "RGB").save(TEXTURES / f"blocks/ShipGantry{name}.png")


def base_blocks():
    """The pipe and the accumulator of a base."""
    rng = np.random.default_rng(13)
    rows, cols = np.indices((16, 16))
    edge = np.minimum.reduce([rows, 15 - rows, cols, 15 - cols])

    def save(name, img, folder="blocks"):
        img = img * (1 + rng.uniform(-0.05, 0.05, (16, 16, 1)))
        pixels = (img.clip(0, 1) * 255).astype(np.uint8)
        Image.fromarray(pixels, "RGB").save(TEXTURES / f"{folder}/{name}.png")

    # a white pipe, its two copper lines and its collars
    pipe = np.zeros((16, 16, 3)) + WHITE.colour * 0.92
    pipe[:, [4, 11]] = DARK.colour
    pipe[:, [5, 10]] = WHITE.colour * 0.75
    pipe[:, 7:9] = ORANGE.colour
    pipe[[0, 15, 4, 11], :] = STEEL.colour * 0.85
    save("Pipe", pipe)
    icon = np.zeros((16, 16, 4))
    body = (np.abs(rows + cols - 15) < 4) & (np.abs(rows - cols) < 13)
    icon[body, :3] = WHITE.colour * 0.92
    icon[body & (np.abs(rows + cols - 15) == 3), :3] = DARK.colour
    icon[body & (np.abs(rows + cols - 15) < 1), :3] = ORANGE.colour
    icon[body & (np.abs(np.abs(rows - cols) - 11) < 2), :3] = STEEL.colour
    icon[body, 3] = 1
    Image.fromarray((icon.clip(0, 1) * 255).astype(np.uint8), "RGBA").save(TEXTURES / "items/Pipe.png")
    # a bank of cells in a frame, with a gauge of four bars on the front
    side = np.zeros((16, 16, 3)) + DARK.colour
    side[edge == 0] = AMBER.colour * 0.9
    side[(edge > 1) & (cols % 4 < 2)] = GREY.colour
    side[(edge > 1) & (rows == 3)] = COPPER.colour
    side[(edge > 1) & (rows == 12)] = COPPER.colour
    save("Accumulator", side)
    top = np.zeros((16, 16, 3)) + DARK.colour
    top[edge == 0] = AMBER.colour * 0.9
    for y in (4, 10):
        for x in (4, 10):
            top[y : y + 2, x : x + 2] = COPPER.colour
    top[7:9, 2:14] = INK.colour
    save("AccumulatorTop", top)
    for bars in range(5):
        front = side.copy()
        front[2:14, 4:12] = INK.colour
        for bar in range(4):
            y = 11 - bar * 3
            front[y : y + 2, 5:11] = CYAN.colour if bar < bars else DARK.colour
        save(f"AccumulatorFront{bars}", front)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    base_blocks()
    crate().save(TEXTURES / "blocks/ShipCrate.png")
    gantry()
    only = set(sys.argv[1:])
    for i, make in enumerate(MODELS + SMALL):
        name, parts = make()
        if only and name not in only:
            continue
        pascal = "".join(word.capitalize() for word in name.split("_"))
        down = name in ("heavy_engine", "main_engine", "ion_drive", "nuclear_engine", "solid_booster")
        if i < len(MODELS):
            # the rooms are seen by the side they are walked through
            icon(parts, name == "landing_leg", down).save(TEXTURES / f"items/{pascal}.png")
        # the grain of a model goes by its rank: those added since stand after the small ones
        added = len(MODELS) - ADDED
        rank = i if i < added else i - ADDED if i >= len(MODELS) else i + len(SMALL)
        triangles, atlas = write_glb(OUT / f"{name}.glb", parts, rank + 1)
        size = (OUT / f"{name}.glb").stat().st_size // 1024
        print(f"{name}: {triangles} triangles, atlas {atlas}, {size} KiB")


if __name__ == "__main__":
    main()
