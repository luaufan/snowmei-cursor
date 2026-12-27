#!/usr/bin/env python3
"""Pure-stdlib WAV synthesizer and non-blocking player for Snowmei sounds."""

from __future__ import annotations

import math
import random
import shutil
import struct
import subprocess
import tempfile
import time
import wave
from pathlib import Path
from typing import Optional

from snowmei_config import CACHE_DIR

SAMPLE_RATE = 44100
SOUND_DIR = CACHE_DIR / "sounds"
CACHE_VERSION = "v2"


def _write_wav(path: Path, samples: list[float]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    pcm = struct.pack(f"<{len(samples)}h", *(round(sample * 32767) for sample in samples))
    # Publish only complete WAVs, even if two app instances fill the cache at once.
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as tmp:
        temp_path = Path(tmp.name)
        try:
            with wave.open(tmp, "wb") as wf:
                wf.setnchannels(1)
                wf.setsampwidth(2)
                wf.setframerate(SAMPLE_RATE)
                wf.writeframes(pcm)
            tmp.close()
            temp_path.replace(path)
        finally:
            temp_path.unlink(missing_ok=True)


def _smoothstep(x: float) -> float:
    x = max(0.0, min(1.0, x))
    return x * x * (3.0 - 2.0 * x)


def _envelope(u: float, attack: float, release: float) -> float:
    # Zero level and slope at both ends keep playback boundaries quiet.
    return _smoothstep(u / attack) * _smoothstep((1.0 - u) / release)


def _gen_meow() -> list[float]:
    dur = 0.40
    n = int(SAMPLE_RATE * dur)
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / (n - 1)
        # A small upward chirp opens into a lower, rounder vowel.
        f = 420.0 + 260.0 * _smoothstep(u / 0.26) - 275.0 * _smoothstep((u - 0.26) / 0.74)
        f += 7.0 * math.sin(math.tau * 2.5 * u)
        phase += math.tau * f / SAMPLE_RATE
        tone = (
            math.sin(phase)
            + (0.20 - 0.10 * u) * math.sin(2.0 * phase)
            + 0.06 * math.sin(3.0 * phase)
        )
        out.append(tone * _envelope(u, 0.13, 0.72) * 0.27)
    return out


def _gen_swat() -> list[float]:
    dur = 0.085
    n = int(SAMPLE_RATE * dur)
    rng = random.Random(42)
    noise = 0.0
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / (n - 1)
        # A padded thump followed by a short, dark brush of fur.
        noise += (0.15 - 0.09 * u) * (rng.uniform(-1.0, 1.0) - noise)
        phase += math.tau * (165.0 - 65.0 * u) / SAMPLE_RATE
        thump = math.sin(phase) * math.exp(-4.0 * u)
        out.append((0.27 * thump + 0.14 * noise) * _envelope(u, 0.10, 0.82))
    return out


def _gen_purr() -> list[float]:
    dur = 1.45
    n = int(SAMPLE_RATE * dur)
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        t = i / SAMPLE_RATE
        u = i / (n - 1)
        breath = math.sin(math.tau * 1.45 * t)
        phase += math.tau * (27.0 + 1.2 * breath) / SAMPLE_RATE
        carrier = (
            0.43 * math.sin(phase)
            + 0.29 * math.sin(2.0 * phase)
            + 0.16 * math.sin(3.0 * phase)
            + 0.08 * math.sin(5.0 * phase)
            + 0.04 * math.sin(7.0 * phase)
        )
        out.append(carrier * (0.86 + 0.14 * breath) * _envelope(u, 0.16, 0.29) * 0.25)
    return out


def _gen_tumble() -> list[float]:
    dur = 0.46
    n = int(SAMPLE_RATE * dur)
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / (n - 1)
        f = 290.0 - 145.0 * _smoothstep(u) + 28.0 * math.sin(2.0 * math.tau * u)
        phase += math.tau * f / SAMPLE_RATE
        bounce = 0.68 - 0.32 * math.cos(2.0 * math.tau * u)
        tone = math.sin(phase) + 0.16 * math.sin(2.0 * phase)
        out.append(tone * bounce * _envelope(u, 0.25, 0.68) * 0.23)
    return out


def _gen_roll() -> list[float]:
    dur = 0.16
    n = int(SAMPLE_RATE * dur)
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / (n - 1)
        f = 195.0 + 105.0 * _smoothstep(u)
        phase += math.tau * f / SAMPLE_RATE
        flutter = 0.86 + 0.14 * math.sin(3.0 * math.tau * u)
        tone = math.sin(phase) + 0.12 * math.sin(2.0 * phase)
        out.append(tone * flutter * _envelope(u, 0.30, 0.60) * 0.15)
    return out


def _gen_yawn() -> list[float]:
    dur = 0.58
    n = int(SAMPLE_RATE * dur)
    rng = random.Random(43)
    air = 0.0
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / (n - 1)
        f = 450.0 + 70.0 * _smoothstep(u / 0.27) - 255.0 * _smoothstep((u - 0.22) / 0.78)
        phase += math.tau * f / SAMPLE_RATE
        air += 0.11 * (rng.uniform(-1.0, 1.0) - air)
        tone = math.sin(phase) + 0.16 * (1.0 - u) * math.sin(2.0 * phase)
        out.append((0.19 * tone + (0.025 + 0.10 * u) * air) * _envelope(u, 0.32, 0.68))
    return out


GENERATORS = {
    "meow": _gen_meow,
    "swat": _gen_swat,
    "purr": _gen_purr,
    "tumble": _gen_tumble,
    "roll": _gen_roll,
    "yawn": _gen_yawn,
}


def ensure_sound_pack() -> dict[str, Path]:
    paths: dict[str, Path] = {}
    for name, fn in GENERATORS.items():
        p = SOUND_DIR / f"{CACHE_VERSION}-{name}.wav"
        if not p.exists():
            _write_wav(p, fn())
        paths[name] = p
    return paths


class SnowmeiAudio:
    """Non-blocking sound player preferring PipeWire pw-play."""

    def __init__(self) -> None:
        self.paths = ensure_sound_pack()
        self.player: Optional[str] = shutil.which("pw-play") or shutil.which("paplay") or shutil.which("aplay")
        self._last_played: dict[str, float] = {}

    def play(self, name: str, volume: float = 0.65, enabled: bool = True, min_gap: float = 0.09) -> None:
        if not enabled or volume <= 0.01 or not self.player:
            return
        path = self.paths.get(name)
        if not path or not path.exists():
            return
        now = time.monotonic()
        if now - self._last_played.get(name, 0.0) < min_gap:
            return
        self._last_played[name] = now
        vol = max(0.0, min(1.0, float(volume)))
        try:
            if self.player.endswith("pw-play"):
                cmd = [self.player, f"--volume={vol:.2f}", str(path)]
            elif self.player.endswith("paplay"):
                cmd = [self.player, f"--volume={int(vol * 65536)}", str(path)]
            else:
                cmd = [self.player, str(path)]
            subprocess.Popen(
                cmd,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                stdin=subprocess.DEVNULL,
                start_new_session=True,
            )
        except OSError:
            pass
