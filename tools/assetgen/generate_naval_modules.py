"""Builds the voxel models of the naval modules (`docs/rfcs/ship-modules.md`, Boats and Big
ships): the hulls of four widths (bow, section, stern), the helm seat, the wheelhouse, the cabin,
the outboard motor, the screw and its rudder, the funnel, the mast and its sail, the bowsprit and
its foresails, the lifeboat and the windlass, the great ships' deck of cabins, bridge, deck crane
and stern ramp, the trawler's gallows, and the submarine's pressure hulls, ballast tank, conning
tower, stern, searchlight and diving bell, each
spanning one block or several, at a sixteenth of a block. Navy topsides over a white boot stripe
and a red bottom, teak decks with their seams, varnished rails, white superstructures, brass and
chrome, and the red, green and white lights of a ship under way. Deterministic.

The paints a livery changes are materials of their own, each in a slot (`Mat.paint`): the
topsides of a hull (1), its boot stripe (2), the seams of the planks of a small hull's topsides
(3), the walls of a deckhouse, a wheelhouse, a funnel or a lifeboat (4) and their trim (5). The
game reads them by these numbers (`crates/client/src/vehicles/livery.rs`); the rest keeps its
colours whatever the livery: decks, rails, antifouling, glass, brass, roofs.

A model's frame is `ship_modules.voxel`'s: `y` out of the block the module is put against, from its
mount at `y = 0`, the core's cell centred on the axis. A hull is put out of a side, `z` up, its
deck at `z = 8` (the top of the core's row). A fitting is put on a deck, `y` up, `z` toward the
bow. The nodes are read by name by `crates/client/src/vehicles/modules.rs`: `hull` stands still,
`glass` is glass, `live` glows, `spin` turns about its `y`, `rudder` and `swivel` about their `z`,
`boom`, `sheet` and `sail` about its `y` (the mast), the sail bellying toward its `x` and furling
toward its pivot, `jib` and `staysail` about their stays, `pennant` streams downwind, a ramp's
`flap` turns about its hinge, and a crane's `slew` and `arm` slew and luff, its `cable` stretches
down to its `hook`, which carries its `load`, a trawl's `net` streams aft once shot, and a
lifeboat's `boat` is hidden once lowered. A conning tower's `hatch` swings about its hinge, a
diving bell's `dive_bell` goes down by its depth and its `dive_cable` stretches down to it.

Usage (from the repository root): just assetgen run naval_modules
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))

from generate_ship_modules import icon  # noqa: E402
from ship_modules.voxel import Mat, Part, write_glb  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / "assets" / "models" / "ship"
TEXTURES = OUT.parents[1] / "graphics" / "base_textures"

NAVY = Mat("1d3354", 0.04, rough=0.32, wear=0.1)
NAVY_DEEP = Mat("15263f", 0.05, rough=0.35, wear=0.1)
ANTIFOUL = Mat("8f2a22", 0.07, rough=0.75, wear=0.08)
HULL_WHITE = Mat("eeece5", 0.035, rough=0.3, wear=0.12)
CREAM = Mat("e4dcc8", 0.04, rough=0.5, wear=0.12)
TEAK = Mat("b07c45", 0.13, rough=0.7, wear=0.1)
TEAK_DARK = Mat("8c5e32", 0.12, rough=0.72, wear=0.1)
CAULK = Mat("2b2119", 0.06, rough=0.9, wear=0.0)
VARNISH = Mat("5f2b15", 0.09, rough=0.22, wear=0.18)
MAHOGANY = Mat("6b2f14", 0.1, rough=0.18, wear=0.12)
PALE_SEAM = Mat("c29a6a", 0.03, rough=0.5, wear=0.0)
SPAR = Mat("b98a52", 0.08, rough=0.3, wear=0.15)
BRASS = Mat("d2a54c", 0.1, rough=0.32, metal=0.6, wear=0.3)
BRONZE = Mat("b06f38", 0.12, rough=0.35, metal=0.65, wear=0.25)
CHROME = Mat("c9ced5", 0.05, rough=0.18, metal=0.7, wear=0.2)
STEEL = Mat("7d838b", 0.08, rough=0.45, metal=0.45, wear=0.22)
GRAPHITE = Mat("33373d", 0.07, rough=0.55, metal=0.2, wear=0.2)
RUBBER = Mat("222326", 0.06, rough=0.9, wear=0.05)
GLASS = Mat("1b3a48", 0.06, rough=0.06, metal=0.1, wear=0.05)
SAILCLOTH = Mat("f2eee2", 0.035, rough=0.85, wear=0.03)
SEAM = Mat("d8d1bf", 0.03, rough=0.85, wear=0.0)
ROPE = Mat("cdb88c", 0.12, rough=0.95, wear=0.05)
ORANGE = Mat("f26a1b", 0.05, rough=0.5, wear=0.12)
RED_PAINT = Mat("b8322a", 0.05, rough=0.45, wear=0.12)
BLACK = Mat("1c1d20", 0.05, rough=0.6, wear=0.1)
CUSHION = Mat("e9e4d6", 0.06, rough=0.85, wear=0.08)
SCREEN = Mat("0f1a20", 0.04, rough=0.1, wear=0.0)
PORT = Mat("ff2a1e", glow=1.0, wear=0)
STARBOARD = Mat("2bff6a", glow=1.0, wear=0)
MASTHEAD = Mat("fff1cf", glow=1.0, wear=0)
LAMP = Mat("ffc27a", glow=0.85, wear=0)
DIAL = Mat("7fe8ff", glow=0.7, wear=0)
# the paints of the liveries, in their slots: as built, navy topsides (varnished mahogany on the
# small hulls) over a white boot stripe, white houses with a navy foot, a funnel's red band
TOPSIDES = Mat("1d3354", 0.04, rough=0.32, wear=0.1, paint=1)
TOPSIDES_WOOD = Mat("6b2f14", 0.1, rough=0.18, wear=0.12, paint=1)
BOOT = Mat("efede6", 0.03, rough=0.35, wear=0.05, paint=2)
TOPSIDES_SEAM = Mat("c29a6a", 0.03, rough=0.5, wear=0.0, paint=3)
HOUSE = Mat("eeece5", 0.035, rough=0.3, wear=0.12, paint=4)
TRIM = Mat("1d3354", 0.04, rough=0.32, wear=0.1, paint=5)
FUNNEL_BAND = Mat("b8322a", 0.05, rough=0.45, wear=0.12, paint=5)

# the waterline over the keel of each width, in voxels: where the boot stripe is painted
WATERLINE = {3: 10, 5: 18, 7: 21, 9: 38}
# how high the bulwark stands over the deck amidships, and how much it rises toward the bow
BULWARK = {3: 0, 5: 5, 7: 7, 9: 8}
SHEER = {3: 3, 5: 6, 7: 9, 9: 10}


def pivoted(part, pivot):
    """A part drawn about its own origin, moved to `pivot` of the module's frame, about which the
    client turns it."""
    part.origin = part.origin - np.array(pivot, float)
    return part, tuple(float(k) for k in pivot)


class _View:
    """A grid of voxels seen along another axis, for an icon."""

    def __init__(self, v):
        self.v = v


def side_icon(parts, order):
    """The icon of a model seen from its side: `order` turns its axes to (across the picture, up
    the picture, toward the eye)."""
    views = {}
    for name, part in parts.items():
        part = part[0] if isinstance(part, tuple) else part
        views[name] = _View(part.v.transpose(order))
    return icon(views, False, False)


def hull_part(width, length, height, top=16, side=3, bottom=6, ahead=0, behind=0):
    """An empty grid around a hull `width` blocks wide, `length` long and `height` high, whose deck
    is at `z = 8`, with room above it, aside, under the keel, and beyond its ends."""
    sx = width * 16 + 2 * side
    sz = height * 16 + bottom + top
    origin = (sx / 2, behind, height * 16 - 8 + bottom)
    return Part((sx, length * 16 + ahead + behind, sz), origin)


def section(p, width, height, plan, keel_rise):
    """The solid of a hull: its half-width at the deck along `y` is `plan`, narrowed toward the
    keel by its bilge, its keel lifted by `keel_rise` along `y`. Returns the mask, and how deep
    each voxel is from the deck over the depth of the hull, 0 to 1."""
    depth = (8 - p.z) / (height * 16)
    full = width * 8
    if width == 3:
        # a planing hull: a V that flattens
        shape = 1 - 0.55 * depth**1.4
    elif width == 5:
        # a round bilge
        shape = 1 - 0.5 * depth**2.6
    else:
        # a ship: wall-sided, its bilge turned at the bottom
        shape = 1 - 0.45 * depth**5
    hw = plan * shape
    bottom = 8 - height * 16 + keel_rise
    solid = (np.abs(p.x) < hw) & (p.z < 8) & (p.z > bottom)
    keel = (np.abs(p.x) < 1.5) & (p.z <= bottom) & (p.z > bottom - 2.5) & (plan > full * 0.2)
    return solid, keel, depth


def paint_hull(p, solid, keel, width, height, keel_rise, water=None):
    """Topsides, the boot stripe at the waterline (`water`, else the one of the width's solid
    hulls), the bottom, the keel."""
    p.put(solid, TOPSIDES_WOOD if width == 3 else TOPSIDES)
    if width == 3:
        p.paint(solid & ((np.floor(p.z) % 5) == 0) & (p.z > -2), TOPSIDES_SEAM)
    if water is None:
        water = 8 - height * 16 + WATERLINE[width]
    p.paint(solid & (p.z < water + 1.5) & (p.z > water - 0.5), BOOT)
    p.paint(solid & (p.z <= water - 0.5), ANTIFOUL)
    p.put(keel, ANTIFOUL)
    # a rubbing strake just under the deck, and a gold cove line under it
    edge = solid & ~(np.roll(solid, 2, 0) & np.roll(solid, -2, 0))
    if width == 3:
        p.paint(edge & (p.z > 6.2), CHROME)
    else:
        p.paint(edge & (p.z > 2) & (p.z < 6), RUBBER)
        p.paint(edge & (p.z > 0.2) & (p.z < 1.2), BRASS)
    return water


def deck(p, solid, width, plan):
    """Teak planks along the hull, black seams between them, a varnished covering board at the
    edge and a king plank down the middle."""
    top = solid & (p.z > 6)
    if width == 3:
        p.paint(top, MAHOGANY)
        p.paint(top & ((np.floor(p.x) % 5) == 0), PALE_SEAM)
        p.paint(top & (np.abs(p.x) < 1), PALE_SEAM)
        return
    p.paint(top, TEAK)
    p.paint(top & ((np.floor(p.x) % 4) == 0), CAULK)
    # butts of the planks, staggered
    butt = ((np.floor(p.y) + 7 * np.floor(p.x / 4)) % 37) == 0
    p.paint(top & butt, CAULK)
    p.paint(top & ((np.floor(p.x / 4) + np.floor(p.y / 9)) % 5 == 0) & ((np.floor(p.x) % 4) != 0), TEAK_DARK)
    p.paint(top & (np.abs(p.x) < 2), TEAK_DARK)
    margin = top & (np.abs(p.x) > plan - 3)
    p.paint(margin, VARNISH)


def bulwark(p, width, plan, rise, opening=False):
    """A bulwark along the deck's edge, rising toward the bow, its cap rail varnished, freeing ports
    at its foot; on the small hulls, a varnished gunwale and a chrome rail on stanchions."""
    h = BULWARK[width] + rise
    inside = np.abs(p.x) < plan
    if width == 3:
        # a runabout has no rail: a chrome strip on its gunwale
        p.put(inside & (np.abs(p.x) > plan - 1.2) & (p.z >= 8) & (p.z < 8.8), CHROME)
        return
    wall = inside & (np.abs(p.x) > plan - 2) & (p.z >= 8) & (p.z < 8 + h)
    p.put(wall, HULL_WHITE if width >= 7 else TOPSIDES)
    cap = (np.abs(p.x) < plan + 0.6) & (np.abs(p.x) > plan - 2.6) & (p.z >= 8 + h) & (p.z < 9.5 + h)
    p.put(cap, VARNISH if width == 5 else HULL_WHITE)
    if width >= 7:
        # a chrome rail over the white bulwark of a ship
        p.put(inside & (np.abs(p.x) > plan - 1.2) & (np.abs(p.z - (14 + h)) < 0.6), CHROME)
        p.put(inside & (np.abs(p.x) > plan - 1.2) & (p.z > 8 + h) & (p.z < 14 + h) & ((np.floor(p.y) % 10) == 4), CHROME)
    ports = wall & (p.z < 10) & ((np.floor(p.y) % 16) > 5) & ((np.floor(p.y) % 16) < 11)
    p.cut(ports)


def portholes(p, plan, z, every, start, r=2.2):
    """Round portholes in brass rims along both sides at height `z`."""
    for y in np.arange(start, p.size[1] - p.origin[1], every):
        for s in (-1, 1):
            d = np.hypot(p.y - y, p.z - z)
            band = (np.abs(p.x * s - plan) < 1.5) & (p.x * s > 0)
            p.paint(band & (d < r + 1.2), BRASS)
            p.paint(band & (d < r), GLASS)


def cleat(p, x, y, z, along=True, mat=None):
    """A cleat, or a pair of bollards on a ship."""
    mat = mat or CHROME
    if along:
        p.put(p.box(x - 1, x + 1, y - 3, y + 3, z, z + 1.5), mat)
        p.put(p.box(x - 1, x + 1, y - 1, y + 1, z - 0.5, z + 1.5), mat)
    else:
        for dy in (-2.5, 2.5):
            p.put(p.cyl((x, y + dy, z - 1), (x, y + dy, z + 3), 1.6), mat)
            p.put(p.cyl((x, y + dy, z + 2.5), (x, y + dy, z + 3.4), 2.2), mat)


def bow_plan(y, width, length):
    full = width * 8
    t = np.clip(y / (length * 16), 0, 1)
    return full * np.clip(1 - t**2.0, 0, 1) ** 0.62


def bow(width, length, height, name):
    """The bow: the hull narrows to a raked stem, its forefoot rises, its bulwark sweeps up; an
    anchor in its hawse, the red and green lights on its shoulders, a pulpit or a fairlead."""
    over = 6
    p = hull_part(width, length, height, top=16 + SHEER[width], ahead=over)
    live, glass = Part(p.v.shape, p.origin), Part(p.v.shape, p.origin)
    n = length * 16
    # the stem rakes forward as it rises: a voxel at height z reaches this far
    rake = (p.z - (8 - height * 16)) / (height * 16) * over
    plan = bow_plan(p.y - rake, width, length)
    plan = np.where(p.y - rake < n, plan, 0)
    t = np.clip(p.y / n, 0, 1)
    keel_rise = np.clip((t - 0.35) / 0.65, 0, 1) ** 1.8 * (height * 16 - 4)
    solid, keel, depth = section(p, width, height, plan, keel_rise)
    paint_hull(p, solid, keel, width, height, keel_rise)
    deck(p, solid, width, plan)
    rise = (np.clip(p.y / n, 0, 1) ** 2) * SHEER[width]
    bulwark(p, width, plan, rise)
    # the stem: a varnished or chrome stem band
    stem = solid & (plan < 3.5) & (plan > 0)
    p.paint(stem, CHROME if width == 3 else BRASS)
    full = width * 8
    if width == 3:
        # a chrome pulpit at the bow, a navigation light on each side of it
        for s in (-1, 1):
            y0 = n * 0.5
            p.put(p.tube((s * full * 0.55, y0, 15), (0, n - 4, 15), 0.7), CHROME)
            p.put(p.cyl((s * full * 0.55, y0, 8), (s * full * 0.55, y0, 15), 0.7), CHROME)
        p.put(p.cyl((0, n - 5, 8), (0, n - 5, 15.5), 0.8), CHROME)
        live.put(live.box(1, 3, n * 0.45, n * 0.45 + 3, 9, 11), STARBOARD)
        live.put(live.box(-3, -1, n * 0.45, n * 0.45 + 3, 9, 11), PORT)
        p.put(p.box(-3.5, 3.5, n * 0.45 - 0.5, n * 0.45 + 3.5, 8, 9), CHROME)
        cleat(p, 0, n * 0.3, 8)
    else:
        # the anchor in its hawse pipe on both bows
        ya = n * 0.6
        for s in (-1, 1):
            x0 = bow_plan(ya, width, length)
            hawse = (np.abs(p.y - ya) < 3) & (np.abs(p.z - 2) < 3) & (np.abs(p.x * s - x0 * 0.95) < 2.5)
            p.paint(solid & hawse, BLACK)
            shank = (np.abs(p.y - ya) < 1.2) & (p.z < 2) & (p.z > -8) & (np.abs(p.x * s - x0 * 0.97) < 1.3)
            p.put(shank, STEEL)
            flukes = (np.abs(p.z + 8) < 1.3) & (np.abs(p.y - ya) < 4.5) & (np.abs(p.x * s - x0 * 0.97) < 1.3)
            p.put(flukes, STEEL)
            # the lights on the shoulders of the bulwark, red to port, green to starboard
            yl = n * 0.32
            xl = bow_plan(yl, width, length)
            hb = 8 + BULWARK[width] + SHEER[width] * 0.32**2
            box = (np.abs(p.y - yl) < 2.5) & (np.abs(p.x * s - xl + 1) < 2) & (p.z > hb + 1.5) & (p.z < hb + 4.5)
            p.put(box & (p.x * s > 0), BLACK)
            # model +x is starboard on a bow (it faces ahead)
            light = (np.abs(p.y - yl - 0.5) < 1.8) & (np.abs(p.x * s - xl - 1.2) < 0.8) & (p.z > hb + 2) & (p.z < hb + 4)
            live.put(light & (p.x * s > 0), STARBOARD if s > 0 else PORT)
        # a fairlead and two bollards on the foredeck
        for s in (-1, 1):
            cleat(p, s * full * 0.45, n * 0.2, 8, along=False, mat=STEEL if width >= 7 else CHROME)
        if width >= 7:
            # a jack staff with its flag at the stem
            p.put(p.cyl((0, n - 6, 8), (0, n - 6, 34), 0.8), HULL_WHITE)
            flag = p.box(-0.5, 0.5, n - 5, n + 6, 26, 33)
            p.put(flag, ORANGE)
            p.paint(flag & (p.z > 28.5) & (p.z < 30.5), HULL_WHITE)
    p.cut(live.v > 0)
    return name, {"hull": p, "live": live, "glass": glass}


def hull_section(width, length, height, name):
    """A length of hull with straight sides: portholes, the deck, a hatch on the larger."""
    p = hull_part(width, length, height)
    live = Part(p.v.shape, p.origin)
    plan = np.full(p.v.shape, width * 8.0)
    plan = np.where((p.y >= 0) & (p.y < length * 16), plan, 0)
    solid, keel, depth = section(p, width, height, plan, 0)
    paint_hull(p, solid, keel, width, height, 0)
    deck(p, solid, width, plan)
    bulwark(p, width, plan, 0)
    full = width * 8
    if width == 5:
        portholes(p, full, -3, 16, 8)
        cleat(p, full - 4, length * 8, 8)
        cleat(p, -full + 4, length * 8, 8)
    if width == 7:
        portholes(p, full, -5, 12, 6, r=2.0)
        portholes(p, full, -17, 24, 12, r=1.6)
        # a steel hatch coaming amidships, its covers in sections
        hatch = p.box(-18, 18, 6, length * 16 - 6, 7, 10)
        p.put(hatch, STEEL)
        p.paint(hatch & (p.z > 8.5), GRAPHITE)
        p.paint(hatch & (p.z > 8.5) & ((np.floor(p.y) % 12) == 0), STEEL)
        for s in (-1, 1):
            cleat(p, s * (full - 5), 8, 8, along=False, mat=STEEL)
    if width == 9:
        # two rows of portholes over the waterline, a bollard on each side; the deck clear, for
        # cars and cabins
        portholes(p, full, -2, 12, 6, r=2.0)
        portholes(p, full, -11, 12, 12, r=1.8)
        for s in (-1, 1):
            cleat(p, s * (full - 5), length * 8, 8, along=False, mat=STEEL)
    p.cut(live.v > 0)
    return name, {"hull": p, "live": live}


def stern(width, length, height, name):
    """The stern: the run of the hull rises to a broad transom with its name board, the stern
    light and the ensign; a swim platform on the small hulls."""
    over = 2
    p = hull_part(width, length, height, behind=0, ahead=over + (6 if width == 3 else 0))
    live = Part(p.v.shape, p.origin)
    n = length * 16
    t = np.clip(p.y / n, 0, 1)
    full = width * 8
    # a little tuck toward the transom, which rakes aft as it rises
    rake = (p.z - (8 - height * 16)) / (height * 16) * over
    plan = full * (1 - 0.08 * t**2)
    # the quarters are rounded into the transom
    r = {3: 6.0, 5: 12.0, 7: 16.0, 9: 20.0}[width]
    into = p.y - (n + rake - r)
    plan = np.where(into > 0, plan - r + np.sqrt(np.clip(r * r - into**2, 0, None)), plan)
    plan = np.where(p.y < n + rake, plan, 0)
    keel_rise = t**2 * (4 if width > 3 else 1)
    solid, keel, depth = section(p, width, height, plan, keel_rise)
    paint_hull(p, solid, keel, width, height, keel_rise)
    deck(p, solid, width, plan)
    bulwark(p, width, plan, 0)
    if width > 3:
        h = BULWARK[width]
        aft_wall = (np.abs(p.x) < plan) & (p.y > n + rake - 2) & (p.y < n + rake) & (p.z >= 8) & (p.z < 8 + h)
        p.put(aft_wall, HULL_WHITE if width >= 7 else TOPSIDES)
        p.put((np.abs(p.x) < plan + 0.6) & (p.y > n + rake - 2.6) & (p.y < n + rake + 0.6) & (p.z >= 8 + h) & (p.z < 9.5 + h), VARNISH if width == 5 else HULL_WHITE)
    # the transom: varnished on the small, its edge banded
    face = solid & (p.y > n + rake - 2)
    if width == 3:
        p.paint(face & (p.z > -1), VARNISH)
        # a swim platform of teak on brackets
        plat = p.box(-full + 3, full - 3, n + 1, n + 7, -4, -1.5)
        p.put(plat, TEAK)
        p.paint(plat & ((np.floor(p.x) % 4) == 0), CAULK)
        live.put(live.box(-1, 1, n + 1, n + 2.5, 8, 10), MASTHEAD)
        # the bench across the stern, white leather, its back to the engine
        p.put(p.box(-full + 2, full - 2, 1, 9, 8, 12), HULL_WHITE)
        p.put(p.box(-full + 2.5, full - 2.5, 1.5, 8.5, 12, 13.5), CUSHION)
        p.put(p.box(-full + 2, full - 2, 9, 12, 8, 19), HULL_WHITE)
        p.put(p.box(-full + 2.5, full - 2.5, 8, 9, 12, 18.5), CUSHION)
        # the flag staff over the transom
        p.put(p.cyl((0, n - 2, 8), (0, n + 3, 26), 0.6), CHROME)
        flag = p.box(-0.5, 0.5, n + 2.5, n + 10, 20, 25.5)
        p.put(flag, ORANGE)
        p.paint(flag & (p.y < n + 6) & (p.z > 23), NAVY)
    else:
        board = face & (np.abs(p.x) < full * 0.55) & (np.abs(p.z - 2) < 3)
        p.paint(board, VARNISH)
        p.paint(board & (np.abs(p.z - 2) < 0.7) & (np.floor(p.x) % 3 != 0), BRASS)
        # the stern light, and the ensign on its staff
        live.put(live.box(-1.2, 1.2, n + over, n + over + 1.8, 9.5 + BULWARK[width], 11.5 + BULWARK[width]), MASTHEAD)
        staff = p.cyl((0, n - 3, 8), (0, n + 2, 34 + width), 0.8)
        p.put(staff, VARNISH if width == 5 else HULL_WHITE)
        flag = p.box(-0.5, 0.5, n + 1.5, n + 13, 26 + width, 34 + width)
        p.put(flag, ORANGE)
        p.paint(flag & (p.y < n + 6.5) & (p.z > 29.5 + width), NAVY)
        for s in (-1, 1):
            cleat(p, s * (full - 5), n - 6, 8, along=False, mat=STEEL if width >= 7 else CHROME)
    p.cut(live.v > 0)
    return name, {"hull": p, "live": live}


# the inside of a hold: the pine of its lining and of its floor, the paint under the deck
PINE = Mat("c99a5e", 0.1, rough=0.7, wear=0.08)
PINE_DARK = Mat("a67a45", 0.1, rough=0.72, wear=0.08)
DECKHEAD = Mat("ece4cf", 0.04, rough=0.6, wear=0.06)
# how deep the solid hulls of each width are, and the hollow ones, in blocks; the height of the
# hold of the narrower ones, from the top of its floor at `z = -40` to the underside of its deck
# at `z = -8` (a great one's floor is a block lower)
SOLID_DEPTH = {5: 2, 7: 3, 9: 4}
HOLLOW_DEPTH = {5: 4, 7: 4, 9: 5}
HOLD_FLOOR, HOLD_CEILING = -40, -8


def hold_inside(p, width, length, floor_at=HOLD_FLOOR):
    """The hold of a hollow hull carved out of its solid, `width` blocks wide, its floor's top at
    `floor_at`: the air of its inner cells, open at both ends; its floor of planks, its lining of
    pine on ribs, the deck beams over it and the paint of the deckhead between them. Returns the
    half-width of the hold, in voxels."""
    inner = (width - 2) * 8
    n = length * 16
    room = (np.abs(p.x) < inner) & (p.z > floor_at) & (p.z < HOLD_CEILING) & (p.y >= 0) & (p.y < n)
    p.cut(room)
    hold = (np.abs(p.x) < inner) & (p.y >= 0) & (p.y < n)
    # the floor: planks along the hull, their seams and butts
    floor = hold & (p.z > floor_at - 2) & (p.z <= floor_at)
    p.paint(floor, PINE)
    p.paint(floor & ((np.floor(p.x) % 4) == 0), CAULK)
    p.paint(floor & (((np.floor(p.y) + 5 * np.floor(p.x / 4)) % 29) == 0), CAULK)
    # the lining of the sides, in strakes
    side = (np.abs(p.x) >= inner) & (np.abs(p.x) < inner + 2) & (p.z > floor_at - 2) & (p.z < HOLD_CEILING + 2)
    p.paint(side, PINE)
    p.paint(side & ((np.floor(p.z) % 6) == 0), PINE_DARK)
    # the deckhead, painted, and the beams under it
    head = hold & (p.z >= HOLD_CEILING) & (p.z < HOLD_CEILING + 2)
    p.paint(head, DECKHEAD)
    every = (np.floor(p.y) % 16 >= 6) & (np.floor(p.y) % 16 < 10)
    p.put(hold & every & (p.z >= HOLD_CEILING - 2) & (p.z < HOLD_CEILING), VARNISH)
    # the ribs up the sides, under each beam
    rib = (np.abs(p.x) >= inner - 1.5) & (np.abs(p.x) < inner) & (p.z > floor_at) & (p.z < HOLD_CEILING)
    p.put(rib & every & (p.y >= 0) & (p.y < n), VARNISH)
    return inner


def wall_lamp(p, inner, y, side=1):
    """A brass lamp on the lining of a hold, lit, under a cage."""
    x = side * inner
    p.put((np.abs(p.x - x) < 2.5) & (np.abs(p.y - y) < 2.5) & (np.abs(p.z + 20) < 3.5), BRASS)
    p.put((np.abs(p.x - (x - side * 2.5)) < 1.2) & (np.abs(p.y - y) < 1.8) & (np.abs(p.z + 20) < 2.5), LAMP)
    cage = (np.abs(p.x - (x - side * 3.2)) < 0.5) & (np.abs(p.y - y) < 2.2) & (np.abs(p.z + 20) < 3)
    p.put(cage & ((np.floor(p.z) % 2) == 0), BRASS)


def hollow(width, length, name, kind="section"):
    """A hollow hull, `HOLLOW_DEPTH` blocks deep: the shell of a hull section around a hold one
    walks in, its boot stripe level with that of the solid hulls of its width. `kind` is
    `section`, a run of hold `length` blocks long; `companion`, a slice whose deck opens on a
    ladder down against its port side, a lantern hung by it; or `bulkhead`, a slice that is a
    wall, planked on both faces."""
    height = HOLLOW_DEPTH[width]
    floor_at = 8 - (height - 1) * 16
    p = hull_part(width, length, height)
    live = Part(p.v.shape, p.origin)
    n = length * 16
    plan = np.full(p.v.shape, width * 8.0)
    plan = np.where((p.y >= 0) & (p.y < n), plan, 0)
    solid, keel, depth = section(p, width, height, plan, 0)
    paint_hull(p, solid, keel, width, height, 0, water=8 - SOLID_DEPTH[width] * 16 + WATERLINE[width])
    deck(p, solid, width, plan)
    bulwark(p, width, plan, 0)
    full = width * 8
    if width == 5:
        portholes(p, full, -3, 16, 8)
    else:
        portholes(p, full, -5, 12, 6, r=2.0)
    if kind == "bulkhead":
        # the wall stands whole: its faces toward the holds on either side are planked, a
        # stiffener up their middle
        inner = (width - 2) * 8
        wall = (np.abs(p.x) < inner) & (p.z > floor_at) & (p.z < HOLD_CEILING) & solid
        face = wall & ((p.y < 1.5) | (p.y > n - 1.5))
        p.paint(face, PINE)
        p.paint(face & ((np.floor(p.x) % 5) == 0), PINE_DARK)
        p.paint(face & (np.abs(p.x) < 1.5), VARNISH)
    elif kind == "companion":
        inner = hold_inside(p, width, length, floor_at)
        # the hatch over the ladder, in the cell next to the port side
        x0, x1 = -inner, -inner + 16
        hatch = (p.x > x0) & (p.x < x1) & (p.y >= 0) & (p.y < n) & (p.z >= HOLD_CEILING - 2)
        p.cut(hatch)
        # its coaming, varnished, lining the opening and standing over the deck
        rim = hatch & (p.z < 10) & ((p.x < x0 + 1.5) | (p.x > x1 - 1.5) | (p.y < 1.5) | (p.y > n - 1.5))
        p.put(rim, VARNISH)
        p.paint(rim & (p.z >= 8.8), BRASS)
        # the lid, laid open on the deck beside it
        lid = (p.x > x1 + 1) & (p.x < x1 + 14) & (p.y > 1.5) & (p.y < n - 1.5) & (p.z >= 8) & (p.z < 9)
        p.put(lid, TEAK)
        p.paint(lid & ((np.floor(p.x) % 3) == 0), CAULK)
        p.put((p.x > x1 - 1) & (p.x < x1 + 2) & ((np.abs(p.y - 4) < 1.2) | (np.abs(p.y - n + 4) < 1.2)) & (p.z >= 8) & (p.z < 9.5), BRASS)
        # the ladder against the side, its stiles up through the hatch to handholds over the deck
        lx = x0 + 3
        for y in (3.5, n - 3.5):
            p.put(p.box(lx - 1.2, lx + 1.2, y - 1, y + 1, floor_at - 0.5, 19), VARNISH)
            p.put(p.box(lx - 1.2, lx + 1.2, y - 1, y + 1, 17, 19) | p.box(lx - 1.2, lx + 3.5, y - 1, y + 1, 17, 19), BRASS)
        for z in np.arange(floor_at + 4, 8, 5.0):
            p.put(p.box(lx - 0.9, lx + 0.9, 2.5, n - 2.5, z - 0.8, z + 0.8), TEAK)
        # a lamp on the far side, by the foot of the ladder
        wall_lamp(p, inner, n / 2, side=1)
    else:
        inner = hold_inside(p, width, length, floor_at)
        # a lamp between two ribs, or one on each side of a long hold
        for k, y in enumerate(range(16, n, 32)):
            wall_lamp(p, inner, y, side=1 if k % 2 == 0 else -1)
        if width >= 7:
            # the hatch covers of the hold over its deck
            hatch = p.box(-18, 18, 6, n - 6, 7, 10)
            p.put(hatch, STEEL)
            p.paint(hatch & (p.z > 8.5), GRAPHITE)
            p.paint(hatch & (p.z > 8.5) & ((np.floor(p.y) % 12) == 0), STEEL)
        else:
            cleat(p, full - 4, n / 2, 8)
            cleat(p, -full + 4, n / 2, 8)
    p.cut(live.v > 0)
    return name, {"hull": p, "live": live}


def helm_seat():
    """The helm of an open boat: a bucket seat on a pedestal, and ahead a white console with its
    tinted windscreen, a chrome wheel, the throttle and the dials. `y` up, `z` ahead."""
    p = Part((20, 40, 40), (10, 0, 12))
    live, glass = Part(p.v.shape, p.origin), Part(p.v.shape, p.origin)
    # the seat
    p.put(p.cyl((0, 0, -1), (0, 4, -1), 1.6), CHROME)
    p.put(p.box(-6, 6, 4, 8, -6, 4), HULL_WHITE)
    p.put(p.box(-5.5, 5.5, 8, 10, -5.5, 3.5), CUSHION)
    p.put(p.box(-6, 6, 8, 21, -7.5, -5), HULL_WHITE)
    p.put(p.box(-5.5, 5.5, 10, 20, -5, -4), CUSHION)
    p.put(p.box(-6, 6, 4, 10, -6, -5) & (p.y < 5), NAVY)
    # the console, its face raked toward the pilot
    body = p.box(-7, 7, 0, 17, 9, 22) & (p.y < 17 - np.clip(10 - (p.z - 9), 0, 10) * 0.5)
    p.put(body, HULL_WHITE)
    p.paint(body & (p.y < 1.5), NAVY)
    dash = p.box(-6, 6, 12, 17, 9.4, 13) & (p.y < 17 - np.clip(10 - (p.z - 9), 0, 10) * 0.5 + 0.2)
    p.paint(dash, GRAPHITE)
    for x in (-3.5, 0, 3.5):
        live.put(live.box(x - 1, x + 1, 13.5, 15.2, 9.6, 10.6), DIAL)
    # the windscreen in its chrome frame
    screen = p.box(-7.5, 7.5, 17, 25, 15, 24) & (np.abs(p.z - (16 + (p.y - 17) * 0.55)) < 0.8)
    frame = screen & ((np.abs(p.x) > 6.6) | (p.y > 24))
    p.put(frame, CHROME)
    glass.put(screen & ~frame, GLASS)
    # the wheel, tilted toward the pilot, and the throttle beside it
    centre = np.array([0, 13.5, 8.5])
    axis = np.array([0, 0.6, -1.0])
    axis /= np.linalg.norm(axis)
    rel = np.stack([p.x, p.y - centre[1], p.z - centre[2]], -1)
    along = rel @ axis
    across = np.linalg.norm(rel - along[..., None] * axis, axis=-1)
    p.put((np.abs(along) < 0.9) & (np.abs(across - 4.2) < 0.8), CHROME)
    p.put((np.abs(along) < 0.6) & (across < 1.4), CHROME)
    for k in range(3):
        a = k * 2 * np.pi / 3
        tip = centre + 4.0 * (np.cos(a) * np.array([1.0, 0, 0]) + np.sin(a) * np.cross(axis, [1.0, 0, 0]))
        p.put(p.tube(tuple(centre), tuple(tip), 0.6), CHROME)
    p.put(p.tube((0, 13.5, 8.5), (0, 15, 10), 0.9), CHROME)
    p.put(p.tube((6, 16, 12), (6, 19.5, 9.5), 0.7), CHROME)
    p.put(p.ball((6, 19.8, 9.3), 1.3), BLACK)
    p.cut(glass.v > 0)
    p.cut(live.v > 0)
    return "helm_seat", {"hull": p, "live": live, "glass": glass}


def wheelhouse():
    """The wheelhouse: a white house three blocks square with raked windows all round under a
    visor, its door aft, a teak floor, the wheel and its console inside; on its roof the radar on
    its arch, the masthead light, the horn and a searchlight. `y` up, `z` ahead. Model `+x` is port."""
    p = Part((56, 64, 56), (28, 0, 28))
    live, glass = Part(p.v.shape, p.origin), Part(p.v.shape, p.origin)
    half, top = 23, 40
    # the front leans forward as it rises
    front = half + (p.y - 16) * 0.12
    walls = (np.abs(p.x) < half) & (p.z > -half) & (p.z < np.minimum(front, half + 3)) & (p.y < top)
    inside = (np.abs(p.x) < half - 1.5) & (p.z > -half + 1.5) & (p.z < np.minimum(front, half + 3) - 1.5) & (p.y > 1) & (p.y < top - 1.5)
    p.put(walls & ~inside, HOUSE)
    p.put((np.abs(p.x) < half) & (p.z > -half) & (p.z < half) & (p.y < 1), TEAK)
    p.paint((np.abs(p.x) < half) & (p.z > -half) & (p.y < 1) & ((np.floor(p.x) % 4) == 0), CAULK)
    # a navy band at the foot, a gold line over it
    p.paint(walls & (p.y < 6), TRIM)
    p.paint(walls & (np.abs(p.y - 6.5) < 0.5), BRASS)
    # windows: a band all round, wide ahead, with mullions
    band = (p.y > 20) & (p.y < 34)
    shell = walls & ~inside
    mull_front = (np.abs(p.x) % 12) < 1.4
    mull_side = (np.abs(p.z) % 14) < 1.4
    front_face = shell & (p.z > half - 2)
    side_face = shell & (np.abs(p.x) > half - 2) & (p.z <= half - 2)
    back_face = shell & (p.z < -half + 2)
    win = band & ((front_face & ~mull_front) | (side_face & ~mull_side & (p.z > -half + 4)) | (back_face & (np.abs(p.x) > 9) & ~mull_front))
    glass.put(win, GLASS)
    p.cut(win)
    # the door aft, varnished, with its porthole
    door = back_face & (np.abs(p.x) < 6) & (p.y < 33)
    p.paint(door, VARNISH)
    d = np.hypot(p.x, p.y - 26)
    p.paint(door & (d < 3.2), BRASS)
    glass.put(back_face & (d < 2.2), GLASS)
    p.cut(back_face & (d < 2.2))
    # the roof with its visor, and a teak grab rail
    roof = (np.abs(p.x) < half + 2) & (p.z > -half - 2) & (p.z < half + 7) & (p.y >= top) & (p.y < top + 2.5)
    p.put(roof, HULL_WHITE)
    p.put((np.abs(p.x) < half + 2.5) & (p.z > half) & (p.z < half + 7.5) & (np.abs(p.y - top) < 0.8), TRIM)
    for s in (-1, 1):
        p.put(p.box(s * half - 1.5 - (s < 0) * 0, s * half + 1.5, top + 2.5, top + 4, -half + 2, half - 2) & (np.abs(p.x) > half - 1.5), VARNISH)
    # inside: the console, its wheel turned to the pilot at the centre, a seat
    p.put(p.box(-14, 14, 1, 15, 12, 21), VARNISH)
    p.put(p.box(-13, 13, 13, 16, 13, 20.5), GRAPHITE)
    for x in (-8, -3, 3, 8):
        live.put(live.box(x - 1.2, x + 1.2, 15.5, 16.4, 14, 16), DIAL if x != 3 else LAMP)
    centre, r = np.array([0.0, 17.0, 10.0]), 6.0
    rel_z = p.z - centre[2]
    across = np.hypot(p.x, p.y - centre[1])
    p.put((np.abs(rel_z) < 0.9) & (np.abs(across - r) < 0.9), VARNISH)
    for k in range(4):
        a = k * np.pi / 4
        d = np.array([np.cos(a), np.sin(a), 0.0]) * (r + 2.2)
        p.put(p.tube(tuple(centre - d), tuple(centre + d), 0.6), BRASS)
    p.put(p.cyl((0, 17, 10), (0, 17, 13), 1.4), BRASS)
    p.put(p.box(-1, 1, 1, 6, -2, 2), CHROME)
    p.put(p.box(-5, 5, 6, 8, -5, 4), CUSHION)
    # the radar arch, its scanner, the masthead light, the horn and a searchlight
    for s in (-1, 1):
        p.put(p.box(s * 12 - 1.5, s * 12 + 1.5, top + 2.5, top + 14, -10, -6), HULL_WHITE)
    p.put(p.box(-13.5, 13.5, top + 12, top + 15, -10.5, -5.5), HULL_WHITE)
    p.put(p.box(-2.5, 2.5, top + 15, top + 17.5, -10, -6), GRAPHITE)
    p.put(p.box(-11, 11, top + 17.5, top + 19.5, -9, -7), HULL_WHITE)
    p.put(p.cyl((0, top + 15, -8), (0, top + 22, -8), 0.7), CHROME)
    live.put(live.box(-1.2, 1.2, top + 22, top + 24, -9.2, -6.8), MASTHEAD)
    p.put(p.tube((7, top + 15, -8), (7, top + 16, -3), 1.2, 2.2), CHROME)
    p.put(p.cyl((-7, top + 2.5, 14), (-7, top + 5, 14), 1.0), CHROME)
    p.put(p.cyl((-7, top + 6.5, 13), (-7, top + 6.5, 18), 2.4), GRAPHITE)
    live.put(live.cyl((-7, top + 6.5, 18), (-7, top + 6.5, 18.8), 1.8), MASTHEAD)
    # the side lights on its wings: model +x is port
    for s, mat in ((1, PORT), (-1, STARBOARD)):
        p.put(p.box(s * half - (s < 0) * 2.5 - (s > 0) * 0, s * half + (s > 0) * 2.5, 30, 35, 12, 18) & (p.x * s > half - 0.5), BLACK)
        live.put(live.box(s * (half + 2.5) - 0.8, s * (half + 2.5) + 0.8, 31, 34, 13, 17), mat)
    p.cut(glass.v > 0)
    p.cut(live.v > 0)
    return "wheelhouse", {"hull": p, "live": live, "glass": glass}


def ship_wheel():
    """The helm of a sailing ship: a teak grating and a stool where the helmsman stands, and ahead a
    spoked wheel of varnished wood on its binnacle, the compass under its brass hood. `y` up, `z`
    ahead."""
    p = Part((28, 36, 40), (14, 0, 12))
    glass = Part(p.v.shape, p.origin)
    grate = p.box(-7, 7, 0, 1.2, -7, 7)
    p.put(grate, TEAK)
    p.paint(grate & (((np.floor(p.x) % 3) == 0) | ((np.floor(p.z) % 3) == 0)), CAULK)
    p.put(p.box(-4, 4, 1, 7, -4, 2), VARNISH)
    p.put(p.box(-4.5, 4.5, 7, 8.5, -4.5, 2.5), TEAK)
    # the binnacle and its compass
    p.put(p.box(-3, 3, 0, 14, 16, 22), VARNISH)
    p.put(p.box(-3.5, 3.5, 13, 14.5, 15.5, 22.5), BRASS)
    p.put(p.ball((0, 14.5, 19), 3.4) & (p.y > 14.5), BRASS)
    glass.put(p.ball((0, 15.5, 19), 2.4) & (p.y > 14.5) & (p.z < 18), GLASS)
    # the wheel, facing the helmsman, on its shaft out of the binnacle
    c = np.array([0.0, 18.0, 12.0])
    d = np.hypot(p.x, p.y - c[1])
    flat = np.abs(p.z - c[2]) < 0.9
    p.put(flat & (np.abs(d - 7.5) < 1.0), VARNISH)
    p.put(flat & (d < 1.8), BRASS)
    for k in range(4):
        a = k * np.pi / 4 + np.pi / 8
        v = np.array([np.cos(a), np.sin(a), 0.0])
        p.put(p.tube(tuple(c - v * 10.5), tuple(c + v * 10.5), 0.55), VARNISH)
        for t in (-1, 1):
            p.put(p.ball(tuple(c + t * v * 10.2), 0.9), VARNISH)
    p.put(p.cyl((0, 18, 12), (0, 18, 16), 0.9), BRASS)
    p.cut(glass.v > 0)
    return "ship_wheel", {"hull": p, "glass": glass}


def cabin():
    """A coachroof: varnished sides with portholes, a white roof with grab rails, a hatch and a
    dorade vent. Three blocks square, two high. `y` up, `z` ahead."""
    p = Part((52, 40, 56), (26, 0, 28))
    glass = Part(p.v.shape, p.origin)
    half, top = 23, 26
    taper = half - np.clip(p.z - 10, 0, None) * 0.25
    body = (np.abs(p.x) < taper) & (p.z > -half) & (p.z < half) & (p.y < top)
    p.put(body, HOUSE)
    p.paint(body & (p.y > top - 3.5), VARNISH)
    p.paint(body & (p.y < 3), TRIM)
    p.paint(body & (np.abs(p.y - 3.5) < 0.5), BRASS)
    # the roof, its edge overhanging
    roof = (np.abs(p.x) < taper + 1.5) & (p.z > -half - 1.5) & (p.z < half + 1.5) & (p.y >= top) & (p.y < top + 2.5)
    p.put(roof, HULL_WHITE)
    p.put((np.abs(p.x) < taper - 3) & (p.z > -half + 2) & (p.z < half - 2) & (p.y >= top + 2.5) & (p.y < top + 3.5), CREAM)
    # portholes and windows on the sides, a door with a porthole aft
    for z in (-12, 0, 12):
        for s in (-1, 1):
            d = np.hypot(p.z - z, p.y - 16)
            side = (np.abs(p.x * s - taper) < 1.6) & (p.x * s > 0)
            p.paint(side & body & (d < 4.2), BRASS)
            glass.put(side & body & (d < 3.0), GLASS)
    aft = body & (p.z < -half + 1.5)
    p.paint(aft & (np.abs(p.x) < 6) & (p.y < 22), VARNISH)
    # grab rails, a hatch with a smoked lid, a dorade vent
    for s in (-1, 1):
        rail = (np.abs(p.x - s * (taper - 5)) < 1) & (p.y >= top + 2.5) & (p.y < top + 5) & (p.z > -half + 4) & (p.z < half - 4)
        p.put(rail & ~((np.abs(p.z) % 10 < 7) & (p.y < top + 4)), VARNISH)
    hatch = p.box(-8, 8, top + 2.5, top + 6, 4, 18)
    p.put(hatch, TEAK)
    glass.put(p.box(-6.5, 6.5, top + 6, top + 6.8, 5.5, 16.5), GLASS)
    p.put(p.cyl((-10, top + 2.5, -12), (-10, top + 9, -12), 2.2), CHROME)
    p.put(p.tube((-10, top + 9, -12), (-10, top + 9, -7), 2.4, 3.4), CHROME)
    p.cut(p.tube((-10, top + 9, -9), (-10, top + 9, -6), 1.6, 2.6))
    p.cut(glass.v > 0)
    return "cabin", {"hull": p, "glass": glass}


def outboard_motor():
    """An outboard: its bracket clamped on the transom, and on its steering pivot the cowling over
    the leg, the anti-ventilation plate and the three-bladed propeller 0.75 block under its core.
    `y` aft, `z` up; `swivel` turns about the pivot, `spin` on its hub."""
    pivot = (0, 4, 0)
    hub = (0, 11.5, -13)
    p = Part((24, 26, 52), (12, 0, 24))
    bracket = p.box(-4, 4, 0, 3, -2, 10)
    p.put(bracket, GRAPHITE)
    p.put(p.box(-5, 5, 0, 1.5, 6, 10), STEEL)
    for s in (-1, 1):
        p.put(p.cyl((s * 3, -1, 8), (s * 3, 3, 8), 1.0), CHROME)
    sw = Part((24, 30, 52), (12, 4, 24))
    # the cowling, rounded, graphite with an orange band and a white crown
    rel = np.stack([sw.x / 6.5, (sw.y - 8) / 7.5, (sw.z - 17) / 9.5], -1)
    blob = (np.abs(rel) ** 2.6).sum(-1) < 1
    sw.put(blob, GRAPHITE)
    sw.paint(blob & (np.abs(sw.z - 15) < 1.4), ORANGE)
    sw.paint(blob & (sw.z > 23), HULL_WHITE)
    sw.put(sw.box(-4, 4, 3, 13, 6, 9), GRAPHITE)
    # the leg down to the gearcase
    leg = (np.abs(sw.x) < 2.2) & (sw.y > 5) & (sw.y < 11 - np.clip(-sw.z - 6, 0, 99) * 0.05) & (sw.z > -12) & (sw.z < 7)
    sw.put(leg, GRAPHITE)
    sw.put(sw.box(-6, 6, 2, 14, -8, -6.5), GRAPHITE)
    torpedo = sw.tube((0, 3, -13 - 0), (0, 10, -13), 2.3, 2.0)
    sw.put(torpedo, GRAPHITE)
    sw.put(sw.box(-0.8, 0.8, 5, 10, -20, -13), GRAPHITE)
    spin = Part((20, 10, 20), (10, 3, 10))
    spin.put(spin.cyl((0, -1, 0), (0, 2.5, 0), 1.6), BRONZE)
    blades = (spin.r < 6.5) & (spin.r > 1) & spin.angular(3, 0.3, 0.0) & (np.abs(spin.y - 0.6 - np.sin(spin.a * 3) * 0.0) < 1.2)
    spin.put(blades, BRONZE)
    return "outboard_motor", {"hull": p, "swivel": (sw, pivot), "spin": pivoted(spin, hub)}


def ship_screw():
    """A ship's screw on its shaft under a strut, and behind it the rudder on its stock: four
    bronze blades at the core, the rudder at the next block aft. `y` aft, `z` up."""
    p = Part((16, 34, 26), (8, 0, 9))
    # the shaft out of the stern tube, its strut
    p.put(p.cyl((0, 0, 0), (0, 8, 0), 1.3), STEEL)
    p.put(p.box(-0.8, 0.8, 2, 5, 0, 8), STEEL)
    p.put(p.tube((0, 0, 0), (0, 2, 0), 2.6, 1.6), ANTIFOUL)
    spin = Part((18, 10, 18), (9, 4, 9))
    spin.put(spin.tube((0, -2.5, 0), (0, 4, 0), 2.0, 1.0), BRONZE)
    blade = (spin.r < 7.4) & (spin.r > 1.5) & spin.angular(4, 0.26, 0.0)
    skew = np.abs(spin.y - (spin.a % (np.pi / 2) - np.pi / 4) * 1.2) < 1.2
    spin.put(blade & skew, BRONZE)
    rud = Part((6, 16, 26), (3, 6, 9))
    blade_r = rud.box(-1.0, 1.0, -3, 8 - np.clip(-rud.z - 2, 0, 99) * 0.25, -7.5, 8)
    rud.put(blade_r, ANTIFOUL)
    rud.put(rud.cyl((0, 0, -7.5), (0, 0, 16), 1.0), STEEL)
    return "ship_screw", {"hull": p, "spin": pivoted(spin, (0, 8, 0)), "rudder": pivoted(rud, (0, 22, 0))}


def funnel():
    """The funnel over the marine diesel: an oval raked aft, white with a red band and a black top,
    its whistle and the exhaust's lip. `y` up, `z` ahead."""
    p = Part((26, 40, 30), (13, 0, 16))
    rake = p.y * 0.18
    ox, oz = 7.5, 9.0
    e = (p.x / ox) ** 2 + ((p.z + rake) / oz) ** 2
    body = (e < 1) & (p.y < 34)
    p.put(body, HOUSE)
    p.paint(body & (p.y > 19) & (p.y < 25), FUNNEL_BAND)
    p.paint(body & (p.y > 29), BLACK)
    p.cut((e < 0.62) & (p.y > 30))
    p.put((e < 1.22) & (e > 0.8) & (p.y < 2), GRAPHITE)
    # a ring of rivets, a ladder of rungs aft, the brass whistle ahead
    p.paint(body & (np.abs(p.y - 18.5) < 0.5), BRASS)
    rungs = (np.abs(p.x) < 2.5) & ((np.floor(p.y) % 4) == 0) & (p.y > 3) & (p.y < 30)
    p.put(rungs & ((p.z + rake) < -oz + 0.6) & ((p.z + rake) > -oz - 2.2), CHROME)
    p.put(p.cyl((0, 24, 9.5 - 24 * 0.18 + 1), (0, 31, 9.5 - 31 * 0.18 + 1), 0.9), BRASS)
    p.put(p.cyl((0, 31, 9.5 - 31 * 0.18 + 1), (0, 34, 9.5 - 31 * 0.18 + 1), 1.6), BRASS)
    return "ship_funnel", {"hull": p}


