#!/usr/bin/env python3
"""Render a 4x4 contact sheet of all 16 real animated desktop rig clips for visual QA."""

from __future__ import annotations

import sys
from pathlib import Path

import cairo

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "desktop"))
import snowmei_rig as rig


def main() -> None:
    cols, rows = 4, 4
    cw, ch = 260, 230
    w, h = cols * cw, rows * ch
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, w, h)
    cr = cairo.Context(surf)

    # Light collectible studio background
    cr.set_source_rgb(0.918, 0.918, 0.918)
    cr.paint()

    for idx, clip_id in enumerate(rig.CLIP_ORDER):
        col = idx % cols
        row = idx // cols
        x0, y0 = col * cw, row * ch
        clip = rig.CLIPS[clip_id]

        # Rounded card
        cr.set_source_rgb(0.965, 0.965, 0.953)
        cr.rectangle(x0 + 8, y0 + 8, cw - 16, ch - 16)
        cr.fill()

        sample_t = clip["duration"] * (0.45 if clip_id in ("pawLeft", "pawRight", "pawBoth", "meow", "spinFall", "purr360", "stretch", "wakeUp", "lieDown") else 0.30)
        pose = clip["pose"](sample_t)
        yaw = -0.85 if clip_id in ("walk", "run", "stretch", "roll") else -0.16
        cx, cy, sc = x0 + cw * 0.5, y0 + ch * 0.72, 1.55
        rig.draw_cat(
            cr,
            cx=cx,
            cy=cy,
            scale=sc,
            yaw=yaw,
            pose=pose,
            coat_id="snowmei",
            mode="lit",
            sticker=True,
            shadow=True,
            show_bones=(clip_id == "loading"),
            disc=True,
        )
        # Draw amber crosshair at the exact computed paw-to-cursor anchor point!
        if clip_id in ("idle", "sit", "pawLeft", "pawRight", "pawBoth"):
            pdx, pdy = rig.paw_screen_offset(pose, sc, yaw)
            ax, ay = cx + pdx, cy + pdy
            cr.set_source_rgba(0.91, 0.71, 0.23, 0.95)
            cr.set_line_width(2.0)
            cr.arc(ax, ay, 5.5, 0, 6.283)
            cr.stroke()
            cr.move_to(ax - 9, ay)
            cr.line_to(ax + 9, ay)
            cr.move_to(ax, ay - 9)
            cr.line_to(ax, ay + 9)
            cr.stroke()

        cr.set_source_rgb(0.10, 0.10, 0.12)
        cr.select_font_face("Sans", cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
        cr.set_font_size(14)
        cr.move_to(x0 + 20, y0 + 30)
        cr.show_text(f"{clip['label']} ({clip_id})")

    out = ROOT / "verification" / "desktop_rig_sheet.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    surf.write_to_png(str(out))
    print(f"Wrote {out} ({w}x{h})")


if __name__ == "__main__":
    main()
