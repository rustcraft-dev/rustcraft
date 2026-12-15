#!/usr/bin/env python3
"""Makes the game's music into assets/music/ with ACE Music V1 Flash, run on this computer.

Every piece of `music/pieces.json` is asked of the model with its prompt, its tempo, its length
and the seed of the take that was kept; those that carry the game's theme follow the score of
the title, `music/theme.abc` (the title itself wrote it). Each is then mastered as every piece of
music is (`sound_master.master`: -23 LUFS integrated, -3 dBTP), with a short fade in and out,
and written as Ogg Vorbis.

The takes kept were picked among four to ten of each piece by their scores of Audiobox
Aesthetics (content enjoyment and production quality), with the too short ones and those with a
silence inside set aside. The model gives the same seed close, not identical, music from one
computer or version to another: running this again makes other takes of the same pieces.

The outputs are the user's under the ACE Music v1 Flash Community License (no right claimed on
them), committed under the repository's license.

Requirements: numpy, scipy, ffmpeg built with libvorbis, and `acemusic` with its service
started (`acemusic service start`, a GPU of 16 GB).
Usage: python3 tools/assetgen/generate_music.py [output_dir] [--only NAME]
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from scipy.io import wavfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sound_master import SR, master  # noqa: E402

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
ONLY = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""
ARGS = [arg for arg in sys.argv[1:] if arg not in ("--only", ONLY)]
OUT = Path(ARGS[0]) if ARGS else ROOT / "assets" / "music"
PIECES = json.loads((HERE / "music" / "pieces.json").read_text())
THEME = HERE / "music" / "theme.abc"
# Pieces shorter than this are short pieces (a victory, a discovery): a quicker fade out
SHORT = 40.0


def decode(path):
    """The samples of `path` at `SR`, channels by samples."""
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-nostdin", "-i", str(path), "-f", "f32le", "-ac", "2", "-ar", str(SR), "-"],
        capture_output=True,
        check=True,
    ).stdout
    return np.frombuffer(raw, dtype=np.float32).astype(np.float64).reshape(-1, 2).T


def fade(x, fade_in, fade_out):
    n_in, n_out = int(fade_in * SR), int(fade_out * SR)
    x = x.copy()
    x[:, :n_in] *= np.linspace(0.0, 1.0, n_in) ** 2
    x[:, -n_out:] *= np.linspace(1.0, 0.0, n_out) ** 2
    return x


def make(piece, folder):
    """Asks the model for `piece` into `folder`; returns the file it wrote."""
    take = folder / f"{piece['name']}.flac"
    prompt = f"{piece['prompt'].rstrip('. ')}. {piece['bpm']} BPM."
    args = ["acemusic", "run", prompt, "--duration", str(piece["seconds"]), "--seed", str(piece["seed"]),
            "-o", str(take), "-q"]
    if piece["name"] == "title":
        # The title writes its score first: the theme the others follow
        args += ["--abc", "--score-output", str(folder / "title.abc")]
    elif piece.get("theme"):
        args += ["--score", str(THEME)]
    subprocess.run(args, check=True)
    return take


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        for piece in PIECES:
            if not piece["name"].startswith(ONLY):
                continue
            x = decode(make(piece, folder))
            short = piece["seconds"] < SHORT
            x = master(f"music/{piece['name']}", fade(x, 0.02, 0.6 if short else 2.5))
            wav = folder / f"{piece['name']}.wav"
            wavfile.write(wav, SR, (np.clip(x.T, -1, 1) * 32767).astype(np.int16))
            path = OUT / f"{piece['name']}.ogg"
            subprocess.run(
                ["ffmpeg", "-y", "-loglevel", "error", "-i", str(wav), "-c:a", "libvorbis", "-q:a", "0", str(path)],
                check=True,
            )
            print(path.relative_to(OUT.parent) if OUT.is_relative_to(ROOT) else path)


if __name__ == "__main__":
    main()
