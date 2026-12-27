#!/usr/bin/env python3
"""Seamless unified-silhouette 3D-projected Snowmei figurine rig in pure Cairo.

Design goals:
  - True sculpted vinyl-figurine silhouette: NO dark radial seams between stacked circles.
  - Draws body/neck/chest/haunches, 2-bone IK limbs, continuous tapered spline tail,
    rounded ears, and head into a unified alpha layer, then applies ONE smooth studio
    directional light gradient + cool bounce shade + soft rim light inside the silhouette.
  - Exact 3D head-surface eye placement so Snowmei's liquid-black Mei Mei eyes stay crisp
    and cleanly separated from front view through 3/4 walk/run profiles.
  - Exposes `paw_screen_offset()` so the desktop overlay aligns Snowmei's actual active
    paw directly with the live cursor hotspot.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field
from typing import Any, Callable

import cairo

DEG = math.pi / 180.0
TAU = math.tau
CAM_ELEV = 22.0 * DEG
CAM_SIN = math.sin(CAM_ELEV)
CAM_COS = math.cos(CAM_ELEV)


def clamp(v: float, lo: float, hi: float) -> float:
    return lo if v < lo else hi if v > hi else v


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def smooth(t: float) -> float:
    x = clamp(t, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


def ease_out_cubic(t: float) -> float:
    x = 1.0 - clamp(t, 0.0, 1.0)
    return 1.0 - x * x * x


def ease_out_back(t: float) -> float:
    c1 = 1.70158
    c3 = c1 + 1.0
    x = clamp(t, 0.0, 1.0) - 1.0
    return 1.0 + c3 * x * x * x + c1 * x * x


def ease_in_out(t: float) -> float:
    x = clamp(t, 0.0, 1.0)
    return 4.0 * x * x * x if x < 0.5 else 1.0 - ((-2.0 * x + 2.0) ** 3) / 2.0


def hex_rgb(h: str) -> tuple[float, float, float]:
    s = h.lstrip("#")
    return (int(s[0:2], 16) / 255.0, int(s[2:4], 16) / 255.0, int(s[4:6], 16) / 255.0)


def lerp_rgb(a: tuple[float, float, float], b: tuple[float, float, float], t: float) -> tuple[float, float, float]:
    return (lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t))


COATS: list[dict[str, Any]] = [
    {
        "id": "snowmei",
        "label": "Snowmei",
        "subtitle": "Snow leopard",
        "fur": "#f4f5f7",
        "furShade": "#c3c8d1",
        "furHighlight": "#ffffff",
        "rim": "#494d56",
        "earInner": "#e3cfd1",
        "earOuter": "#666a73",
        "earStyle": "round",
        "eyeOuter": "#191110",
        "eyeInner": "#3c261d",
        "eyeRing": "#0f0a09",
        "eyeScale": 1.08,
        "pupil": None,
        "nose": "#2b2b30",
        "mouth": "#1c1c20",
        "tongue": "#de7f89",
        "pad": "#17171a",
        "tailTip": "#26282e",
        "tailRings": True,
        "tailThick": 1.24,
        "speckles": True,
        "rosettes": True,
        "cheekStripes": True,
        "noseBridge": True,
        "sticker": "#fcfcfa",
        "accent": "#7ea2bf",
        "spin": ["#18181b", "#7e8694"],
    },
    {
        "id": "black",
        "label": "Obsidian",
        "subtitle": "Black cat",
        "fur": "#1d1e22",
        "furShade": "#0b0b0e",
        "furHighlight": "#44464f",
        "rim": "#3a3b42",
        "earInner": "#563b40",
        "earOuter": "#151518",
        "earStyle": "pointy",
        "eyeOuter": "#eab73c",
        "eyeInner": "#f8d46d",
        "eyeRing": "#050505",
        "eyeScale": 0.96,
        "pupil": "#0b0b0e",
        "nose": "#3f383b",
        "mouth": "#a32a38",
        "tongue": "#cc5260",
        "pad": "#2c2729",
        "tailTip": "#121215",
        "tailRings": False,
        "tailThick": 0.92,
        "speckles": False,
        "rosettes": False,
        "cheekStripes": False,
        "noseBridge": False,
        "sticker": "#f8f8f5",
        "accent": "#eab73c",
        "spin": ["#eab73c", "#4d4d52"],
    },
    {
        "id": "ginger",
        "label": "Bengal",
        "subtitle": "Golden spotted",
        "fur": "#e2a258",
        "furShade": "#b47028",
        "furHighlight": "#f9cf90",
        "rim": "#6e4118",
        "earInner": "#ebb3a5",
        "earOuter": "#8d5320",
        "earStyle": "pointy",
        "eyeOuter": "#6dae4d",
        "eyeInner": "#a2d679",
        "eyeRing": "#1f1712",
        "eyeScale": 0.96,
        "pupil": "#15120f",
        "nose": "#5a3525",
        "mouth": "#3e2318",
        "tongue": "#dc7478",
        "pad": "#5e3c31",
        "tailTip": "#5d3719",
        "tailRings": True,
        "tailThick": 0.94,
        "speckles": False,
        "rosettes": True,
        "cheekStripes": True,
        "noseBridge": False,
        "sticker": "#faf9f5",
        "accent": "#dfa055",
        "spin": ["#dfa055", "#6f4219"],
    },
    {
        "id": "ragdoll",
        "label": "Ragdoll",
        "subtitle": "Cream point",
        "fur": "#f4eee4",
        "furShade": "#ccc0af",
        "furHighlight": "#ffffff",
        "rim": "#6f5b4f",
        "earInner": "#dfc4c0",
        "earOuter": "#6c564a",
        "earStyle": "pointy",
        "eyeOuter": "#4590d6",
        "eyeInner": "#7abaf0",
        "eyeRing": "#1a2029",
        "eyeScale": 1.02,
        "pupil": "#0c121b",
        "nose": "#5d4942",
        "mouth": "#4a3833",
        "tongue": "#df828c",
        "pad": "#6b534c",
        "tailTip": "#6b5548",
        "tailRings": False,
        "tailThick": 1.15,
        "speckles": False,
        "rosettes": False,
        "cheekStripes": False,
        "noseBridge": True,
        "mask": "#6c5548",
        "sticker": "#fafaf7",
        "accent": "#4590d6",
        "spin": ["#4590d6", "#6c5548"],
    },
    {
        "id": "british",
        "label": "British Blue",
        "subtitle": "Shorthair",
        "fur": "#7e8b9d",
        "furShade": "#535f70",
        "furHighlight": "#aab6c6",
        "rim": "#3f4957",
        "earInner": "#b99ca5",
        "earOuter": "#5d697a",
        "earStyle": "round",
        "eyeOuter": "#ea9e36",
        "eyeInner": "#f7c164",
        "eyeRing": "#1d1c1a",
        "eyeScale": 1.02,
        "pupil": "#15120f",
        "nose": "#464d59",
        "mouth": "#2e333c",
        "tongue": "#cf747f",
        "pad": "#4a4e57",
        "tailTip": "#5a6576",
        "tailRings": False,
        "tailThick": 1.04,
        "speckles": False,
        "rosettes": False,
        "cheekStripes": False,
        "noseBridge": False,
        "sticker": "#fafaf7",
        "accent": "#ea9e36",
        "spin": ["#ea9e36", "#566273"],
    },
    {
        "id": "calico",
        "label": "Bobtail",
        "subtitle": "Calico",
        "fur": "#f5efe6",
        "furShade": "#d0c3b2",
        "furHighlight": "#ffffff",
        "rim": "#3c342e",
        "earInner": "#e7c1b8",
        "earOuter": "#2d2825",
        "earStyle": "pointy",
        "eyeOuter": "#b8943a",
        "eyeInner": "#dfbe64",
        "eyeRing": "#1a1714",
        "eyeScale": 0.98,
        "pupil": "#110f0d",
        "nose": "#d6938c",
        "mouth": "#443530",
        "tongue": "#de7882",
        "pad": "#d89b94",
        "tailTip": "#d97a36",
        "tailRings": False,
        "tailThick": 0.78,
        "speckles": False,
        "rosettes": False,
        "cheekStripes": False,
        "noseBridge": False,
        "patchA": "#2a2623",
        "patchB": "#d97a36",
        "sticker": "#fafaf7",
        "accent": "#d97a36",
        "spin": ["#d97a36", "#2a2623"],
    },
    {
        "id": "fold",
        "label": "Scottish Fold",
        "subtitle": "Silver tabby",
        "fur": "#aeb5be",
        "furShade": "#7a828d",
        "furHighlight": "#d4dae1",
        "rim": "#484f59",
        "earInner": "#c8aeb3",
        "earOuter": "#6e7682",
        "earStyle": "fold",
        "eyeOuter": "#84c254",
        "eyeInner": "#b2df84",
        "eyeRing": "#17191c",
        "eyeScale": 1.04,
        "pupil": "#101215",
        "nose": "#4b5059",
        "mouth": "#2f343b",
        "tongue": "#d87a83",
        "pad": "#555861",
        "tailTip": "#4d545e",
        "tailRings": True,
        "tailThick": 0.98,
        "speckles": False,
        "rosettes": False,
        "cheekStripes": True,
        "noseBridge": False,
        "sticker": "#fafaf7",
        "accent": "#84c254",
        "spin": ["#84c254", "#555d69"],
    },
]

COAT_BY_ID = {c["id"]: c for c in COATS}


@dataclass
class Pose:
    root_x: float = 0.0
    root_y: float = 0.0
    root_z: float = 0.0
    root_yaw: float = 0.0
    root_pitch: float = 0.0
    root_roll: float = 0.0
    root_squash: float = 1.0
    pelvis: list[float] = field(default_factory=lambda: [0.0, 14.5, -6.8])
    chest: list[float] = field(default_factory=lambda: [0.0, 16.5, 5.6])
    head: list[float] = field(default_factory=lambda: [0.0, 34.0, 7.4])
    head_yaw: float = 0.0
    head_pitch: float = 0.0
    head_roll: float = 0.0
    ear_l_pitch: float = 0.0
    ear_r_pitch: float = 0.0
    ear_l_splay: float = 0.0
    ear_r_splay: float = 0.0
    # x, y, z, show_pad (0..1), curl (0..1)
    leg_fl: list[float] = field(default_factory=lambda: [-5.8, 3.2, 6.2, 0.0, 0.0])
    leg_fr: list[float] = field(default_factory=lambda: [5.8, 3.2, 6.2, 0.0, 0.0])
    leg_bl: list[float] = field(default_factory=lambda: [-6.2, 3.2, -6.6, 0.0, 0.0])
    leg_br: list[float] = field(default_factory=lambda: [6.2, 3.2, -6.6, 0.0, 0.0])
    tail_lift: float = 52.0 * DEG
    tail_side: float = 0.0
    tail_curl_up: float = 34.0 * DEG
    tail_curl_side: float = 0.0
    tail_wave: float = 0.0
    tail_phase: float = 0.0
    tail_ground: bool = False
    eye_open: float = 1.0
    eye_look_x: float = 0.0
    eye_look_y: float = 0.0
    eye_happy: float = 0.0
    eye_dizzy: float = 0.0
    eye_phase: float = 0.0
    mouth_open: float = 0.0
    spinner_alpha: float = 0.0
    spinner_phase: float = 0.0
    shadow_alpha: float = 1.0
    shadow_scale: float = 1.0
    fx_zzz: float = 0.0
    fx_hearts: float = 0.0
    fx_stars: float = 0.0
    fx_impact_l: float = 0.0
    fx_impact_r: float = 0.0
    fx_meow: float = 0.0
    fx_purr: float = 0.0
    fx_phase: float = 0.0
    active_paw: str = "center"  # "center" | "left" | "right" | "both"


def _blink_at(t: float, period: float, at: float) -> float:
    u = t % period
    d = abs(u - at)
    if d > 0.12:
        return 1.0
    return smooth(d / 0.12)


def _apply_sit(p: Pose, breath: float, phase: float) -> None:
    p.pelvis = [0.0, 12.0 + breath * 0.35, -5.8]
    p.chest = [0.0, 23.2 + breath * 0.65, 2.4]
    p.head = [0.0, 39.8 + breath * 0.85, 4.8]
    p.head_pitch = 0.03 * breath
    p.head_roll = 0.025 * math.sin(phase)
    p.leg_bl = [-7.6, 3.6, -5.8, 0.0, 0.0]
    p.leg_br = [7.6, 3.6, -5.8, 0.0, 0.0]
    p.leg_fl = [-5.8, 3.2, 7.2, 0.0, 0.0]
    p.leg_fr = [5.8, 3.2, 7.2, 0.0, 0.0]
    p.tail_lift = -0.27
    p.tail_side = -1.05 + 0.04 * math.sin(phase)
    p.tail_curl_side = -1.35 + 0.06 * math.sin(phase - 0.6)
    p.tail_curl_up = 0.22
    p.tail_wave = 0.035
    p.tail_phase = phase
    p.tail_ground = True


# ---------------------------------------------------------------------------
# All 16 procedural clips matched to original durations & snappy anticipation
# ---------------------------------------------------------------------------

def _pose_idle(t: float) -> Pose:
    p = Pose()
    ph = (t / 4.0) * TAU
    breath = math.sin(ph) + 0.14 * math.sin(2.0 * ph)
    p.pelvis[1] += 0.22 * breath
    p.chest[1] += 0.58 * breath
    p.chest[2] += 0.22 * breath
    p.head[1] += 0.38 * math.sin(ph - 0.32)
    p.head_yaw = 0.045 * math.sin(ph - 0.42)
    p.head_pitch = 0.018 * math.sin(ph - 0.32)
    p.head_roll = 0.015 * math.sin(ph + 0.6)

    # Sleek upright curving flag tail with clear daylight behind the ears.
    p.tail_lift = 0.84 + 0.05 * math.sin(ph * 1.5)
    p.tail_side = 0.08 * math.sin(ph)
    p.tail_curl_up = 0.56 + 0.06 * math.cos(ph)
    p.tail_curl_side = 0.05 * math.sin(ph - 0.8)
    p.tail_wave = 0.08
    p.tail_phase = ph

    # Two brief, independent flicks per loop, with a quicker attack than release.
    u = t % 4.0
    left = smooth((u - 1.12) / 0.06) * (1.0 - smooth((u - 1.18) / 0.15))
    right = smooth((u - 2.93) / 0.05) * (1.0 - smooth((u - 2.98) / 0.13))
    p.ear_l_pitch = -0.085 * left
    p.ear_r_pitch = -0.070 * right
    p.ear_l_splay = 0.05 * left
    p.ear_r_splay = 0.045 * right
    p.eye_open = min(_blink_at(t, 4.0, 2.2), _blink_at(t, 4.0, 3.65))
    p.eye_phase = ph
    return p


def _pose_walk(t: float) -> Pose:
    p = Pose()
    cycle = t / 0.72
    ph = cycle * TAU
    twist = math.sin(ph)
    beat = 2.0 * ph
    p.pelvis = [-0.40 * twist, 14.5 - 0.45 * math.cos(beat + 0.3), -6.8]
    p.chest = [0.45 * twist, 16.4 - 0.48 * math.cos(beat - 0.15), 5.7]
    p.head = [0.16 * twist, 33.8 - 0.38 * math.cos(beat - 0.65), 8.0]
    p.head_pitch = 0.024 * math.sin(beat - 0.48)
    p.head_yaw = -0.032 * twist
    p.root_roll = 0.024 * twist
    p.head_roll = -0.018 * twist
    sin_roll, cos_roll = math.sin(p.root_roll), math.cos(p.root_roll)

    # Diagonal contacts overlap slightly; hind paws follow their front partners.
    stance = 0.56
    for leg, offset, half_stride, height in (
        (p.leg_fl, 0.0, 4.6, 3.5),
        (p.leg_br, -0.025, 4.2, 2.9),
        (p.leg_fr, 0.5, 4.6, 3.5),
        (p.leg_bl, 0.475, 4.2, 2.9),
    ):
        step = (cycle + offset) % 1.0
        lift = 0.0
        if step < stance:
            travel = 1.0 - 2.0 * step / stance
        else:
            swing = (step - stance) / (1.0 - stance)
            lift = math.sin(math.pi * swing) ** 2
            # Match the backward stance velocity at toe-off and touchdown.
            tangent = swing * (1.0 - swing) * (1.0 - 2.0 * swing)
            travel = lerp(-1.0, 1.0, smooth(swing)) - 2.0 * (1.0 - stance) / stance * tangent
        leg[1] = 18.0 + (3.2 + height * lift - 18.0 - leg[0] * sin_roll) / cos_roll
        leg[2] += half_stride * travel

    p.tail_lift = 0.91 + 0.045 * math.sin(beat - 0.75)
    p.tail_side = 0.19 * math.sin(ph - 0.75)
    p.tail_curl_up = 0.49
    p.tail_curl_side = 0.13 * math.sin(ph - 1.35)
    p.tail_wave = 0.11
    p.tail_phase = ph
    return p


def _pose_run(t: float) -> Pose:
    """Gather, push into a low horizontal leap, glide, then fold back underneath."""
    p = Pose()
    u = (t / 0.44) % 1.0
    ph = u * TAU
    extension = smooth(u / 0.34) * (1.0 - smooth((u - 0.49) / 0.40))
    air = clamp((u - 0.14) / 0.69, 0.0, 1.0)
    arc = math.sin(math.pi * air)
    p.root_y = 6.3 * arc ** 2
    p.root_pitch = -0.064 * arc * math.sin(TAU * air)
    p.root_squash = 1.0 - 0.045 * (1.0 - extension)
    p.pelvis = [0.0, lerp(13.8, 13.0, extension), lerp(-6.6, -10.8, extension)]
    p.chest = [0.0, lerp(15.8, 13.8, extension), lerp(5.1, 7.8, extension)]
    p.head = [0.0, lerp(32.5, 30.4, extension), lerp(8.0, 12.2, extension)]
    p.head_pitch = -0.035 - 0.09 * extension - 0.5 * p.root_pitch

    # Forepaws reach and lower for landing while the hind paws are still folding in.
    for name, x, delay in (("leg_fl", -5.4, 0.0), ("leg_fr", 5.4, 0.035)):
        reach = smooth((u - 0.09 - delay) / 0.39) * (1.0 - smooth((u - 0.74 - delay) / 0.22))
        lower = smooth((u - 0.45 - delay) / 0.30) * (1.0 - smooth((u - 0.82 - delay) / 0.14))
        setattr(p, name, [x, lerp(7.3, 3.25, lower), lerp(6.4, 13.4, reach), 0.0, 0.0])

    # The backward kick persists through the glide; tuck lifts the toes on recovery.
    for name, x, delay, end_z in (("leg_bl", -5.4, 0.0, -25.8), ("leg_br", 5.4, 0.025, -24.4)):
        kick = smooth((u - delay) / 0.32) * (1.0 - smooth((u - 0.50 - delay) / 0.43))
        flick = smooth((u - 0.17 - delay) / 0.21) * (1.0 - smooth((u - 0.65 - delay) / 0.29))
        setattr(p, name, [x, 3.3 + 4.3 * flick, lerp(-4.8, end_z, kick), 0.0, 0.0])

    # The upright flag trails the push and recovers after the torso.
    drag = smooth((u - 0.10) / 0.32) * (1.0 - smooth((u - 0.58) / 0.40))
    p.tail_lift = 1.38 - 0.20 * drag
    p.tail_side = 0.09 * math.sin(ph - 0.85)
    p.tail_curl_up = 0.31 - 0.05 * drag
    p.tail_curl_side = 0.10 * math.sin(ph - 1.4)
    p.tail_wave = 0.15
    p.tail_phase = ph
    p.shadow_scale = 1.05 - p.root_y * 0.015
    p.shadow_alpha = 1.0 - p.root_y * 0.022
    p.ear_l_pitch = p.ear_r_pitch = -0.10 - 0.10 * drag
    return p


def _pose_sit(t: float) -> Pose:
    p = Pose()
    ph = (t / 4.0) * TAU
    _apply_sit(p, math.sin(ph), ph)
    # Keep the beans forward of the chest and the tail low off the haunch.
    p.leg_fr = [4.8, 16.8 + 0.65 * math.sin(ph), 18.0, 1.0, 0.9]
    p.head_pitch = 0.035 * math.sin(ph)
    p.eye_open = _blink_at(t, 4.0, 1.9)
    p.active_paw = "right"
    return p


def _pose_loading(t: float) -> Pose:
    p = Pose()
    ph = (t / 3.2) * TAU
    _apply_sit(p, math.sin(ph * 2.0), ph)
    p.head_roll = 0.24 * math.sin(ph)
    p.head_yaw = 0.22 * math.cos(ph)
    p.eye_look_x = math.cos(ph) * 0.72
    p.eye_look_y = math.sin(ph) * 0.56
    p.spinner_alpha = 1.0
    p.spinner_phase = ph * 2.0
    p.leg_fr = [5.6, 13.8 + math.sin(ph * 2.0) * 2.0, 13.8, 0.9, 1.0]
    p.active_paw = "right"
    return p


def _pose_lie_down(t: float) -> Pose:
    u = clamp(t / 2.1, 0.0, 1.0)
    s = ease_in_out(u)
    p = Pose()
    _apply_sit(p, math.sin(u * math.pi), u * TAU)
    nap = _pose_sleep(0.0)
    p = blend_pose(p, nap, s)
    p.eye_open = lerp(1.0, nap.eye_open, smooth((u - 0.35) / 0.6))
    p.fx_zzz = smooth((u - 0.84) / 0.16)
    return p


def _pose_sleep(t: float) -> Pose:
    p = Pose()
    ph = (t / 3.6) * TAU
    br = math.sin(ph)
    p.pelvis = [0.0, 9.6 + br * 0.45, -6.8]
    p.chest = [0.0, 10.6 + br * 0.75, 5.2]
    p.head = [0.0, 20.4 + br * 0.65, 10.4]
    p.head_yaw = 0.26
    p.head_pitch = 0.26
    p.head_roll = 0.20
    p.leg_fl = [-5.8, 3.2, 10.8, 0.0, 0.0]
    p.leg_fr = [5.8, 3.2, 10.8, 0.0, 0.0]
    p.leg_bl = [-7.6, 3.4, -6.2, 0.0, 0.0]
    p.leg_br = [7.6, 3.4, -6.2, 0.0, 0.0]
    p.tail_lift = -0.23
    p.tail_side = -1.22
    p.tail_curl_side = -2.35
    p.tail_curl_up = 0.18
    p.tail_wave = 0.018
    p.tail_phase = ph
    p.tail_ground = True
    p.eye_open = 0.03
    p.fx_zzz = 1.0
    p.fx_phase = (t / 3.6) % 1.0
    p.shadow_scale = 1.06
    return p


def _pose_wake_up(t: float) -> Pose:
    u = clamp(t / 2.8, 0.0, 1.0)
    s = ease_out_back(clamp((u - 0.12) / 0.72, 0.0, 1.0))
    nap = _pose_sleep(0.0)
    sit = Pose()
    _apply_sit(sit, 0.0, 0.0)
    p = blend_pose(nap, sit, smooth(u / 0.84))
    p.chest[1] = lerp(nap.chest[1], sit.chest[1], clamp(s, 0.0, 1.06))
    p.head[1] = lerp(nap.head[1], sit.head[1], clamp(s, 0.0, 1.08))
    p.head_pitch = lerp(nap.head_pitch, -0.08, smooth(u / 0.50)) * (1.0 - smooth((u - 0.50) / 0.34))
    p.eye_open = lerp(nap.eye_open, 1.0, smooth((u - 0.28) / 0.48))
    p.fx_zzz = 1.0 - smooth(u / 0.22)
    p.mouth_open = math.sin(clamp((u - 0.18) / 0.44, 0.0, 1.0) * math.pi) * 0.80
    p.ear_l_pitch = 0.20 * math.sin(u * math.pi)
    p.ear_r_pitch = 0.20 * math.sin(u * math.pi)
    return p


def _pose_paw_left(t: float) -> Pose:
    p = Pose()
    apply_swat_target(p, "pawLeft", t, None)
    return p


def _pose_paw_right(t: float) -> Pose:
    p = Pose()
    apply_swat_target(p, "pawRight", t, None)
    return p


def _pose_paw_both(t: float) -> Pose:
    p = Pose()
    apply_swat_target(p, "pawBoth", t, None)
    return p


def _pose_spin_fall(t: float) -> Pose:
    u = clamp(t / 3.6, 0.0, 1.0)
    p = Pose()
    _apply_sit(p, 0.0, u * TAU)
    if u < 0.36:
        s = u / 0.36
        p.root_yaw = ease_in_out(s) * TAU * 3.0
        p.root_y = math.sin(s * math.pi) * 18.0
        p.eye_dizzy = 1.0
        p.fx_stars = s
    elif u < 0.72:
        s = (u - 0.36) / 0.36
        p.root_yaw = TAU * 3.0
        p.root_roll = math.sin(min(1.0, s * 1.4) * math.pi * 0.5) * 1.38
        p.root_y = abs(math.sin(s * TAU)) * 6.0 * (1.0 - s)
        p.eye_dizzy = 1.0
        p.fx_stars = 1.0
    else:
        s = ease_out_back((u - 0.72) / 0.28)
        p.root_roll = lerp(1.38, 0.0, s)
        p.eye_dizzy = 1.0 - smooth((u - 0.72) / 0.25)
        p.fx_stars = 1.0 - smooth((u - 0.72) / 0.25)
    tail_drag = smooth((u - 0.36) / 0.26) * (1.0 - smooth((u - 0.72) / 0.28))
    p.tail_lift += 0.13 * tail_drag
    p.tail_side += 0.20 * tail_drag
    p.eye_phase = t * 6.0
    p.fx_phase = t
    p.shadow_scale = 1.0 - p.root_y * 0.012
    return p


def _pose_purr360(t: float) -> Pose:
    u = clamp(t / 2.6, 0.0, 1.0)
    p = Pose()
    _apply_sit(p, math.sin(u * math.pi * 4.0) * 0.75, u * TAU)
    p.root_yaw = ease_in_out(u) * TAU
    p.root_y = math.sin(u * math.pi) * 6.5
    p.eye_happy = math.sin(u * math.pi)
    # Keep front paw cleanly tucked in front of chest (no clipping through body during spin!)
    p.leg_fr = [5.8, 12.5, 11.8, 0.9, 0.8]
    p.tail_lift = 1.05
    p.tail_curl_up = 0.48
    p.tail_side = math.sin(u * TAU * 2.0) * 0.34
    p.tail_curl_side = -0.24 * math.sin(u * TAU * 2.0 - 0.8)
    p.tail_ground = False
    p.fx_hearts = 1.0
    p.fx_purr = math.sin(u * math.pi)
    p.fx_phase = u
    p.active_paw = "right"
    return p


def _pose_stretch(t: float) -> Pose:
    u = (t / 2.8) % 1.0
    ph = u * TAU
    reach = smooth(u / 0.34) * (1.0 - smooth((u - 0.60) / 0.34))
    bow = smooth((u - 0.055) / 0.32) * (1.0 - smooth((u - 0.55) / 0.35))
    rump = smooth((u - 0.08) / 0.33) * (1.0 - smooth((u - 0.61) / 0.32))
    head = smooth((u - 0.09) / 0.32) * (1.0 - smooth((u - 0.54) / 0.35))
    flag = smooth((u - 0.12) / 0.33) * (1.0 - smooth((u - 0.63) / 0.34))

    p = Pose()
    # Reach into the bow, breathe through the hold, then let the rump follow up.
    breath = 0.20 * bow * math.sin(2.0 * ph)
    p.pelvis = [0.0, lerp(14.5, 20.0, rump), lerp(-6.8, -10.0, rump)]
    p.chest = [0.0, lerp(16.5, 10.4, bow) + breath, lerp(5.6, 9.1, bow)]
    p.head = [0.0, lerp(34.0, 21.6, head) + breath, lerp(7.4, 15.3, head)]
    p.head_pitch = -0.18 * head
    p.leg_fl[2] = p.leg_fr[2] = lerp(6.2, 17.8, reach)
    p.leg_bl[2] = p.leg_br[2] = lerp(-6.6, -10.0, rump)
    p.tail_lift = lerp(0.58, 1.14, flag)
    p.tail_side = lerp(0.42, 0.16, flag) + 0.08 * math.sin(ph - 0.6)
    p.tail_curl_up = lerp(0.40, 0.83, flag)
    p.tail_curl_side = 0.22 + 0.18 * flag
    p.tail_wave = 0.10
    p.tail_phase = ph
    p.eye_happy = 0.9 * head
    return p


def _pose_meow(t: float) -> Pose:
    u = clamp(t / 1.1, 0.0, 1.0)
    m = math.sin(u * math.pi)
    p = Pose()
    _apply_sit(p, m * 0.85, u * TAU)
    p.head[1] += m * 2.8
    p.head_pitch = -0.20 * m
    p.mouth_open = math.sin(clamp((u - 0.1) / 0.7, 0.0, 1.0) * math.pi)
    p.leg_fr = [5.4, 15.8 + m * 2.4, 14.5, 1.0, 1.0]
    p.ear_l_splay = 0.16 * m
    p.ear_r_splay = 0.16 * m
    p.fx_meow = m
    p.fx_phase = u
    p.active_paw = "right"
    return p


def _pose_roll(t: float) -> Pose:
    """Scroll down: cozy forward tucked somersault."""
    u = (t / 0.64) % 1.0
    turn = smooth((u - 0.08) / 0.84)
    tuck = math.sin(math.pi * turn)
    p = Pose()
    p.root_y = 4.5 + 12.0 * tuck
    p.root_pitch = TAU * turn
    p.root_roll = 0.08 * math.sin(p.root_pitch)
    landing = 1.0 - smooth(u / 0.08) + smooth((u - 0.92) / 0.08)
    p.root_squash = 1.0 - 0.08 * tuck - 0.04 * landing
    p.pelvis = [0.0, 12.2, -5.2]
    p.chest = [0.0, 14.8, 5.0]
    p.head = [0.0, 28.0 - 2.8 * tuck, 7.0 - tuck]
    p.head_pitch = 0.10 + 0.22 * tuck
    p.leg_fl = [-5.8, 3.2 + 5.0 * tuck, 7.0, 0.22 * tuck, tuck]
    p.leg_fr = [5.8, 3.2 + 5.0 * tuck, 7.0, 0.22 * tuck, tuck]
    p.leg_bl = [-6.4, 3.2 + 4.2 * tuck, -6.5 + 2.8 * tuck, 0.0, tuck]
    p.leg_br = [6.4, 3.2 + 4.2 * tuck, -6.5 + 2.8 * tuck, 0.0, tuck]
    p.tail_lift = 0.03
    p.tail_curl_up = 0.32
    p.tail_side = -1.0
    p.tail_curl_side = -2.85
    p.shadow_scale = 1.0 - 0.13 * tuck
    p.eye_happy = 0.85
    return p


def _pose_roll_up(t: float) -> Pose:
    """Scroll up: springy backward flip with tucked bean paws and flying tail."""
    u = (t / 0.64) % 1.0
    turn = smooth((u - 0.12) / 0.76)
    jump = smooth(u / 0.43) * (1.0 - smooth((u - 0.54) / 0.46))
    tuck = smooth((u - 0.09) / 0.24) * (1.0 - smooth((u - 0.68) / 0.30))
    spring = math.sin(TAU * u)
    p = Pose()
    p.root_y = 4.0 + 21.0 * jump
    p.root_pitch = -TAU * turn
    p.root_roll = -0.10 * spring
    p.root_squash = 0.95 + 0.05 * jump + 0.09 * max(0.0, spring) * (1.0 - tuck)
    p.pelvis = [0.0, 13.0, -4.8]
    p.chest = [0.0, 16.0, 4.6]
    p.head = [0.0, 31.0 - 4.0 * tuck, 6.2 - 1.2 * tuck]
    p.head_pitch = -0.24 * jump
    p.ear_l_pitch = p.ear_r_pitch = -0.22 * jump
    p.leg_fl = [-6.2, 3.2 + 7.4 * tuck, 7.6 + 4.2 * tuck, tuck, tuck]
    p.leg_fr = [6.2, 3.2 + 7.4 * tuck, 7.6 + 4.2 * tuck, tuck, tuck]
    p.leg_bl = [-6.6, 3.2 + 4.0 * tuck, -7.2 + 2.0 * tuck, 0.0, tuck]
    p.leg_br = [6.6, 3.2 + 4.0 * tuck, -7.2 + 2.0 * tuck, 0.0, tuck]
    p.tail_lift = 0.25 + 0.22 * jump
    p.tail_curl_up = 0.44
    p.tail_side = 1.12 + 0.22 * spring
    p.tail_curl_side = 2.45
    p.tail_wave = 0.12 * jump
    p.tail_phase = TAU * u
    p.shadow_scale = 1.0 - 0.23 * jump
    p.eye_happy = 0.30 + 0.42 * tuck
    return p


CLIPS: dict[str, dict[str, Any]] = {
    "idle": {"label": "Idle", "duration": 4.0, "loop": True, "pose": _pose_idle},
    "walk": {"label": "Walk", "duration": 0.72, "loop": True, "pose": _pose_walk},
    "run": {"label": "Run", "duration": 0.44, "loop": True, "pose": _pose_run},
    "sit": {"label": "Sit", "duration": 4.0, "loop": True, "pose": _pose_sit},
    "loading": {"label": "Loading", "duration": 3.2, "loop": True, "pose": _pose_loading},
    "lieDown": {"label": "Lie down", "duration": 2.1, "loop": False, "next": "sleep", "pose": _pose_lie_down},
    "sleep": {"label": "Sleep", "duration": 3.6, "loop": True, "pose": _pose_sleep},
    "wakeUp": {"label": "Wake up", "duration": 2.8, "loop": False, "next": "idle", "pose": _pose_wake_up},
    "pawLeft": {"label": "Left paw", "duration": 0.42, "loop": False, "next": "idle", "pose": _pose_paw_left},
    "pawRight": {"label": "Right paw", "duration": 0.42, "loop": False, "next": "idle", "pose": _pose_paw_right},
    "pawBoth": {"label": "Both paws", "duration": 0.52, "loop": False, "next": "idle", "pose": _pose_paw_both},
    "spinFall": {"label": "Spin & fall", "duration": 3.6, "loop": False, "next": "idle", "pose": _pose_spin_fall},
    "purr360": {"label": "Purr 360°", "duration": 2.6, "loop": False, "next": "idle", "pose": _pose_purr360},
    "stretch": {"label": "Stretch", "duration": 2.8, "loop": True, "pose": _pose_stretch},
    "meow": {"label": "Meow", "duration": 1.1, "loop": False, "next": "idle", "pose": _pose_meow},
    "roll": {"label": "Roll down", "duration": 0.64, "loop": True, "pose": _pose_roll},
    "rollUp": {"label": "Roll up", "duration": 0.64, "loop": True, "pose": _pose_roll_up},
}

CLIP_ORDER = list(CLIPS.keys())


def lerp_angle(a: float, b: float, t: float) -> float:
    diff = math.atan2(math.sin(b - a), math.cos(b - a))
    return a + diff * t


def clone_pose(p: Pose) -> Pose:
    return Pose(
        root_x=p.root_x,
        root_y=p.root_y,
        root_z=p.root_z,
        root_yaw=p.root_yaw,
        root_pitch=p.root_pitch,
        root_roll=p.root_roll,
        root_squash=p.root_squash,
        pelvis=list(p.pelvis),
        chest=list(p.chest),
        head=list(p.head),
        head_yaw=p.head_yaw,
        head_pitch=p.head_pitch,
        head_roll=p.head_roll,
        ear_l_pitch=p.ear_l_pitch,
        ear_r_pitch=p.ear_r_pitch,
        ear_l_splay=p.ear_l_splay,
        ear_r_splay=p.ear_r_splay,
        leg_fl=list(p.leg_fl),
        leg_fr=list(p.leg_fr),
        leg_bl=list(p.leg_bl),
        leg_br=list(p.leg_br),
        tail_lift=p.tail_lift,
        tail_side=p.tail_side,
        tail_curl_up=p.tail_curl_up,
        tail_curl_side=p.tail_curl_side,
        tail_wave=p.tail_wave,
        tail_phase=p.tail_phase,
        tail_ground=p.tail_ground,
        eye_open=p.eye_open,
        eye_look_x=p.eye_look_x,
        eye_look_y=p.eye_look_y,
        eye_happy=p.eye_happy,
        eye_dizzy=p.eye_dizzy,
        eye_phase=p.eye_phase,
        mouth_open=p.mouth_open,
        spinner_alpha=p.spinner_alpha,
        spinner_phase=p.spinner_phase,
        shadow_alpha=p.shadow_alpha,
        shadow_scale=p.shadow_scale,
        fx_zzz=p.fx_zzz,
        fx_hearts=p.fx_hearts,
        fx_stars=p.fx_stars,
        fx_impact_l=p.fx_impact_l,
        fx_impact_r=p.fx_impact_r,
        fx_meow=p.fx_meow,
        fx_purr=p.fx_purr,
        fx_phase=p.fx_phase,
        active_paw=p.active_paw,
    )


def blend_pose(a: Pose, b: Pose, alpha: float) -> Pose:
    """Smoothly cross-fade two posed skeletons using shortest-arc angles."""
    t = clamp(alpha, 0.0, 1.0)
    if t == 0.0:
        return clone_pose(a)
    if t == 1.0:
        return clone_pose(b)

    tail_height = tail_sweep = t
    if a.tail_ground != b.tail_ground:
        # Lower before curling in; uncurl before lifting on the way back out.
        into_ground = t if b.tail_ground else 1.0 - t
        tail_height = smooth(into_ground / 0.72)
        tail_sweep = smooth((into_ground - 0.22) / 0.78)
        if a.tail_ground:
            tail_height = 1.0 - tail_height
            tail_sweep = 1.0 - tail_sweep

    return Pose(
        root_x=lerp(a.root_x, b.root_x, t),
        root_y=lerp(a.root_y, b.root_y, t),
        root_z=lerp(a.root_z, b.root_z, t),
        root_yaw=lerp_angle(a.root_yaw, b.root_yaw, t),
        root_pitch=lerp_angle(a.root_pitch, b.root_pitch, t),
        root_roll=lerp_angle(a.root_roll, b.root_roll, t),
        root_squash=lerp(a.root_squash, b.root_squash, t),
        pelvis=[lerp(a.pelvis[i], b.pelvis[i], t) for i in range(3)],
        chest=[lerp(a.chest[i], b.chest[i], t) for i in range(3)],
        head=[lerp(a.head[i], b.head[i], t) for i in range(3)],
        head_yaw=lerp_angle(a.head_yaw, b.head_yaw, t),
        head_pitch=lerp_angle(a.head_pitch, b.head_pitch, t),
        head_roll=lerp_angle(a.head_roll, b.head_roll, t),
        ear_l_pitch=lerp_angle(a.ear_l_pitch, b.ear_l_pitch, t),
        ear_r_pitch=lerp_angle(a.ear_r_pitch, b.ear_r_pitch, t),
        ear_l_splay=lerp(a.ear_l_splay, b.ear_l_splay, t),
        ear_r_splay=lerp(a.ear_r_splay, b.ear_r_splay, t),
        leg_fl=[lerp(a.leg_fl[i], b.leg_fl[i], t) for i in range(5)],
        leg_fr=[lerp(a.leg_fr[i], b.leg_fr[i], t) for i in range(5)],
        leg_bl=[lerp(a.leg_bl[i], b.leg_bl[i], t) for i in range(5)],
        leg_br=[lerp(a.leg_br[i], b.leg_br[i], t) for i in range(5)],
        tail_lift=lerp_angle(a.tail_lift, b.tail_lift, tail_height),
        tail_side=lerp_angle(a.tail_side, b.tail_side, tail_sweep),
        # Curl values accumulate along the segments; a full turn changes the shape.
        tail_curl_up=lerp(a.tail_curl_up, b.tail_curl_up, tail_height),
        tail_curl_side=lerp(a.tail_curl_side, b.tail_curl_side, tail_sweep),
        tail_wave=lerp(a.tail_wave, b.tail_wave, t),
        # Tail waves use twice this phase, so the repeat interval is pi.
        tail_phase=0.5 * lerp_angle(2.0 * a.tail_phase, 2.0 * b.tail_phase, t),
        tail_ground=a.tail_ground or b.tail_ground,
        eye_open=lerp(a.eye_open, b.eye_open, t),
        eye_look_x=lerp(a.eye_look_x, b.eye_look_x, t),
        eye_look_y=lerp(a.eye_look_y, b.eye_look_y, t),
        eye_happy=lerp(a.eye_happy, b.eye_happy, t),
        eye_dizzy=lerp(a.eye_dizzy, b.eye_dizzy, t),
        eye_phase=b.eye_phase,
        mouth_open=lerp(a.mouth_open, b.mouth_open, t),
        spinner_alpha=lerp(a.spinner_alpha, b.spinner_alpha, t),
        spinner_phase=lerp_angle(a.spinner_phase, b.spinner_phase, t),
        shadow_alpha=lerp(a.shadow_alpha, b.shadow_alpha, t),
        shadow_scale=lerp(a.shadow_scale, b.shadow_scale, t),
        fx_zzz=lerp(a.fx_zzz, b.fx_zzz, t),
        fx_hearts=lerp(a.fx_hearts, b.fx_hearts, t),
        fx_stars=lerp(a.fx_stars, b.fx_stars, t),
        fx_impact_l=lerp(a.fx_impact_l, b.fx_impact_l, t),
        fx_impact_r=lerp(a.fx_impact_r, b.fx_impact_r, t),
        fx_meow=lerp(a.fx_meow, b.fx_meow, t),
        fx_purr=lerp(a.fx_purr, b.fx_purr, t),
        fx_phase=b.fx_phase,
        active_paw=b.active_paw if t >= 0.5 else a.active_paw,
    )


def transition_duration(from_clip: str, to_clip: str) -> float:
    """Return natural cross-fade duration in seconds between two animation clips."""
    if from_clip == to_clip:
        return 0.0
    if to_clip in ("pawLeft", "pawRight", "pawBoth"):
        return 0.045
    if from_clip in ("roll", "rollUp") and to_clip in ("roll", "rollUp"):
        return 0.09
    if to_clip in ("roll", "rollUp"):
        return 0.11
    if from_clip in ("roll", "rollUp"):
        return 0.18
    if (from_clip, to_clip) in (("lieDown", "sleep"), ("sleep", "wakeUp")):
        return 0.16
    if from_clip in ("idle", "walk", "run") and to_clip in ("idle", "walk", "run"):
        return 0.14
    if to_clip in ("lieDown", "wakeUp", "sleep", "stretch", "sit") or from_clip in ("lieDown", "wakeUp", "sleep", "stretch", "sit"):
        return 0.24
    return 0.16


# ---------------------------------------------------------------------------
# 3D math & exact paw-to-cursor anchor projection
# ---------------------------------------------------------------------------

def _rot_pt(x: float, y: float, z: float, yaw: float, pitch: float, roll: float) -> tuple[float, float, float]:
    cp, sp = math.cos(pitch), math.sin(pitch)
    y1, z1 = y * cp - z * sp, y * sp + z * cp
    cr, sr = math.cos(roll), math.sin(roll)
    x2, y2 = x * cr - y1 * sr, x * sr + y1 * cr
    cy, sy = math.cos(yaw), math.sin(yaw)
    return (x2 * cy + z1 * sy, y2, -x2 * sy + z1 * cy)


def _apply_root(pt: tuple[float, float, float], pose: Pose) -> tuple[float, float, float]:
    cy = pose.root_y + 18.0
    rp = _rot_pt(pt[0], (pt[1] - 18.0) * pose.root_squash, pt[2], pose.root_yaw, pose.root_pitch, pose.root_roll)
    return (rp[0] + pose.root_x, rp[1] + cy, rp[2] + pose.root_z)


def _proj(pt: tuple[float, float, float], cx: float, cy: float, scale: float, yaw: float) -> tuple[float, float, float, float]:
    cyw, syw = math.cos(yaw), math.sin(yaw)
    rx = pt[0] * cyw + pt[2] * syw
    rz = -pt[0] * syw + pt[2] * cyw
    ry = pt[1]
    vy = ry * CAM_COS - rz * CAM_SIN
    vz = ry * CAM_SIN + rz * CAM_COS
    k = 380.0 / (380.0 - vz * 0.42)
    return (cx + rx * scale * k, cy - vy * scale * k, vz, scale * k)


def screen_to_local_paw(dx_px: float, dy_px: float, scale: float, yaw: float, y_target: float = 4.0) -> tuple[float, float, float]:
    """Inverse-project screen offset (click - cat) into Snowmei's local 3D space (natural arm reach)."""
    if scale <= 1e-4:
        return (0.0, y_target, 18.0)
    sx = dx_px / scale
    sy = dy_px / scale
    rx = sx
    rz = (y_target * CAM_COS + sy) / max(0.2, CAM_SIN)
    cyw, syw = math.cos(yaw), math.sin(yaw)
    lx = rx * cyw - rz * syw
    lz = rx * syw + rz * cyw
    # Clamp strictly to natural short plush paw reach (whole body leans in to close the gap!)
    dist = math.hypot(lx, lz - 6.0)
    max_reach = 22.0
    if dist > max_reach:
        k = max_reach / dist
        lx *= k
        lz = 6.0 + (lz - 6.0) * k
    return (lx, y_target, lz)