# How deep the cloth of a sail bellies at most, in voxels, toward its `x`: the client scales its
# `x` by how full it is, the other way on the other tack (`crates/client/src/vehicles/modules.rs`).
BELLY = 4.5


def sail_mast():
    """A wooden mast ten blocks high with its spreaders, shrouds and a masthead light, its pennant,
    and its mainsail on the boom, set aft of the mast: cloth in panels, battens, reef points. `y`
    up, `z` ahead; the `boom` and the `sail` turn about the mast at the gooseneck, the sail bellies
    toward its `x` and furls or reefs toward the boom, and the `pennant` at the head streams
    downwind."""
    top = 158
    goose = 40
    p = Part((64, 168, 24), (32, 0, 12))
    live = Part(p.v.shape, p.origin)
    r = 2.6 - p.y / top * 1.0
    mast = (np.hypot(p.x, p.z) < r) & (p.y < top)
    p.put(mast, SPAR)
    p.paint(mast & ((np.floor(p.y) % 32) < 1.5), BRASS)
    p.put(p.cyl((0, 0, 0), (0, 2, 0), 4.5), BRASS)
    # spreaders and shrouds to the rails
    for y0 in (70, 112):
        p.put(p.box(-16 + (y0 - 70) * 0.12, 16 - (y0 - 70) * 0.12, y0, y0 + 1.5, -0.8, 0.8), SPAR)
    for s in (-1, 1):
        p.put(p.path([(s * 28, 2, 0), (s * 16, 70, 0), (s * 11, 112, 0), (s * 1.5, top - 2, 0)], 0.5), STEEL)
        p.put(p.box(s * 28 - 1, s * 28 + 1, 0, 3, -1, 1), CHROME)
    # the forestay toward the bow, the pennant's staff and the light at the head
    p.put(p.tube((0, top - 3, 0.5), (0, top - 60, 11.5), 0.45), STEEL)
    p.put(p.cyl((0, top, 0), (0, top + 8, 0), 0.6), CHROME)
    live.put(live.box(-1.2, 1.2, top - 1, top + 1, -0.6, 1.6), MASTHEAD)
    p.cut(live.v > 0)
    # the pennant, aft from its staff: a long tapering swallowtail
    f = Part((4, 10, 20), (2, 5, 19))
    length = 16
    t = np.clip(-f.z / length, 0, 1)
    flag = (np.abs(f.x) < 0.6) & (f.z < 0) & (f.z > -length) & (np.abs(f.y) < 2.4 * (1 - 0.7 * t))
    flag &= ~((t > 0.75) & (np.abs(f.y) < (t - 0.75) * 5))
    f.put(flag, ORANGE)
    f.paint(flag & (t < 0.3), RED_PAINT)

    # the boom, its pivot at the gooseneck: `y` from the gooseneck up
    length = 60
    b = Part((8, 16, length + 6), (4, 8, length + 2))
    b.put(b.tube((0, 0, -1), (0, 0, -length), 1.8, 1.5), SPAR)
    b.put(b.cyl((0, -1, -length + 2), (0, 1.5, -length + 2), 2.2), BRASS)
    # a sheet down from the end of the boom
    s = Part((8, goose + 4, length + 6), (4, goose - 2, length + 2))
    b_sheet = s.tube((0, 0, -length + 6), (0, -goose + 9, -length + 8), 0.75)
    # the sail, on the same pivot: bellied toward `x`
    height = top - goose - 6
    c = Part((2 * int(BELLY) + 6, top - goose + 24, length + 6), (int(BELLY) + 3, 20, length + 2))
    h = np.clip(c.y / height, 0, 1)
    # the leech: from the clew (aft end of the boom) to the head, with a little roach
    leech = -length * (1 - h) - 6 * np.sin(np.pi * h)
    chord = np.clip(c.z / np.minimum(leech, -1), 0, 1)
    belly = BELLY * np.sin(np.pi * chord ** 0.8) * (1 - 0.45 * h)
    cloth = (c.y > 1.5) & (c.y < height) & (c.z < -2.5) & (c.z > leech) & (np.abs(c.x - belly) < 0.7)
    c.put(cloth, SAILCLOTH)
    c.paint(cloth & ((np.floor(c.y) % 14) == 0), SEAM)
    # battens on the leech, the luff on its track, the reef points, the head board
    battens = cloth & ((np.floor(c.y) % 28) == 13) & (c.z < leech + 14)
    c.paint(battens, ROPE)
    c.paint(cloth & (c.z > -4.2), SEAM)
    for reef in (18, 30):
        c.paint(cloth & (np.abs(c.y - reef) < 0.6) & ((np.floor(c.z) % 6) == 0), ROPE)
    c.paint(cloth & (c.y > height - 6) & (c.z > -8), SEAM)
    s.put(b_sheet, ROPE)
    return "sail_mast", {
        "hull": p,
        "live": live,
        "boom": pivoted(b, (0, goose, 0)),
        "sheet": pivoted(s, (0, goose, 0)),
        "sail": pivoted(c, (0, goose, 0)),
        "pennant": pivoted(f, (0, top + 5, 0)),
    }


