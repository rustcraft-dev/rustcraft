"""The whale of the open sea (Whale, `docs/rfcs/living-sea.md`, L11): a humpback-like whale, 30
long from its nose to the tips of its flukes at its native size, 5.5 tall at its hump. A dark
slate back mottled paler, a pale throat and belly grooved from the chin to the navel, knobs and a
few barnacles on its long flat head, small eyes over the corners of its mouth, a blowhole on top
behind the head, a small hooked dorsal fin; long pectoral fins, white beneath and on their
knobbed leading edges, and broad flukes with a ragged trailing edge, white and black beneath.
Its calf is the same model drawn smaller (the game's `Giant::size`). Voxel 1/4.

Parts: `body` (the root, the chest and the belly), `head`, `fin_L` and `fin_R` (the pectoral
fins, hanging from the body), `tail1` to `tail3` (the tail, each hanging from the one before)
and `flukes`.

Positions at the native size, in blocks (forward, left, up) from the origin, the bottom-centre
of its 7 x 5 x 7 box (the head, the tail and the fins reach out of it):

| what | where, when |
|---|---|
| blowhole | (7.4, 0, 4.6) at rest (`WHALE_BLOWHOLE` in `crates/shared/src/world/giants.rs`) |
| nose | (14.0, 0, 2.2) |
| fluke tips | (-16.0, +-4.9, 2.5) at rest: 9.8 across |
| fin tips | (-0.4, +-10.4, 0.5) at rest |
| Walk, 3 s loop | one beat of the flukes, a wave running down the body; a cycle carries it 8 blocks |
| Idle, 6 s loop | a slow glide: a lazy beat, the fins sculling |
| Spout, 2.5 s | at the surface: the head and the back rise a little as it blows, and settle |
| Breach, 4.5 s | two hard beats, out of the water at 1.0 s (`WHALE_BREACH.leaves`), the fins flung wide as it rolls onto its back in the air, back into the water at 2.9 s (`lands`), rolling upright under it by 4.5 s |
| Fall, 3 s | it rolls belly up, the fins and the tail limp (the last frame is held) |

The server pitches the whole whale as it rises and dives (and steeply through its breach); the
clips bend it and roll it within that."""

import math

import numpy as np

PI = math.pi
VS = 1 / 4
BOX = (7.0, 5.0, 7.0)  # width, height, depth
SIDES = (("L", 1), ("R", -1))

# the spine: where its middle is along x, and its half width and half height there
SPINE = [  # x, z of the middle, half width, half height
    (14.2, 2.2, 0.55, 0.45),
    (13.0, 2.25, 1.35, 0.85),
    (10.5, 2.35, 2.2, 1.55),
    (7.5, 2.5, 2.75, 2.15),
    (3.5, 2.65, 2.95, 2.6),
    (0.0, 2.7, 2.85, 2.65),
    (-3.5, 2.75, 2.45, 2.35),
    (-7.0, 2.65, 1.7, 1.8),
    (-10.0, 2.55, 0.95, 1.2),
    (-12.6, 2.5, 0.5, 0.65),
    (-13.4, 2.5, 0.4, 0.45),
]
HEAD = (4.5, 0.0, 2.6)
BODY = (1.0, 0.0, 2.7)
TAILS = ((-3.5, 0.0, 2.75), (-7.0, 0.0, 2.65), (-10.3, 0.0, 2.55))
FLUKES = (-12.7, 0.0, 2.5)
FIN = (5.4, 2.55, 1.35)  # the left fin's root
BLOWHOLE = (7.4, 0.0, 4.6)
NOSE = (14.0, 0.0, 2.2)
FLUKE_TIP = (-16.0, 4.9, 2.5)
FIN_TIP = (-0.4, 10.4, 0.5)

MARKS = {"blowhole": ("head", BLOWHOLE), "nose": ("head", NOSE), "fluke_L": ("flukes", FLUKE_TIP),
         "fin_L": ("fin_L", FIN_TIP)}
EVENTS = {"Walk": [0, 18, 36, 54], "Idle": [0, 72], "Spout": [0, 24, 60], "Breach": [0, 24, 47, 70, 108],
          "Fall": [0, 72]}
PREVIEW = {"Walk": [0, 12, 24, 36, 48, 60], "Idle": [0, 36, 72, 108], "Spout": [0, 15, 30, 45, 60],
           "Breach": [0, 12, 24, 40, 56, 70, 90, 108], "Fall": [0, 24, 48, 72]}
HERO = ("Walk", 12, (0.62, 0.7, 0.34), 45)

FPS = 24
LEAVES, LANDS, BREACH_LENGTH = 1.0, 2.9, 4.5  # `WHALE_BREACH`


def mirror(p, s):
    return (p[0], s * p[1], p[2])