def apply_swat_target(
    pose: Pose,
    clip_id: str,
    t: float,
    target: tuple[float, float, float] | None,
    full_local: tuple[float, float, float] | None = None,
) -> None:
    """Animate the slap, using a forward target when previewing without a dot."""
    if clip_id not in ("pawLeft", "pawRight", "pawBoth"):
        return
    both = clip_id == "pawBoth"
    side = 0.0 if both else (-1.0 if clip_id == "pawLeft" else 1.0)
    u = clamp(t / CLIPS[clip_id]["duration"], 0.0, 1.0)
    tx, ty, tz = full_local if full_local is not None else (target or (7.8 * side, 5.0, 21.0))

    # Build tension, spend it in a short whip, and hold the contact through recoil.
    whip = smooth((u - 0.22) / 0.18)
    coil = smooth(u / 0.22) * (1.0 - whip)
    reach = whip * (1.0 - smooth((u - 0.49) / 0.42))
    arc = 4.0 * whip * (1.0 - whip)
    impact = smooth((u - 0.37) / 0.03) * (1.0 - smooth((u - 0.44) / 0.16))
    rebound = smooth((u - 0.43) / 0.13) * (1.0 - smooth((u - 0.56) / 0.19))
    settle = smooth((u - 0.59) / 0.12) * (1.0 - smooth((u - 0.71) / 0.29))

    travel = min(0.62, 24.0 / max(1.0, math.hypot(tx, tz)))
    lunge = reach - 0.18 * coil - 0.09 * rebound
    pose.root_x = tx * travel * lunge
    pose.root_z = tz * travel * lunge
    pose.root_y = (7.0 if both else 3.8) * arc + 1.5 * rebound
    pose.root_pitch = 0.17 * reach - 0.12 * coil - 0.07 * rebound
    pose.root_yaw = side * (0.19 * reach - 0.34 * coil)
    pose.root_roll = side * (0.13 * reach - 0.12 * coil - 0.04 * rebound)
    pose.root_squash = 1.0 - 0.07 * coil + 0.04 * arc - 0.12 * impact + 0.055 * rebound - 0.018 * settle
    pose.pelvis = [0.0, 14.5 - 1.5 * coil, -6.8]
    pose.chest = [0.0, 16.5 - 1.8 * coil, 5.6 + 1.4 * reach]
    pose.head = [0.0, 34.0 - 2.0 * coil - 1.4 * impact, 7.4 + reach]
    pose.head_yaw = clamp(tx * 0.018, -0.30, 0.30) * (coil + reach) - pose.root_yaw * 0.55
    pose.head_pitch = 0.08 * reach - 0.09 * coil
    pose.ear_l_pitch = pose.ear_r_pitch = -0.20 * coil - 0.12 * impact
    pose.tail_lift = 0.76 - 0.30 * coil - 0.24 * reach
    pose.tail_side = side * (0.54 * coil - 0.36 * reach + 0.22 * rebound)
    pose.tail_curl_up = 0.64
    pose.tail_wave = 0.08 + 0.16 * rebound
    pose.tail_phase = u * TAU
    pose.eye_happy = 0.55 * impact if both else 0.0
    pose.shadow_scale = 1.0 - 0.11 * arc + 0.07 * impact

    # Undo the root transform so squash, twist and recoil cannot drag the planted paw.
    gap = (tx - pose.root_x, ty - pose.root_y - 18.0, tz - pose.root_z)
    x, y, z = _rot_pt(*gap, -pose.root_yaw, 0.0, 0.0)
    x, y, z = _rot_pt(x, y, z, 0.0, 0.0, -pose.root_roll)
    x, y, z = _rot_pt(x, y, z, 0.0, -pose.root_pitch, 0.0)
    y = y / pose.root_squash + 18.0

    for paw_side, name in ((-1.0, "leg_fl"), (1.0, "leg_fr")):
        if both or side == paw_side:
            paw_x = lerp(paw_side * (5.8 + 2.1 * coil), x + (3.6 * paw_side if both else 0.0), reach)
            paw_y = lerp(3.2 + 15.0 * coil, y, reach) + 5.5 * arc + 4.0 * rebound * (1.0 - reach)
            paw_z = lerp(6.2 - 3.0 * coil, z, reach)
            # Keep the slapping arm a short plush kitten limb from its shoulder.
            sh_x = pose.chest[0] + paw_side * 4.6
            sh_y = pose.chest[1] - 3.5
            sh_z = pose.chest[2] + 0.65
            dx = clamp(paw_x - sh_x, -9.5, 9.5)
            dy = clamp(paw_y - sh_y, -11.0, 8.0)
            dz = clamp(paw_z - sh_z, -5.0, 9.5)
            dist = math.sqrt(dx * dx + dy * dy + dz * dz)
            max_arm = 13.0
            if dist > max_arm:
                k = max_arm / dist
                dx *= k
                dy *= k
                dz *= k
            paw_x = sh_x + dx
            paw_y = max(2.0, sh_y + dy)
            paw_z = sh_z + dz
            pad = clamp(0.72 * coil + reach, 0.0, 1.0)
            setattr(pose, name, [paw_x, paw_y, paw_z, pad, pad])
        else:
            setattr(pose, name, [paw_side * (5.8 + coil), 3.2, 6.2 - 1.5 * reach, 0.0, 0.0])

    pose.fx_impact_l = impact if side <= 0.0 else 0.0
    pose.fx_impact_r = impact if side >= 0.0 else 0.0
    pose.fx_phase = u
    pose.active_paw = "both" if both else ("left" if side < 0.0 else "right")