# The stays of a foresail, from the tack of each sail up to its head: as many voxels aft as
# `STAY_RUN` for `STAY_RISE` up. The client turns the jib and the staysail about them
# (`FORESTAY` in `crates/client/src/vehicles/modules.rs`).
STAY_RISE = 112
STAY_RUN = 49


def head_sail(tack, rise, clew):
    """A sail hanked on a stay: its tack at the pivot, its head `rise` voxels up the stay, its
    clew at `clew` (`y`, `z`) from its tack; bellied toward `x`, in panels."""
    head = (rise, -rise * STAY_RUN / STAY_RISE)
    ys, zs = [0, head[0], clew[0]], [0, head[1], clew[1]]
    lo_y, hi_y, lo_z, hi_z = min(ys) - 2, max(ys) + 2, min(zs) - 2, max(zs) + 2
    q = Part((2 * int(BELLY) + 6, int(hi_y - lo_y), int(hi_z - lo_z)), (int(BELLY) + 3, -lo_y, -lo_z))

    def side(a, b):
        # which side of the edge from `a` to `b` each voxel is on
        return (b[1] - a[1]) * (q.y - a[0]) - (b[0] - a[0]) * (q.z - a[1])

    o = (0.0, 0.0)
    # the side of the edges the clew is on, from the tack to the head
    sign = np.sign(head[1] * clew[0] - head[0] * clew[1])
    inside = (side(o, head) * sign >= 0) & (side(head, clew) * sign >= 0) & (side(clew, o) * sign >= 0)
    # how far from the luff, over the most: the cloth bellies most a third of the way aft
    luff = np.array(head) / np.hypot(*head)
    off = np.abs(q.y * luff[1] - q.z * luff[0])
    most = abs(clew[0] * luff[1] - clew[1] * luff[0])
    chord = np.clip(off / most, 0, 1)
    along = np.clip((q.y * luff[0] + q.z * luff[1]) / np.hypot(*head), 0, 1)
    belly = BELLY * 0.8 * np.sin(np.pi * chord ** 0.7) * (1 - 0.5 * along)
    cloth = inside & (np.abs(q.x - belly) < 0.7)
    q.put(cloth, SAILCLOTH)
    q.paint(cloth & ((np.floor(q.y + q.z * 0.4) % 13) == 0), SEAM)
    # the luff tape, the hanks on the stay, and the clew's patch
    q.paint(cloth & (off < 1.6), SEAM)
    q.paint(cloth & (off < 1.6) & ((np.floor(along * 40) % 5) == 0), BRASS)
    q.paint(cloth & (np.hypot(q.y - clew[0], q.z - clew[1]) < 5), SEAM)
    return q


