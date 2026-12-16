"""Voxel models at a sixteenth of a block, the pixel of the game's textures: shapes put into a
grid with a material a voxel, meshed into rectangles whatever their materials, whose colours,
wear, occlusion and glow are baked into an atlas of a pixel a voxel face, and written as a GLB
with a node a part.

A material can be a paint of a livery (`Mat.paint`, a slot from 1): the GLB then carries a fourth
image, which no material uses, the same size as the atlas, whose red is the slot of each pixel (0
where it is no paint) and whose green is half the tone its colour was multiplied by. The game
paints a module again from it (`crates/client/src/vehicles/livery.rs`): the colour of its livery
for the slot, times the tone, where the model's colour was.

The frame of a model: `y` goes out of the block the module is placed against, from its mount at
`y = 0`; `x` and `z` are across, `x = z = 0` on the axis. Lengths are in voxels, 16 a block.
"""

import json
import struct
import zlib

import numpy as np
from scipy.ndimage import uniform_filter

PX = 16


class Mat:
    """A material: its colour, how much its voxels differ, its glow and how shiny it is, and the
    slot of the livery it is a paint of, 0 for none."""

    all = []

    def __init__(self, colour, noise=0.05, glow=0.0, rough=0.8, metal=0.0, wear=0.16, paint=0):
        self.colour = np.array([int(colour[i : i + 2], 16) / 255 for i in (0, 2, 4)])
        self.noise, self.glow, self.rough, self.metal, self.wear = noise, glow, rough, metal, wear
        self.paint = paint
        self.id = len(Mat.all) + 1
        Mat.all.append(self)