def spine_at(X):
    """The middle's height, the half width and the half height of the body at each x."""
    xs = [k[0] for k in SPINE][::-1]
    cols = [[k[i] for k in SPINE][::-1] for i in (1, 2, 3)]
    inside = (X <= SPINE[0][0]) & (X >= SPINE[-1][0])
    return [np.interp(X, xs, c) for c in cols], inside


# ------------------------------------------------------------------ the sculpt

def sculpt():
    import generate_giants as gg
    from generate_abyss_creatures import Sculpt, shades

    sc = Sculpt((-16.6, -11.2, -0.6), (14.8, 11.2, 6.4), VS, 31)
    Mo = sc.M
    X, Y, Z = Mo.X, Mo.Y, Mo.Z
    sc.nz = gg.noise(Mo, 1.2, 4)
    mottle = gg.noise(Mo, 2.2, 17)
    rng = np.random.default_rng(31)

    slate, slate2 = shades("#2d3843", 0.05), shades("#3b4855", 0.05)
    pale_mottle = shades("#6c7b88", 0.05)
    flank = shades("#4b5864", 0.05)
    belly, groove = shades("#d6dcdf", 0.04), shades("#9aa6ae", 0.04)
    white, ink = shades("#e8ebea", 0.03), shades("#1c2329", 0.04)
    knob, barnacle = shades("#46525d", 0.05), shades("#d2cbb6", 0.06)
    mouth, eye, eye_rim = "#161c21", "#0c0f12", "#8b969e"

    sc.part("body", BODY)
    sc.part("head", HEAD, "body")
    parent = "body"
    for k, at in enumerate(TAILS):
        sc.part(f"tail{k + 1}", at, parent)
        parent = f"tail{k + 1}"
    sc.part("flukes", FLUKES, parent)
    for side, s in SIDES:
        sc.part(f"fin_{side}", mirror(FIN, s), "body")

    # the body: an ellipse across, wider than tall, a little flat beneath
    (zc, half_w, half_h), inside = spine_at(X)
    dz = Z - zc
    flat = np.where(dz < 0, 1.12, 1.0)
    across = (np.abs(Y) / half_w) ** 2.2 + (np.abs(dz) * flat / half_h) ** 2.2
    body = inside & (across <= 1.0)
    angle = np.arctan2(np.abs(Y), -dz)  # 0 straight down, pi straight up

    # the parts, by where along it a voxel is
    def region(lo, hi):
        return body & (X >= lo) & (X < hi)

    regions = {"head": region(HEAD[0], 99), "body": region(TAILS[0][0], HEAD[0]),
               "tail1": region(TAILS[1][0], TAILS[0][0]), "tail2": region(TAILS[2][0], TAILS[1][0]),
               "tail3": region(FLUKES[0], TAILS[2][0]), "flukes": region(-99, FLUKES[0])}
    # each joint plugged: a collar of the child, inside the parent's skin, that fills the gap a
    # bend opens at the joint
    inner = body & (across < 0.75)
    collars = {"head": inner & (X >= HEAD[0] - 0.75) & (X < HEAD[0])}
    for part, (x, _, _) in (("tail1", TAILS[0]), ("tail2", TAILS[1]), ("tail3", TAILS[2]), ("flukes", FLUKES)):
        collars[part] = inner & (X >= x) & (X < x + 0.75)

    # the head: a line of the mouth from the nose back and down, the eye over its corner, knobs
    # on its top and on its chin, a few barnacles
    mouth_z = np.interp(X, [8.3, 14.2], [1.55, 2.05])
    shell = body & (across > 0.72)
    sc.put("head", shell & (X > 8.3) & (np.abs(Z - mouth_z) < 0.14) & (dz < 0.2), mouth)
    for s in (1, -1):
        e = np.array([8.6, 0.0, 2.05])
        (_, hw, _), _ = spine_at(np.array([8.6]))
        e[1] = s * (float(hw[0]) - 0.15)
        sc.put("head", Mo.ellipsoid(e, (0.18, 0.3, 0.16)), eye)
        sc.put("head", Mo.ellipsoid(e, (0.32, 0.42, 0.3)) & body, eye_rim)
    blow = np.array(BLOWHOLE)
    for s in (1, -1):
        sc.put("head", Mo.box((blow[0] - 0.35, s * 0.14 - 0.1, blow[2] - 0.45), (blow[0] + 0.35, s * 0.14 + 0.1, blow[2] + 0.2)) & body, ink)
    sc.put("head", Mo.ellipsoid(blow + (0.55, 0, -0.15), (0.45, 0.55, 0.3)) & ~body, slate2)
    for _ in range(46):
        x = rng.uniform(9.0, 14.0)
        (zx, hw, hh), _ = spine_at(np.array([x]))
        side = rng.uniform(-0.8, 0.8)
        top = rng.random() < 0.7
        c = (x, side * float(hw[0]) * 0.75, float(zx[0]) + (1 if top else -1) * float(hh[0]) * math.sqrt(max(0.0, 1 - side * side * 0.56)))
        sc.put("head", Mo.ellipsoid(c, (0.22, 0.22, 0.2)), knob if top else belly)
    for _ in range(7):
        x = rng.uniform(10.0, 13.6)
        (zx, hw, hh), _ = spine_at(np.array([x]))
        c = (x, rng.uniform(-0.6, 0.6), float(zx[0]) - float(hh[0]) * 0.95)
        sc.put("head", Mo.ellipsoid(c, (0.32, 0.3, 0.26)), barnacle)

    # the dorsal fin: a small hook on a hump, two thirds of the way back
    hump = (-6.6, 0.0, 2.7 + 1.95)
    dorsal = Mo.fan([np.array(hump) + d for d in ((1.6, 0, -0.3), (-0.2, 0, 1.05), (-0.75, 0, 0.95), (-1.0, 0, -0.2))], 0.5)
    sc.put("tail1", dorsal & (X >= TAILS[1][0]), slate)
    sc.put("tail2", dorsal, slate)

    # the flukes: broad, swept back, notched in the middle, ragged at their trailing edge
    fl = np.zeros(Mo.shape, bool)
    for s in (1, -1):
        pts = [(-12.5, 0.0), (-13.6, s * 2.2), (-14.9, s * 4.1), (-16.0, s * 4.9), (-15.6, s * 3.9),
               (-15.0, s * 2.4), (-14.7, s * 0.9), (-14.3, 0.0)]
        fl |= Mo.fan([np.array((x, y, FLUKES[2])) for x, y in pts], 0.42)
    ragged = (X < -14.6) & (np.sin(Y * 5.3) > 0.55)
    fl &= ~ragged
    sc.put("flukes", fl & (Z >= FLUKES[2]), slate)
    sc.put("flukes", fl & (mottle > 0.35), ink)
    sc.put("flukes", fl, white)
    sc.put("flukes", regions["flukes"], slate)

    # the fins: long, narrow, white beneath and along their knobbed leading edge, dark above near
    # the body
    for side, s in SIDES:
        name = f"fin_{side}"
        lead = [mirror(p, s) for p in ((6.4, 2.5, 1.5), (4.6, 5.2, 1.2), (2.6, 7.8, 0.9), (0.3, 10.3, 0.55))]
        trail = [mirror(p, s) for p in ((4.5, 2.5, 1.25), (2.9, 5.0, 1.0), (1.2, 7.4, 0.75), (-0.4, 10.4, 0.5))]
        fin = Mo.strip(lead, trail, 0.5)
        for a, b in zip(lead, lead[1:]):
            for t in np.linspace(0, 1, 4, endpoint=False):
                c = np.array(a) + (np.array(b) - np.array(a)) * t
                sc.put(name, Mo.ellipsoid(c, (0.3, 0.3, 0.26)), white)
        over = fin & (Z > np.interp(np.abs(Y), [2.5, 10.4], [1.4, 0.65]))
        sc.put(name, over & (np.abs(Y) < 7.2) & (mottle < 0.45), slate2)
        sc.put(name, fin, white)

    # the skin: the back dark and mottled, the flanks lighter low down; the throat and the belly
    # pale and grooved from the chin to the navel, darker behind it
    for part, collar in collars.items():
        sc.put(part, collar, slate2)
    for part, mask in regions.items():
        if part == "flukes":
            continue
        low = mask & (angle < 0.95 + 0.15 * sc.nz)
        grooved = mask & (angle < 1.2 + 0.1 * sc.nz) & (X > -1.0)
        pleat = (np.mod(angle * 9.5 + 0.4 * np.sin(X * 0.25), 1.0) < 0.28) & (angle < 1.15)
        sc.put(part, grooved & pleat, groove)
        sc.put(part, grooved, belly)
        sc.put(part, low & (mottle > 0.25), pale_mottle)
        sc.put(part, low, flank)
        side = mask & (angle < 1.5 + 0.2 * sc.nz)
        sc.put(part, side & (mottle > 0.5), pale_mottle)
        sc.put(part, side, flank if part in ("head",) else slate2)
        sc.put(part, mask & (mottle > 0.62), slate2)
        sc.put(part, mask, slate)
    return sc