def foresail():
    """A bowsprit out over the stem, a stay post eight blocks high at the core, and the jib and
    staysail hanked on their stays from the post to the bowsprit, a cutter's foretriangle. `y` up,
    `z` ahead; the `jib` and the `staysail` turn about their stays, belly toward their `x` and
    come down toward their tacks."""
    top = 124
    sprit = 52
    p = Part((40, top + 8, sprit + 24), (20, 0, 12))
    r = 2.1 - p.y / top * 0.8
    post = (np.hypot(p.x, p.z) < r) & (p.y < top)
    p.put(post, SPAR)
    p.paint(post & ((np.floor(p.y) % 32) < 1.5), BRASS)
    p.put(p.cyl((0, 0, 0), (0, 2, 0), 3.8), BRASS)
    p.put(p.cyl((0, top - 1, 0), (0, top + 2, 0), 1.6), CHROME)
    # the spreader and the shrouds
    p.put(p.box(-11, 11, 78, 79.5, -0.7, 0.7), SPAR)
    for s in (-1, 1):
        p.put(p.path([(s * 7, 2, -6), (s * 10.5, 78, 0), (s * 1.2, top - 3, 0)], 0.45), STEEL)
        p.put(p.box(s * 7 - 1, s * 7 + 1, 0, 3, -7, -5), CHROME)
    # the bowsprit, its whisker stays and the bobstay down to the stem
    p.put(p.tube((0, 6, 3), (0, 7.5, sprit + 4), 2.0, 1.4), SPAR)
    p.put(p.cyl((0, 7.5, sprit), (0, 7.5, sprit + 5), 1.8), BRASS)
    for s in (-1, 1):
        p.put(p.tube((s * 6.5, 5, 6), (0, 7, sprit + 2), 0.4), STEEL)
    p.put(p.tube((0, 6.5, sprit + 2), (0, -6, 10), 0.45), STEEL)
    # the stays: the jib's from the head of the post, the staysail's from lower down
    jib_tack = (0, 9, sprit)
    jib_rise = top - 6 - jib_tack[1]
    head = lambda tack, rise: (0, tack[1] + rise, tack[2] - rise * STAY_RUN / STAY_RISE)  # noqa: E731
    jib_head = head(jib_tack, jib_rise)
    p.put(p.tube(jib_tack, (0, jib_head[1] + 4, jib_head[2] - 4 * STAY_RUN / STAY_RISE), 0.45), STEEL)
    stay_tack = (0, 9, jib_tack[2] - 26)
    stay_rise = jib_head[1] - 48 - stay_tack[1]
    stay_head = head(stay_tack, stay_rise)
    p.put(p.tube(stay_tack, (0, stay_head[1] + 3, stay_head[2] - 3 * STAY_RUN / STAY_RISE), 0.4), STEEL)
    # a high-cut jib, its clew over the staysail's; the staysail low, its clew by the post
    jib = head_sail(jib_tack, jib_rise, (44, -jib_tack[2] + 13))
    staysail = head_sail(stay_tack, stay_rise, (4, -stay_tack[2] + 5))
    return "foresail", {
        "hull": p,
        "jib": pivoted(jib, jib_tack),
        "staysail": pivoted(staysail, stay_tack),
    }


