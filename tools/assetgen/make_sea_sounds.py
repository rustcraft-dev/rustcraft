#!/usr/bin/env python3
"""Synthesises the sounds of the sea into assets/sounds/: the loops and calls the client plays by
the shore, over open water and under the surface (`crates/client/src/audio/sea.rs`).

- `ambient/surf`, 16 s: waves breaking on a shore. Five waves, each a swell that builds, crashes
  and runs back up the beach as a long hiss, over the low wash of the water behind them.
- `ambient/sea_wind`, 20 s: a steady wind over open water, with the slap of small waves in it.
- `ambient/storm_sea`, 20 s: the open sea in a gale: a howling wind in gusts, and big crests
  breaking all around, each a heavy roar that tumbles into a long hiss of foam.
- `ambient/sea_drone`, 16 s: the low hum of being under water: a few deep tones, slowly beating,
  and a dull rumble with now and then a muffled knock.
- `sea/gull1` to `sea/gull3`: a gull's cries, one-shots, each a call of its own.

The loops are seamless: every wave and every swell is laid on a circle as long as the loop, every
tone has a whole number of cycles per loop, and the noise is crossfaded at the seam.

Built with the primitives of `generate_sounds.py` (its seed, its loudness and its output),
entirely original (MIT, like the code).

Requirements: numpy, scipy, and ffmpeg built with libvorbis.
Usage: python3 tools/assetgen/make_sea_sounds.py [output_dir]
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from generate_sounds import SR, band, colored, loop_swell, loudness, n_of, outdoors, seam, t_axis, write_ogg  # noqa: E402


def wave_envelope(d, at, rise, fall):
    """The envelope of a wave whose crest is at `at` seconds on a circle `d` seconds long: it
    builds over `rise` seconds, falls over `fall` seconds."""
    t = t_axis(d)
    # signed distance to the crest, wrapped to the circle: negative before it
    s = (t - at + d / 2) % d - d / 2
    up = np.clip(1 + s / rise, 0, 1) ** 2.2
    down = np.exp(-np.clip(s, 0, None) / fall)
    return np.where(s < 0, up, down)


def build_surf(rng):
    """Seamless 16 s loop of waves breaking on a beach."""
    d, xf = 16.0, 2.0
    length = d + xf
    # the waves are unevenly spaced round the circle, and not alike
    crests = (np.arange(5) + rng.uniform(0.2, 0.8, 5)) * d / 5
    crash = np.zeros(n_of(d))
    hiss = np.zeros(n_of(d))
    for at in crests:
        size = rng.uniform(0.6, 1.0)
        crash += size * wave_envelope(d, at, rng.uniform(1.8, 2.8), rng.uniform(0.9, 1.5))
        hiss += size * wave_envelope(d, at + 0.5, rng.uniform(2.0, 3.0), rng.uniform(2.8, 4.2))
    crash = np.minimum(crash, 1.3)
    hiss = np.minimum(hiss, 1.3)
    body = seam(band(colored(rng, length, 1), 120, 2200, order=2), d, xf)
    foam = seam(band(colored(rng, length, 0.5), 2200, 7500, order=2), d, xf)
    wash = seam(band(colored(rng, length, 2), 40, 260, order=2), d, xf)
    y = (
        wash * (0.35 + 0.5 * crash)
        + body * crash**1.3 * 0.9
        + foam * hiss**1.2 * 0.5
        + foam * crash**3 * 0.25
    )
    return y * 10 ** ((-24 - loudness(y)) / 20)


def build_sea_wind(rng):
    """Seamless 20 s loop of the wind over open water, with small waves lapping in it."""
    d, xf = 20.0, 2.0
    length = d + xf
    t = t_axis(d)
    gust = sum(np.sin(2 * np.pi * k * t / d + rng.uniform(0, 2 * np.pi)) * a for k, a in ((1, 0.5), (2, 0.3), (3, 0.2), (4, 0.1)))
    gust = (gust - gust.min()) / (gust.max() - gust.min())
    rumble = seam(band(colored(rng, length, 2), 50, 300, order=2), d, xf)
    rush = seam(band(colored(rng, length, 1), 200, 1100, order=2), d, xf)
    lap = seam(band(colored(rng, length, 1), 700, 3200, order=2), d, xf)
    # the lapping: a ripple of 9 slaps a loop, a swell of its own
    slap = loop_swell(rng, d, d, 0.9, (9, 11, 13))
    y = rumble * (0.7 + 0.5 * gust) + rush * 0.4 * (0.4 + gust) + lap * 0.12 * np.clip(slap, 0, None) ** 2
    return y * 10 ** ((-26 - loudness(y)) / 20)


def build_storm_sea(rng):
    """Seamless 20 s loop of the open sea in a gale."""
    d, xf = 20.0, 2.0
    length = d + xf
    t = t_axis(d)
    gust = sum(np.sin(2 * np.pi * k * t / d + rng.uniform(0, 2 * np.pi)) * a for k, a in ((2, 0.5), (3, 0.35), (5, 0.25), (7, 0.15)))
    gust = (gust - gust.min()) / (gust.max() - gust.min())
    # the crests breaking around: seven of them, unevenly spaced, some near, some far
    crests = (np.arange(7) + rng.uniform(0.1, 0.9, 7)) * d / 7
    crash = np.zeros(n_of(d))
    hiss = np.zeros(n_of(d))
    for at in crests:
        size = rng.uniform(0.5, 1.0)
        crash += size * wave_envelope(d, at, rng.uniform(0.8, 1.4), rng.uniform(0.6, 1.1))
        hiss += size * wave_envelope(d, at + 0.3, rng.uniform(1.0, 1.6), rng.uniform(1.8, 3.0))
    crash = np.minimum(crash, 1.4)
    hiss = np.minimum(hiss, 1.4)
    roar = seam(band(colored(rng, length, 1.5), 50, 900, order=2), d, xf)
    body = seam(band(colored(rng, length, 1), 150, 2500, order=2), d, xf)
    foam = seam(band(colored(rng, length, 0.5), 2000, 8000, order=2), d, xf)
    howl = seam(band(colored(rng, length, 1), 400, 1600, order=4), d, xf)
    y = (
        roar * (0.6 + 0.6 * gust)
        + howl * 0.35 * gust**2
        + body * crash**1.2 * 1.1
        + foam * hiss**1.3 * 0.45
    )
    return y * 10 ** ((-22 - loudness(y)) / 20)


def build_sea_drone(rng):
    """Seamless 16 s loop of the low hum under the surface."""
    d, xf = 16.0, 2.0
    length = d + xf
    t = t_axis(d)
    y = np.zeros(n_of(d))
    # tones on whole cycles a loop, a few cycles apart, so that they beat slowly
    for f, gain in ((48, 1.0), (49.5, 0.8), (73, 0.5), (96.5, 0.3), (131, 0.15)):
        f = round(f * d) / d
        y += gain * np.sin(2 * np.pi * f * t + rng.uniform(0, 2 * np.pi)) * loop_swell(rng, d, d, 0.35, (1, 2))
    rumble = seam(band(colored(rng, length, 2), 25, 220, order=3), d, xf)
    y = y * 0.5 + rumble * 1.2 * loop_swell(rng, d, d, 0.4, (1, 2, 3))
    # now and then a dull knock far off, on the circle
    for at in rng.uniform(0, d, 4):
        knock = band(colored(rng, 0.9, 2), 60, 240, order=2) * np.exp(-np.linspace(0, 6, n_of(0.9)))
        np.add.at(y, (np.arange(len(knock)) + n_of(at)) % len(y), knock * rng.uniform(0.4, 0.9) * 0.5)
    # filtered on three turns of the circle, the middle one kept, so that the seam stays smooth
    n = len(y)
    y = band(np.tile(y, 3), high=420, order=2)[n : 2 * n]
    return y * 10 ** ((-24 - loudness(y)) / 20)


def cry(rng, d, f0, f1, harsh):
    """One cry of `d` seconds gliding from `f0` to `f1` Hz: a bright tone with harmonics, a flutter
    of vibrato, and the rasp of breath through it."""
    t = np.linspace(0, 1, n_of(d))
    f = (f0 + (f1 - f0) * t ** 0.8) * (1 + 0.03 * np.sin(2 * np.pi * rng.uniform(18, 30) * t * d))
    phase = 2 * np.pi * np.cumsum(f) / SR
    voice = sum(np.sin(k * phase) / k**1.1 for k in range(1, 7))
    rasp = band(colored(rng, d, 0), 1500, 5500, order=2) * harsh
    shape = np.sin(np.pi * np.clip(t * 1.15, 0, 1)) ** 0.6 * (1 - 0.3 * t)
    return (voice * (1 - harsh * 0.3) + rasp * 3) * shape


def gull(rng, calls, f_top, pace, d_call):
    """A gull's cries: `calls` of them, each lower and longer than the one before, from `f_top` Hz."""
    out = np.zeros(n_of(calls * pace + d_call + 1.5))
    at = 0.0
    for i in range(calls):
        top = f_top * rng.uniform(0.95, 1.05) * (1 - 0.04 * i)
        x = cry(rng, d_call * (1 + 0.15 * i), top, top * rng.uniform(0.55, 0.7), rng.uniform(0.25, 0.5))
        out[n_of(at) : n_of(at) + len(x)] += x * (1 - 0.06 * i)
        at += pace * rng.uniform(0.9, 1.15)
    out = band(out, 600, 6500, order=2)
    return outdoors(rng, out, 0.3)


def build_gull1(rng):
    return gull(rng, 4, 2300, 0.42, 0.32)


def build_gull2(rng):
    return gull(rng, 3, 1900, 0.55, 0.45)


def build_gull3(rng):
    return gull(rng, 6, 2700, 0.27, 0.2)


if __name__ == "__main__":
    write_ogg("ambient/surf", build_surf)
    write_ogg("ambient/sea_wind", build_sea_wind)
    write_ogg("ambient/storm_sea", build_storm_sea)
    write_ogg("ambient/sea_drone", build_sea_drone)
    write_ogg("sea/gull1", build_gull1)
    write_ogg("sea/gull2", build_gull2)
    write_ogg("sea/gull3", build_gull3)
