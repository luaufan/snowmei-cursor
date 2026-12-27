#!/usr/bin/env python3
"""Build sticker-outlined Snowmei cutouts and a native Linux XCursor theme via xcursorgen."""

from __future__ import annotations

import math
import os
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
THEME_DIR = ROOT / "desktop" / "xcursor" / "Snowmei"
CURSORS_DIR = THEME_DIR / "cursors"
WORK = ROOT / "desktop" / "xcursor" / "_work"


def trim_and_sticker(src: Path, out: Path, sticker_px: int = 12, pad: int = 20) -> Image.Image:
    im = Image.open(src).convert("RGBA")
    arr = np.array(im)
    ys, xs = np.where(arr[:, :, 3] > 18)
    if len(xs) == 0:
        raise RuntimeError(f"Empty alpha channel in {src}")
    x0, x1 = int(xs.min()), int(xs.max()) + 1
    y0, y1 = int(ys.min()), int(ys.max()) + 1
    crop = im.crop((x0, y0, x1, y1))

    # Expand canvas to make room for sticker border + soft drop shadow
    w, h = crop.size
    canvas = Image.new("RGBA", (w + pad * 2, h + pad * 2), (0, 0, 0, 0))
    alpha = crop.split()[3]

    # Dilate alpha for crisp die-cut warm-white sticker rim
    dil = alpha.filter(ImageFilter.MaxFilter(sticker_px * 2 + 1))
    sticker_layer = Image.new("RGBA", (w + pad * 2, h + pad * 2), (0, 0, 0, 0))
    white = Image.new("RGBA", (w, h), (250, 250, 247, 255))
    sticker_layer.paste(white, (pad, pad), dil)

    # Subtle contact drop shadow underneath the sticker
    shadow_alpha = dil.filter(ImageFilter.GaussianBlur(5))
    shadow_layer = Image.new("RGBA", (w + pad * 2, h + pad * 2), (0, 0, 0, 0))
    dark = Image.new("RGBA", (w, h), (18, 20, 26, 68))
    shadow_layer.paste(dark, (pad, pad + 3), shadow_alpha)

    canvas = Image.alpha_composite(canvas, shadow_layer)
    canvas = Image.alpha_composite(canvas, sticker_layer)
    canvas.alpha_composite(crop, (pad, pad))
    canvas.save(out)
    return canvas


def draw_pointer_tip(base: Image.Image, size: int, hotspot_dot: bool = True, click_ring: bool = False) -> Image.Image:
    """Place Snowmei cleanly beside a crisp dark-outlined pointer tip at (2, 2) so clicks stay exact."""
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    cat_max = int(size * 0.80)
    cat = base.copy()
    cat.thumbnail((cat_max, cat_max), Image.Resampling.LANCZOS)
    cw, ch = cat.size
    canvas.alpha_composite(cat, (size - cw, size - ch))

    if hotspot_dot:
        d = ImageDraw.Draw(canvas)
        s = size / 48.0
        # Classic tiny high-contrast cursor arrowhead anchored right at (1, 1)
        pts = [
            (1.5 * s, 1.5 * s),
            (1.5 * s, 18.0 * s),
            (6.0 * s, 13.8 * s),
            (10.0 * s, 21.0 * s),
            (12.6 * s, 19.6 * s),
            (8.8 * s, 12.6 * s),
            (14.5 * s, 12.2 * s),
        ]
        # White outer stroke for dark wallpapers
        d.polygon(pts, fill=(250, 250, 247, 255))
        d.line(pts + [pts[0]], fill=(250, 250, 247, 255), width=max(2, int(round(3.0 * s))))
        # Charcoal inner fill
        d.polygon(pts, fill=(18, 18, 22, 255))
    if click_ring:
        d = ImageDraw.Draw(canvas)
        s = size / 48.0
        d.ellipse((1 * s, 1 * s, 13 * s, 13 * s), outline=(233, 181, 58, 235), width=max(2, int(round(2.0 * s))))
    return canvas