def lifeboat():
    """An orange lifeboat under its canopy on two chocks, its painter and its grab line. `y` up,
    `z` along it. The `boat` is hidden once lowered, its chocks (`hull`) left empty."""
    p = Part((20, 22, 56), (10, 0, 28))
    b = Part((20, 22, 56), (10, 0, 28))
    long_, wide = 26, 7.5
    t = b.z / long_
    w = wide * np.clip(1 - np.abs(t) ** 3, 0, 1) ** 0.5
    depth = (b.y - 4) / 7
    hull = (np.abs(b.x) < w * (1 - 0.35 * np.clip(1 - depth, 0, 1) ** 2)) & (b.y > 4) & (b.y < 11)
    b.put(hull, HOUSE)
    b.paint(hull & (b.y < 6.5), ORANGE)
    canopy = ((b.x / (w * 0.95 + 0.01)) ** 2 + ((b.y - 11) / 7) ** 2 < 1) & (b.y >= 11) & (np.abs(t) < 0.82)
    b.put(canopy, ORANGE)
    b.paint(canopy & ((np.floor(b.z) % 9) == 0), HULL_WHITE)
    b.put(b.box(-2, 2, 17, 19, -4, 4), HULL_WHITE)
    b.put(hull & (np.abs(b.y - 10.5) < 0.6), ROPE)
    for z in (-14, 14):
        p.put(p.box(-7, 7, 0, 5, z - 2, z + 2) & (p.y < 4 + np.abs(p.x) * 0.25), VARNISH)
    return "lifeboat", {"hull": p, "boat": b}


def anchor_winch():
    """The windlass: a drum and its gypsy on a steel bed, the brake's handwheel, the chain running
    ahead to its pipe. Clicked, it lets the anchor go, or heaves it in. `y` up, `z` ahead."""
    p = Part((18, 14, 18), (9, 0, 9))
    p.put(p.box(-7, 7, 0, 2, -6, 6), GRAPHITE)
    for s in (-1, 1):
        p.put(p.box(s * 6.5 - 1, s * 6.5 + 1, 2, 9, -3, 3), RED_PAINT)
    drum = (np.hypot(p.y - 7, p.z) < 3.5) & (np.abs(p.x) < 5.5)
    p.put(drum, STEEL)
    p.paint(drum & (np.abs(p.x) < 2), BLACK)
    p.put(p.cyl((-5.5, 7, 0), (5.5, 7, 0), 1.0), CHROME)
    # the brake's handwheel
    wheel = (np.abs(p.x - 7.8) < 0.6) & (np.abs(np.hypot(p.y - 7, p.z) - 3.5) < 0.7)
    p.put(wheel, BRASS)
    # the chain: links along the deck, forward
    for k in range(4):
        z = 3.5 + k * 1.6
        link = (np.abs(p.x) < (0.6 if k % 2 else 1.4)) & (np.abs(p.z - z) < 0.8) & (p.y > 2) & (p.y < 3.6 + (k == 0) * 1.5)
        p.put(link, STEEL)
    p.put(p.cyl((0, 1, 8.5), (0, 3, 8.5), 2.2), BLACK)
    return "anchor_winch", {"hull": p}


def passenger_deck():
    """A deck of cabins seven blocks wide, two high and five long: white walls on a navy foot,
    a row of windows on each side, two doors at each end, a varnished band under the eaves and a
    teak deck on its roof, where the next deck stacks. `y` up, `z` ahead."""
    p = Part((116, 36, 84), (58, 0, 42))
    glass = Part(p.v.shape, p.origin)
    half_x, half_z, top = 55, 39, 30
    walls = (np.abs(p.x) < half_x) & (np.abs(p.z) < half_z) & (p.y < top)
    p.put(walls, HOUSE)
    p.paint(walls & (p.y < 3), TRIM)
    p.paint(walls & (np.abs(p.y - 3.5) < 0.5), BRASS)
    p.paint(walls & (p.y > top - 3), VARNISH)
    # the windows: square, in brass, along the sides and across the ends between the doors
    band = (p.y > 12) & (p.y < 22)
    side = walls & (np.abs(p.x) > half_x - 1.5)
    end = walls & (np.abs(p.z) > half_z - 1.5)
    on_side = ((np.floor(p.z + 100) % 10) >= 2) & ((np.floor(p.z + 100) % 10) < 8)
    on_end = ((np.floor(p.x + 100) % 10) >= 2) & ((np.floor(p.x + 100) % 10) < 8) & (np.abs(p.x) < 12)
    rim = band & ((side & on_side & (np.abs(p.z) < half_z - 4)) | (end & on_end))
    p.paint(rim, BRASS)
    pane = rim & (p.y > 13) & (p.y < 21)
    pane &= (side & ((np.floor(p.z + 100) % 10) >= 3) & ((np.floor(p.z + 100) % 10) < 7)) | (
        end & ((np.floor(p.x + 100) % 10) >= 3) & ((np.floor(p.x + 100) % 10) < 7)
    )
    glass.put(pane, GLASS)
    p.cut(pane)
    # the doors at the ends, varnished, a brass handle and a porthole each
    for s in (-1, 1):
        for x in (-28, 28):
            door = end & (p.z * s > 0) & (np.abs(p.x - x) < 5) & (p.y > 3) & (p.y < 24)
            p.paint(door, VARNISH)
            p.paint(door & (np.abs(p.x - x - 3) < 0.8) & (np.abs(p.y - 12) < 0.8), BRASS)
            d = np.hypot(p.x - x, p.y - 18)
            p.paint(door & (d < 2.6), BRASS)
            glass.put(end & (p.z * s > 0) & (d < 1.6), GLASS)
            p.cut(end & (p.z * s > 0) & (d < 1.6))
    # the roof: a teak deck to its edge, its seams across, its covering board varnished
    roof = (np.abs(p.x) < half_x + 1) & (np.abs(p.z) < half_z + 1) & (p.y >= top) & (p.y < top + 2)
    p.put(roof, TEAK)
    p.paint(roof & ((np.floor(p.x) % 4) == 0), CAULK)
    p.paint(roof & ((np.abs(p.x) > half_x - 2) | (np.abs(p.z) > half_z - 2)), VARNISH)
    p.cut(glass.v > 0)
    return "passenger_deck", {"hull": p, "glass": glass}