class Part:
    """A grid of voxels, `size` = (x, y, z) in voxels, centred on the axis across."""

    def __init__(self, size, origin=None):
        self.size = np.array(size, int)
        self.origin = np.array(origin if origin is not None else (size[0] / 2, 0, size[2] / 2), float)
        self.v = np.zeros(size, np.uint8)
        grid = np.indices(size).astype(np.float32) + 0.5
        self.x, self.y, self.z = (grid[i] - self.origin[i] for i in range(3))
        self.r = np.hypot(self.x, self.z)
        self.a = np.arctan2(self.z, self.x)

    # how many voxels of a model one of this grid is wide
    scale = 1

    def far(self, k=4):
        """The same, seen from far: a voxel for `k` of them along each axis, of the material most
        of them are, where a quarter of them is full."""
        size = [-(-n // k) for n in self.v.shape]
        full = np.pad(self.v, [(0, s * k - n) for s, n in zip(size, self.v.shape)])
        a, b, c = size
        cubes = full.reshape(a, k, b, k, c, k).transpose(0, 2, 4, 1, 3, 5).reshape(a, b, c, -1)
        most, best = np.zeros(size, np.int32), np.zeros(size, np.uint8)
        for mat in np.unique(cubes[cubes > 0]):
            count = (cubes == mat).sum(-1)
            best[count > most] = mat
            most = np.maximum(most, count)
        out = Part(size, self.origin / k)
        out.v = np.where((cubes > 0).sum(-1) * 4 >= k**3, best, 0).astype(np.uint8)
        out.scale = k
        return out

    def put(self, where, mat):
        self.v[where] = mat.id
        return self

    def cut(self, where):
        self.v[where] = 0
        return self

    def paint(self, where, mat):
        """Changes the material of the voxels already there."""
        self.v[where & (self.v > 0)] = mat.id
        return self

    # Shapes, as masks
    def box(self, x0, x1, y0, y1, z0, z1):
        return (
            (self.x > x0) & (self.x < x1) & (self.y > y0) & (self.y < y1) & (self.z > z0) & (self.z < z1)
        )

    def tube(self, a, b, r, r1=None):
        """A rod from `a` to `b` of radius `r` (to `r1`)."""
        a, b = np.array(a, float), np.array(b, float)
        d = b - a
        px, py, pz = self.x - a[0], self.y - a[1], self.z - a[2]
        t = np.clip((px * d[0] + py * d[1] + pz * d[2]) / (d @ d), 0, 1)
        dist = np.sqrt((px - t * d[0]) ** 2 + (py - t * d[1]) ** 2 + (pz - t * d[2]) ** 2)
        return dist < (r if r1 is None else r + (r1 - r) * t)

    def cyl(self, a, b, r):
        """A rod with flat ends."""
        a, b = np.array(a, float), np.array(b, float)
        d = b - a
        px, py, pz = self.x - a[0], self.y - a[1], self.z - a[2]
        t = (px * d[0] + py * d[1] + pz * d[2]) / (d @ d)
        dist = np.sqrt((px - t * d[0]) ** 2 + (py - t * d[1]) ** 2 + (pz - t * d[2]) ** 2)
        return (dist < r) & (t >= 0) & (t <= 1)

    def path(self, points, r):
        """A pipe through `points`."""
        out = np.zeros(self.v.shape, bool)
        for a, b in zip(points, points[1:]):
            out |= self.tube(a, b, r)
        return out

    def ball(self, c, r, squash=1.0):
        return (
            np.sqrt((self.x - c[0]) ** 2 + ((self.y - c[1]) / squash) ** 2 + (self.z - c[2]) ** 2) < r
        )

    def torus(self, y, radius, r, centre=(0, 0)):
        d = np.hypot(self.x - centre[0], self.z - centre[1]) - radius
        return np.hypot(d, self.y - y) < r

    def ring(self, y0, y1, r0, r1):
        return (self.y > y0) & (self.y < y1) & (self.r > r0) & (self.r < r1)

    def sector(self, n, width, phase=0.0):
        """`n` bands about the axis, each `width` voxels wide at any radius."""
        step = 2 * np.pi / n
        off = (self.a - phase + step / 2) % step - step / 2
        return np.abs(np.sin(off) * self.r) < width / 2

    def angular(self, n, share, phase=0.0):
        """`n` bands about the axis, each `share` of the turn."""
        return ((self.a - phase) / (2 * np.pi) * n + share / 2) % 1.0 < share


def _hash(p, salt):
    h = (p[..., 0] * 73856093) ^ (p[..., 1] * 19349663) ^ (p[..., 2] * 83492791) ^ (salt * 2654435)
    h = (h ^ (h >> 13)) * 1274126177
    return ((h ^ (h >> 16)) & 0xFFFF) / 65535.0


def _rects(mask):
    """The rectangles that cover `mask`, largest runs first."""
    mask = mask.copy()
    h, w = mask.shape
    out = []
    for i in range(h):
        j = 0
        row = mask[i]
        while j < w:
            if not row[j]:
                j += 1
                continue
            k = j
            while k < w and row[k]:
                k += 1
            e = i + 1
            while e < h and mask[e, j:k].all():
                e += 1
            mask[i:e, j:k] = False
            out.append((i, j, e - i, k - j))
            j = k
    return out


class Atlas:
    """Rectangles of pixels put on shelves."""

    def __init__(self, width):
        self.width, self.x, self.y, self.shelf = width, 0, 0, 0
        self.items = []

    def pack(self, sizes):
        order = sorted(range(len(sizes)), key=lambda i: (-sizes[i][0], -sizes[i][1]))
        at = [None] * len(sizes)
        for i in order:
            h, w = sizes[i]
            if self.x + w > self.width:
                self.x, self.y, self.shelf = 0, self.y + self.shelf, 0
            at[i] = (self.y, self.x)
            self.x += w
            self.shelf = max(self.shelf, h)
        return at, self.y + self.shelf


def _faces(part, others):
    """The rectangles of the faces of a part that show, with the voxels they cover."""
    solid = part.v > 0
    out = []
    for axis in range(3):
        for sign in (1, -1):
            hidden = np.zeros_like(solid)
            src = [slice(None)] * 3
            dst = [slice(None)] * 3
            if sign > 0:
                src[axis], dst[axis] = slice(1, None), slice(None, -1)
            else:
                src[axis], dst[axis] = slice(None, -1), slice(1, None)
            hidden[tuple(dst)] = solid[tuple(src)]
            shown = np.moveaxis(solid & ~hidden, axis, 0)
            for layer in np.nonzero(shown.any(axis=(1, 2)))[0]:
                for i, j, h, w in _rects(shown[layer]):
                    out.append((axis, sign, int(layer), i, j, h, w))
    return out


def write_glb(path, parts, salt=1):
    """Writes `parts`, a dict of a part, or of a (part, pivot in voxels), by name, and each again
    under its name and `_far`, coarser (`Part.far`)."""
    for name, entry in list(parts.items()):
        if isinstance(entry, tuple):
            parts[f"{name}_far"] = (entry[0].far(), entry[1])
        else:
            parts[f"{name}_far"] = entry.far()
    mats = Mat.all
    table = lambda get: np.array([0.0] + [get(m) for m in mats], np.float32)  # noqa: E731
    colour = np.vstack([[0, 0, 0]] + [m.colour for m in mats])
    noise, glow, wear = table(lambda m: m.noise), table(lambda m: m.glow), table(lambda m: m.wear)
    rough, metal = table(lambda m: m.rough), table(lambda m: m.metal)
    paint = table(lambda m: m.paint)

    all_faces, sizes = [], []
    for name, part in parts.items():
        part = part[0] if isinstance(part, tuple) else part
        for face in _faces(part, parts):
            all_faces.append((name, face))
            sizes.append((face[5], face[6]))
    area = sum(h * w for h, w in sizes)
    width = 256
    while width * width < area * 1.08:
        width *= 2
    at, height = Atlas(width).pack(sizes)
    height = int(np.ceil(height / 4) * 4)
    base = np.zeros((height, width, 3), np.float32)
    emit = np.zeros((height, width, 3), np.float32)
    orm = np.zeros((height, width, 3), np.float32)
    slots = np.zeros((height, width, 3), np.float32)

    near, wide = {}, {}
    for name, part in parts.items():
        part = part[0] if isinstance(part, tuple) else part
        solid = np.pad((part.v > 0).astype(np.float32), 8)
        near[name], wide[name] = uniform_filter(solid, 5), uniform_filter(solid, 13)

    geo = {name: ([], [], [], []) for name in parts}
    for (name, (axis, sign, layer, i, j, h, w)), (v0, u0) in zip(all_faces, at):
        entry = parts[name]
        part, pivot = entry if isinstance(entry, tuple) else (entry, (0, 0, 0))
        others = [a for a in range(3) if a != axis]
        # the voxels of the rectangle, and the empty ones before them
        idx = [None] * 3
        idx[axis] = np.full((h, w), layer)
        idx[others[0]], idx[others[1]] = np.meshgrid(
            np.arange(i, i + h), np.arange(j, j + w), indexing="ij"
        )
        ids = part.v[idx[0], idx[1], idx[2]]
        out = [k + 8 + (sign if a == axis else 0) for a, k in enumerate(idx)]
        occ = 0.45 * near[name][out[0], out[1], out[2]] + 0.55 * wide[name][out[0], out[1], out[2]]
        shade = np.clip(1.28 - 0.95 * occ, 0.34, 1.0)
        inner = [k + 8 for k in idx]
        edge = np.clip((0.52 - near[name][inner[0], inner[1], inner[2]]) * 3.2, 0, 1)
        speck = _hash(np.stack(idx, -1), salt)
        patch = _hash(np.stack([k // 5 for k in idx], -1), salt + 7)
        tone = 1 + noise[ids] * ((speck - 0.5) * 1.3 + (patch - 0.5) * 1.1)
        tone = tone * shade + wear[ids] * edge * (0.6 + 0.8 * speck)
        lit = glow[ids] > 0
        tone = np.where(lit, 1.0, tone)
        rgb = np.clip(colour[ids] * tone[..., None], 0, 1)
        base[v0 : v0 + h, u0 : u0 + w] = np.where(lit[..., None], rgb * 0.4, rgb)
        emit[v0 : v0 + h, u0 : u0 + w] = colour[ids] * glow[ids][..., None]
        orm[v0 : v0 + h, u0 : u0 + w] = np.stack(
            [np.ones_like(tone), np.clip(rough[ids] + (speck - 0.5) * 0.12, 0.05, 1), metal[ids]], -1
        )
        painted = paint[ids] > 0
        slots[v0 : v0 + h, u0 : u0 + w] = np.stack(
            [paint[ids] / 255, np.where(painted, tone / 2, 0), np.zeros_like(tone)], -1
        )

        pos, nor, uvs, ind = geo[name]
        plane = layer + (1 if sign > 0 else 0)
        corners = [(i, j), (i + h, j), (i + h, j + w), (i, j + w)]
        uv = [(v0, u0), (v0 + h, u0), (v0 + h, u0 + w), (v0, u0 + w)]
        first = len(pos)
        for (p, q), (v, u) in zip(corners, uv):
            point = [0.0] * 3
            point[axis], point[others[0]], point[others[1]] = plane, p, q
            pos.append(
                [((point[k] - part.origin[k]) * part.scale - pivot[k]) / PX for k in range(3)]
            )
            normal = [0.0] * 3
            normal[axis] = float(sign)
            nor.append(normal)
            uvs.append([u / width, v / height])
        # (others[0], others[1], axis) is right-handed but for y
        forward = (sign > 0) != (axis == 1)
        order = (0, 1, 2, 0, 2, 3) if forward else (0, 2, 1, 0, 3, 2)
        ind.extend(first + k for k in order)

    blob, views, accessors, meshes, nodes = b"", [], [], [], []

    def add(data, target=None):
        nonlocal blob
        blob += b"\0" * (-len(blob) % 4)
        view = {"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)}
        if target:
            view["target"] = target
        views.append(view)
        blob += data
        return len(views) - 1

    triangles = 0
    for name, entry in parts.items():
        pivot = entry[1] if isinstance(entry, tuple) else (0, 0, 0)
        pos, nor, uvs, ind = geo[name]
        if not pos:
            continue
        pos = np.array(pos, np.float32)
        triangles += len(ind) // 3
        attributes = {}
        for key, array, kind in (
            ("POSITION", pos, "VEC3"),
            ("NORMAL", np.array(nor, np.float32), "VEC3"),
            ("TEXCOORD_0", np.array(uvs, np.float32), "VEC2"),
        ):
            accessor = {
                "bufferView": add(array.tobytes(), 34962),
                "componentType": 5126,
                "count": len(array),
                "type": kind,
            }
            if key == "POSITION":
                accessor["min"], accessor["max"] = pos.min(0).tolist(), pos.max(0).tolist()
            accessors.append(accessor)
            attributes[key] = len(accessors) - 1
        accessors.append(
            {
                "bufferView": add(np.array(ind, np.uint32).tobytes(), 34963),
                "componentType": 5125,
                "count": len(ind),
                "type": "SCALAR",
            }
        )
        meshes.append(
            {
                "name": name,
                "primitives": [
                    {"attributes": attributes, "indices": len(accessors) - 1, "material": 0}
                ],
            }
        )
        nodes.append(
            {"name": name, "mesh": len(meshes) - 1, "translation": [p / PX for p in pivot]}
        )

    images = []
    # the slots of the paints, only in a model that has some
    arrays = (base, emit, orm, slots) if slots[..., 0].any() else (base, emit, orm)
    for array in arrays:
        png = _png((np.clip(array, 0, 1) * 255 + 0.5).astype(np.uint8))
        images.append({"bufferView": add(png), "mimeType": "image/png"})
    doc = {
        "asset": {"version": "2.0", "generator": "rustcraft ship_modules"},
        "scene": 0,
        "scenes": [{"nodes": list(range(len(nodes)))}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": [
            {
                "name": "module",
                "pbrMetallicRoughness": {
                    "baseColorTexture": {"index": 0},
                    "metallicRoughnessTexture": {"index": 2},
                },
                "emissiveTexture": {"index": 1},
                "emissiveFactor": [1, 1, 1],
            }
        ],
        "textures": [{"source": i, "sampler": 0} for i in range(len(images))],
        "samplers": [{"magFilter": 9728, "minFilter": 9728, "wrapS": 33071, "wrapT": 33071}],
        "images": images,
        "accessors": accessors,
        "bufferViews": views,
        "buffers": [{"byteLength": len(blob)}],
    }
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    blob += b"\0" * (-len(blob) % 4)
    with open(path, "wb") as f:
        f.write(struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(blob)))
        f.write(struct.pack("<I4s", len(text), b"JSON") + text)
        f.write(struct.pack("<I4s", len(blob), b"BIN\0") + blob)
    return triangles, (width, height)


def _png(pixels):
    h, w, _ = pixels.shape
    raw = np.concatenate([np.zeros((h, 1), np.uint8), pixels.reshape(h, w * 3)], 1).tobytes()
    chunk = lambda kind, data: (  # noqa: E731
        struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    )
    head = struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    )