def paw_screen_offset(pose: Pose, scale: float, yaw: float) -> tuple[float, float]:
    """Return exact (dx, dy) in pixels from root (cx, cy) to the active paw contact point."""
    if pose.active_paw == "left":
        wp = _apply_root((pose.leg_fl[0], pose.leg_fl[1], pose.leg_fl[2]), pose)
    elif pose.active_paw == "right":
        wp = _apply_root((pose.leg_fr[0], pose.leg_fr[1], pose.leg_fr[2]), pose)
    elif pose.active_paw == "both":
        wp = _apply_root((
            (pose.leg_fl[0] + pose.leg_fr[0]) * 0.5,
            (pose.leg_fl[1] + pose.leg_fr[1]) * 0.5,
            (pose.leg_fl[2] + pose.leg_fr[2]) * 0.5,
        ), pose)
    else:
        wp = _apply_root((0.0, 2.0, (pose.leg_fl[2] + pose.leg_fr[2]) * 0.5 + 3.0), pose)
    px, py, _z, _s = _proj(wp, 0.0, 0.0, scale, yaw)
    return (px, py)


def _compute_tail(pose: Pose, coat: dict[str, Any]) -> list[tuple[float, float, float, float, float]]:
    segs = 12
    step = 3.1 * (0.45 if coat["id"] == "calico" else 1.0)
    thickness = coat.get("tailThick", 1.0)
    radii = []
    for i in range(segs + 1):
        f = i / segs
        radii.append(lerp(5.4, 5.92, f) * thickness * (1.0 - 0.29 * smooth((f - 0.70) / 0.30)))

    # World height is affine in local coordinates. Use the lower of the two
    # renderer pivots (Cairo at 18, GL at 14) for the ground clearance test.
    sin_pitch, cos_pitch = math.sin(pose.root_pitch), math.cos(pose.root_pitch)
    sin_roll, cos_roll = math.sin(pose.root_roll), math.cos(pose.root_roll)
    squash = pose.root_squash
    up_x, up_y, up_z = sin_roll, cos_roll * cos_pitch, -cos_roll * sin_pitch
    floor_offset = pose.root_y + min(14.0 * (1.0 - up_y * squash), 18.0 * (1.0 - up_y * squash))
    radius_scale = math.sqrt(up_x ** 2 + (up_y * squash) ** 2 + up_z ** 2)

    x, y, z = pose.pelvis[0], pose.pelvis[1] + 1.5, pose.pelvis[2] - 7.8
    pts = []
    for i in range(segs + 1):
        f = i / segs
        r = radii[i]
        neighbor_radius = max(r, radii[max(0, i - 1)], radii[min(segs, i + 1)])
        clearance = neighbor_radius * max(1.0, radius_scale) + 0.45
        if pose.tail_ground:
            clearance = max(clearance, 4.0)
        height = floor_offset + up_x * x + up_y * squash * y + up_z * z
        # Round the contact over a small band. Keep the correction out of the
        # integration so the free curve doesn't kink or creep up off the floor.
        gap = clearance - height
        lift = max(0.0, gap) + 0.25 * max(0.0, 1.0 - abs(gap)) ** 2
        pts.append((x + up_x * lift, y + up_y * lift / squash, z + up_z * lift, r, f))

        # Integrate the tangent at each segment midpoint: a steady root and
        # progressively more bend and phase lag toward the tip.
        mid = (i + 0.5) / segs
        bend = mid * (0.64 + 0.36 * mid)
        wave = pose.tail_wave * mid * math.sin(pose.tail_phase - 3.6 * mid)
        yaw = math.pi + pose.tail_side + pose.tail_curl_side * bend + wave
        pitch = pose.tail_lift + pose.tail_curl_up * bend + 0.32 * wave
        x += math.sin(yaw) * math.cos(pitch) * step
        z += math.cos(yaw) * math.cos(pitch) * step
        y += math.sin(pitch) * step
    return pts