def ship_bridge():
    """The bridge of a great ship, nine blocks wide: a white wheelhouse five wide with raked
    windows all round, its wheel and console inside, and a wing out to each side with a dodger
    and the side light at its end; on its roof the radar mast with the masthead light, the
    scanner, the horn and two searchlights. `y` up, `z` ahead. Model `+x` is port."""
    p = Part((150, 72, 56), (75, 0, 28))
    live, glass = Part(p.v.shape, p.origin), Part(p.v.shape, p.origin)
    half, deep, top = 39, 22, 30
    front = deep + (p.y - 14) * 0.15
    walls = (np.abs(p.x) < half) & (p.z > -deep) & (p.z < np.minimum(front, deep + 3)) & (p.y < top)
    inside = (np.abs(p.x) < half - 1.5) & (p.z > -deep + 1.5) & (p.z < np.minimum(front, deep + 3) - 1.5) & (p.y > 1) & (p.y < top - 1.5)
    shell = walls & ~inside
    p.put(shell, HOUSE)
    p.put((np.abs(p.x) < half) & (np.abs(p.z) < deep) & (p.y < 1), TEAK)
    p.paint(shell & (p.y < 4), TRIM)
    p.paint(shell & (np.abs(p.y - 4.5) < 0.5), BRASS)
    # the windows all round, wide ahead, with mullions; a name board under those ahead
    band = (p.y > 14) & (p.y < 26)
    front_face = shell & (p.z > deep - 2)
    side_face = shell & (np.abs(p.x) > half - 2) & (p.z <= deep - 2)
    back_face = shell & (p.z < -deep + 2)
    win = band & (
        (front_face & ((np.abs(p.x) % 10) > 1.4))
        | (side_face & ((np.abs(p.z) % 11) > 1.4) & (p.z > -deep + 4))
        | (back_face & (np.abs(p.x) > 10) & ((np.abs(p.x) % 10) > 1.4))
    )
    glass.put(win, GLASS)
    p.cut(win)
    board = front_face & (np.abs(p.x) < 20) & (p.y > 8) & (p.y < 12.5)
    p.paint(board, VARNISH)
    p.paint(board & (np.abs(p.y - 10.2) < 0.8) & ((np.floor(p.x) % 3) != 0), BRASS)
    # the door aft
    door = back_face & (np.abs(p.x) < 6) & (p.y < 24)
    p.paint(door, VARNISH)
    # the roof overhanging, its visor ahead
    roof = (np.abs(p.x) < half + 2) & (p.z > -deep - 2) & (p.z < deep + 8) & (p.y >= top) & (p.y < top + 2.5)
    p.put(roof, HULL_WHITE)
    p.put((np.abs(p.x) < half + 2.5) & (p.z > deep) & (p.z < deep + 8.5) & (np.abs(p.y - top) < 0.8), TRIM)
    # the wings: a teak floor, a white dodger ahead and at the end, a rail aft
    for s in (-1, 1):
        wing = (p.x * s > half - 1) & (p.x * s < 72) & (p.z > -10) & (p.z < 20)
        p.put(wing & (p.y < 2), TEAK)
        p.paint(wing & (p.y < 2) & ((np.floor(p.z) % 4) == 0), CAULK)
        dodger = wing & (p.y >= 2) & (p.y < 16) & ((p.z > 18) | (p.x * s > 70))
        p.put(dodger, HULL_WHITE)
        p.put(wing & (p.y >= 16) & (p.y < 17.5) & ((p.z > 17.5) | (p.x * s > 69.5)), VARNISH)
        rail = wing & (p.z < -8) & (np.abs(p.y - 15) < 0.7)
        p.put(rail, CHROME)
        for x in (48, 60, 70):
            p.put(p.cyl((s * x, 2, -9), (s * x, 15, -9), 0.6), CHROME)
        # the side light at the end of the wing, in its black screen: red to port
        p.put((p.x * s > 66) & (p.x * s < 71) & (np.abs(p.z - 10) < 3) & (p.y > 16) & (p.y < 22), BLACK)
        live.put((p.x * s > 66.5) & (p.x * s < 70) & (np.abs(p.z - 12.5) < 0.9) & (p.y > 17) & (p.y < 21), PORT if s > 0 else STARBOARD)
        # a repeater of the compass on the wing
        p.put(p.cyl((s * 60, 2, 8), (s * 60, 10, 8), 1.6), VARNISH)
        p.put(p.ball((s * 60, 11, 8), 2.4), BRASS)
    # inside: the console across, its dials, the wheel at the centre
    p.put(p.box(-26, 26, 1, 13, 12, 19), VARNISH)
    p.put(p.box(-25, 25, 11, 14, 13, 18.5), GRAPHITE)
    for x in (-18, -10, 10, 18):
        live.put(live.box(x - 1.5, x + 1.5, 13.5, 14.5, 14, 16.5), DIAL if x < 0 else LAMP)
    centre, r = np.array([0.0, 16.0, 8.0]), 5.5
    across = np.hypot(p.x, p.y - centre[1])
    p.put((np.abs(p.z - centre[2]) < 0.9) & (np.abs(across - r) < 0.9), VARNISH)
    for k in range(4):
        a = k * np.pi / 4
        d = np.array([np.cos(a), np.sin(a), 0.0]) * (r + 2.0)
        p.put(p.tube(tuple(centre - d), tuple(centre + d), 0.6), BRASS)
    p.put(p.cyl((0, 16, 8), (0, 16, 12), 1.4), BRASS)
    # the radar mast on the roof: its scanner, the masthead light, the horn, the searchlights
    p.put(p.box(-2, 2, top + 2.5, top + 30, -6, -2), HULL_WHITE)
    for s in (-1, 1):
        p.put(p.tube((s * 10, top + 2.5, -4), (s * 1.5, top + 22, -4), 1.0), HULL_WHITE)
    p.put(p.box(-14, 14, top + 22, top + 24, -5, -3), GRAPHITE)
    p.put(p.box(-3, 3, top + 20, top + 22, -6, -2), GRAPHITE)
    p.put(p.cyl((0, top + 30, -4), (0, top + 36, -4), 0.7), CHROME)
    live.put(live.box(-1.2, 1.2, top + 36, top + 38, -5.2, -2.8), MASTHEAD)
    p.put(p.tube((6, top + 26, -4), (6, top + 27, 2), 1.2, 2.4), BRASS)
    for s in (-1, 1):
        p.put(p.cyl((s * 30, top + 2.5, 18), (s * 30, top + 5, 18), 1.0), CHROME)
        p.put(p.cyl((s * 30, top + 6.5, 16), (s * 30, top + 6.5, 21), 2.4), GRAPHITE)
        live.put(live.cyl((s * 30, top + 6.5, 21), (s * 30, top + 6.5, 21.8), 1.8), MASTHEAD)
    p.cut(glass.v > 0)
    p.cut(live.v > 0)
    return "ship_bridge", {"hull": p, "live": live, "glass": glass}


# The deck crane, in voxels: the height of the heel of its jib over the deck, and its length,
# the crane's reach (`shared::vehicles::crane::REACH`). The client swings and luffs the jib and
# lowers the hook from its tip (`CRANE_HEEL` and `CRANE_JIB` in
# `crates/client/src/vehicles/modules.rs`).
CRANE_HEEL = 46
CRANE_JIB = 160


def deck_crane():
    """A deck crane: a white post three blocks high on its flange, the cab and its counterweight
    slewing on top, a lattice jib ten blocks long luffing from the cab, and the hook on its wire
    with a crate of cargo in its slings. `y` up, `z` ahead, where the jib rests. The `slew` turns
    about the post, the jib (`arm`: `jib` is a foresail's) about its heel as well, the `cable` hangs from the tip of the jib,
    stretched down to the `hook`, which carries the `load`."""
    p = Part((28, 48, 28), (14, 0, 14))
    p.put(p.cyl((0, 0, 0), (0, 2, 0), 10), GRAPHITE)
    for k in range(8):
        a = k * np.pi / 4
        p.put(p.cyl((8.5 * np.cos(a), 2, 8.5 * np.sin(a)), (8.5 * np.cos(a), 3, 8.5 * np.sin(a)), 0.9), BRASS)
    post = p.cyl((0, 2, 0), (0, 40, 0), 6)
    p.put(post, HULL_WHITE)
    p.paint(post & (p.y > 36), BLACK)
    p.paint(post & (np.abs(p.y - 6) < 1), TRIM)
    rungs = (np.abs(p.x) < 2.5) & ((np.floor(p.y) % 4) == 0) & (p.y > 4) & (p.y < 38) & (p.z < -6) & (p.z > -8)
    p.put(rungs, CHROME)
    # the cab, on its slewing ring, its counterweight behind it
    c = Part((30, 22, 40), (15, 0, 22))
    c.put(c.cyl((0, 0, 0), (0, 2, 0), 8.5), GRAPHITE)
    cab = c.box(-7, 7, 2, 16, -14, 4)
    c.put(cab, HULL_WHITE)
    c.paint(cab & (c.y > 14), TRIM)
    c.paint(cab & (c.y > 8) & (c.y < 13) & ((c.z > 2.5) | (np.abs(c.x) > 5.5)) & (c.z > -10), GLASS)
    c.put(c.box(-6, 6, 2, 10, -20, -14), RED_PAINT)
    c.put(c.box(-6.5, 6.5, 10, 11, -20.5, -13.5), HULL_WHITE)
    for s in (-1, 1):
        c.put(c.box(s * 4 - 1.5, s * 4 + 1.5, 4, CRANE_HEEL - 40 + 3, 2, 6), GRAPHITE)
    # the jib, along `z` from its heel: two chords each side, laced, tapering to its sheave
    j = Part((16, 16, CRANE_JIB + 8), (8, 8, 2))
    t = np.clip(j.z / CRANE_JIB, 0, 1)
    w = 4.5 - 2.5 * t
    chord = (j.z > 0) & (j.z < CRANE_JIB) & (np.abs(np.abs(j.x) - w) < 0.8) & (np.abs(np.abs(j.y) - w) < 0.8)
    j.put(chord, HULL_WHITE)
    lace = (j.z > 0) & (j.z < CRANE_JIB) & (np.abs(j.x) < w + 0.5) & (np.abs(j.y) < w + 0.5)
    zig = np.abs(((j.z % 8) - 4) - (j.y / np.maximum(w, 0.1)) * 4) < 0.9
    j.put(lace & zig & (np.abs(np.abs(j.x) - w) < 0.6), HULL_WHITE)
    j.put(lace & (np.abs(j.y - w) < 0.6) & (np.abs(((j.z % 8) - 4) - (j.x / np.maximum(w, 0.1)) * 4) < 0.9), HULL_WHITE)
    j.put(lace & ((j.z < 6) | (j.z > CRANE_JIB - 8)) & (np.abs(np.abs(j.x) - w) < 0.9), RED_PAINT)
    j.put(j.cyl((-2.5, 0, CRANE_JIB), (2.5, 0, CRANE_JIB), 3), BRASS)
    j.put(j.cyl((-5, 0, 0), (5, 0, 0), 1.2), STEEL)
    # the wire, a block long down from the tip, which the client stretches
    w_ = Part((4, 20, 4), (2, 18, 2))
    w_.put(w_.box(-0.5, 0.5, -16, 0, -0.5, 0.5), STEEL)
    # the hook block, its hook under it
    h = Part((12, 16, 12), (6, 14, 6))
    h.put(h.box(-3, 3, -6, 0, -2, 2), GRAPHITE)
    h.put(h.box(-3.2, 3.2, -4, -2.5, -2.2, 2.2), ORANGE)
    h.put(h.cyl((0, -6, 0), (0, -8, 0), 0.8), STEEL)
    hook = (np.abs(np.hypot(h.x, h.y + 10) - 2.2) < 0.8) & (np.abs(h.z) < 0.8) & ~((h.x < 0) & (h.y > -10))
    h.put(hook, STEEL)
    # the load in its slings: a crate of planks, banded
    ld = Part((20, 30, 20), (10, 28, 10))
    crate = ld.box(-7, 7, -26, -14, -6, 6)
    ld.put(crate, PINE)
    ld.paint(crate & ((np.floor(ld.x) % 4) == 0), PINE_DARK)
    ld.paint(crate & (np.abs(ld.y + 20) < 0.8), STEEL)
    for sx in (-1, 1):
        for sz in (-1, 1):
            ld.put(ld.tube((0, -12, 0), (sx * 6.5, -14, sz * 5.5), 0.4), ROPE)
    return "deck_crane", {
        "hull": p,
        "slew": pivoted(c, (0, 40, 0)),
        "arm": pivoted(j, (0, CRANE_HEEL, 0)),
        "cable": pivoted(w_, (0, CRANE_HEEL, CRANE_JIB)),
        "hook": pivoted(h, (0, CRANE_HEEL - 16, CRANE_JIB)),
        "load": pivoted(ld, (0, CRANE_HEEL - 16, CRANE_JIB)),
    }


