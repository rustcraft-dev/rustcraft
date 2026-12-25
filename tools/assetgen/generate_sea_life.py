"""Builds the creatures of the living sea (`docs/rfcs/living-sea.md`, L12),
assets/models/animated/<Name>.glb, voxel by voxel in Blender, with the parts, palettes and exporter
of `generate_hostiles.py`: the Dolphin, the SeaTurtle, the MantaRay, the Stingray, the Jellyfish,
the Crab and the Octopus; the birds of the sea (L13), the Gull and the Gannet; and the Shark
(L14). Each has Idle and Walk, and Attack or Run where it strikes or darts;
the exporter sorts the clips by name into the glTF animations. Colours marked `*` glow (the
jellyfish's). The models face -Y in Blender, +Z in glTF, the bottom of their box on the origin.

Usage:
  blender --background --factory-startup --python tools/assetgen/generate_sea_life.py -- [Name ...]
  blender --background --factory-startup --python tools/assetgen/generate_sea_life.py -- --render DIR [Name ...]
"""

import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import generate_hostiles as h  # noqa: E402
from generate_hostiles import bob, box, keys, mirror, swing  # noqa: E402

PI = math.pi
EYE = "#101418"


def pick(rng, colours):
    return lambda *_: rng.choice(colours)


# ------------------------------------------------------------------ the dolphin