def _draw_capsule(cr: cairo.Context, x0: float, y0: float, x1: float, y1: float, w: float) -> None:
    cr.set_line_cap(cairo.LINE_CAP_ROUND)
    cr.set_line_width(max(1.0, w))
    cr.new_path()
    cr.move_to(x0, y0)
    cr.line_to(x1, y1)
    cr.stroke()


def _draw_rosette(cr: cairo.Context, x: float, y: float, r: float, rgb: tuple[float, float, float], alpha: float) -> None:
    cr.save()
    cr.set_source_rgba(rgb[0], rgb[1], rgb[2], alpha)
    for ox, oy, rr in ((-0.54, -0.44, 0.34), (0.50, -0.34, 0.31), (-0.28, 0.54, 0.33), (0.46, 0.44, 0.28)):
        cr.new_path()
        cr.arc(x + ox * r, y + oy * r, max(0.6, rr * r), 0.0, TAU)
        cr.fill()
    cr.set_source_rgba(rgb[0], rgb[1], rgb[2], alpha * 0.30)
    cr.new_path()
    cr.arc(x, y, r * 0.32, 0.0, TAU)
    cr.fill()
    cr.restore()


# Reusable ARGB32 offscreen surfaces
_BUFS: dict[str, Any] = {"w": 0, "h": 0}