# The net of the trawl winch, in voxels: how far aft of its sheave it streams, as drawn level.
NET_LENGTH = 80
NET = Mat("2f6b4a", 0.08, rough=0.9, wear=0.02)


def trawl_winch():
    """A trawler's stern gallows: a red A-frame three blocks wide and two high, leaning aft over
    the stern, its sheave at the top, the net drum and its motor on deck under it, the warp led up
    to the sheave. `y` up, `z` ahead. The `net` streams aft from the sheave, its warps out to the
    otter boards and the net behind them, its floats along the headline and its cod end: the
    client draws it out once shot, along its `-z`, and lets it sink the more, the slower it is
    towed."""
    p = Part((52, 36, 28), (26, 0, 14))
    for s in (-1, 1):
        p.put(p.box(s * 20 - 3, s * 20 + 3, 0, 1.5, -1, 7), GRAPHITE)
        p.put(p.tube((s * 20, 0, 3), (s * 17, 30, -7), 2.0), RED_PAINT)
        p.put(p.tube((s * 20, 1, -5), (s * 18, 16, -5), 0.9), RED_PAINT)
    beam = p.box(-19, 19, 28, 32.5, -9.5, -4.5)
    p.put(beam, RED_PAINT)
    p.paint(beam & (p.y > 31.5), HULL_WHITE)
    # the sheave, hung under the beam
    p.put(p.box(-3, 3, 23, 28, -8.5, -5.5), STEEL)
    p.put(p.cyl((-1.5, 25, -7), (1.5, 25, -7), 2.8), BRASS)
    # the net drum and its flanges, the motor beside it, the warp led up to the sheave
    p.put(p.box(-14, 14, 0, 2, -2, 10), GRAPHITE)
    drum = p.cyl((-11, 7, 4), (11, 7, 4), 4.5)
    p.put(drum, NET)
    p.paint(drum & ((np.floor(p.x) % 3) == 0), ROPE)
    for x in (-11.5, 11.5):
        p.put(p.cyl((x - 1, 7, 4), (x + 1, 7, 4), 6.2), RED_PAINT)
    p.put(p.box(12.5, 17, 2, 10, 0, 8), GRAPHITE)
    p.put(p.box(13, 16.5, 9.5, 11, 1, 7), CHROME)
    p.put(p.tube((0, 11.5, 4), (0, 23, -7), 0.6), ROPE)
    n = Part((44, 24, NET_LENGTH + 4), (22, 12, NET_LENGTH + 2))
    # the warps out to the otter boards, the boards standing in the water
    mouth = 26
    for s in (-1, 1):
        n.put(n.tube((0, 0, 0), (s * 16, 0, -mouth), 0.5), STEEL)
        board = n.box(s * 16 - 0.8, s * 16 + 0.8, -5, 5, -mouth - 6, -mouth + 2)
        n.put(board, ORANGE)
        n.paint(board & (n.y < -2), STEEL)
        n.put(n.tube((s * 16, 0, -mouth - 2), (s * 12, 0, -mouth - 8), 0.5), STEEL)
    # the net, a funnel of mesh from its mouth to the cod end
    along = np.clip((-n.z - mouth - 8) / (NET_LENGTH - mouth - 14), 0, 1)
    rx, ry = 12 - 9 * along, 7 - 4.5 * along
    shell = np.abs((n.x / rx) ** 2 + (n.y / ry) ** 2 - 1) < 0.35
    body = (n.z < -mouth - 8) & (n.z > -NET_LENGTH + 6)
    mesh = ((np.floor(n.z) % 3) == 0) | ((np.floor(n.x + n.y) % 3) == 0)
    n.put(shell & body & mesh, NET)
    n.put(n.ball((0, 0, -NET_LENGTH + 4), 4.5, 0.8), NET)
    n.put(n.box(-4.5, 4.5, -2, 2, -NET_LENGTH + 5, -NET_LENGTH + 6.5), ORANGE)
    # the floats along the headline
    for k in range(-4, 5):
        n.put(n.ball((k * 2.6, 7.5 - abs(k) * 0.3, -mouth - 9), 1.3), ORANGE)
    return "trawl_winch", {"hull": p, "net": pivoted(n, (0, 25, -7))}


# The flap of the stern ramp, in voxels: its length, and where it is hinged, at the outer edge of
# the sill, level with the deck (`shared::vehicles::ramp::flap`).
RAMP_FLAP = 64
RAMP_HINGE = (0, 16, 8)


def stern_ramp():
    """The stern ramp of a ferry: a steel sill level with the deck and, hinged on its outer edge,
    the flap seven blocks wide and four long, ridged against slipping, kerbs along its sides and
    toes at its end; raised, it shuts the stern, its navy face out. `y` out of the stern, `z` up.
    The `flap` turns about its hinge: lying along `y` as drawn, standing up `z` once raised."""
    half = 56
    p = Part((116, 20, 20), (58, 0, 10))
    sill = p.box(-half, half, 0, 16, 2, 8)
    p.put(sill, GRAPHITE)
    p.paint(sill & (p.z > 7) & ((np.floor(p.y) % 4) == 0), STEEL)
    for x in (-40, -14, 14, 40):
        p.put(p.cyl((x - 5, 16, 6), (x + 5, 16, 6), 2.2), STEEL)
    p.put(p.box(-half, half, 0, 16, -8, 2), NAVY)
    f = Part((120, RAMP_FLAP + 4, 12), (60, 2, 8))
    plate = f.box(-half, half, 0, RAMP_FLAP, -4, 0)
    f.put(plate, NAVY)
    top = plate & (f.z > -1)
    f.paint(top, GRAPHITE)
    f.put(f.box(-half + 4, half - 4, 0, RAMP_FLAP - 4, 0, 0.8) & ((np.floor(f.y) % 6) == 0), STEEL)
    for s in (-1, 1):
        kerb = (f.x * s > half - 3) & (f.x * s < half) & (f.y > 0) & (f.y < RAMP_FLAP) & (f.z >= 0) & (f.z < 3)
        f.put(kerb, HULL_WHITE)
        f.paint(kerb & ((np.floor(f.y) % 16) < 8), RED_PAINT)
    toe = f.box(-half + 2, half - 2, RAMP_FLAP, RAMP_FLAP + 3, -2.5, 0) & (f.z < -(f.y - RAMP_FLAP) * 0.8 + 0.2)
    f.put(toe, STEEL)
    for x in (-40, -14, 14, 40):
        f.put(f.cyl((x - 4, 0, -2), (x + 4, 0, -2), 2.0), STEEL)
    return "stern_ramp", {"hull": p, "flap": pivoted(f, RAMP_HINGE)}


# Under the sea (`docs/rfcs/ship-modules.md`): the pressure hulls of a submarine, five wide and
# five deep, laid as the hulls are (`y` along the run, `z` up, the deck at `z = 8`), around the
# axis of their cylinder at `z = -32`; the room of the crew three wide and two high over a floor
# at `z = -40`; and the searchlight and the diving bell's davit.
SUB_HULL = Mat("272c33", 0.05, rough=0.55, metal=0.2, wear=0.14)
SUB_DECK = Mat("3b4148", 0.06, rough=0.8, metal=0.1, wear=0.12)
SUB_INSIDE = Mat("d9d3c2", 0.04, rough=0.6, wear=0.08)
BELL_YELLOW = Mat("e0a92c", 0.06, rough=0.45, metal=0.2, wear=0.2)
SUB_AXIS = -32
SUB_RADIUS = 39.5
SUB_ROOM = (24, -40, -8)
# the top of the red bottom of a submarine, under its white boot line, in voxels from the core's
# centre: dark steel over the axis of its hull and down its sides
SUB_WATER = -46


def sub_part(length, ahead=0, behind=0, top=4, side=4):
    """An empty grid around a pressure hull `length` blocks long, with room beyond its ends."""
    return Part((80 + 2 * side, length * 16 + ahead + behind, 82 + top), (40 + side, behind, 74))


def pressure_body(p, radius):
    """The solid of a pressure hull whose radius along `y` is `radius` (0 where there is none): its
    cylinder and the flat casing of its deck, dark steel over a red bottom, a white boot line
    between them, the casing's grating. Returns the solid."""
    round_ = np.hypot(p.x, p.z - SUB_AXIS) < radius
    casing = (np.abs(p.x) < 18 * radius / SUB_RADIUS) & (p.z < 8) & (p.z > SUB_AXIS) & (radius > 20)
    solid = round_ | casing
    p.put(solid, SUB_HULL)
    p.paint(solid & (p.z < SUB_WATER + 1.5), HULL_WHITE)
    p.paint(solid & (p.z < SUB_WATER), ANTIFOUL)
    top = solid & (p.z > 6) & (np.abs(p.x) < 18)
    p.paint(top, SUB_DECK)
    p.paint(top & ((np.floor(p.y) % 4) == 0), GRAPHITE)
    # the welded seams of the plates, ringing the hull
    p.paint(solid & ((np.floor(p.y) % 24) == 0) & (p.z < 6), GRAPHITE)
    return solid


def sub_room(p, n):
    """The room of the crew carved through a section `n` voxels long, open at both ends: its floor
    plates, its painted walls, a pipe along each upper corner and a lamp under the deck."""
    half, floor_at, ceiling = SUB_ROOM
    room = (np.abs(p.x) < half) & (p.z > floor_at) & (p.z < ceiling) & (p.y >= 0) & (p.y < n)
    p.cut(room)
    inside = (np.abs(p.x) < half + 2) & (p.z > floor_at - 2) & (p.z < ceiling + 2) & (p.y >= 0) & (p.y < n)
    p.paint(inside, SUB_INSIDE)
    floor = inside & (p.z <= floor_at)
    p.paint(floor, STEEL)
    p.paint(floor & (((np.floor(p.x / 3) + np.floor(p.y / 3)) % 2) == 0), GRAPHITE)
    for s in (-1, 1):
        p.put(p.cyl((s * (half - 2), 0, ceiling - 2.5), (s * (half - 2), n, ceiling - 2.5), 1.3), BRASS)
    for y in range(8, n, 16):
        p.put(p.box(-3, 3, y - 2, y + 2, ceiling - 1.5, ceiling), BRASS)
        p.put(p.box(-2, 2, y - 1.5, y + 1.5, ceiling - 2.5, ceiling - 1.5), LAMP)


def sub_bulkhead(p, at_y):
    """A bulkhead where the room of the sections beside ends at `at_y`: its riveted plate."""
    half, floor_at, ceiling = SUB_ROOM
    face = (np.abs(p.x) < half) & (p.z > floor_at) & (p.z < ceiling) & (np.abs(p.y - at_y) < 1.5)
    p.paint(face, SUB_INSIDE)
    p.paint(face & ((np.floor(p.x) % 8) == 0) & ((np.floor(p.z) % 8) == 0), BRASS)


def pressure_hull(name, kind="section", top=4):
    """A section of pressure hull three blocks long around the room of its crew; with `portholes`,
    two brass-rimmed glass portholes a side to look out of; a `tank`, all tank with no room, its
    flood holes along its bottom and its vent valve on the casing."""
    n = 48
    p = sub_part(3, top=top)
    radius = np.where((p.y >= 0) & (p.y < n), SUB_RADIUS, 0.0)
    pressure_body(p, radius)
    parts = {"hull": p}
    if kind == "tank":
        for s in (-1, 1):
            holes = (p.x * s > 28) & (np.abs(p.z - (SUB_AXIS - 22)) < 2.5) & ((np.floor(p.y) % 8) < 4)
            p.cut(holes & (p.y > 3) & (p.y < n - 3))
        p.put(p.cyl((0, 24, 8), (0, 24, 11), 3.5), STEEL)
        p.put(p.cyl((0, 24, 11), (0, 24, 12), 2), BRASS)
        sub_bulkhead(p, 0.5)
        sub_bulkhead(p, n - 0.5)
        return name, parts
    sub_room(p, n)
    if kind == "portholes":
        glass = Part(p.v.shape, p.origin)
        for y in (12, 36):
            d = np.hypot(p.y - y, p.z + 24)
            through = (np.abs(p.x) > 20) & (d < 4.5)
            p.cut(through)
            p.put((np.abs(p.x) > 32) & (np.abs(p.x) < SUB_RADIUS + 1) & (d >= 4.5) & (d < 7), BRASS)
            glass.put(through & (np.abs(p.x) > 34) & (np.abs(p.x) < 35.5), GLASS)
        parts["glass"] = glass
    return name, parts


def pressure_bow():
    """The bow of a submarine: the pressure hull rounded to its nose four blocks ahead, the bow
    planes folded along its casing, a bulkhead behind."""
    p = sub_part(4, ahead=2)
    t = np.clip((p.y - 24) / 40, 0, 1)
    radius = np.where((p.y >= 0) & (p.y < 64), SUB_RADIUS * np.sqrt(np.clip(1 - t**2, 0, 1)), 0.0)
    solid = pressure_body(p, radius)
    p.paint(solid & (np.hypot(p.x, p.z - SUB_AXIS) < 5) & (p.y > 60), BRASS)
    p.put((np.abs(p.x) > 30) & (np.abs(p.x) < 44) & (p.y > 20) & (p.y < 34) & (p.z > -3) & (p.z < -1), SUB_HULL)
    sub_bulkhead(p, 0.5)
    return "pressure_bow", {"hull": p}


# the screw of a submarine's stern, in voxels: where it turns past the end of its hull, on the
# hull's axis (`SUB_SCREW` of `crates/server/src/vehicles/forces.rs` is at the stern's centre)
SUB_SCREW_AT = (0, 54, SUB_AXIS)
SUB_RUDDER_AT = (0, 40, SUB_AXIS)


