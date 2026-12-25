"""The built things of the upper Abyss and the aigrettes' seeds, as voxel models."""
import math
import numpy as np
from vox import Model
from creatures import explorer


# ------------------------------------------------------------ the hermit's hut on the broken arch
def cabane(vs=0.5, seed=31):
    """A hut of planks and kite-cloth on the arch's broken end (+X is the void), a crane over the
    void with a basket on a rope, kites on lines, wind chimes."""
    M = Model((-6, -6, 0), (14, 6, 14), vs, seed)
    plank = M.color((150, 112, 72), jitter=0.08)
    plank2 = M.color((120, 88, 58), jitter=0.08)
    cloth = [M.color(c, jitter=0.06) for c in ((196, 120, 60), (70, 126, 128), (160, 66, 48), (220, 190, 120))]
    rope = M.color((196, 176, 136))
    iron = M.color((70, 66, 64), rough=0.5)
    lamp = M.color((255, 186, 80), emit=8.0, jitter=0)
    glass = M.color((180, 220, 230), trans=0.6, rough=0.1)
    # walls
    M.put(M.box((-4, -3.5, 0), (2, 3.5, 4.5)) & ~M.box((-3.5, -3, 0.5), (1.5, 3, 4.5)), plank)
    M.put(M.box((-4, -3.5, 0), (2, 3.5, 4.5)) & (np.floor(M.Z / 1.0) % 2 == 0), plank2, only=plank)
    M.put(M.box((1.9, -1, 0.5), (2.1, 1, 3.5)), 0)
    M.put(M.box((-4.1, -0.8, 2), (-3.9, 0.8, 3.2)), glass)
    # roof of stretched kite-cloth panels
    for i, x in enumerate(np.arange(-5, 3.5, 1.5)):
        roof = M.box((x, -4.5, 0), (x + 1.5, 4.5, 14)) & (M.Z > 4.5 + (4.5 - np.abs(M.Y)) * 0.75) & (M.Z < 5.1 + (4.5 - np.abs(M.Y)) * 0.75)
        M.put(roof, cloth[i % 4])
    # lantern at the door
    M.put(M.box((2.2, 1.3, 3.2), (2.8, 1.9, 4.0)), lamp)
    # the crane: a post and a boom over the void, a rope and a basket
    M.put(M.box((3, 2.5, 0), (3.8, 3.3, 9)), plank2)
    M.put(M.tube([(3.4, 2.9, 8.6), (8, 2.9, 10), (12.5, 2.9, 10.5)], [0.35, 0.3, 0.25]), plank)
    M.put(M.box((12.2, 2.75, 1.5), (12.5, 3.05, 10.5)), rope)
    M.put(M.box((10.8, 1.4, -0.0), (14, 4.4, 1.6)) & ~M.box((11.2, 1.8, 0.4), (13.6, 4.0, 1.6)), plank2)
    M.put(M.box((4, 2, 1), (5, 3.8, 2.2)), iron)  # the winch
    # wind chimes under the boom
    for k in range(5):
        x = 6 + k * 0.9
        M.put(M.box((x, 2.8, 7.5 - k * 0.3 - 1.5), (x + 0.25, 3.05, 9.6)), iron)
    return M


# ------------------------------------------------------------ an explorer under a glider
def planeur(vs=1 / 8, seed=33):
    """The Aile de toile: a kite of ombrelle silk on a wooden frame, an explorer hanging under it.
    Faces +X."""
    M = explorer(vs)
    # re-home it in a larger box
    B = Model((-1.6, -3.0, -0.2), (1.8, 3.0, 3.4), vs, seed)
    ox = int(round((M.lo[0] - B.lo[0]) / vs)); oy = int(round((M.lo[1] - B.lo[1]) / vs)); oz = int(round((M.lo[2] - B.lo[2]) / vs))
    sx, sy, sz = M.shape
    B.pal = list(M.pal)
    B.m[ox:ox + sx, oy:oy + sy, oz:oz + sz] = M.m
    silk = B.color((236, 226, 210), trans=0.5, jitter=0.05)
    band = B.color((200, 96, 56), jitter=0.05)
    wood = B.color((120, 90, 60))
    a = (1.5, 0, 2.9); l = (-0.6, 2.8, 2.6); r = (-0.6, -2.8, 2.6); t = (-1.0, 0, 2.95)
    B.put(B.fan([a, l, t, r, a]), silk)
    B.put(B.tri(a, l, t) & (B.Y > 2.0), band); B.put(B.tri(a, t, r) & (B.Y < -2.0), band)
    B.put(B.tube([a, t], [0.06, 0.06]) | B.tube([l, r], [0.06, 0.06]), wood)
    B.put(B.capsule((0.1, 0.4, 1.5), (0.3, 0.3, 2.7), 0.04) | B.capsule((0.1, -0.4, 1.5), (0.3, -0.3, 2.7), 0.04), wood)
    return B


# ------------------------------------------------------------ aigrette seeds in a thermal
def aigrettes(n=260, rad=6, height=60, vs=0.25, seed=35):
    """Dandelion-like seeds rising in a spiral column: they show where the air goes up."""
    M = Model((-rad - 2, -rad - 2, 0), (rad + 2, rad + 2, height), vs, seed)
    s = M.color((250, 248, 240), emit=0.6, trans=0.3, jitter=0.03)
    rng = M.rng
    pts = []
    for _ in range(n):
        z = height * rng.random() ** 0.8
        a = rng.uniform(0, 2 * np.pi) + z * 0.08
        r = rad * math.sqrt(rng.random()) * (0.6 + 0.4 * z / height)
        pts.append((r * math.cos(a), r * math.sin(a), z))
    for p in pts:
        M.put(M.box((p[0] - 0.12, p[1] - 0.12, p[2] - 0.12), (p[0] + 0.12, p[1] + 0.12, p[2] + 0.12)), s)
    return M


# ------------------------------------------------------------ a kite of the hermit
def cerf_volant(vs=0.25, seed=37):
    """A diamond kite of patched cloth with a ribbon tail, facing +X (its face is the YZ plane)."""
    M = Model((-0.5, -2.2, -9), (0.5, 2.2, 3.2), vs, seed)
    c = [M.color(x, jitter=0.05) for x in ((200, 96, 56), (236, 210, 150), (70, 126, 128))]
    wood = M.color((110, 84, 56))
    top, l, r, bot = (0, 0, 3.0), (0, 2.0, 0.8), (0, -2.0, 0.8), (0, 0, -1.8)
    M.put(M.fan([top, l, bot, r, top]), c[1])
    M.put(M.tri(top, l, (0, 0, 0.8)) | M.tri(bot, r, (0, 0, 0.8)), c[0])
    M.put(M.capsule(top, bot, 0.07) | M.capsule(l, r, 0.07), wood)
    pts = [(0, 0.6 * math.sin(k * 0.9), -1.8 - k * 0.8) for k in range(9)]
    for i, p in enumerate(pts[:-1]):
        M.put(M.capsule(p, pts[i + 1], 0.12), c[2 if i % 2 else 0])
    return M
