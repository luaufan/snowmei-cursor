#!/usr/bin/env python3
"""Pure-stdlib WAV synthesizer and non-blocking player for Snowmei sounds."""

from __future__ import annotations

import math
import random
import shutil
import struct
import subprocess
import time
import wave
from pathlib import Path
from typing import Optional

from snowmei_config import CACHE_DIR

SAMPLE_RATE = 44100
SOUND_DIR = CACHE_DIR / "sounds"


def _write_wav(path: Path, samples: list[float]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    pcm = bytearray()
    for s in samples:
        v = max(-1.0, min(1.0, s))
        pcm.extend(struct.pack("<h", int(v * 32767)))
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(SAMPLE_RATE)
        wf.writeframes(bytes(pcm))


def _gen_meow() -> list[float]:
    dur = 0.40
    n = int(SAMPLE_RATE * dur)
    phase1 = 0.0
    phase2 = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / n
        # Soft snow-leopard chirp-meow pitch contour
        if u < 0.28:
            f = 540.0 + (u / 0.28) * 310.0
        else:
            f = 850.0 - ((u - 0.28) / 0.72) * 300.0
        phase1 += math.tau * f / SAMPLE_RATE
        phase2 += math.tau * (f * 2.0) / SAMPLE_RATE
        # Soft triangle + sine harmonic for warm organic tone
        tri = (2.0 / math.pi) * math.asin(math.sin(phase1))
        sine2 = math.sin(phase2) * 0.26
        env = math.sin(min(1.0, u / 0.14) * math.pi * 0.5) * math.pow(max(0.0, 1.0 - u), 1.35)
        out.append((tri * 0.65 + sine2) * env * 0.42)
    return out


def _gen_swat() -> list[float]:
    dur = 0.085
    n = int(SAMPLE_RATE * dur)
    rng = random.Random(42)
    prev = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / n
        white = rng.uniform(-1.0, 1.0)
        # Simple low-pass filter sweep for soft paw-pad pat
        alpha = 0.35 * (1.0 - u * 0.65)
        prev = prev + alpha * (white - prev)
        thump = math.sin(math.tau * (180.0 - 95.0 * u) * (i / SAMPLE_RATE)) * 0.35
        env = math.exp(-u * 6.0)
        out.append((prev * 0.8 + thump) * env * 0.48)
    return out


def _gen_purr() -> list[float]:
    dur = 1.45
    n = int(SAMPLE_RATE * dur)
    out: list[float] = []
    for i in range(n):
        t = i / SAMPLE_RATE
        u = i / n
        lfo = 0.55 + 0.45 * math.sin(math.tau * 25.0 * t)
        carrier = (
            math.sin(math.tau * 28.0 * t) * 0.55
            + math.sin(math.tau * 56.0 * t) * 0.28
            + math.sin(math.tau * 84.0 * t) * 0.12
        )
        env = min(1.0, u / 0.16) * min(1.0, (1.0 - u) / 0.24)
        out.append(carrier * lfo * env * 0.34)
    return out


def _gen_tumble() -> list[float]:
    dur = 0.46
    n = int(SAMPLE_RATE * dur)
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / n
        f = 340.0 - 190.0 * math.sin(u * math.pi)
        phase += math.tau * f / SAMPLE_RATE
        env = math.sin(u * math.pi) * 0.32
        out.append(math.sin(phase) * env)
    return out


def _gen_roll() -> list[float]:
    dur = 0.16
    n = int(SAMPLE_RATE * dur)
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / n
        f = 240.0 + 160.0 * u
        phase += math.tau * f / SAMPLE_RATE
        env = math.sin(u * math.pi) * 0.16
        out.append(math.sin(phase) * env)
    return out


def _gen_yawn() -> list[float]:
    dur = 0.58
    n = int(SAMPLE_RATE * dur)
    phase = 0.0
    out: list[float] = []
    for i in range(n):
        u = i / n
        f = 620.0 - 300.0 * (u ** 1.15)
        phase += math.tau * f / SAMPLE_RATE
        env = math.sin(u * math.pi) ** 1.2
        out.append(math.sin(phase) * env * 0.22)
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
        p = SOUND_DIR / f"{name}.wav"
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