def _get_bufs(w: int, h: int) -> tuple[cairo.ImageSurface, cairo.ImageSurface, cairo.ImageSurface, cairo.ImageSurface]:
    if _BUFS["w"] != w or _BUFS["h"] != h:
        _BUFS["w"] = w
        _BUFS["h"] = h
        _BUFS["sil"] = cairo.ImageSurface(cairo.FORMAT_ARGB32, w, h)
        _BUFS["cat"] = cairo.ImageSurface(cairo.FORMAT_ARGB32, w, h)
        _BUFS["out"] = cairo.ImageSurface(cairo.FORMAT_ARGB32, w, h)
        _BUFS["body"] = cairo.ImageSurface(cairo.FORMAT_ARGB32, w, h)
    return _BUFS["sil"], _BUFS["cat"], _BUFS["out"], _BUFS["body"]


def _clear_surf(s: cairo.ImageSurface) -> cairo.Context:
    ctx = cairo.Context(s)
    ctx.set_operator(cairo.OPERATOR_SOURCE)
    ctx.set_source_rgba(0, 0, 0, 0)
    ctx.paint()
    ctx.set_operator(cairo.OPERATOR_OVER)
    return ctx


def _draw_silhouette_geometry(
    cr: cairo.Context,
    pose: Pose,
    coat: dict[str, Any],
    P: Callable[[tuple[float, float, float]], tuple[float, float, float, float]],
    head_pt: Callable[[float, float, float], tuple[float, float, float, float]],
    tail_proj: list[Any],
    color: tuple[float, float, float],
) -> None:
    """Draw the complete connected figurine silhouette in one flat color (zero seams!)."""
    cr.set_source_rgb(*color)

    # 1. Continuous smooth tapered spline tail
    for i in range(len(tail_proj) - 1):
        a, ra, _fa = tail_proj[i]
        b, rb, _fb = tail_proj[i + 1]
        _draw_capsule(cr, a[0], a[1], b[0], b[1], (ra + rb) * a[3])

    # 2. Connected smooth torso capsule (pelvis -> chest -> neck)
    p_pel = P((pose.pelvis[0], pose.pelvis[1], pose.pelvis[2]))
    p_ch = P((pose.chest[0], pose.chest[1], pose.chest[2]))
    p_hd = P((pose.head[0], pose.head[1], pose.head[2]))
    _draw_capsule(cr, p_pel[0], p_pel[1], p_ch[0], p_ch[1], 30.0 * p_pel[3])
    _draw_capsule(cr, p_ch[0], p_ch[1], p_hd[0], p_hd[1], 24.5 * p_ch[3])
    # Slightly broader plump seated haunches
    cr.save()
    cr.translate(p_pel[0], p_pel[1])
    cr.scale(17.5 * p_pel[3], 15.6 * p_pel[3])
    cr.new_path()
    cr.arc(0, 0, 1.0, 0.0, TAU)
    cr.fill()
    cr.restore()

    # 3. Four smooth 2-bone IK limbs
    for base, leg, ox, w_px in (
        (pose.pelvis, pose.leg_bl, -9.2, 13.0),
        (pose.pelvis, pose.leg_br, 9.2, 13.0),
        (pose.chest, pose.leg_fl, -7.8, 13.4),
        (pose.chest, pose.leg_fr, 7.8, 14.0),
    ):
        sh = P((base[0] + ox, base[1] - 2.0, base[2]))
        pw = P((leg[0], leg[1], leg[2]))
        knee = (
            lerp(sh[0], pw[0], 0.5) + (leg[4] * 1.8 * pw[3]),
            lerp(sh[1], pw[1], 0.5) - (leg[4] * 2.5 * pw[3]),
        )
        _draw_capsule(cr, sh[0], sh[1], knee[0], knee[1], w_px * sh[3])
        _draw_capsule(cr, knee[0], knee[1], pw[0], pw[1], (w_px + 1.4) * pw[3])
        if leg[3] > 0.25:
            # Plush wide raised snow-leopard paw pad
            cr.save()
            cr.translate(pw[0], pw[1])
            cr.scale(9.4 * pw[3], 8.8 * pw[3])
            cr.new_path()
            cr.arc(0, 0, 1.0, 0.0, TAU)
            cr.fill()
            cr.restore()

    # 4. Sculpted broad snow-leopard head + fluffy lower cheeks
    cr.save()
    cr.translate(p_hd[0], p_hd[1])
    cr.scale((19.5 if coat["id"] == "snowmei" else 18.2) * p_hd[3], 16.6 * p_hd[3])
    cr.new_path()
    cr.arc(0, 0, 1.0, 0.0, TAU)
    cr.fill()
    cr.restore()
    for sx in (-9.6, 9.6):
        ck = head_pt(sx, -3.2, 4.2)
        cr.save()
        cr.translate(ck[0], ck[1])
        cr.scale(8.8 * ck[3], 7.4 * ck[3])
        cr.new_path()
        cr.arc(0, 0, 1.0, 0.0, TAU)
        cr.fill()
        cr.restore()

    # 5. Ears (short wide rounded for Snowmei, pointy for housecats, folded for Scottish Fold)
    style = coat["earStyle"]
    for side in (-1, 1):
        epitch = pose.ear_l_pitch if side < 0 else pose.ear_r_pitch
        esplay = pose.ear_l_splay if side < 0 else pose.ear_r_splay
        if style == "round":
            bp = head_pt(side * 12.8, 10.6 + epitch * 2.0, -0.5)
            tp = head_pt(side * (16.4 + esplay * 2.5), 16.8 + epitch * 2.0, -0.6)
            cr.save()
            cr.translate(lerp(bp[0], tp[0], 0.48), lerp(bp[1], tp[1], 0.48))
            cr.scale(7.2 * bp[3], 6.6 * bp[3])
            cr.new_path()
            cr.arc(0, 0, 1.0, 0.0, TAU)
            cr.fill()
            cr.restore()
        elif style == "fold":
            bp = head_pt(side * 12.0, 11.4, 2.0)
            cr.save()
            cr.translate(bp[0], bp[1])
            cr.rotate(side * 0.5)
            cr.scale(7.5 * bp[3], 5.0 * bp[3])
            cr.new_path()
            cr.arc(0, 0, 1.0, 0.0, TAU)
            cr.fill()
            cr.restore()
        else:
            bp = head_pt(side * 11.0, 11.6 + epitch * 2.0, -1.0)
            tp = head_pt(side * (14.4 + esplay * 3.5), 24.4 + epitch * 3.0, -0.8)
            er = 7.0 * bp[3]
            cr.new_path()
            cr.move_to(bp[0] - er * 0.72, bp[1] + er * 0.38)
            cr.curve_to(bp[0] - er * 0.25, tp[1] - er * 0.15, tp[0], tp[1] - er * 0.18, bp[0] + er * 0.80, bp[1] + er * 0.32)
            cr.close_path()
            cr.fill()