def dolphin():
    """A sleek grey dolphin, 36 voxels from its beak to its flukes: dark back, pale belly, a
    curved dorsal fin; its tail stock flexes up and down."""
    rng = random.Random(41)
    back, side, belly = ["#4a5f70", "#516777", "#465a6a"], ["#7d93a3", "#8599a8"], "#dfe6ea"
    centre = 5  # the height of its axis
    body, tail = {}, {}
    for j in range(-17, 18):
        along = (j + 17) / 35
        # thickest a third of the way back, thin at the tail stock
        r = 4.3 * math.sin(PI * min(1.0, 0.08 + along * 0.95)) ** 0.7
        if j > 8:
            r = max(1.2, r * 0.8)
        for i in range(-6, 6):
            for k in range(0, 11):
                x, z = (i + 0.5) / (r * 0.82), (k - centre + 0.5) / r
                if x * x + z * z > 1:
                    continue
                height = k - centre
                colour = belly if height < -r * 0.35 else rng.choice(back) if height > r * 0.25 else rng.choice(side)
                (tail if j > 7 else body)[(i, j, k)] = colour
    # the beak and the melon over it
    for j in range(-21, -17):
        for i in (-1, 0):
            body[(i, j, centre - 1)] = belly
            body[(i, j, centre)] = rng.choice(side)
    for i in (-3, 2):
        body[(i, -12, centre + 1)] = EYE
    # the dorsal fin, curved back
    for n, (j0, top) in enumerate(((-3, 4), (-2, 4), (-1, 4), (0, 3), (1, 3), (2, 2), (3, 2), (4, 1))):
        base = centre + 3 + (1 if n > 3 else 2)
        for k in range(base, base + top):
            body[(-1, j0 + (k - base), k)] = back[0]
            body[(0, j0 + (k - base), k)] = back[0]
    # the flukes, flat and wide
    for j in range(16, 21):
        spread = 2 + (j - 16) * 2 if j < 19 else 7 - (j - 19) * 2
        for i in range(-spread, spread):
            if j >= 19 and abs(i + 0.5) < 1.5:
                continue
            tail[(i, j, centre - 1)] = back[1]
    fin = {}
    for n in range(5):
        for j in range(-9 + n // 2, -6 + n // 2):
            fin[(-5 - n, j, centre - 2 - n // 2)] = rng.choice(back)
    parts = {"body": body, "tail": tail, "fin_L": fin, "fin_R": mirror(fin)}
    pivots = {"body": (0, 0, centre), "tail": (0, 7.5, centre), "fin_L": (-4.5, -7, centre - 2),
              "fin_R": (4.5, -7, centre - 2)}
    return parts, pivots, {"tail": (-18, 0, 0), "fin_L": (0, -15, 0), "fin_R": (0, 15, 0)}


def clips_dolphin():
    walk = {"tail": swing(24, period=12, axis=0), "body": swing(4, period=12, axis=0, phase=PI),
            "fin_L": swing(8, period=12, axis=1), "fin_R": swing(-8, period=12, axis=1)}
    run = {"tail": swing(34, period=8, frames=24, axis=0), "body": swing(6, period=8, frames=24, axis=0, phase=PI),
           "fin_L": keys((0, (0, -20, 0)), (24, (0, -20, 0))), "fin_R": keys((0, (0, 20, 0)), (24, (0, 20, 0)))}
    idle = {"tail": swing(10, period=36, frames=72, axis=0), "body": bob(0.4, period=36, frames=72),
            "fin_L": swing(6, period=36, frames=72, axis=1), "fin_R": swing(-6, period=36, frames=72, axis=1)}
    return {"Idle": idle, "Run": run, "Walk": walk}


# ------------------------------------------------------------------ the sea turtle

def sea_turtle():
    """A green sea turtle: a domed shell of scutes, a pale plastron, a blunt head, long front
    flippers it flies through the water with and small hind ones."""
    rng = random.Random(42)
    scute, seam, plastron = ["#6b5a2e", "#7a6833", "#5d4f27", "#806d3a"], "#a89058", "#d9c99a"
    skin = ["#7d8c5e", "#71814f", "#869566"]
    spots = "#c9c49a"
    shell = {}
    for i in range(-8, 8):
        for j in range(-11, 11):
            r = math.hypot((i + 0.5) / 8, (j + 0.5) / 11)
            if r > 1:
                continue
            top = 3 + round(4 * math.sqrt(max(0.0, 1 - r * r)))
            for k in range(2, top + 1):
                shell[(i, j, k)] = rng.choice(scute)
            # the seams between the scutes, on the top
            if (i + 8) % 5 == 0 or (j + 11) % 6 == 0:
                shell[(i, j, top)] = seam
            if r < 0.9:
                shell[(i, j, 1)] = plastron
    head = {}
    box(head, range(-2, 2), range(-16, -10), range(2, 6), pick(rng, skin))
    for (i, j, k) in list(head):
        if rng.random() < 0.2:
            head[(i, j, k)] = spots
    head[(-2, -14, 4)] = EYE
    head[(1, -14, 4)] = EYE
    flipper = {}
    for n, i in enumerate(range(-8, -18, -1)):
        width = 4 if n < 3 else 3 if n < 7 else 2
        for j in range(-7 + n // 2, -7 + n // 2 + width):
            flipper[(i, j, 2)] = rng.choice(skin)
            if n < 5:
                flipper[(i, j, 3)] = rng.choice(skin)
    hind = {}
    for n, i in enumerate(range(-6, -10, -1)):
        for j in range(7 + n // 2, 10 + n // 2):
            hind[(i, j, 2)] = rng.choice(skin)
    shell[(0, 11, 2)] = skin[0]
    shell[(-1, 11, 2)] = skin[0]
    parts = {"shell": shell, "head": head, "flip_L": flipper, "flip_R": mirror(flipper),
             "hind_L": hind, "hind_R": mirror(hind)}
    pivots = {"shell": (0, 0, 2), "head": (0, -10, 3.5), "flip_L": (-7, -6, 2.5), "flip_R": (7, -6, 2.5),
              "hind_L": (-5.5, 7.5, 2.5), "hind_R": (5.5, 7.5, 2.5)}
    return parts, pivots, {"flip_L": (0, -25, 15), "flip_R": (0, 25, -15), "head": (8, 0, 0)}


def clips_turtle():
    def stroke(amp, period, frames):
        # the front flippers beat down and sweep back, the hind ones paddle
        return {"flip_L": swing(amp, period=period, frames=frames, axis=1),
                "flip_R": swing(-amp, period=period, frames=frames, axis=1),
                "hind_L": swing(amp / 3, period=period, frames=frames, axis=2, phase=PI / 2),
                "hind_R": swing(-amp / 3, period=period, frames=frames, axis=2, phase=PI / 2),
                "shell": bob(0.5, period=period, frames=frames, phase=PI / 2),
                "head": swing(4, period=period, frames=frames, axis=0, phase=PI)}
    return {"Idle": stroke(10, 72, 72), "Walk": stroke(32, 36, 36)}


# ------------------------------------------------------------------ the manta ray

def manta_ray():
    """A manta ray, 40 voxels from wingtip to wingtip: black back with white shoulder patches,
    a white belly, the two horns of its mouth and a long thin tail."""
    rng = random.Random(43)
    top, patch, under = ["#20262d", "#262d35", "#1c2228"], "#cfd6dc", "#e6ebee"
    body, wing = {}, {}
    for i in range(0, 20):
        x = (i + 0.5) / 20
        # the leading edge sweeps back to the tip, the trailing edge comes in to the tail
        front = -10 + 15 * x ** 1.5
        back = 9 - 4 * x - 3 * x ** 6
        for j in range(math.floor(front), math.ceil(back)):
            thick = 3 if i < 5 else 2 if i < 9 else 1
            for k in range(1, 1 + thick):
                colour = rng.choice(top) if k == thick else under
                if k == thick and 5 <= i <= 10 and -5 + (i - 5) // 2 <= j <= -2 + (i - 5) // 2:
                    colour = patch
                cell = (-1 - i, j, k)
                (body if i < 5 else wing)[cell] = colour
    body = {**body, **mirror(body)}
    for k in (2, 3):
        body[(-5, -9, k)] = EYE if k == 3 else top[0]
        body[(4, -9, k)] = EYE if k == 3 else top[0]
    # the horns of the mouth
    for side in (-1, 1):
        for n, j in enumerate(range(-13, -9)):
            i = side * (3 + (1 if n == 0 else 0)) - (1 if side < 0 else 0)
            body[(i, j, 1)] = top[1]
            body[(i, j, 2)] = top[1]
    tail = {}
    for j in range(8, 24):
        tail[(0 if j % 2 else -1, j, 2)] = top[2]
    parts = {"body": body, "wing_L": wing, "wing_R": mirror(wing), "tail": tail}
    pivots = {"body": (0, 0, 2), "wing_L": (-5, 0, 2), "wing_R": (5, 0, 2), "tail": (0, 8, 2)}
    return parts, pivots, {"wing_L": (0, -22, 0), "wing_R": (0, 22, 0)}


def clips_ray(slow, fast, amp):
    def beat(a, period, frames):
        return {"wing_L": swing(a, period=period, frames=frames, axis=1),
                "wing_R": swing(-a, period=period, frames=frames, axis=1),
                "body": bob(0.6, period=period, frames=frames, phase=PI),
                "tail": swing(6, period=period, frames=frames, axis=2, phase=PI / 2)}
    return {"Idle": beat(amp / 3, slow * 2, slow * 2), "Run": beat(amp * 1.2, fast, fast * 2),
            "Walk": beat(amp, slow, slow)}


def clips_manta():
    return clips_ray(48, 20, 26)


# ------------------------------------------------------------------ the stingray

def stingray():
    """A small round stingray of the sandy floors, the colour of the sand with dark spots, a
    thin tail with its spine; it lies flat."""
    rng = random.Random(44)
    sand, spots, under = ["#a08866", "#ab926f", "#957d5c"], "#6e5c43", "#e6ddd0"
    body, wing = {}, {}
    for i in range(0, 7):
        for j in range(-7, 7):
            r = math.hypot((i + 0.5) / 7, (j + 0.5) / 7)
            if r > 1:
                continue
            thick = 2 if r < 0.55 else 1
            for k in range(0, thick):
                colour = under if k == 0 and thick == 2 else rng.choice(sand)
                if k == thick - 1 and rng.random() < 0.12:
                    colour = spots
                (body if i < 3 else wing)[(-1 - i, j, k)] = colour
    body = {**body, **mirror(body)}
    body[(-2, -3, 2)] = "#2a241c"
    body[(1, -3, 2)] = "#2a241c"
    tail = {}
    for j in range(7, 19):
        tail[(0 if j < 13 else -1, j, 1)] = "#5a4a36"
    tail[(0, 12, 2)] = "#d8d0c0"
    parts = {"body": body, "wing_L": wing, "wing_R": mirror(wing), "tail": tail}
    pivots = {"body": (0, 0, 1), "wing_L": (-3, 0, 1), "wing_R": (3, 0, 1), "tail": (0, 7, 1)}
    return parts, pivots, {"wing_L": (0, -10, 0), "wing_R": (0, 10, 0), "tail": (0, 0, 12)}


def clips_stingray():
    clips = clips_ray(24, 8, 14)
    # lying on the sand, it only ripples the edges of its disc
    clips["Idle"] = {"wing_L": swing(3, period=48, frames=48, axis=1),
                     "wing_R": swing(-3, period=48, frames=48, axis=1),
                     "tail": swing(4, period=48, frames=48, axis=2)}
    return clips


# ------------------------------------------------------------------ the jellyfish

JELLY_TOP = 18


def jellyfish():
    """A moon jellyfish: a pale violet bell with four glowing rings, a glowing rim of four
    flaps, four frilled arms under it and glowing tentacles hanging from the rim."""
    rng = random.Random(45)
    bell_colours, ring, rim, arm, tentacle = ["#cdb9e6", "#d7c6ee", "#c5b0e0"], "*#ff8fd0", "*#9fd8ff", "#efd6f6", "*#b6e2ff"
    bell = {}
    radius = 6
    for i in range(-radius, radius):
        for j in range(-radius, radius):
            r = math.hypot(i + 0.5, j + 0.5) / radius
            if r > 1:
                continue
            top = 13 + round(4.5 * math.sqrt(max(0.0, 1 - r * r)))
            bottom = 13 if r < 0.75 else 14
            for k in range(bottom, top + 1):
                bell[(i, j, k)] = rng.choice(bell_colours)
            # the four rings of the gonads, glowing through the top
            for a in range(4):
                cx, cy = 2.2 * math.cos(a * PI / 2 + PI / 4), 2.2 * math.sin(a * PI / 2 + PI / 4)
                if abs(math.hypot(i + 0.5 - cx, j + 0.5 - cy) - 1.1) < 0.6:
                    bell[(i, j, top)] = ring
    flaps = {name: {} for name in ("skirt_N", "skirt_S", "skirt_E", "skirt_W")}
    for i in range(-radius - 1, radius + 1):
        for j in range(-radius - 1, radius + 1):
            r = math.hypot(i + 0.5, j + 0.5)
            if not radius - 0.6 <= r <= radius + 0.9:
                continue
            angle = math.atan2(j + 0.5, i + 0.5)
            name = ("skirt_E", "skirt_S", "skirt_W", "skirt_N")[round(angle / (PI / 2)) % 4]
            flaps[name][(i, j, 12)] = rim
            flaps[name][(i, j, 13)] = rim if rng.random() < 0.5 else rng.choice(bell_colours)
    arms = {}
    for a in range(4):
        dx, dy = math.cos(a * PI / 2 + PI / 4), math.sin(a * PI / 2 + PI / 4)
        for n, k in enumerate(range(12, 4, -1)):
            wiggle = 0.6 * math.sin(n * 1.3 + a)
            i, j = round(dx * (1 + n * 0.25) + wiggle - 0.5), round(dy * (1 + n * 0.25) - 0.5)
            arms[(i, j, k)] = arm
    tentacles = {}
    for t in range(8):
        a = t * PI / 4 + PI / 8
        i0, j0 = round(math.cos(a) * (radius - 0.5) - 0.5), round(math.sin(a) * (radius - 0.5) - 0.5)
        cells = {}
        length = 9 + (t * 5) % 4
        for n in range(length):
            drift = round(0.8 * math.sin(n * 0.7 + t))
            cells[(i0 + (drift if t % 2 else 0), j0 + (0 if t % 2 else drift), 11 - n)] = tentacle
        tentacles[f"tentacle{t}"] = (cells, (i0 + 0.5, j0 + 0.5, 12))
    parts = {"bell": bell, "arms": arms, **flaps}
    pivots = {"bell": (0, 0, 15), "arms": (0, 0, 12)}
    for name, cells in flaps.items():
        dx, dy = {"skirt_N": (0, -1), "skirt_S": (0, 1), "skirt_E": (1, 0), "skirt_W": (-1, 0)}[name]
        pivots[name] = (dx * radius, dy * radius, 14)
    for name, (cells, pivot) in tentacles.items():
        parts[name] = cells
        pivots[name] = pivot
    return parts, pivots, {"skirt_N": (-20, 0, 0), "skirt_S": (20, 0, 0), "skirt_E": (0, 20, 0), "skirt_W": (0, -20, 0)}


def clips_jellyfish():
    def pulse(period, frames, amp, rise):
        # the rim flaps close in, the bell lifts, then the flaps open again: a beat of the bell
        clip = {"skirt_N": swing(-amp, period=period, frames=frames, axis=0),
                "skirt_S": swing(amp, period=period, frames=frames, axis=0),
                "skirt_E": swing(amp, period=period, frames=frames, axis=1),
                "skirt_W": swing(-amp, period=period, frames=frames, axis=1),
                "bell": bob(rise, period=period, frames=frames),
                "arms": bob(rise * 0.6, period=period, frames=frames, phase=-0.6)}
        for t in range(8):
            clip[f"tentacle{t}"] = swing(6 + t % 3 * 2, period=frames, frames=frames, axis=t % 2,
                                         phase=t * 0.8)
        return clip
    attack = pulse(12, 24, 28, 1.0)
    return {"Attack": attack, "Idle": pulse(48, 48, 14, 0.8), "Walk": pulse(32, 64, 22, 1.2)}


# ------------------------------------------------------------------ the crab

def crab():
    """A red shore crab: a wide shell, eyes on stalks, two claws held up and three legs each
    side. It faces -Y as the others; the server turns it sideways as it walks."""
    rng = random.Random(46)
    shell, belly, leg = ["#c4502b", "#b8462a", "#cf5d36"], "#e8b48a", ["#b04428", "#c25230"]
    body = {}
    for i in range(-5, 5):
        for j in range(-4, 4):
            r = math.hypot((i + 0.5) / 5, (j + 0.5) / 4)
            if r > 1.05:
                continue
            top = 4 + (1 if r < 0.7 else 0)
            for k in range(2, top + 1):
                body[(i, j, k)] = belly if k == 2 else rng.choice(shell)
    for i in (-2, 1):
        body[(i, -4, 5)] = shell[0]
        body[(i, -4, 6)] = EYE
    claw = {}
    box(claw, range(-7, -5), range(-6, -3), range(3, 5), pick(rng, shell))
    box(claw, range(-8, -5), range(-9, -6), range(3, 6), pick(rng, shell))
    claw[(-8, -10, 5)] = "#3a1a10"
    claw[(-6, -10, 4)] = "#3a1a10"
    legs = {}
    for j in (-2, 0, 2):
        for n, i in enumerate(range(-6, -10, -1)):
            legs[(i, j, 3 - (n + 1) // 2)] = rng.choice(leg)
    parts = {"body": body, "claw_L": claw, "claw_R": mirror(claw), "legs_L": legs, "legs_R": mirror(legs)}
    pivots = {"body": (0, 0, 2), "claw_L": (-5.5, -4, 3.5), "claw_R": (5.5, -4, 3.5),
              "legs_L": (-5.5, 0, 3), "legs_R": (5.5, 0, 3)}
    return parts, pivots, {"claw_L": (15, 0, 10), "claw_R": (15, 0, -10)}


def clips_crab():
    walk = {"legs_L": swing(22, period=6, axis=1, steps=24), "legs_R": swing(22, period=6, axis=1, steps=24, phase=PI),
            "body": bob(0.3, period=6, steps=24), "claw_L": swing(5, period=12, axis=0),
            "claw_R": swing(5, period=12, axis=0, phase=PI)}
    idle = {"claw_L": keys((0, (0, 0, 0)), (24, (10, 0, 8)), (48, (0, 0, 0)), (72, (0, 0, 0))),
            "claw_R": keys((0, (0, 0, 0)), (36, (0, 0, 0)), (54, (12, 0, -8)), (72, (0, 0, 0))),
            "body": bob(0.2, period=72, frames=72)}
    attack = {"claw_L": keys((0, (0, 0, 0)), (4, (25, 0, 25)), (8, (-10, 0, -10)), (16, (0, 0, 0))),
              "claw_R": keys((0, (0, 0, 0)), (4, (25, 0, -25)), (8, (-10, 0, 10)), (16, (0, 0, 0))),
              "body": bob(0.5, period=16, frames=16)}
    return {"Attack": attack, "Idle": idle, "Walk": walk}


# ------------------------------------------------------------------ the octopus

def octopus():
    """A reef octopus: a bulbous mantle behind golden eyes, and eight arms spread on the floor,
    curling at their tips. Its rusty red the client blends to the floor when it keeps still."""
    rng = random.Random(47)
    skin, spot, sucker = ["#b9522c", "#a8472a", "#c65f36"], "#e2915f", "#f0c8a0"
    mantle = {}
    for i in range(-5, 5):
        for j in range(-3, 9):
            for k in range(2, 13):
                x, y, z = (i + 0.5) / 4.6, (j + 0.5 - 3) / 5.4, (k + 0.5 - 7) / 5.2
                if x * x + y * y + z * z > 1:
                    continue
                mantle[(i, j, k)] = spot if rng.random() < 0.14 else rng.choice(skin)
    # the head under the mantle, where the arms meet
    box(mantle, range(-3, 3), range(-3, 3), range(1, 4), pick(rng, skin))
    for i, pupil in ((-5, -5), (4, 4)):
        mantle[(i, -1, 5)] = "#e7c25a"
        mantle[(i, -1, 6)] = "#e7c25a"
        mantle[(pupil, -2, 5)] = EYE
    parts, pivots = {"mantle": mantle}, {"mantle": (0, 3, 2)}
    for a in range(8):
        angle = a * PI / 4 + PI / 8
        length = 11 + (a % 3)
        side = 1 if a % 2 else -1
        # the line of the arm: out from the head, bending gently, its tip curled
        line = []
        for s in range(length * 4 + 1):
            n = s / 4
            t = n / length
            turn = angle + side * (0.35 * math.sin(t * PI) + 1.4 * max(0.0, t - 0.75) ** 1.5 * 4)
            line.append((t, turn))
        points, x, y = [], math.cos(angle) * 2.0, math.sin(angle) * 2.0
        for t, turn in line:
            points.append((x, y, t))
            x, y = x + math.cos(turn) * 0.25, y + math.sin(turn) * 0.25
        cells = {}
        for (px, py, t) in points:
            width = 1.6 - 0.85 * t
            for i in range(math.floor(px - 2), math.ceil(px + 2)):
                for j in range(math.floor(py - 2), math.ceil(py + 2)):
                    if math.hypot(i + 0.5 - px, j + 0.5 - py) > width:
                        continue
                    lift = 0 if t < 0.8 else 1 + (1 if t > 0.92 else 0)
                    cells[(i, j, lift)] = sucker if t < 0.45 and lift == 0 else rng.choice(skin)
                    if t < 0.45:
                        cells[(i, j, 1)] = rng.choice(skin)
        parts[f"arm{a}"] = cells
        pivots[f"arm{a}"] = (math.cos(angle) * 2.5, math.sin(angle) * 2.5, 1)
    return parts, pivots, {"arm0": (0, 0, 12), "arm3": (0, 0, -10), "mantle": (-8, 0, 0)}


def clips_octopus():
    def arms(amp, period, frames, lift=0):
        clip = {}
        for a in range(8):
            frames_keys = []
            for s in range(9):
                f = frames * s / 8
                w = amp * math.sin(2 * PI * f / period + a * PI / 4)
                frames_keys.append((round(f), (0, 0, max(0, w) * lift), (0, 0, w)))
            clip[f"arm{a}"] = frames_keys
        return clip
    idle = {**arms(6, 72, 72), "mantle": bob(0.5, period=36, frames=72)}
    walk = {**arms(16, 24, 24, lift=0.08), "mantle": swing(5, period=12, axis=0)}
    run = {**arms(24, 8, 16, lift=0.1), "mantle": keys((0, (-20, 0, 0)), (8, (-26, 0, 0)), (16, (-20, 0, 0)))}
    return {"Idle": idle, "Run": run, "Walk": walk}


# ------------------------------------------------------------------ the gull

def wing_cells(rng, span, chord, root_j, colours, tip, tip_from, spots=None):
    """A flat wing out to -X from the shoulder at i = -1: `span` voxels long, `chord` wide at the
    root and narrowing to the tip, swept back a little; its outer part from `tip_from` of
    `tip`'s colour, with white spots on it when `spots` is given."""
    wing = {}
    for n in range(span):
        i = -1 - n
        t = n / span
        width = max(2, round(chord * (1 - 0.55 * t ** 1.5)))
        front = root_j + round(2.5 * t ** 2)
        for j in range(front, front + width):
            colour = rng.choice(colours)
            if n >= tip_from:
                colour = tip
                if spots and n in spots and j == front:
                    colour = "#f4f4f0"
            # the trailing edge, paler
            elif j == front + width - 1 and n > 2:
                colour = "#e9ecee"
            wing[(i, j, 0)] = colour
    return wing


def gull():
    """A herring gull: white head and body, a pale grey mantle and wings with black tips spotted
    white, a yellow beak with its red spot, pink legs."""
    rng = random.Random(51)
    white, grey = ["#f4f5f2", "#eceeea", "#f8f8f5"], ["#a9b4bd", "#a2adb6", "#b0bac2"]
    body = {}
    for j in range(-6, 8):
        along = (j + 6) / 13
        r = 2.6 * math.sin(PI * min(1.0, 0.12 + along * 0.95)) ** 0.6
        for i in range(-3, 3):
            for k in range(3, 10):
                x, z = (i + 0.5) / max(r, 0.8), (k - 6 + 0.5) / max(r * 0.95, 0.8)
                if x * x + z * z > 1:
                    continue
                body[(i, j, k)] = rng.choice(grey) if k >= 7 and -3 <= j <= 6 else rng.choice(white)
    # the tail, white, and the black wingtips folded over it show in the wings
    for j in range(8, 11):
        for i in (-2, -1, 0, 1):
            body[(i, j, 6)] = white[0]
    head = {}
    box(head, range(-2, 2), range(-10, -5), range(7, 11), pick(rng, white))
    head[(-2, -9, 9)] = EYE
    head[(1, -9, 9)] = EYE
    for i in (-1, 0):
        head[(i, -11, 8)] = "#f2c230"
        head[(i, -12, 8)] = "#f2c230"
        head[(i, -13, 8)] = "#e0a820"
        head[(i, -12, 7)] = "#d63a2a"
    legs = {}
    for i in (-2, 1):
        for k in range(0, 3):
            legs[(i, 0, k)] = "#e3a59a"
        legs[(i, -1, 0)] = "#e3a59a"
    wing = wing_cells(rng, 12, 6, -3, grey, "#202224", 8, spots={10, 11})
    parts = {"body": body, "head": head, "legs": legs,
             "wing_L": {(i - 2, j, k + 8): c for (i, j, k), c in wing.items()},
             "wing_R": mirror({(i - 2, j, k + 8): c for (i, j, k), c in wing.items()})}
    pivots = {"body": (0, 0, 6), "head": (0, -6, 8), "legs": (0, 0, 3),
              "wing_L": (-3, -1, 8.5), "wing_R": (3, -1, 8.5)}
    return parts, pivots, {"wing_L": (0, 15, 0), "wing_R": (0, -15, 0)}


def folded(side, amp=0):
    """The rotation of a wing folded along the body: turned on edge, then swept back."""
    return (-80 - amp, 0, -side * 78)


def clips_gull():
    tucked = keys((0, (-75, 0, 0)), (24, (-75, 0, 0)))
    # flying: slow beats, a glide between them
    walk = {"wing_L": keys((0, (0, -25, 0)), (8, (0, 30, 0)), (16, (0, 8, 0)), (32, (0, 6, 0))),
            "wing_R": keys((0, (0, 25, 0)), (8, (0, -30, 0)), (16, (0, -8, 0)), (32, (0, -6, 0))),
            "body": bob(0.5, period=16, frames=32), "legs": tucked,
            "head": keys((0, (0, 0, 0)), (32, (0, 0, 0)))}
    # gliding in to land: the wings held up a little, the legs let down
    run = {"wing_L": keys((0, (0, 10, 0)), (24, (0, 14, 0)), (48, (0, 10, 0))),
           "wing_R": keys((0, (0, -10, 0)), (24, (0, -14, 0)), (48, (0, -10, 0))),
           "body": bob(0.3, period=48, frames=48), "legs": keys((0, (-20, 0, 0)), (48, (-20, 0, 0)))}
    # standing: the wings folded, the head looking about
    idle = {"wing_L": keys((0, folded(1)), (72, folded(1))), "wing_R": keys((0, folded(-1)), (72, folded(-1))),
            "head": keys((0, (0, 0, 0)), (18, (0, 0, 30)), (36, (0, 0, 30)), (54, (10, 0, -20)), (72, (0, 0, 0))),
            "body": bob(0.2, period=72, frames=72)}
    return {"Idle": idle, "Run": run, "Walk": walk}


# ------------------------------------------------------------------ the gannet

def gannet():
    """A northern gannet: white, a buff yellow head, a long pale blue-grey dagger of a beak with
    a black mask about the eyes, long narrow wings with black tips, a pointed tail."""
    rng = random.Random(52)
    white, buff = ["#f6f6f2", "#eeeeea", "#fafaf6"], ["#ecd58a", "#e6cd7c"]
    body = {}
    for j in range(-7, 9):
        along = (j + 7) / 15
        r = 3.0 * math.sin(PI * min(1.0, 0.1 + along * 0.95)) ** 0.6
        for i in range(-3, 3):
            for k in range(2, 10):
                x, z = (i + 0.5) / max(r, 0.8), (k - 5.5 + 0.5) / max(r * 0.95, 0.8)
                if x * x + z * z > 1:
                    continue
                body[(i, j, k)] = rng.choice(white)
    # the pointed tail
    for n, j in enumerate(range(9, 14)):
        for i in ((-2, -1, 0, 1) if n < 2 else (-1, 0)):
            body[(i, j, 5)] = white[0] if n < 4 else "#2a2a2a"
    head = {}
    box(head, range(-2, 2), range(-11, -6), range(4, 9), pick(rng, buff))
    for i in (-2, 1):
        head[(i, -10, 7)] = "#1a1a1a"
        head[(i, -11, 6)] = "#1a1a1a"
    head[(-2, -9, 7)] = "#dfe9f2"
    head[(1, -9, 7)] = "#dfe9f2"
    for n, j in enumerate(range(-12, -18, -1)):
        for i in (-1, 0):
            head[(i, j, 6)] = "#b9c6cf" if n < 5 else "#8c9aa4"
            if n < 3:
                head[(i, j, 5)] = "#a8b6c0"
    wing = wing_cells(rng, 15, 5, -2, white, "#1c1c1c", 10)
    parts = {"body": body, "head": head,
             "wing_L": {(i - 2, j, k + 7): c for (i, j, k), c in wing.items()},
             "wing_R": mirror({(i - 2, j, k + 7): c for (i, j, k), c in wing.items()})}
    pivots = {"body": (0, 0, 5.5), "head": (0, -7, 6), "wing_L": (-3, -1, 7.5), "wing_R": (3, -1, 7.5)}
    return parts, pivots, {"wing_L": (0, 12, 0), "wing_R": (0, -12, 0)}


def clips_gannet():
    # flying: a few deep beats, then a long glide on stiff wings
    walk = {"wing_L": keys((0, (0, -20, 0)), (6, (0, 24, 0)), (12, (0, -20, 0)), (18, (0, 24, 0)),
                           (24, (0, 4, 0)), (48, (0, 2, 0))),
            "wing_R": keys((0, (0, 20, 0)), (6, (0, -24, 0)), (12, (0, 20, 0)), (18, (0, -24, 0)),
                           (24, (0, -4, 0)), (48, (0, -2, 0))),
            "body": bob(0.4, period=12, frames=48)}
    # the plunge: the wings swept right back along the body, an arrow
    run = {"wing_L": keys((0, (8, -10, -70)), (8, (10, -12, -74)), (16, (8, -10, -70))),
           "wing_R": keys((0, (8, 10, 70)), (8, (10, 12, 74)), (16, (8, 10, 70))),
           "head": keys((0, (0, 0, 0)), (16, (0, 0, 0)))}
    # sitting on the water: the wings folded, the head turning
    idle = {"wing_L": keys((0, folded(1)), (72, folded(1))), "wing_R": keys((0, folded(-1)), (72, folded(-1))),
            "head": keys((0, (0, 0, 0)), (24, (0, 0, 25)), (48, (0, 0, -25)), (72, (0, 0, 0))),
            "body": bob(0.3, period=36, frames=72)}
    return {"Idle": idle, "Run": run, "Walk": walk}


# ------------------------------------------------------------------ the shark

def shark():
    """A grey reef shark, 42 voxels from its snout to its tail: a slate back over a white belly,
    a tall dorsal fin that breaks the surface when it swims just under it, long pectoral fins,
    a crescent tail whose upper lobe is the longer, gill slits and a lower jaw that opens."""
    rng = random.Random(53)
    back, side, belly, gill = ["#5f6d79", "#66747f", "#58656f"], ["#7b8893", "#83909a"], "#e8ecee", "#3d4850"
    centre = 6
    body, tail = {}, {}
    for j in range(-21, 15):
        along = (j + 21) / 35
        r = 5.0 * math.sin(PI * min(1.0, 0.06 + along * 0.9)) ** 0.55
        if j > 6:
            r = max(1.4, r * (1 - (j - 6) / 14))
        for i in range(-6, 6):
            for k in range(0, 13):
                x, z = (i + 0.5) / (r * 0.85), (k - centre + 0.5) / r
                if x * x + z * z > 1:
                    continue
                height = k - centre
                colour = belly if height < -r * 0.2 else rng.choice(back) if height > r * 0.35 else rng.choice(side)
                (tail if j > 5 else body)[(i, j, k)] = colour
    # the snout, flat and pale under
    for j in range(-23, -21):
        for i in (-2, -1, 0, 1):
            body[(i, j, centre)] = rng.choice(side)
            body[(i, j, centre - 1)] = belly
    for i in (-4, 3):
        body[(i, -15, centre + 1)] = EYE
    # the gill slits
    for side_i in (-5, 4):
        for j in (-11, -9, -7):
            for k in (centre - 1, centre, centre + 1):
                if (side_i + 0.5) ** 2 / 16 + (k - centre + 0.5) ** 2 / 16 <= 1.6:
                    body[(side_i, j, k)] = gill
    # the dorsal fin: tall, swept back, its tip over its trailing edge
    for n, k in enumerate(range(centre + 4, centre + 15)):
        lead = -5 + n
        trail = 4 + n // 3 if n < 8 else 6 - (n - 8)
        for j in range(lead, max(lead + 1, trail)):
            body[(-1, j, k)] = back[0]
            body[(0, j, k)] = back[0]
    # the lower jaw, its mouth a dark line
    jaw = {}
    for j in range(-21, -13):
        for i in range(-3, 3):
            jaw[(i, j, 1)] = belly
            jaw[(i, j, 2)] = "#2a2226" if j < -15 else belly
    for i in range(-3, 3):
        jaw[(i, -21, 2)] = "#f2f2ea"
        jaw[(i, -20, 3)] = "#f2f2ea"
    # the tail: its crescent, the upper lobe long
    for n in range(10):
        j = 14 + n // 2 + (1 if n > 6 else 0)
        for k in range(centre + n, centre + n + 2):
            tail[(-1, j + 1, k)] = back[1]
            tail[(0, j + 1, k)] = back[1]
    for n in range(6):
        j = 14 + n // 2
        k = centre - n
        if k < 0:
            break
        tail[(-1, j + 1, k)] = side[0]
        tail[(0, j + 1, k)] = side[0]
    fin = {}
    for n in range(9):
        for j in range(-8 + n // 2, -4 + n // 2 + (1 if n < 3 else 0)):
            fin[(-5 - n, j, centre - 2 - n // 3)] = rng.choice(back) if n > 1 else rng.choice(side)
    # a body without its jaw: the jaw cells are its own
    for cell in jaw:
        body.pop(cell, None)
    parts = {"body": body, "tail": tail, "jaw": jaw, "fin_L": fin, "fin_R": mirror(fin)}
    pivots = {"body": (0, 0, centre), "tail": (0, 6, centre), "jaw": (0, -13, 2.5),
              "fin_L": (-4.5, -6, centre - 2), "fin_R": (4.5, -6, centre - 2)}
    return parts, pivots, {"tail": (0, 0, 14), "jaw": (20, 0, 0)}


def clips_shark():
    def sweep(amp, period, frames):
        # the tail sweeps side to side, the body against it, the fins steady
        return {"tail": swing(amp, period=period, frames=frames, axis=2),
                "body": swing(-amp / 6, period=period, frames=frames, axis=2),
                "fin_L": swing(4, period=period, frames=frames, axis=1),
                "fin_R": swing(-4, period=period, frames=frames, axis=1)}
    attack = {**sweep(26, 12, 16),
              "jaw": keys((0, (0, 0, 0)), (3, (32, 0, 0)), (9, (32, 0, 0)), (14, (0, 0, 0)), (16, (0, 0, 0))),
              "body": keys((0, (0, 0, 0)), (3, (-8, 0, 0)), (9, (4, 0, 0)), (16, (0, 0, 0)))}
    return {"Attack": attack, "Idle": sweep(10, 48, 48), "Run": sweep(26, 12, 24), "Walk": sweep(18, 24, 48)}


CREATURES = {
    "Dolphin": ("Dauphin", dolphin, clips_dolphin),
    "SeaTurtle": ("TortueMarine", sea_turtle, clips_turtle),
    "MantaRay": ("Manta", manta_ray, clips_manta),
    "Stingray": ("Pastenague", stingray, clips_stingray),
    "Jellyfish": ("Meduse", jellyfish, clips_jellyfish),
    "Crab": ("Crabe", crab, clips_crab),
    "Octopus": ("Poulpe", octopus, clips_octopus),
    "Gull": ("Goeland", gull, clips_gull),
    "Gannet": ("FouDeBassan", gannet, clips_gannet),
    "Shark": ("Requin", shark, clips_shark),
}
# height of the centre of the frame, lift off the ground, and distance of the camera
FRAMING = {"Dolphin": (0.35, 0.3, 4.0), "SeaTurtle": (0.25, 0.2, 3.2), "MantaRay": (0.25, 0.4, 4.6),
           "Stingray": (0.1, 0, 2.4), "Jellyfish": (0.6, 0.2, 3.0), "Crab": (0.2, 0, 1.8),
           "Octopus": (0.3, 0, 2.6), "Gull": (0.35, 0.3, 2.6), "Gannet": (0.35, 0.3, 3.0),
           "Shark": (0.45, 0.3, 4.6)}


def main():
    # The builder of the hostiles makes these too
    h.MOBS.clear()
    h.MOBS.update(CREATURES)
    args = h.ARGS
    if "--render" in args:
        out = Path(args[args.index("--render") + 1])
        out.mkdir(parents=True, exist_ok=True)
        top = "--top" in args
        names = [a for a in args[args.index("--render") + 2:] if not a.startswith("--")]
        for name in names or list(CREATURES):
            scene = h.set_scene()
            root, _ = h.build(name, scene.collection, posed=True)
            centre, lift, distance = FRAMING[name]
            root.location.z = lift
            h.ground(scene.collection)
            h.lights(scene.collection)
            if top:
                h.camera(scene, scene.collection, (0, 0, centre), 0.3, centre + distance * 1.1)
            else:
                h.camera(scene, scene.collection, (0, 0, centre), distance, centre + distance * 0.45)
            h.render(scene, out / f"{name}{'_top' if top else ''}.png", 600, 600)
        return
    for name in args or CREATURES:
        h.export(name, h.ROOT / "assets" / "models" / "animated" / f"{name}.glb")


if __name__ == "__main__":
    main()