def pressure_stern():
    """The stern of a submarine: the pressure hull drawn to a point three blocks aft, its cross of
    planes and fins, the rudder behind the fins, and the screw on its shaft past the end. `y` aft,
    `z` up."""
    p = sub_part(3, ahead=22)
    t = np.clip(p.y / 48, 0, 1)
    radius = np.where((p.y >= 0) & (p.y < 48), SUB_RADIUS * (1 - 0.82 * t**1.6), 0.0)
    pressure_body(p, radius)
    sub_bulkhead(p, 0.5)
    p.put(p.cyl((0, 40, SUB_AXIS), (0, 54, SUB_AXIS), 2.2), STEEL)
    # the stern planes across, and the fixed fins over and under
    p.put((np.abs(p.x) < 46) & (p.y > 24) & (p.y < 40) & (np.abs(p.z - SUB_AXIS) < 1.2) & (np.abs(p.x) > 6), SUB_HULL)
    p.put((np.abs(p.x) < 1.2) & (p.y > 24) & (p.y < 40) & (np.abs(p.z - SUB_AXIS) < 30) & (np.abs(p.z - SUB_AXIS) > 6), SUB_HULL)
    rud = Part((6, 12, 64), (3, 1, 32))
    rud.put(rud.box(-1.0, 1.0, 0, 9, -28, 28) & (np.abs(rud.z) > 4), SUB_HULL)
    rud.paint(rud.box(-1.0, 1.0, 0, 9, -28, 28) & (rud.z < SUB_WATER - SUB_AXIS), ANTIFOUL)
    spin = Part((30, 10, 30), (15, 4, 15))
    spin.put(spin.tube((0, -2.5, 0), (0, 4, 0), 2.6, 1.2), BRONZE)
    blade = (spin.r < 13) & (spin.r > 2) & spin.angular(7, 0.2, 0.0)
    skew = np.abs(spin.y - (spin.a % (2 * np.pi / 7) - np.pi / 7) * 1.6) < 1.2
    spin.put(blade & skew, BRONZE)
    return "pressure_stern", {"hull": p, "rudder": pivoted(rud, SUB_RUDDER_AT), "spin": pivoted(spin, SUB_SCREW_AT)}


# the hatch of the conning tower, in voxels: its centre, the radius of its opening, and its hinge
# on the side of the sail, about which the client swings its lid (`HATCH` of
# `crates/shared/src/vehicles/submarine.rs` is its cell)
HATCH_AT = (-16, 40)
HATCH_R = 5.5
HATCH_HINGE = (-16, 33.5, 10)


def conning_tower():
    """A section of pressure hull under the sail: the sail streamlined over the deck, its bridge
    windows, the fairwater planes, two periscopes and a mast; aft of it, the hatch in the deck on
    its coaming, over a ladder down into the room. The `hatch` is its lid, hinged on the side of
    the sail."""
    name, parts = pressure_hull("conning_tower", top=66)
    p = parts["hull"]
    # the sail, a teardrop in plan
    u = (p.y - 16) / 15.5
    w = 7.5 * np.sqrt(np.clip(1 - u**2, 0, 1)) * (1 - 0.25 * np.clip(-u, 0, 1))
    sail = (np.abs(p.x) < w) & (p.z >= 6) & (p.z < 54)
    p.put(sail, SUB_HULL)
    p.paint(sail & (p.z > 51), GRAPHITE)
    p.paint(sail & (p.z > 44) & (p.z < 47) & (p.y < 12) & (p.y > 3), GLASS)
    p.cut((np.abs(p.x) < np.maximum(w - 1.5, 0)) & (p.z > 50) & (p.y > 4) & (p.y < 20))
    for s in (-1, 1):
        p.put((p.x * s > 6) & (p.x * s < 22) & (p.y > 6) & (p.y < 15) & (np.abs(p.z - 38) < 1.2), SUB_HULL)
    for y, top, r in ((20, 72, 1.3), (24, 66, 1.1), (27, 62, 0.8)):
        p.put(p.cyl((0, y, 50), (0, y, top), r), STEEL)
    p.put(p.cyl((0, 20, 70), (0, 22.5, 70), 1.6), GRAPHITE)
    # the hatch: its coaming, the opening down through the deck, the ladder below
    hx, hy = HATCH_AT
    d = np.hypot(p.x - hx, p.y - hy)
    p.cut((d < HATCH_R) & (p.z > SUB_ROOM[2] - 1) & (p.z < 12))
    p.put((d >= HATCH_R) & (d < HATCH_R + 1.6) & (p.z >= 6) & (p.z < 10), STEEL)
    lx = -20
    for y in (hy - 4.5, hy + 4.5):
        p.put(p.box(lx - 1, lx + 1, y - 0.8, y + 0.8, SUB_ROOM[1] - 0.5, 9), STEEL)
    for z in np.arange(SUB_ROOM[1] + 4, 8, 5.0):
        p.put(p.box(lx - 0.8, lx + 0.8, hy - 4, hy + 4, z - 0.7, z + 0.7), BRASS)
    lid = Part((16, 16, 6), (8, 1, 1))
    disc = (np.hypot(lid.x, lid.y - HATCH_R - 1) < HATCH_R + 1.2) & (lid.z > -0.5) & (lid.z < 1.2)
    lid.put(disc, SUB_HULL)
    lid.put((np.abs(np.hypot(lid.x, lid.y - HATCH_R - 1) - 2.6) < 0.6) & (lid.z >= 1.2) & (lid.z < 2.2), BRASS)
    lid.put(lid.box(-1.5, 1.5, -0.5, 1.5, -0.5, 1.5), STEEL)
    parts["hatch"] = pivoted(lid, HATCH_HINGE)
    return name, parts


def searchlight():
    """A searchlight on its pedestal: a drum on a yoke, finned, its brass-rimmed lens ahead, which
    glows while it shines (`live`). `y` ahead, `z` up, standing on the deck at `z = -8`."""
    p = Part((18, 18, 20), (9, 0, 11))
    p.put(p.box(-4, 4, 3, 13, -8, -5), GRAPHITE)
    p.put(p.cyl((0, 8, -5), (0, 8, -2), 3), STEEL)
    p.put((np.abs(np.abs(p.x) - 6) < 0.8) & (p.y > 6) & (p.y < 10) & (p.z > -3) & (p.z < 2), STEEL)
    drum = p.cyl((0, 2, 2), (0, 13, 2), 5.5)
    p.put(drum, SUB_HULL)
    p.paint(drum & ((np.floor(p.y) % 3) == 0) & (p.y < 10), GRAPHITE)
    p.put((np.abs(np.hypot(p.x, p.z - 2) - 5.2) < 1.0) & (p.y > 12.5) & (p.y < 14.5), BRASS)
    live = Part(p.v.shape, p.origin)
    live.put(live.cyl((0, 13, 2), (0, 14, 2), 4.4), LAMP)
    return "searchlight", {"hull": p, "live": live}


# the diving bell, in voxels: the sheave at the tip of the davit's arm, where its cable hangs,
# and the top of the bell raised, which the client lowers by its depth (`ARM` and
# `ARM_HEIGHT` of `crates/shared/src/vehicles/bell.rs`)
BELL_SHEAVE = (0, 56, 24)
BELL_TOP = (0, 56, 8)


def diving_bell():
    """The davit of a diving bell out of a transom, `y` aft, `z` up: its bracket and post, and the
    arm out over the water to the sheave. The `dive_cable` hangs a block down from the sheave
    (the client stretches it to the bell); the `dive_bell` is a yellow bell of steel, open
    underneath, its crown's lifting eye, its viewports and its ballast ring at the rim."""
    p = Part((16, 66, 52), (8, 0, 12))
    p.put(p.box(-6, 6, 0, 3, -8, 8), GRAPHITE)
    p.put(p.cyl((0, 8, -8), (0, 8, 36), 3), HULL_WHITE)
    p.put(p.cyl((0, 1, -2), (0, 8, -2), 1.5) | p.cyl((0, 1, 4), (0, 8, 4), 1.5), STEEL)
    p.put(p.box(-2.5, 2.5, 5, 58, 28, 35), HULL_WHITE)
    p.paint(p.box(-2.5, 2.5, 5, 58, 28, 35) & ((np.floor(p.y) % 12) < 2), BLACK)
    p.put(p.cyl((-3.5, 56, 28), (3.5, 56, 28), 4), STEEL)
    p.put(p.cyl((-4, 56, 28), (4, 56, 28), 1.2), BRASS)
    cable = Part((4, 4, 20), (2, 2, 18))
    cable.put(cable.box(-0.7, 0.7, -0.7, 0.7, -16, 0), STEEL)
    b = Part((52, 52, 54), (26, 26, 50))
    zf = b.z
    radius = 14 + 9 * np.clip(-zf / 46, 0, 1) ** 0.7
    dome = np.hypot(b.x, b.y) < np.where(zf > -10, 14 * np.sqrt(np.clip(1 - ((zf + 10) / 10) ** 2, 0, 1)), radius)
    body = dome & (zf < 0) & (zf > -48)
    b.put(body, BELL_YELLOW)
    inner = (np.hypot(b.x, b.y) < radius - 2.5) & (zf < -12) & (zf > -49)
    b.cut(inner)
    b.paint(body & (zf < -43), GRAPHITE)
    for k in range(4):
        a = k * np.pi / 2 + np.pi / 4
        c = np.array([np.cos(a), np.sin(a)])
        d = np.hypot(b.x - c[0] * (radius - 1), b.y - c[1] * (radius - 1))
        b.paint(body & (np.hypot(d, zf + 26) < 4.5), BRASS)
        b.paint(body & (np.hypot(d, zf + 26) < 3), GLASS)
    b.put((np.abs(np.hypot(b.x, zf - 2) - 2.2) < 0.8) & (np.abs(b.y) < 0.8), STEEL)
    b.put(b.cyl((0, 0, -2), (0, 0, 0.5), 2.5), STEEL)
    return "diving_bell", {
        "hull": p,
        "dive_cable": pivoted(cable, BELL_SHEAVE),
        "dive_bell": pivoted(b, BELL_TOP),
    }


# under the sea: after the others, which keep their seeds
SUBS = [
    pressure_bow,
    lambda: pressure_hull("pressure_hull"),
    lambda: pressure_hull("porthole_hull", "portholes"),
    lambda: pressure_hull("ballast_tank", "tank"),
    conning_tower,
    pressure_stern,
    searchlight,
    diving_bell,
]


HULLS = [
    (lambda: bow(3, 3, 1, "small_bow"), False),
    (lambda: hull_section(3, 2, 1, "small_hull"), False),
    (lambda: stern(3, 1, 1, "small_stern"), False),
    (lambda: bow(5, 4, 2, "hull_bow"), False),
    (lambda: hull_section(5, 3, 2, "hull_section"), False),
    (lambda: stern(5, 2, 2, "stern"), False),
    (lambda: bow(7, 6, 3, "large_bow"), False),
    (lambda: hull_section(7, 4, 3, "large_hull"), False),
    (lambda: stern(7, 3, 3, "large_stern"), False),
]
FITTINGS = [
    helm_seat,
    ship_wheel,
    wheelhouse,
    cabin,
    outboard_motor,
    ship_screw,
    funnel,
    sail_mast,
    lifeboat,
    anchor_winch,
    # last, so that the noise of the models before it stays the same
    foresail,
]


# the hollow hulls, below deck: after the others, which keep their seeds
HOLLOWS = [
    lambda: hollow(5, 3, "hollow_hull"),
    lambda: hollow(5, 1, "hull_companion", "companion"),
    lambda: hollow(5, 1, "hull_bulkhead", "bulkhead"),
    lambda: hollow(7, 4, "large_hollow_hull"),
    lambda: hollow(7, 1, "large_companion", "companion"),
    lambda: hollow(7, 1, "large_bulkhead", "bulkhead"),
]


# the great ships' (`docs/rfcs/ship-modules.md`, Big ships): after the others, which keep their
# seeds
GREAT = [
    lambda: bow(9, 8, 4, "great_bow"),
    lambda: hull_section(9, 4, 4, "great_hull"),
    lambda: stern(9, 3, 4, "great_stern"),
    lambda: hollow(9, 4, "great_hollow_hull"),
    lambda: hollow(9, 1, "great_companion", "companion"),
    lambda: hollow(9, 1, "great_bulkhead", "bulkhead"),
    passenger_deck,
    ship_bridge,
    deck_crane,
    stern_ramp,
    # the trades of the sea's (`docs/rfcs/ship-modules.md`, Trades of the sea)
    trawl_winch,
]
# the great ships' fittings that stand on a deck, the others lying as hulls do
GREAT_FITTINGS = ("passenger_deck", "ship_bridge", "deck_crane", "trawl_winch")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    only = set(sys.argv[1:])
    makers = [make for make, _ in HULLS] + FITTINGS + HOLLOWS + GREAT + SUBS
    for i, make in enumerate(makers):
        name, parts = make()
        if only and name not in only:
            continue
        pascal = "".join(word.capitalize() for word in name.split("_"))
        # all seen from the side: the hulls and what is put on a side lie along `y`, `z` up; the
        # fittings stand up `y`, `z` ahead
        hull = (i < len(HULLS) or i >= len(HULLS) + len(FITTINGS)) and name not in GREAT_FITTINGS
        lying = hull or name in ("outboard_motor", "ship_screw")
        # the wheel, the crane (its jib toward the eye) and the ramp (from over its flap) from
        # ahead
        order = (0, 1, 2) if name in ("ship_wheel", "deck_crane", "stern_ramp", "trawl_winch") else (1, 2, 0) if lying else (2, 1, 0)
        side_icon(parts, order).save(TEXTURES / f"items/{pascal}.png")
        triangles, atlas = write_glb(OUT / f"{name}.glb", parts, 101 + i)
        size = (OUT / f"{name}.glb").stat().st_size // 1024
        print(f"{name}: {triangles} triangles, atlas {atlas}, {size} KiB")


if __name__ == "__main__":
    main()
