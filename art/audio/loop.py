"""Edit the original 144 s stereo Sound take into the embedded game loop.

Run with Python, NumPy and FFmpeg. The checked-in FLAC is ready to embed,
so building the game doesn't require the original WAV or audio tools.
"""
import argparse
from pathlib import Path
import subprocess

import numpy as np


RATE = 44_100
END = 136 * RATE
BLEND = 4 * RATE


def render(take: Path, destination: Path) -> None:
    raw = subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", str(take), "-vn", "-ar", str(RATE),
        "-ac", "2", "-f", "f32le", "-",
    ])
    original = np.frombuffer(raw, "<f4").reshape(-1, 2)
    if len(original) != RATE * 144:
        raise ValueError("Expected the 144 second stereo take of Crossing")

    # The reprise is in time with the opening. Overlap two bars *after*
    # resampling, so the very last and first samples are neighbours from
    # the original performance. Compensate for correlated low strings.
    song = original[:END].copy()
    tail = original[END:END + BLEND]
    intro = song[:BLEND]
    phase = np.linspace(0, np.pi / 2, BLEND)[:, None]
    a, b = np.cos(phase), np.sin(phase)
    correlation = np.clip(np.corrcoef(intro.ravel(), tail.ravel())[0, 1], 0, 1)
    intro[:] = (a * tail + b * intro) / np.sqrt(1 + 2 * a * b * correlation)
    song *= 10 ** (3 / 20)
    if np.max(np.abs(song)) > 0.9:
        raise ValueError("Not enough peak headroom")
    pcm = np.rint(song * 32768).astype("<i2").tobytes()
    subprocess.run([
        "ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(RATE),
        "-ac", "2", "-i", "-", "-c:a", "flac", "-compression_level", "8",
        "-metadata", "title=Crossing", "-metadata", "album=Harmony Arena",
        "-fflags", "+bitexact", str(destination),
    ], input=pcm, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("take", type=Path)
    parser.add_argument("destination", type=Path, nargs="?",
                        default=Path(__file__).resolve().parents[2] / "assets/audio/crossing.flac")
    args = parser.parse_args()
    render(args.take, args.destination)
