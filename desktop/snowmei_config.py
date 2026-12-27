#!/usr/bin/env python3
"""Persistent configuration for the Snowmei desktop cursor app."""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Any

CONFIG_DIR = Path(os.environ.get("XDG_CONFIG_HOME", Path.home() / ".config")) / "snowmei-cursor"
CONFIG_PATH = CONFIG_DIR / "config.json"
CACHE_DIR = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "snowmei-cursor"
CTL_SOCKET = Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp")) / "snowmei-cursor.ctl"

DEFAULTS: dict[str, Any] = {
    "coat": "snowmei",
    "size": 104,
    "anchor": "paw",         # "paw" (paw tip right at cursor) | "beside"
    "follow_mode": "instant",# "instant" | "snappy" | "relaxed"
    "offset_x": 42,
    "offset_y": 32,
    "fps": 90,
    "mode": "lit",           # "lit" | "flat"
    "sticker": True,
    "show_bones": False,
    "click_marker": "paw",   # "paw" | "dot" | "ring" | "none"
    "marker_color": "#e9b53a",
    "marker_size": 1.0,
    "sound_enabled": True,
    "sound_volume": 0.65,
    "paused": False,
    "idle_sleep_sec": 18.0,
    "global_input": True,
    "moves": {
        "walk_run": True,
        "click_swat": True,
        "drag_hold": True,
        "scroll_roll": True,
        "shake_tumble": True,
        "idle_sleep": True,
        "idle_flourish": True,
    },
}


def _deep_merge(base: dict[str, Any], patch: dict[str, Any]) -> dict[str, Any]:
    out = dict(base)
    for k, v in patch.items():
        if isinstance(v, dict) and isinstance(out.get(k), dict):
            out[k] = _deep_merge(out[k], v)
        else:
            out[k] = v
    return out


def load_config() -> dict[str, Any]:
    if not CONFIG_PATH.exists():
        return json.loads(json.dumps(DEFAULTS))
    try:
        raw = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))
        if isinstance(raw, dict):
            return _deep_merge(DEFAULTS, raw)
    except (OSError, json.JSONDecodeError, ValueError):
        pass
    return json.loads(json.dumps(DEFAULTS))


def save_config(cfg: dict[str, Any]) -> None:
    CONFIG_DIR.mkdir(parents=True, exist_ok=True)
    tmp = CONFIG_PATH.with_suffix(".json.tmp")
    tmp.write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")
    tmp.replace(CONFIG_PATH)


def config_mtime() -> float:
    try:
        return CONFIG_PATH.stat().st_mtime
    except OSError:
        return 0.0