def draw_spinner_frame(base: Image.Image, size: int, angle_deg: float) -> Image.Image:
    canvas = draw_pointer_tip(base, size, hotspot_dot=True)
    d = ImageDraw.Draw(canvas)
    pad = max(2, int(size * 0.06))
    r_box = (size - int(size * 0.42), pad, size - pad, pad + int(size * 0.36))
    w = max(2, int(size * 0.075))
    d.arc(r_box, start=0, end=360, fill=(120, 126, 138, 110), width=w)
    d.arc(r_box, start=angle_deg, end=angle_deg + 130, fill=(233, 181, 58, 255), width=w)
    return canvas


def write_xcursor(name: str, entries: list[tuple[int, int, int, Path, int]]) -> None:
    cfg = WORK / f"{name}.cursor"
    lines = [f"{size} {hx} {hy} {path} {delay}" for size, hx, hy, path, delay in entries]
    cfg.write_text("\n".join(lines) + "\n")
    out = CURSORS_DIR / name
    subprocess.run(["xcursorgen", str(cfg), str(out)], check=True)


def main() -> None:
    if not shutil.which("xcursorgen"):
        print("xcursorgen not found", file=sys.stderr)
        sys.exit(1)

    WORK.mkdir(parents=True, exist_ok=True)
    CURSORS_DIR.mkdir(parents=True, exist_ok=True)

    # 1. Produce crisp sticker-outlined transparent Snowmei sprites in assets/
    sticker_hero = trim_and_sticker(ASSETS / "snowmei_cutout_hero.png", ASSETS / "snowmei_sticker_hero.png")
    sticker_front = trim_and_sticker(ASSETS / "snowmei_cutout_front.png", ASSETS / "snowmei_sticker_front.png")
    trim_and_sticker(ASSETS / "snowmei_cutout_side_r.png", ASSETS / "snowmei_sticker_side_r.png")
    trim_and_sticker(ASSETS / "snowmei_cutout_side_l.png", ASSETS / "snowmei_sticker_side_l.png")

    # Save a crisp pointer preview icon for web/docs
    draw_pointer_tip(sticker_hero, 256, hotspot_dot=True).save(ASSETS / "snowmei_pointer.png")

    sizes = [32, 48, 64]

    # 2. left_ptr (Snowmei hero 3/4 + crisp pointer tip at (2, 2))
    left_entries = []
    for sz in sizes:
        p = WORK / f"left_ptr_{sz}.png"
        draw_pointer_tip(sticker_hero, sz, hotspot_dot=True).save(p)
        left_entries.append((sz, 2, 2, p, 50))
    write_xcursor("left_ptr", left_entries)

    # 3. pointer / hand2 (Snowmei front *paws at you* with amber click ring)
    ptr_entries = []
    for sz in sizes:
        p = WORK / f"pointer_{sz}.png"
        draw_pointer_tip(sticker_front, sz, hotspot_dot=True, click_ring=True).save(p)
        ptr_entries.append((sz, 2, 2, p, 50))
    write_xcursor("pointer", ptr_entries)

    # 4. watch / wait (animated 8-frame spinning amber arc beside Snowmei)
    wait_entries = []
    for sz in sizes:
        for i in range(8):
            ang = i * 45.0
            p = WORK / f"wait_{sz}_{i}.png"
            draw_spinner_frame(sticker_front, sz, ang).save(p)
            wait_entries.append((sz, 2, 2, p, 85))
    write_xcursor("wait", wait_entries)

    # Symlink standard XCursor aliases
    aliases = {
        "left_ptr": ["default", "arrow", "top_left_arrow", "left_ptr_watch"],
        "pointer": ["hand1", "hand2", "pointing_hand", "grab", "grabbing", "openhand", "closedhand", "link"],
        "wait": ["watch", "progress"],
    }
    for target, names in aliases.items():
        for alias in names:
            dst = CURSORS_DIR / alias
            if dst.exists() or dst.is_symlink():
                dst.unlink()
            os.symlink(target, dst)

    # 5. Write index.theme
    (THEME_DIR / "index.theme").write_text(
        "[Icon Theme]\n"
        "Name=Snowmei\n"
        "Comment=Snowmei (snow leopard Mei Mei) collectible figurine cursor theme\n"
        "Inherits=Adwaita\n"
    )

    shutil.rmtree(WORK, ignore_errors=True)
    print(f"Built Snowmei XCursor theme at {THEME_DIR}")
    print("Cursors:", sorted(p.name for p in CURSORS_DIR.iterdir()))


if __name__ == "__main__":
    main()