def _draw_markings_and_face(
    cr: cairo.Context,
    pose: Pose,
    coat: dict[str, Any],
    P: Callable[[tuple[float, float, float]], tuple[float, float, float, float]],
    head_pt: Callable[[float, float, float], tuple[float, float, float, float]],
    tail_proj: list[Any],
    mode: str,
) -> None:
    """Layer markings, tail rings/tip, ear details, toe beans & face cleanly over unified body."""
    rim = hex_rgb(coat["rim"])
    ear_in = hex_rgb(coat["earInner"])
    ear_out = hex_rgb(coat["earOuter"])
    tail_tip = hex_rgb(coat["tailTip"])
    pad = hex_rgb(coat["pad"])
    eye_out = hex_rgb(coat["eyeOuter"])
    eye_in = hex_rgb(coat["eyeInner"])
    eye_ring = hex_rgb(coat["eyeRing"])
    nose_rgb = hex_rgb(coat["nose"])
    mouth_rgb = hex_rgb(coat["mouth"])
    tongue_rgb = hex_rgb(coat["tongue"])

    p_pel = P((pose.pelvis[0], pose.pelvis[1], pose.pelvis[2]))
    p_hd = P((pose.head[0], pose.head[1], pose.head[2]))

    # Check toe-bean & paw visibility against body depth in _draw_markings_and_face
    # Wait: also skip paw-pad bulge in silhouette when paw is directly behind torso? Keep silhouette clean!
    #    in draw_cat() so the torso/head cleanly occlude the tail (zero overlap seams!).

    # 2. Flank & back snow-leopard rosettes (or calico patch)
    if coat.get("rosettes"):
        for ox, oy, oz, rr in (
            (-14.5, 2.0, 2.0, 5.4),
            (14.5, 2.0, 2.0, 5.4),
            (0.0, 6.0, -14.0, 5.8),
        ):
            rp = P((pose.pelvis[0] + ox, pose.pelvis[1] + oy, pose.pelvis[2] + oz))
            if rp[2] > p_pel[2] - 6.0:
                _draw_rosette(cr, rp[0], rp[1], rr * rp[3], rim, 0.50)
    if coat["id"] == "calico":
        rp = P((pose.pelvis[0] + 10.0, pose.pelvis[1] + 2.0, pose.pelvis[2]))
        cr.set_source_rgb(*hex_rgb(coat["patchB"]))
        cr.new_path()
        cr.arc(rp[0], rp[1], 10.0 * rp[3], 0, TAU)
        cr.fill()

    # 3. Soft rounded snow-leopard ear rims & pink inner cups (inner cups only when facing forward!)
    head_facing = head_pt(0.0, 0.0, 16.0)[2] - p_hd[2]
    style = coat["earStyle"]
    for side in (-1, 1):
        epitch = pose.ear_l_pitch if side < 0 else pose.ear_r_pitch
        if style == "round":
            bp = head_pt(side * 12.8, 10.6 + epitch * 2.0, -0.5)
            tp = head_pt(side * 16.4, 16.8 + epitch * 2.0, -0.6)
            mx, my = lerp(bp[0], tp[0], 0.48), lerp(bp[1], tp[1], 0.48)
            er = 6.9 * bp[3]
            cr.save()
            cr.translate(mx, my)
            cr.set_source_rgb(*ear_out)
            cr.set_line_width(max(1.2, er * 0.25))
            cr.new_path()
            cr.arc(0, 0, er * 0.84, math.pi * (1.05 if side < 0 else 1.2), math.pi * (1.8 if side < 0 else 1.95))
            cr.stroke()
            if head_facing > -1.0:
                cr.set_source_rgb(*ear_in)
                cr.save()
                cr.translate(0, er * 0.08)
                cr.scale(er * 0.52, er * 0.44)
                cr.new_path()
                cr.arc(0, 0, 1, 0, TAU)
                cr.fill()
                cr.restore()
            cr.restore()
        elif style == "pointy":
            bp = head_pt(side * 11.0, 11.6 + epitch * 2.0, -1.0)
            tp = head_pt(side * 14.4, 24.4 + epitch * 3.0, -0.8)
            er = 6.5 * bp[3]
            ec = hex_rgb(coat["patchA"]) if coat["id"] == "calico" and side < 0 else hex_rgb(coat["patchB"]) if coat["id"] == "calico" else ear_out
            cr.set_source_rgba(ec[0], ec[1], ec[2], 0.65)
            cr.new_path()
            cr.move_to(bp[0] - er * 0.65, bp[1] + er * 0.28)
            cr.line_to(tp[0], tp[1])
            cr.line_to(bp[0] + er * 0.68, bp[1] + er * 0.24)
            cr.close_path()
            cr.fill()
            cr.set_source_rgb(*ear_in)
            cr.new_path()
            cr.move_to(bp[0] - er * 0.34, bp[1] + er * 0.16)
            cr.line_to(lerp(bp[0], tp[0], 0.72), lerp(bp[1], tp[1], 0.72))
            cr.line_to(bp[0] + er * 0.36, bp[1] + er * 0.14)
            cr.close_path()
            cr.fill()

    # 4. Ragdoll mask / Calico patch / Back-of-head rosette
    if coat.get("mask"):
        pm = head_pt(0.0, 1.0, 11.5)
        if pm[2] > p_hd[2] - 2.0:
            mr = hex_rgb(coat["mask"])
            cr.set_source_rgba(mr[0], mr[1], mr[2], 0.85)
            cr.save()
            cr.translate(pm[0], pm[1])
            cr.scale(14.5 * pm[3], 10.2 * pm[3])
            cr.new_path()
            cr.arc(0, 0, 1, 0, TAU)
            cr.fill()
            cr.restore()
    if coat["id"] == "calico":
        pa = head_pt(-8.0, 6.0, 8.0)
        if pa[2] > p_hd[2] - 4.0:
            cr.set_source_rgb(*hex_rgb(coat["patchA"]))
            cr.new_path()
            cr.arc(pa[0], pa[1], 7.8 * pa[3], 0, TAU)
            cr.fill()
    p_back = head_pt(0.0, 1.0, -15.5)
    if coat.get("rosettes") and p_back[2] > p_hd[2]:
        _draw_rosette(cr, p_back[0], p_back[1], 6.0 * p_back[3], rim, 0.50)

    # 5. Front face features — 100% SOLID opaque (zero ghostly fading!),
    #    hard-culled cleanly behind the curved head horizon like a physical 3D toy.
    facing = head_pt(0.0, 0.0, 16.0)[2] - p_hd[2]
    if facing > 0.0:
        fa = 1.0

        if coat.get("speckles"):
            cr.set_source_rgba(0.32, 0.34, 0.39, 0.88)
            for fx, fy in (
                (-4.8, 12.8), (-1.6, 13.4), (1.6, 13.4), (4.8, 12.8),
                (-6.2, 10.6), (-3.1, 11.2), (0.0, 11.5), (3.1, 11.2), (6.2, 10.6),
                (-4.5, 8.8), (-1.5, 9.2), (1.5, 9.2), (4.5, 8.8),
                (-2.8, 7.0), (0.0, 7.2), (2.8, 7.0),
            ):
                sp = head_pt(fx, fy, 14.2 - abs(fx) * 0.25)
                if sp[2] < p_hd[2]:
                    continue
                cr.save()
                cr.translate(sp[0], sp[1])
                cr.rotate(fx * 0.04)
                cr.scale(max(0.5, 0.62 * sp[3]), max(0.8, 1.15 * sp[3]))
                cr.new_path()
                cr.arc(0, 0, 1, 0, TAU)
                cr.fill()
                cr.restore()

        if coat.get("noseBridge"):
            pb = head_pt(0.0, -1.2, 15.8)
            cr.save()
            cr.translate(pb[0], pb[1])
            cr.scale(4.6 * pb[3], 6.6 * pb[3])
            g = cairo.RadialGradient(0, 0, 0.1, 0, 0, 1.0)
            g.add_color_stop_rgba(0.0, 0.35, 0.37, 0.42, 0.30 * fa)
            g.add_color_stop_rgba(1.0, 0.35, 0.37, 0.42, 0.0)
            cr.set_source(g)
            cr.new_path()
            cr.arc(0, 0, 1, 0, TAU)
            cr.fill()
            cr.restore()

        if coat.get("cheekStripes"):
            cs = hex_rgb("#40434a") if coat["id"] == "snowmei" else rim
            cr.set_source_rgba(cs[0], cs[1], cs[2], fa)
            for side in (-1, 1):
                for j in range(3):
                    cp = head_pt(side * (13.0 + j * 0.3), 1.0 - j * 2.7, 9.6 - j * 0.6)
                    if cp[2] > p_hd[2] - 1.0:
                        cr.save()
                        cr.translate(cp[0], cp[1])
                        cr.rotate(side * (0.18 - j * 0.08))
                        cr.scale(1.85 * cp[3], 0.88 * cp[3])
                        cr.new_path()
                        cr.arc(0, 0, 1, 0, TAU)
                        cr.fill()
                        cr.restore()

        # Properly foreshortened Mei Mei eyes (NEVER overlap at 3/4 angles!)
        for side in (-1, 1):
            ep = head_pt(side * 8.2, 1.6, 13.0)
            eye_front = ep[2] - p_hd[2]
            if eye_front < 1.2:
                continue
            vis = smooth((eye_front - 1.2) / 5.5)
            er = 4.6 * coat.get("eyeScale", 1.0) * ep[3]
            xw = lerp(0.55, 1.0, vis)
            if pose.eye_dizzy > 0.25:
                cr.save()
                cr.translate(ep[0], ep[1])
                cr.scale(xw, 1.0)
                cr.rotate(pose.eye_phase * 1.4 * side)
                cr.set_source_rgba(eye_ring[0], eye_ring[1], eye_ring[2], fa)
                cr.set_line_width(max(1.3, er * 0.22))
                cr.new_path()
                for k in range(22):
                    a = (k / 21.0) * math.pi * 3.8
                    rr = (a / (math.pi * 3.8)) * er * 0.84
                    cr.move_to(math.cos(a) * rr, math.sin(a) * rr) if k == 0 else cr.line_to(math.cos(a) * rr, math.sin(a) * rr)
                cr.stroke()
                cr.restore()
            elif pose.eye_happy > 0.4:
                cr.save()
                cr.translate(ep[0], ep[1] + er * 0.18)
                cr.scale(xw, 1.0)
                cr.set_source_rgba(eye_ring[0], eye_ring[1], eye_ring[2], fa)
                cr.set_line_width(max(1.7, er * 0.26))
                cr.set_line_cap(cairo.LINE_CAP_ROUND)
                cr.new_path()
                cr.arc(0, 0, er * 0.66, math.pi * 1.15, math.pi * 1.85)
                cr.stroke()
                cr.restore()
            elif pose.eye_open < 0.2:
                cr.save()
                cr.translate(ep[0], ep[1] - er * 0.08)
                cr.scale(xw, 1.0)
                cr.set_source_rgba(eye_ring[0], eye_ring[1], eye_ring[2], fa)
                cr.set_line_width(max(1.5, er * 0.22))
                cr.set_line_cap(cairo.LINE_CAP_ROUND)
                cr.new_path()
                cr.arc(0, 0, er * 0.62, math.pi * 0.18, math.pi * 0.82)
                cr.stroke()
                cr.restore()
            else:
                hs = clamp(pose.eye_open, 0.2, 1.0)
                lx = clamp(pose.eye_look_x, -1.0, 1.0) * er * 0.16
                ly = clamp(pose.eye_look_y, -1.0, 1.0) * er * 0.15
                cr.save()
                cr.translate(ep[0], ep[1])
                cr.scale(xw, hs)
                cr.set_source_rgba(eye_ring[0], eye_ring[1], eye_ring[2], fa)
                cr.new_path()
                cr.arc(0, 0, er * 1.02, 0, TAU)
                cr.fill()
                g = cairo.RadialGradient(lx - er * 0.2, ly - er * 0.24, er * 0.08, 0, 0, er)
                g.add_color_stop_rgba(0.0, eye_in[0], eye_in[1], eye_in[2], fa)
                g.add_color_stop_rgba(0.55, eye_out[0], eye_out[1], eye_out[2], fa)
                g.add_color_stop_rgba(1.0, eye_ring[0], eye_ring[1], eye_ring[2], fa)
                cr.set_source(g)
                cr.new_path()
                cr.arc(0, 0, er * 0.89, 0, TAU)
                cr.fill()
                if coat.get("pupil"):
                    pu = hex_rgb(coat["pupil"])
                    cr.save()
                    cr.translate(lx, ly)
                    cr.scale(er * 0.55, er * 0.62)
                    cr.set_source_rgba(pu[0], pu[1], pu[2], fa)
                    cr.new_path()
                    cr.arc(0, 0, 1, 0, TAU)
                    cr.fill()
                    cr.restore()
                # Single crisp white catchlight
                cr.save()
                cr.translate(lx - er * 0.27, ly - er * 0.27)
                cr.rotate(-0.35)
                cr.scale(er * 0.29, er * 0.26)
                cr.set_source_rgba(1, 1, 1, fa)
                cr.new_path()
                cr.arc(0, 0, 1, 0, TAU)
                cr.fill()
                cr.restore()
                cr.restore()

        # Wide feline nose + deadpan Snowmei mouth
        np_ = head_pt(0.0, -4.6, 16.5)
        nr = 3.1 * np_[3]
        cr.set_source_rgba(nose_rgb[0], nose_rgb[1], nose_rgb[2], fa)
        cr.new_path()
        cr.move_to(np_[0] - nr * 1.05, np_[1] - nr * 0.36)
        cr.curve_to(np_[0], np_[1] - nr * 0.88, np_[0] + nr * 0.55, np_[1] - nr * 0.62, np_[0] + nr * 1.05, np_[1] - nr * 0.36)
        cr.curve_to(np_[0] + nr * 0.65, np_[1] + nr * 0.50, np_[0] + nr * 0.25, np_[1] + nr * 0.68, np_[0], np_[1] + nr * 0.72)
        cr.curve_to(np_[0] - nr * 0.25, np_[1] + nr * 0.68, np_[0] - nr * 0.65, np_[1] + nr * 0.50, np_[0] - nr * 1.05, np_[1] - nr * 0.36)
        cr.fill()

        mp = head_pt(0.0, -7.2, 16.0)
        if pose.mouth_open > 0.12:
            cr.save()
            cr.translate(mp[0], mp[1] + 0.8 * mp[3])
            cr.scale(2.8 * mp[3], (1.5 + pose.mouth_open * 2.7) * mp[3])
            cr.set_source_rgba(tongue_rgb[0], tongue_rgb[1], tongue_rgb[2], fa)
            cr.new_path()
            cr.arc(0, 0, 1, 0, TAU)
            cr.fill_preserve()
            cr.set_source_rgba(mouth_rgb[0], mouth_rgb[1], mouth_rgb[2], fa)
            cr.set_line_width(0.35)
            cr.stroke()
            cr.restore()
        else:
            cr.save()
            cr.set_source_rgba(mouth_rgb[0], mouth_rgb[1], mouth_rgb[2], fa)
            cr.set_line_width(max(1.1, 1.15 * mp[3]))
            cr.set_line_cap(cairo.LINE_CAP_ROUND)
            cr.new_path()
            cr.move_to(np_[0], np_[1] + nr * 0.65)
            cr.line_to(mp[0], mp[1] - 0.1 * mp[3])
            cr.move_to(mp[0] - 3.2 * mp[3], mp[1] + 0.7 * mp[3])
            cr.curve_to(mp[0] - 1.9 * mp[3], mp[1] + 1.9 * mp[3], mp[0] - 0.8 * mp[3], mp[1] + 1.3 * mp[3], mp[0], mp[1] - 0.1 * mp[3])
            cr.curve_to(mp[0] + 0.8 * mp[3], mp[1] + 1.3 * mp[3], mp[0] + 1.9 * mp[3], mp[1] + 1.9 * mp[3], mp[0] + 3.2 * mp[3], mp[1] + 0.7 * mp[3])
            cr.stroke()
            cr.restore()

    # 6. Soft chin & raised-paw contact shading + signature chunky glossy black toe beans!
    p_chin = head_pt(0.0, -14.5, 10.5)
    if head_pt(0.0, 0.0, 16.0)[2] - p_hd[2] > 1.8:
        cr.save()
        cr.translate(p_chin[0], p_chin[1])
        cr.scale(10.5 * p_chin[3], 3.2 * p_chin[3])
        g = cairo.RadialGradient(0, 0, 0.1, 0, 0, 1.0)
        g.add_color_stop_rgba(0.0, 0.18, 0.20, 0.24, 0.16)
        g.add_color_stop_rgba(1.0, 0.18, 0.20, 0.24, 0.0)
        cr.set_source(g)
        cr.new_path()
        cr.arc(0, 0, 1, 0, TAU)
        cr.fill()
        cr.restore()

    # Hard geometric depth check for toe beans — 100% SOLID opaque (zero fading!),
    # visible whenever facing forward or in front of the chest plane.
    chest_facing = head_pt(0.0, 0.0, 14.0)[2] - p_hd[2]
    p_ch = P((pose.chest[0], pose.chest[1], pose.chest[2]))
    for leg in (pose.leg_fl, pose.leg_fr):
        if leg[3] > 0.15:
            pw = P((leg[0], leg[1], leg[2]))
            if chest_facing <= 2.0 and pw[2] < p_ch[2] + 1.0:
                continue
            pr = 8.4 * pw[3]
            a = 1.0
            # Subtle rim around plush raised paw for instant depth separation
            cr.save()
            cr.translate(pw[0], pw[1])
            cr.scale(9.2 * pw[3], 8.6 * pw[3])
            cr.set_source_rgba(0.28, 0.30, 0.35, 0.14 * a)
            cr.set_line_width(0.14)
            cr.new_path()
            cr.arc(0, 0, 1, 0, TAU)
            cr.stroke()
            cr.restore()
            for bx, by, rx, ry, rot in (
                (-0.48, -0.22, 0.19, 0.26, -0.35),
                (-0.17, -0.44, 0.19, 0.27, -0.10),
                (0.17, -0.44, 0.19, 0.27, 0.10),
                (0.48, -0.22, 0.19, 0.26, 0.35),
            ):
                cr.save()
                cr.translate(pw[0] + bx * pr, pw[1] + by * pr)
                cr.rotate(rot)
                cr.set_source_rgba(pad[0], pad[1], pad[2], a)
                cr.scale(rx * pr, ry * pr)
                cr.new_path()
                cr.arc(0, 0, 1, 0, TAU)
                cr.fill()
                if mode != "flat":
                    cr.set_source_rgba(1, 1, 1, 0.30 * a)
                    cr.new_path()
                    cr.arc(-0.26, -0.30, 0.26, 0, TAU)
                    cr.fill()
                cr.restore()
            cr.save()
            cr.translate(pw[0], pw[1] + pr * 0.24)
            cr.set_source_rgba(pad[0], pad[1], pad[2], a)
            cr.scale(pr * 0.44, pr * 0.34)
            cr.new_path()
            cr.arc(0, 0, 1, 0, TAU)
            cr.fill()
            if mode != "flat":
                cr.set_source_rgba(1, 1, 1, 0.24 * a)
                cr.new_path()
                cr.arc(-0.28, -0.34, 0.24, 0, TAU)
                cr.fill()
            cr.restore()


