"""Synthesises the voices of the creatures of the living sea (`docs/rfcs/living-sea.md`, L12),
assets/sounds/mob/<creature>/cry1.ogg, cry2.ogg and hurt.ogg, with the tools of
`generate_sounds.py` and `generate_feature_sounds.py` (MIT, like the code): the dolphin's clicks
and whistles, the turtle's huff, the manta's and the stingray's wings and sand, the jellyfish's
glassy pulse, the crab's clicking claws and the octopus's squelch.

Requirements: numpy, scipy, and ffmpeg built with libvorbis.
Usage: python3 tools/assetgen/generate_sea_life_sounds.py [output_dir] [--only PREFIX]
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from generate_feature_sounds import bubbles  # noqa: E402
from generate_sounds import (  # noqa: E402
    SR,
    band,
    colored,
    env,
    finish,
    grains,
    mix,
    n_of,
    place_at,
    sweep,
    t_axis,
    thump,
    vibrato,
    white,
    whoosh,
    write_ogg,
)


def clicks(rng, d, rate, low, high):
    """A train of sharp clicks, `rate` a second, a little uneven."""
    out = np.zeros(n_of(d))
    t = rng.uniform(0.0, 0.02)
    while t < d - 0.01:
        click = band(white(rng, 0.004), low, high) * env(0.004, 0.0002, 0.0008)
        out += place_at(d, click * rng.uniform(0.5, 1.0), t)
        t += rng.uniform(0.6, 1.4) / rate
    return out


def whistle(rng, d, f0, f1, wobble):
    """A clear whistle gliding from `f0` to `f1`, wavering."""
    t = t_axis(d)
    f = (f0 + (f1 - f0) * (t / d) ** 0.7) * vibrato(d, rng.uniform(9, 14), wobble, rng)
    tone = np.sin(2 * np.pi * np.cumsum(f) / SR) + 0.15 * np.sin(4 * np.pi * np.cumsum(f) / SR)
    return tone * env(d, 0.03, d / 2.5)


def build_dolphin_cry(rng, variant):
    """Clicks, then a rising or a falling whistle."""
    d = 0.9
    rises = variant == 1
    w = whistle(rng, 0.55, 5200 if rises else 8500, 8800 if rises else 4800, 0.04)
    return finish(mix(clicks(rng, d, 35, 2500, 9000) * 0.5, place_at(d, w * 0.6, 0.25)), -24)


def build_dolphin_hurt(rng):
    """A short squeal falling, and a burst of bubbles."""
    d = 0.45
    squeal = whistle(rng, 0.3, 9000, 5000, 0.08)
    return finish(mix(squeal * 0.7, bubbles(rng, d, 10, 900, 2200) * 0.6), -19)


def build_turtle_cry(rng, variant):
    """A slow, breathy huff out of the water, and a few low bubbles."""
    d = 0.9
    huff = band(colored(rng, d, 1), 250, 1600) * env(d, 0.12, 0.22)
    return finish(mix(huff, bubbles(rng, d, 3 + variant, 300, 700) * 0.4), -26)


def build_turtle_hurt(rng):
    """A knock on its shell and a sharp hiss."""
    d = 0.4
    knock = thump(rng, d, 320, 140, 0.05) + band(white(rng, d), 900, 3500) * env(d, 0.0005, 0.01)
    hiss = band(white(rng, d), 2000, 7000) * env(d, 0.02, 0.08)
    return finish(knock * 0.8 + place_at(d, hiss * 0.3, 0.03), -18)


def build_manta_cry(rng, variant):
    """The slow sweep of its wings through the water, low and soft."""
    d = 1.1
    beat = whoosh(rng, d, 120, 700 + 100 * variant, 0.35, 0.3)
    return finish(mix(beat, bubbles(rng, d, 2, 400, 900) * 0.3), -27)


def build_manta_hurt(rng):
    d = 0.5
    slap = band(white(rng, d), 500, 4000) * env(d, 0.0005, 0.02)
    return finish(slap * 0.6 + whoosh(rng, d, 150, 900, 0.05, 0.15) * 0.6, -19)


def build_stingray_cry(rng, variant):
    """A puff of sand stirred, and a bubble or two."""
    d = 0.6
    puff = grains(rng, d, np.full(n_of(d), 220), 600, 4000, (0.0005, 0.002), 0.5, bands=3)
    puff = puff * env(d, 0.05, 0.15)
    return finish(mix(puff, bubbles(rng, d, 1 + variant, 700, 1400) * 0.4), -27)


def build_stingray_hurt(rng):
    d = 0.4
    slap = band(white(rng, d), 600, 5000) * env(d, 0.0005, 0.018)
    return finish(slap * 0.6 + bubbles(rng, d, 8, 800, 1800) * 0.5, -19)


def build_jellyfish_cry(rng, variant):
    """A soft, glassy pulse: a low bloop with a faint shimmer over it."""
    d = 0.8
    bloop = sweep(d, 180 + 40 * variant, 320, 0.08) * env(d, 0.03, 0.12)
    t = t_axis(d)
    shimmer = sum(np.sin(2 * np.pi * f * t + rng.uniform(0, 6.28)) for f in (2100, 3170, 4420))
    shimmer = shimmer * env(d, 0.05, 0.25) * 0.08
    return finish(bloop + shimmer, -28)


def build_jellyfish_hurt(rng):
    """A wet squelch."""
    d = 0.35
    squelch = band(colored(rng, d, 1), 300, 2500) * env(d, 0.002, 0.04)
    return finish(squelch + sweep(d, 500, 150, 0.03) * env(d, 0.001, 0.05) * 0.5, -20)


def build_crab_cry(rng, variant):
    """Its claws clicking and its legs tapping."""
    d = 0.7
    return finish(clicks(rng, d, 14 + 6 * variant, 1800, 7000), -24)


def build_crab_hurt(rng):
    """A crack of its shell and a scrabble of its legs."""
    d = 0.4
    crack = band(white(rng, d), 1200, 7000) * env(d, 0.0003, 0.012)
    return finish(crack * 0.8 + place_at(d, clicks(rng, 0.3, 30, 2000, 8000) * 0.5, 0.05), -18)


def build_octopus_cry(rng, variant):
    """A slow squelch and a burble of bubbles."""
    d = 0.8
    squelch = band(colored(rng, d, 2), 150, 1200) * env(d, 0.06, 0.18)
    return finish(mix(squelch, bubbles(rng, d, 4 + variant, 500, 1300) * 0.5), -26)


def build_octopus_hurt(rng):
    """A squelch, and the spurt of its ink."""
    d = 0.5
    spurt = whoosh(rng, d, 400, 3000, 0.01, 0.12)
    squelch = band(colored(rng, d, 1), 250, 2000) * env(d, 0.002, 0.04)
    return finish(squelch * 0.7 + spurt * 0.5, -19)


CREATURES = {
    "dolphin": (build_dolphin_cry, build_dolphin_hurt),
    "sea_turtle": (build_turtle_cry, build_turtle_hurt),
    "manta_ray": (build_manta_cry, build_manta_hurt),
    "stingray": (build_stingray_cry, build_stingray_hurt),
    "jellyfish": (build_jellyfish_cry, build_jellyfish_hurt),
    "crab": (build_crab_cry, build_crab_hurt),
    "octopus": (build_octopus_cry, build_octopus_hurt),
}


def main():
    for name, (cry, hurt) in CREATURES.items():
        for i in (1, 2):
            write_ogg(f"mob/{name}/cry{i}", cry, i)
        write_ogg(f"mob/{name}/hurt", hurt)


if __name__ == "__main__":
    main()
