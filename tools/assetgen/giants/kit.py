"""Helpers of the giants' concept art: the voxel giants (`beasts/`), the in-game models, an
explorer for scale, footprints."""
import importlib
import math
import os

import bpy

import vox

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))

R = math.radians

# The size in blocks of each giant, for framing
BEASTS = {"sovereign": 100, "forge": 38, "grove": 60, "hillcrab": 28, "tusker": 34, "wanderer": 84, "turtle": 100,
          "worm": 70, "drake": 44, "tempest": 120, "whale": 126}


def beast(name, **kw):
    return getattr(importlib.import_module(name), name)(**kw).to_blender(name)


def game_model(name, clip=None, frame=None, scale=1.0, loc=(0, 0, 0), yaw=0.0):
    """Imports assets/models/animated/NAME.glb, posed at `frame` of `clip` (game models face +Z
    in glTF, -Y in Blender: yaw 0 faces -Y; we turn them to face +X like the voxel models)."""
    path = os.path.join(ROOT, "assets", "models", "animated", name + ".glb")
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    new = [o for o in bpy.data.objects if o not in before]
    roots = [o for o in new if o.parent is None]
    if clip is not None:
        moving = [o for o in new if o.animation_data is not None]
        for o in moving:
            # the importer stacks every clip in the NLA; a name of a clip is not enough to find its
            # action, another model may have a clip of that name
            o.animation_data.action = None
            for t in o.animation_data.nla_tracks:
                t.mute = True
                if t.name == clip:
                    o.animation_data.action = t.strips[0].action
                    o.animation_data.action_slot = t.strips[0].action_slot
        if frame is not None:
            bpy.context.scene.frame_set(frame)
        # the frame is the whole scene's: keep the pose, so that the next model may take another
        for o in moving:
            pose = o.matrix_basis.copy()
            o.animation_data_clear()
            o.matrix_basis = pose
    piv = bpy.data.objects.new(name + "_root", None)
    bpy.context.scene.collection.objects.link(piv)
    for r in roots:
        r.parent = piv
    piv.location = loc
    piv.rotation_euler = (0, 0, yaw + math.pi / 2)
    piv.scale = (scale, scale, scale)
    return piv


def explorer(loc, yaw=0.0, scale=1.0):
    import creatures
    ob = creatures.explorer().to_blender("explorer")
    vox.place(ob, loc, yaw, scale=scale)
    return ob


def footprints(land, pts, w=7, ln=11, sink=1):
    """Flattened, sunk prints along `pts` [(x, y, yaw)]: the trail a giant leaves.
    Returns the cells sunk."""
    cells = []
    dirt = land.named("print", (104, 82, 60), jitter=0.12)
    for (x, y, yaw) in pts:
        c, s = math.cos(yaw), math.sin(yaw)
        for i in range(-ln, ln + 1):
            for j in range(-w, w + 1):
                if (i / ln) ** 2 + (j / w) ** 2 > 1:
                    continue
                px, py = x + c * i * 0.5 - s * j * 0.5, y + s * i * 0.5 + c * j * 0.5
                ii, jj = land.ij(px, py)
                if not (0 <= ii < land.shape[0] and 0 <= jj < land.shape[1]):
                    continue
                h = land.height[ii, jj]
                land.m[ii, jj, h - sink:] = 0
                land.m[ii, jj, h - sink - 1] = dirt
                land.height[ii, jj] = h - sink
                cells.append((ii, jj))
    return cells