def _draw_bones(cr: cairo.Context, pose: Pose, tail_proj: list[Any], P: Callable[[tuple[float, float, float]], tuple[float, float, float, float]]) -> None:
    p_pel = P((pose.pelvis[0], pose.pelvis[1], pose.pelvis[2]))
    p_ch = P((pose.chest[0], pose.chest[1], pose.chest[2]))
    p_hd = P((pose.head[0], pose.head[1], pose.head[2]))
    s = p_hd[3]

    def bone(a: Any, b: Any, col: tuple[float, float, float]) -> None:
        cr.set_source_rgb(*col)
        cr.set_line_width(max(1.4, 1.8 * s))
        cr.move_to(a[0], a[1])
        cr.line_to(b[0], b[1])
        cr.stroke()

    def joint(p: Any, col: tuple[float, float, float], r: float) -> None:
        cr.set_source_rgb(*col)
        cr.new_path()
        cr.arc(p[0], p[1], max(2.3, r * s), 0, TAU)
        cr.fill_preserve()
        cr.set_source_rgb(1, 1, 1)
        cr.set_line_width(max(0.9, 0.85 * s))
        cr.stroke()

    cr.save()
    cr.set_line_cap(cairo.LINE_CAP_ROUND)
    bone(p_pel, p_ch, (0.88, 0.33, 0.24))
    bone(p_ch, p_hd, (0.88, 0.33, 0.24))
    for i in range(len(tail_proj) - 1):
        bone(tail_proj[i][0], tail_proj[i + 1][0], (0.30, 0.48, 0.91))
    for base, leg, ox, col in (
        (pose.chest, pose.leg_fl, -7.8, (0.17, 0.62, 0.42)),
        (pose.chest, pose.leg_fr, 7.8, (0.17, 0.62, 0.42)),
        (pose.pelvis, pose.leg_bl, -9.2, (0.72, 0.46, 0.11)),
        (pose.pelvis, pose.leg_br, 9.2, (0.72, 0.46, 0.11)),
    ):
        sh = P((base[0] + ox, base[1] - 2.0, base[2]))
        pw = P((leg[0], leg[1], leg[2]))
        bone(sh, pw, col)
        joint(sh, col, 2.3)
        joint(pw, (0.09, 0.09, 0.11) if leg[3] > 0.35 else col, 2.6)
    joint(p_pel, (0.88, 0.33, 0.24), 3.0)
    joint(p_ch, (0.88, 0.33, 0.24), 3.0)
    joint(p_hd, (0.88, 0.33, 0.24), 3.3)
    cr.restore()