# ------------------------------------------------------------------ posing

def beat(p, phase, amp, body_amp=1.0, head_amp=1.0):
    """The tail bent by a wave of `amp` (degrees at the flukes) at `phase` (radians), running from
    the body to the flukes; the body and the head swaying against it."""
    s = math.sin
    p.set("body", off=(0, 0, 0.06 * body_amp * math.cos(phase)), rot=(-1.2 * body_amp * s(phase + 0.5), 0, 0))
    p.set("head", rot=(1.4 * head_amp * s(phase + 1.3), 0, 0))
    p.set("tail1", rot=(0.25 * amp * s(phase - 0.5), 0, 0))
    p.set("tail2", rot=(0.4 * amp * s(phase - 1.1), 0, 0))
    p.set("tail3", rot=(0.55 * amp * s(phase - 1.7), 0, 0))
    p.set("flukes", rot=(0.9 * amp * s(phase - 2.4), 0, 0))


def fins(p, pitch=0.0, roll=0.0, yaw=0.0):
    """Both fins turned alike: `roll` raises their tips, `yaw` sweeps them forward."""
    p.side("fin", "L", rot=(pitch, -roll, yaw))
    p.side("fin", "R", rot=(pitch, -roll, yaw))


def swim(gg, rig, L, amp, fin_amp):
    clip = gg.Clip(rig, L)
    for f in range(L + 1):
        ph = 2 * PI * f / L
        p = gg.Pose(rig)
        beat(p, ph, amp)
        fins(p, pitch=3 * fin_amp * math.sin(ph + 0.8), roll=5 * fin_amp * math.sin(ph), yaw=4 * fin_amp * math.sin(ph - 0.6))
        clip.add(f, p)
    return clip


