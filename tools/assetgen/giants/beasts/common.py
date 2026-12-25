"""Helpers shared by the concept giants: noise, surfaces, painting by bands."""
import math

import numpy as np

from vox import Model  # noqa: F401
from creatures import spline, lerp  # noqa: F401


def noise3(M, scale, seed=0, octaves=3):
    """Smooth noise in about [-1, 1] over the model's voxels (sums of sine products)."""
    rng = np.random.default_rng(seed)
    n = np.zeros(M.shape, np.float32)
    tot = 0.0
    for k in range(octaves):
        f = (2 ** k) / scale
        for _ in range(2):
            d = rng.normal(size=3)
            d /= np.linalg.norm(d)
            e = rng.normal(size=3)
            e /= np.linalg.norm(e)
            ph = rng.uniform(0, 2 * math.pi, 2)
            n += np.sin((M.X * d[0] + M.Y * d[1] + M.Z * d[2]) * f * 6.28 + ph[0]) * \
                np.sin((M.X * e[0] + M.Y * e[1] + M.Z * e[2]) * f * 6.28 + ph[1]) / (2 ** k)
            tot += 1 / (2 ** k)
    return n / tot * 2


def tops(M, depth=1):
    """Voxels within `depth` voxels under an empty voxel (the upward skin)."""
    s = M.m > 0
    t = np.zeros_like(s)
    for d in range(depth):
        above = np.zeros_like(s)
        above[:, :, :-(d + 1)] = s[:, :, d + 1:]
        t |= s & ~above
    return t


def shell(M, mask=None):
    """Voxels of `mask` (default: all solid) that touch an empty voxel."""
    s = M.m > 0 if mask is None else mask
    inner = s.copy()
    for ax in range(3):
        for sh in (1, -1):
            inner &= np.roll(s, sh, axis=ax)
    return s & ~inner


def bands(M, mask, cols, n, edges):
    """Paints `mask` with cols[i] where edges[i-1] <= n < edges[i]."""
    lo = -1e9
    for c, hi in zip(cols, list(edges) + [1e9]):
        M.put(mask & (n >= lo) & (n < hi), c)
        lo = hi


def along(M, body, S):
    """For each voxel of `body`, how far along the spine `S` its nearest sample is, and the
    index of that sample."""
    acc = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(S, axis=0), axis=1))])
    P = np.stack([M.X[body], M.Y[body], M.Z[body]], 1)
    best = np.full(len(P), 1e9, np.float32)
    bi = np.zeros(len(P), np.int32)
    for i, s in enumerate(S):
        d = ((P - s) ** 2).sum(1)
        m = d < best
        best[m] = d[m]
        bi[m] = i
    return acc[bi], bi


def scatter(M, mask, col, p, seed=0):
    rng = np.random.default_rng(seed)
    M.put(mask & (rng.random(M.shape) < p), col)


def v(*a):
    return np.array(a, np.float32)