def _draw_fx(
    cr: cairo.Context,
    pose: Pose,
    coat: dict[str, Any],
    cx: float,
    cy: float,
    scale: float,
    P: Callable[[tuple[float, float, float]], tuple[float, float, float, float]],
) -> None:
    if pose.fx_zzz > 0.1:
        cr.save()
        cr.select_font_face("Sans", cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
        cr.set_font_size(max(10.0, 13.5 * scale))
        for i in range(3):
            u = (pose.fx_phase + i * 0.33) % 1.0
            a = math.sin(u * math.pi) * 0.88
            cr.set_source_rgba(0.30, 0.32, 0.38, a)
            cr.move_to(cx + (18.0 + u * 20.0) * scale, cy - (42.0 + u * 34.0) * scale)
            cr.show_text("Z" if i == 1 else "z")
        cr.restore()

    if pose.fx_hearts > 0.1:
        cr.save()
        for i in range(3):
            u = (pose.fx_phase + i * 0.28) % 1.0
            hx = cx + math.sin(u * TAU + i) * 24.0 * scale
            hy = cy - (56.0 + u * 36.0) * scale
            hs = (5.2 + (i % 2) * 2.0) * scale
            a = math.sin(u * math.pi) * 0.92
            cr.set_source_rgba(0.92, 0.42, 0.48, a) if i == 1 else cr.set_source_rgba(0.95, 0.58, 0.63, a)
            cr.new_path()
            cr.move_to(hx, hy + hs * 0.45)
            cr.curve_to(hx - hs, hy - hs * 0.4, hx - hs * 0.4, hy - hs, hx, hy - hs * 0.35)
            cr.curve_to(hx + hs * 0.4, hy - hs, hx + hs, hy - hs * 0.4, hx, hy + hs * 0.45)
            cr.fill()
        cr.restore()

    if pose.fx_stars > 0.1:
        cr.save()
        for i in range(3):
            ang = pose.fx_phase * 5.0 + i * (TAU / 3.0)
            sx = cx + math.cos(ang) * 26.0 * scale
            sy = cy - (66.0 + math.sin(ang) * 7.0) * scale
            sr = 4.2 * scale
            cr.set_source_rgba(0.91, 0.71, 0.23, pose.fx_stars)
            cr.new_path()
            for k in range(8):
                rr = sr if k % 2 == 0 else sr * 0.38
                aa = (k / 8.0) * TAU
                px, py = sx + math.cos(aa) * rr, sy + math.sin(aa) * rr
                cr.move_to(px, py) if k == 0 else cr.line_to(px, py)
            cr.close_path()
            cr.fill()
        cr.restore()

    for side, imp, leg in ((-1, pose.fx_impact_l, pose.leg_fl), (1, pose.fx_impact_r, pose.leg_fr)):
        if imp > 0.08:
            pw = P((leg[0], leg[1], leg[2]))
            cr.save()
            cr.set_source_rgba(0.91, 0.71, 0.23, imp * 0.92)
            cr.set_line_width(max(1.5, 2.1 * scale))
            cr.set_line_cap(cairo.LINE_CAP_ROUND)
            for k in range(5):
                ang = (k - 2) * 0.48 + (0.45 if side > 0 else math.pi - 0.45)
                r0 = 11.0 * scale
                r1 = (16.0 + (1.0 - imp) * 8.0) * scale
                cr.new_path()
                cr.move_to(pw[0] + math.cos(ang) * r0, pw[1] + math.sin(ang) * r0)
                cr.line_to(pw[0] + math.cos(ang) * r1, pw[1] + math.sin(ang) * r1)
                cr.stroke()
            cr.restore()

    if pose.fx_meow > 0.1:
        ac = hex_rgb(coat.get("accent", "#7ea2bf"))
        cr.save()
        cr.set_source_rgba(ac[0], ac[1], ac[2], pose.fx_meow * 0.85)
        cr.set_line_width(max(1.5, 2.0 * scale))
        cr.set_line_cap(cairo.LINE_CAP_ROUND)
        r = (14.0 + pose.fx_phase * 22.0) * scale
        cr.new_path()
        cr.arc(cx + 20.0 * scale, cy - 64.0 * scale, r, -0.7, 0.7)
        cr.stroke()
        cr.restore()

    if pose.spinner_alpha > 0.05:
        c0 = hex_rgb(coat["spin"][0])
        c1 = hex_rgb(coat["spin"][1])
        r = 46.0 * scale
        cr.save()
        cr.translate(cx, cy - 40.0 * scale)
        cr.set_line_width(max(2.0, 3.2 * scale))
        cr.set_source_rgba(c1[0], c1[1], c1[2], 0.25 * pose.spinner_alpha)
        cr.new_path()
        cr.arc(0, 0, r, 0, TAU)
        cr.stroke()
        cr.set_source_rgba(c0[0], c0[1], c0[2], pose.spinner_alpha)
        cr.set_line_cap(cairo.LINE_CAP_ROUND)
        cr.new_path()
        cr.arc(0, 0, r, pose.spinner_phase, pose.spinner_phase + math.pi * 0.72)
        cr.stroke()
        cr.restore()


def draw_cat(
    cr: cairo.Context,
    cx: float,
    cy: float,
    scale: float,
    yaw: float,
    pose: Pose,
    coat_id: str = "snowmei",
    mode: str = "lit",
    sticker: bool = True,
    shadow: bool = True,
    show_bones: bool = False,
    disc: bool = False,
) -> None:
    coat = COAT_BY_ID.get(coat_id, COATS[0])
    fur = hex_rgb(coat["fur"])
    fur_shade = hex_rgb(coat["furShade"])
    fur_hi = hex_rgb(coat["furHighlight"])

    # 1. Soft studio shadow / pedestal disc
    if shadow:
        sc = pose.shadow_scale or 1.0
        sa = (pose.shadow_alpha if pose.shadow_alpha is not None else 1.0) * (0.94 if disc else 0.22)
        cr.save()
        cr.translate(cx, cy + 4.0 * scale)
        if disc:
            cr.scale(52.0 * scale * sc, 20.0 * scale * sc)
            cr.set_source_rgba(0.79, 0.80, 0.82, sa)
            cr.new_path()
            cr.arc(0, 0, 1, 0, TAU)
            cr.fill()
        else:
            cr.scale(36.0 * scale * sc, 13.0 * scale * sc)
            g = cairo.RadialGradient(0, 0, 0.08, 0, 0, 1.0)
            g.add_color_stop_rgba(0.0, 0.05, 0.06, 0.08, sa)
            g.add_color_stop_rgba(1.0, 0.05, 0.06, 0.08, 0.0)
            cr.set_source(g)
            cr.new_path()
            cr.arc(0, 0, 1, 0, TAU)
            cr.fill()
        cr.restore()

    # 2. Unified silhouette offscreen pass (eliminates ALL stacked-circle seams!)
    pad = int(math.ceil(98.0 * scale))
    bw = max(64, pad * 2)
    bh = max(64, int(math.ceil(pad * 2.15)))
    ocx, ocy = bw * 0.5, bh * 0.72
    sil_s, cat_s, out_s, body_s = _get_bufs(bw, bh)

    def OP(pt: tuple[float, float, float]) -> tuple[float, float, float, float]:
        return _proj(_apply_root(pt, pose), ocx, ocy, scale, yaw)

    def Ohead(lx: float, ly: float, lz: float) -> tuple[float, float, float, float]:
        rp = _rot_pt(lx, ly, lz, pose.head_yaw, pose.head_pitch, pose.head_roll)
        return OP((pose.head[0] + rp[0], pose.head[1] + rp[1], pose.head[2] + rp[2]))

    tail_pts = _compute_tail(pose, coat)
    tail_proj = [(OP((x, y, z)), r, f) for (x, y, z, r, f) in tail_pts]

    def _draw_tail_pass(ctx: cairo.Context) -> None:
        for i in range(len(tail_proj) - 1):
            a, ra, fa = tail_proj[i]
            b, rb, _fb = tail_proj[i + 1]
            if fa >= 0.80:
                ctx.set_source_rgb(*hex_rgb(coat["tailTip"]))
            elif coat.get("tailRings") and 0.64 <= fa < 0.72:
                ctx.set_source_rgb(*hex_rgb("#595c64"))
            elif coat["id"] == "calico" and 0.45 < fa < 0.78:
                ctx.set_source_rgb(*hex_rgb(coat["patchA"]))
            else:
                ctx.set_source_rgb(*fur)
            _draw_capsule(ctx, a[0], a[1], b[0], b[1], (ra + rb) * a[3])
            if coat.get("rosettes") and 0.14 < fa < 0.58 and i % 3 == 0:
                ctx.set_source_rgba(0.18, 0.19, 0.22, 0.58)
                ctx.new_path()
                ctx.arc(a[0], a[1], max(1.2, ra * 0.34 * a[3]), 0.0, TAU)
                ctx.fill()

    def _draw_body_no_tail(ctx: cairo.Context) -> None:
        _draw_silhouette_geometry(ctx, pose, coat, OP, Ohead, [], fur)

    sctx = _clear_surf(sil_s)
    _draw_silhouette_geometry(sctx, pose, coat, OP, Ohead, tail_proj, fur)

    # Copy unified silhouette into cat surface & apply ONE silky studio directional light!
    tail_avg_z = sum(tp[0][2] for tp in tail_proj[len(tail_proj) // 2:]) / max(1, len(tail_proj) - len(tail_proj) // 2)
    pel_z = OP((pose.pelvis[0], pose.pelvis[1], pose.pelvis[2]))[2]
    tail_in_front = tail_avg_z > pel_z + 3.0

    cctx = _clear_surf(cat_s)
    if not tail_in_front:
        _draw_tail_pass(cctx)
        if mode != "flat":
            cctx.set_operator(cairo.OPERATOR_ATOP)
            tg = cairo.LinearGradient(ocx - 42 * scale, ocy - 78 * scale, ocx + 38 * scale, ocy + 8 * scale)
            tg.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.18)
            tg.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.18)
            cctx.set_source(tg)
            cctx.paint()
            cctx.set_operator(cairo.OPERATOR_OVER)

    # Render seamless body silhouette on top of tail (or under tail if facing away)
    bctx = _clear_surf(body_s)
    _draw_body_no_tail(bctx)
    if mode != "flat":
        bctx.set_operator(cairo.OPERATOR_ATOP)
        g = cairo.LinearGradient(ocx - 42 * scale, ocy - 78 * scale, ocx + 38 * scale, ocy + 8 * scale)
        g.add_color_stop_rgba(0.0, fur_hi[0], fur_hi[1], fur_hi[2], 0.55)
        g.add_color_stop_rgba(0.50, fur[0], fur[1], fur[2], 0.0)
        g.add_color_stop_rgba(1.0, fur_shade[0], fur_shade[1], fur_shade[2], 0.72)
        bctx.set_source(g)
        bctx.paint()
        rg = cairo.RadialGradient(ocx - 16 * scale, ocy - 54 * scale, 4 * scale, ocx, ocy - 30 * scale, 64 * scale)
        rg.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.25)
        rg.add_color_stop_rgba(1.0, fur_shade[0], fur_shade[1], fur_shade[2], 0.14)
        bctx.set_source(rg)
        bctx.paint()
    bctx.set_operator(cairo.OPERATOR_ATOP)
    _draw_markings_and_face(bctx, pose, coat, OP, Ohead, tail_proj, mode)
    bctx.set_operator(cairo.OPERATOR_OVER)

    cctx.set_source_surface(body_s, 0, 0)
    cctx.paint()

    if tail_in_front:
        _draw_tail_pass(cctx)

    # 3. Crisp die-cut sticker outline + soft drop shadow so Snowmei pops on any wallpaper
    if sticker:
        thick = max(2.2, min(5.5, 3.4 * scale))
        octx = _clear_surf(out_s)
        for i in range(12):
            a = (i / 12.0) * TAU
            octx.set_source_surface(sil_s, math.cos(a) * thick, math.sin(a) * thick)
            octx.paint()
        octx.set_operator(cairo.OPERATOR_IN)
        st = hex_rgb(coat.get("sticker", "#fcfcfa"))
        octx.set_source_rgba(st[0], st[1], st[2], 1.0)
        octx.paint()
        octx.set_operator(cairo.OPERATOR_OVER)

        cr.save()
        for ox, oy, a in ((0.0, 2.0, 0.16), (1.0, 1.2, 0.08), (-1.0, 1.2, 0.08)):
            cr.set_source_surface(out_s, cx - ocx + ox, cy - ocy + oy)
            cr.paint_with_alpha(a)
        cr.set_source_surface(out_s, cx - ocx, cy - ocy)
        cr.paint()
        cr.set_source_surface(cat_s, cx - ocx, cy - ocy)
        cr.paint()
        cr.restore()
    else:
        cr.set_source_surface(cat_s, cx - ocx, cy - ocy)
        cr.paint()

    def WP(pt: tuple[float, float, float]) -> tuple[float, float, float, float]:
        return _proj(_apply_root(pt, pose), cx, cy, scale, yaw)

    if show_bones:
        _draw_bones(cr, pose, [(WP((x, y, z)), r, f) for (x, y, z, r, f) in tail_pts], WP)

    _draw_fx(cr, pose, coat, cx, cy, scale, WP)


def draw_click_marker(
    cr: cairo.Context,
    x: float,
    y: float,
    kind: str,
    color_hex: str,
    age: float,
    max_age: float,
    size_mult: float = 1.0,
) -> None:
    if kind == "none" or age >= max_age:
        return
    u = clamp(age / max_age, 0.0, 1.0)
    a = (1.0 - u) * 0.88
    r, g, b = hex_rgb(color_hex)
    cr.save()
    cr.translate(x, y)
    if kind == "dot":
        rad = (6.0 + u * 10.0) * size_mult
        cr.set_source_rgba(r, g, b, a)
        cr.new_path()
        cr.arc(0, 0, rad, 0, TAU)
        cr.fill()
    elif kind == "ring":
        rad = (8.0 + u * 18.0) * size_mult
        cr.set_source_rgba(r, g, b, a)
        cr.set_line_width(max(1.5, 2.5 * (1.0 - u * 0.4)))
        cr.new_path()
        cr.arc(0, 0, rad, 0, TAU)
        cr.stroke()
    else:
        rad = (7.5 + u * 7.0) * size_mult
        cr.set_source_rgba(r, g, b, a)
        cr.save()
        cr.translate(0, 2.8 * size_mult)
        cr.scale(rad * 0.65, rad * 0.50)
        cr.new_path()
        cr.arc(0, 0, 1, 0, TAU)
        cr.fill()
        cr.restore()
        for tx, ty in ((-0.65, -0.35), (-0.22, -0.68), (0.22, -0.68), (0.65, -0.35)):
            cr.save()
            cr.translate(tx * rad, ty * rad)
            cr.rotate(tx * 0.35)
            cr.scale(rad * 0.24, rad * 0.32)
            cr.new_path()
            cr.arc(0, 0, 1, 0, TAU)
            cr.fill()
            cr.restore()
    cr.restore()