def spout(gg, rig):
    """2.5 s: the head and the back lift a little as it blows, then settle; a lazy beat."""
    L = 60
    c = gg.curve
    lift = c((0, 0.0), (14, 0.25), (34, 0.25), (L, 0.0))
    nod = c((0, 0.0), (14, -3.0), (34, -2.5), (L, 0.0))
    clip = gg.Clip(rig, L)
    for f in range(L + 1):
        ph = 2 * PI * f / L
        p = gg.Pose(rig)
        beat(p, ph, 6.0, body_amp=0.5, head_amp=0.3)
        p.set("body", off=(0, 0, lift(f)), rot=(nod(f) * 0.5, 0, 0))
        p.set("head", rot=(nod(f), 0, 0))
        fins(p, roll=6 * math.sin(ph), yaw=-4)
        clip.add(f, p)
    return clip


def breach(gg, rig):
    """4.5 s: two hard beats, out at 1.0 s; in the air the fins flung wide, the body arched, it
    rolls onto its back and falls in at 2.9 s; under the water it rolls on upright."""
    L = round(BREACH_LENGTH * FPS)
    out, back = round(LEAVES * FPS), round(LANDS * FPS)
    c = gg.curve
    roll = c((0, 0.0), (out, 0.0), (back, 150.0), (L - 6, 360.0), (L, 360.0))
    spread = c((0, -25.0), (out - 4, -25.0), (out + 8, 40.0), (back - 4, 40.0), (back + 6, 0.0), (L, 0.0))
    arch = c((0, 0.0), (out, 0.0), (out + 14, -8.0), (back, -4.0), (back + 10, 0.0), (L, 0.0))
    clip = gg.Clip(rig, L)
    for f in range(L + 1):
        p = gg.Pose(rig)
        if f <= out:
            ph = 2 * PI * 2 * f / out
            beat(p, ph, 26.0, body_amp=1.5)
        else:
            beat(p, 0.0, 0.0, body_amp=0.0, head_amp=0.0)
            a = arch(f)
            p.set("head", rot=(a, 0, 0))
            for k, part in enumerate(("tail1", "tail2", "tail3", "flukes")):
                p.set(part, rot=(-a * (0.6 + 0.3 * k), 0, 0))
        p.set("body", rot=(0, roll(f), 0))
        fins(p, roll=spread(f), yaw=8 if f > out else -18)
        clip.add(f, p)
    return clip


def fall(gg, rig):
    """3 s: it rolls belly up, the fins and the tail going limp; held."""
    L = 72
    c = gg.curve
    roll = c((0, 0.0), (48, 180.0), (L, 180.0))
    limp = c((0, 0.0), (48, 1.0), (L, 1.0))
    clip = gg.Clip(rig, L)
    for f in range(L + 1):
        p = gg.Pose(rig)
        k = limp(f)
        p.set("body", rot=(0, roll(f), 0))
        p.set("head", rot=(4 * k, 0, 0))
        for n, part in enumerate(("tail1", "tail2", "tail3", "flukes")):
            p.set(part, rot=(3 * k * (n + 1), 0, 0))
        fins(p, roll=-20 * k, yaw=-6 * k)
        clip.add(f, p)
    return clip


def clips(rig):
    import generate_giants as gg
    return {"Walk": swim(gg, rig, 72, 22.0, 1.0), "Idle": swim(gg, rig, 144, 9.0, 1.6),
            "Spout": spout(gg, rig), "Breach": breach(gg, rig), "Fall": fall(gg, rig)}
