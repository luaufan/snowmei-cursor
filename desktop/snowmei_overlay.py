#!/usr/bin/env python3
"""Native Wayland click-through Snowmei desktop companion for fht-compositor.

Uses:
  - GTK4 + Gtk4LayerShell (zwlr_layer_shell_v1, LAYER_OVERLAY, empty input region)
  - Active fht-compositor IPC Unix socket (`fhtc-*-wayland-*.socket`) for sub-ms
    live cursor coordinates (~0.12 ms/call), zero root, zero compositor restart.
  - Real Baku Cycles RGBA sticker-outlined Snowmei cutouts (`--mode sprite`) or
    procedural Cairo Snowmei (`--mode procedural`).
"""

from __future__ import annotations

import argparse
import ctypes.util
import glob
import json
import math
import os
import signal
import socket
import sys
import time
from pathlib import Path
from typing import Optional


def _ensure_layer_shell_preloaded() -> None:
    """libgtk4-layer-shell must be loaded before libwayland-client in Python GI."""
    if "--self-test" in sys.argv:
        return
    if os.environ.get("SNOWMEI_LS_PRELOADED") == "1":
        return
    cur = os.environ.get("LD_PRELOAD", "")
    if "libgtk4-layer-shell" in cur:
        return
    candidates = [
        ctypes.util.find_library("gtk4-layer-shell"),
        "/usr/lib/x86_64-linux-gnu/libgtk4-layer-shell.so.0",
        "/lib/x86_64-linux-gnu/libgtk4-layer-shell.so.0",
        "/usr/lib/libgtk4-layer-shell.so.0",
    ]
    lib_path = next((p for p in candidates if p and os.path.exists(p)), None)
    if lib_path:
        env = os.environ.copy()
        env["LD_PRELOAD"] = f"{lib_path}:{cur}" if cur else lib_path
        env["SNOWMEI_LS_PRELOADED"] = "1"
        os.execvpe(sys.executable, [sys.executable, *sys.argv], env)


_ensure_layer_shell_preloaded()
if not os.environ.get("GDK_BACKEND") and os.environ.get("WAYLAND_DISPLAY"):
    os.environ["GDK_BACKEND"] = "wayland"

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")
import cairo
from gi.repository import Gdk, GLib, Gtk, Gtk4LayerShell

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"


def find_live_fht_socket() -> Optional[str]:
    """Find a live, responsive fht-compositor IPC socket (ignores stale env vars)."""
    candidates: list[str] = []
    env_sock = os.environ.get("FHTC_SOCKET_PATH")
    if env_sock:
        candidates.append(env_sock)
    runtime_dir = os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")
    disp = os.environ.get("WAYLAND_DISPLAY", "wayland-1")
    pattern_exact = os.path.join(runtime_dir, f"fhtc-*-{disp}.socket")
    pattern_any = os.path.join(runtime_dir, "fhtc-*.socket")
    found = sorted(
        set(glob.glob(pattern_exact) + glob.glob(pattern_any)),
        key=lambda p: os.path.getmtime(p) if os.path.exists(p) else 0,
        reverse=True,
    )
    for p in found:
        if p not in candidates:
            candidates.append(p)

    for path in candidates:
        if not os.path.exists(path):
            continue
        try:
            with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
                s.settimeout(0.25)
                s.connect(path)
                s.sendall(b'"version"\n')
                reply = s.recv(1024)
                if reply:
                    return path
        except OSError:
            continue
    return None


class FhtIPC:
    """Tiny persistent Unix-socket client for fht-compositor IPC."""

    def __init__(self, sock_path: str) -> None:
        self.sock_path = sock_path
        self.sock: Optional[socket.socket] = None
        self._buf = b""
        self.connect()

    def connect(self) -> None:
        self.close()
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.settimeout(0.15)
        s.connect(self.sock_path)
        self.sock = s
        self._buf = b""

    def close(self) -> None:
        if self.sock is not None:
            try:
                self.sock.close()
            except OSError:
                pass
            self.sock = None

    def query(self, req: str) -> Optional[dict]:
        for attempt in range(2):
            try:
                if self.sock is None:
                    self.connect()
                assert self.sock is not None
                self.sock.sendall((json.dumps(req) + "\n").encode("utf-8"))
                while b"\n" not in self._buf:
                    chunk = self.sock.recv(16384)
                    if not chunk:
                        raise OSError("EOF")
                    self._buf += chunk
                line, self._buf = self._buf.split(b"\n", 1)
                return json.loads(line.decode("utf-8"))
            except (OSError, json.JSONDecodeError, ValueError):
                self.close()
                if attempt == 0:
                    new_path = find_live_fht_socket()
                    if new_path:
                        self.sock_path = new_path
                continue
        return None

    def cursor_pos(self) -> Optional[tuple[float, float]]:
        res = self.query("cursor-position")
        if not res:
            return None
        cp = res.get("cursor-position") if isinstance(res, dict) else None
        if isinstance(cp, dict) and "x" in cp and "y" in cp:
            return float(cp["x"]), float(cp["y"])
        return None

    def primary_output(self) -> tuple[str, int, int, int, int]:
        res = self.query("outputs")
        if isinstance(res, dict):
            outs = res.get("outputs", res)
            if isinstance(outs, dict):
                for name, info in outs.items():
                    if isinstance(info, dict) and "size" in info:
                        px, py = info.get("position", [0, 0])
                        sw, sh = info["size"]
                        return name, int(px), int(py), int(sw), int(sh)
        return "default", 0, 0, 1920, 1080


def load_sprite_surface(path: Path) -> Optional[cairo.ImageSurface]:
    if not path.exists():
        return None
    return cairo.ImageSurface.create_from_png(str(path))


def draw_procedural_snowmei(cr: cairo.Context, cx: float, cy: float, size: float, t: float, state: str, flip: bool) -> None:
    """Clean pure-Cairo fallback Snowmei figurine when sprites aren't used."""
    s = size / 110.0
    bob = math.sin(t * (11.0 if state == "walk" else 2.8)) * (3.5 if state == "walk" else 1.8) * s
    cr.save()
    cr.translate(cx, cy + bob)
    if flip:
        cr.scale(-1, 1)

    # Shadow
    cr.set_source_rgba(0.08, 0.09, 0.12, 0.22)
    cr.save()
    cr.scale(1.0, 0.34)
    cr.arc(0, 112 * s, 36 * s, 0, math.tau)
    cr.fill()
    cr.restore()

    # Plush tail with charcoal tip
    cr.set_line_cap(cairo.LINE_CAP_ROUND)
    cr.set_line_width(14 * s)
    cr.set_source_rgb(0.95, 0.95, 0.96)
    cr.move_to(14 * s, 26 * s)
    cr.curve_to(44 * s, 26 * s, 50 * s, 8 * s, 44 * s, -4 * s)
    cr.stroke()
    cr.set_source_rgb(0.18, 0.18, 0.20)
    cr.arc(44 * s, -4 * s, 7.5 * s, 0, math.tau)
    cr.fill()

    # White sticker backing
    cr.set_source_rgba(0.98, 0.98, 0.97, 0.96)
    cr.arc(0, 10 * s, 28 * s, 0, math.tau)
    cr.arc(0, -18 * s, 24 * s, 0, math.tau)
    cr.fill()

    # Rounded snow-leopard ears with smoky rim
    for side in (-1, 1):
        cr.set_source_rgb(0.45, 0.46, 0.49)
        cr.arc(side * 16 * s, -34 * s, 8.8 * s, 0, math.tau)
        cr.fill()
        cr.set_source_rgb(0.87, 0.82, 0.82)
        cr.arc(side * 16 * s, -34 * s, 4.8 * s, 0, math.tau)
        cr.fill()

    # Body & head
    cr.set_source_rgb(0.94, 0.95, 0.96)
    cr.arc(0, 12 * s, 23 * s, 0, math.tau)
    cr.arc(0, -18 * s, 20.5 * s, 0, math.tau)
    cr.fill()

    # Forehead speckles
    cr.set_source_rgb(0.26, 0.27, 0.30)
    for fx, fy in ((-5, -31), (0, -32), (5, -31), (-3, -28), (3, -28), (0, -25)):
        cr.arc(fx * s, fy * s, 1.3 * s, 0, math.tau)
        cr.fill()

    # Liquid-black Mei Mei eyes + crisp catchlight
    if state == "sleep":
        cr.set_source_rgb(0.09, 0.07, 0.07)
        cr.set_line_width(2.2 * s)
        for side in (-1, 1):
            cr.arc(side * 7.8 * s, -19 * s, 4.5 * s, 0.2, math.pi - 0.2)
            cr.stroke()
    else:
        for side in (-1, 1):
            cr.set_source_rgb(0.09, 0.06, 0.06)
            cr.arc(side * 7.8 * s, -19 * s, 5.2 * s, 0, math.tau)
            cr.fill()
            cr.set_source_rgb(1, 1, 1)
            cr.arc((side * 7.8 - 1.8) * s, -21 * s, 1.6 * s, 0, math.tau)
            cr.fill()

    # Wide nose
    cr.set_source_rgb(0.18, 0.18, 0.21)
    cr.save()
    cr.translate(0, -11 * s)
    cr.scale(1.3, 0.85)
    cr.arc(0, 0, 2.8 * s, 0, math.tau)
    cr.fill()
    cr.restore()

    # Signature raised paw with black toe beans
    cr.set_source_rgb(0.96, 0.96, 0.97)
    cr.arc(10 * s, 14 * s, 10.5 * s, 0, math.tau)
    cr.fill()
    cr.set_source_rgb(0.09, 0.09, 0.11)
    cr.arc(10 * s, 16 * s, 4.2 * s, 0, math.tau)
    cr.fill()
    for tx, ty in ((-5, -3), (-1.8, -5.5), (1.8, -5.5), (5, -3)):
        cr.arc((10 + tx) * s, (14 + ty) * s, 1.8 * s, 0, math.tau)
        cr.fill()

    cr.restore()


class SnowmeiOverlayWindow(Gtk.ApplicationWindow):
    def __init__(self, app: Gtk.Application, ipc: FhtIPC, args: argparse.Namespace) -> None:
        super().__init__(application=app, title="Snowmei Cursor Overlay")
        self.ipc = ipc
        self.args = args

        out_name, ox, oy, ow, oh = ipc.primary_output()
        self.out_x, self.out_y, self.out_w, self.out_h = ox, oy, ow, oh

        # Configure click-through Wayland layer-shell overlay
        Gtk4LayerShell.init_for_window(self)
        Gtk4LayerShell.set_namespace(self, "snowmei-cursor")
        Gtk4LayerShell.set_layer(self, Gtk4LayerShell.Layer.OVERLAY)
        Gtk4LayerShell.set_exclusive_zone(self, -1)
        Gtk4LayerShell.set_keyboard_mode(self, Gtk4LayerShell.KeyboardMode.NONE)
        for edge in (
            Gtk4LayerShell.Edge.TOP,
            Gtk4LayerShell.Edge.BOTTOM,
            Gtk4LayerShell.Edge.LEFT,
            Gtk4LayerShell.Edge.RIGHT,
        ):
            Gtk4LayerShell.set_anchor(self, edge, True)

        self.set_decorated(False)
        self.set_default_size(ow, oh)

        # Transparent CSS background
        css = Gtk.CssProvider()
        css.load_from_data(b"window, drawingarea { background: transparent; background-color: rgba(0,0,0,0); }")
        Gtk.StyleContext.add_provider_for_display(
            Gdk.Display.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

        # Load Snowmei Cycles sticker cutouts
        self.sprites: dict[str, Optional[cairo.ImageSurface]] = {
            "hero": load_sprite_surface(ASSETS / "snowmei_sticker_hero.png"),
            "front": load_sprite_surface(ASSETS / "snowmei_sticker_front.png"),
            "side_r": load_sprite_surface(ASSETS / "snowmei_sticker_side_r.png"),
            "side_l": load_sprite_surface(ASSETS / "snowmei_sticker_side_l.png"),
        }

        self.area = Gtk.DrawingArea()
        self.area.set_hexpand(True)
        self.area.set_vexpand(True)
        self.area.set_draw_func(self.on_draw)
        self.set_child(self.area)

        # State
        pos = ipc.cursor_pos() or (ow * 0.5, oh * 0.5)
        self.target_x, self.target_y = pos[0] - ox, pos[1] - oy
        self.cat_x, self.cat_y = self.target_x + args.offset_x, self.target_y + args.offset_y
        self.facing_left = False
        self.anim_state = "idle"
        self.idle_sec = 0.0
        self.t = 0.0
        self.last_tick = time.monotonic()
        self.last_cursor = pos

        self.connect("realize", self._apply_click_through)
        self.connect("map", self._apply_click_through)

        interval_ms = max(8, int(round(1000.0 / max(15, args.fps))))
        GLib.timeout_add(interval_ms, self.on_tick)

        print(
            f"[snowmei-overlay] Active on {out_name} ({ow}x{oh}), socket={ipc.sock_path}, mode={args.mode}, size={args.size}px",
            flush=True,
        )

    def _apply_click_through(self, *_args: object) -> None:
        surface = self.get_surface()
        if surface is not None:
            empty = cairo.Region()
            surface.set_input_region(empty)
            try:
                # Re-assert once mapped so Wayland commits the empty input region cleanly
                self.area.queue_draw()
            except Exception:
                pass

    def on_tick(self) -> bool:
        now = time.monotonic()
        dt = min(0.08, max(0.001, now - self.last_tick))
        self.last_tick = now
        self.t += dt

        pos = self.ipc.cursor_pos()
        if pos is not None:
            moved = math.hypot(pos[0] - self.last_cursor[0], pos[1] - self.last_cursor[1])
            self.last_cursor = pos
            self.target_x = pos[0] - self.out_x + self.args.offset_x
            self.target_y = pos[1] - self.out_y + self.args.offset_y
            if moved > 1.5:
                self.idle_sec = 0.0
            else:
                self.idle_sec += dt

        dx = self.target_x - self.cat_x
        dy = self.target_y - self.cat_y
        dist = math.hypot(dx, dy)

        if dist > 6.0:
            speed = min(640.0, max(190.0, dist * 4.5))
            step = min(dist, speed * dt)
            self.cat_x += (dx / dist) * step
            self.cat_y += (dy / dist) * step
            if abs(dx) > 2.0:
                self.facing_left = dx < 0
            self.anim_state = "walk"
        else:
            if not self.args.no_sleep and self.idle_sec > 15.0:
                self.anim_state = "sleep"
            else:
                self.anim_state = "idle"

        self.area.queue_draw()
        return True

    def on_draw(self, _area: Gtk.DrawingArea, cr: cairo.Context, _w: int, _h: int) -> None:
        cr.set_operator(cairo.OPERATOR_SOURCE)
        cr.set_source_rgba(0, 0, 0, 0)
        cr.paint()
        cr.set_operator(cairo.OPERATOR_OVER)

        # Optional subtle amber click-clarity ring right under the OS cursor
        if self.args.cursor_ring:
            rx = self.last_cursor[0] - self.out_x
            ry = self.last_cursor[1] - self.out_y
            cr.set_source_rgba(0.914, 0.710, 0.227, 0.55)
            cr.set_line_width(2.0)
            cr.arc(rx, ry, 10.0, 0, math.tau)
            cr.stroke()

        use_sprite = self.args.mode == "sprite" and self.sprites.get("hero") is not None
        if not use_sprite:
            draw_procedural_snowmei(cr, self.cat_x, self.cat_y, self.args.size, self.t, self.anim_state, self.facing_left)
        else:
            if self.anim_state == "walk":
                surf = self.sprites["side_l"] if self.facing_left else self.sprites["side_r"]
                bob = -abs(math.sin(self.t * 11.0)) * 9.0
                tilt = math.sin(self.t * 11.0) * 0.08
                sy = 1.0 + math.sin(self.t * 22.0) * 0.04
            elif self.anim_state == "sleep":
                surf = self.sprites["front"]
                bob = math.sin(self.t * 2.0) * 2.0 + 4.0
                tilt = 0.06
                sy = 0.90 + math.sin(self.t * 2.0) * 0.025
            else:
                surf = self.sprites["hero"] if self.facing_left else self.sprites["front"]
                bob = math.sin(self.t * 2.6) * 2.5
                tilt = math.sin(self.t * 1.4) * 0.03
                sy = 1.0 + math.sin(self.t * 2.6) * 0.018

            if surf is None:
                surf = self.sprites["hero"]
            assert surf is not None
            sw, sh = surf.get_width(), surf.get_height()
            scale = self.args.size / max(sw, sh)

            cr.save()
            cr.translate(self.cat_x, self.cat_y + bob)
            cr.rotate(tilt)
            cr.scale(scale, scale * sy)
            cr.set_source_surface(surf, -sw * 0.5, -sh * 0.55)
            cr.paint()
            cr.restore()

        # Sleepy drifting Zzz particles
        if self.anim_state == "sleep":
            cr.select_font_face("Sans", cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
            cr.set_font_size(max(11, self.args.size * 0.16))
            for i in range(3):
                u = (self.t * 0.45 + i * 0.33) % 1.0
                alpha = math.sin(u * math.pi) * 0.85
                cr.set_source_rgba(0.28, 0.31, 0.38, alpha)
                cr.move_to(self.cat_x + self.args.size * (0.22 + u * 0.18), self.cat_y - self.args.size * (0.22 + u * 0.32))
                cr.show_text("Z" if i == 1 else "z")


def run_self_test() -> int:
    sock = find_live_fht_socket()
    if not sock:
        print("FAIL: no live fht-compositor IPC socket found", file=sys.stderr)
        return 1
    ipc = FhtIPC(sock)
    pos = ipc.cursor_pos()
    out = ipc.primary_output()
    ipc.close()
    sprites_ok = all((ASSETS / f"snowmei_sticker_{k}.png").exists() for k in ("hero", "front", "side_r", "side_l"))
    print(json.dumps({
        "status": "ok",
        "socket": sock,
        "output": {"name": out[0], "position": [out[1], out[2]], "size": [out[3], out[4]]},
        "cursor_position": pos,
        "sprites_ready": sprites_ok,
        "layer_shell_available": True,
    }, indent=2))
    return 0 if (pos is not None and sprites_ok) else 1


def main() -> int:
    parser = argparse.ArgumentParser(description="Snowmei click-through Wayland overlay for fht-compositor")
    parser.add_argument("--size", type=float, default=96.0, help="Snowmei figurine height/width in px (default: 96)")
    parser.add_argument("--offset-x", type=float, default=56.0, help="Horizontal follow offset from pointer (default: 56)")
    parser.add_argument("--offset-y", type=float, default=44.0, help="Vertical follow offset from pointer (default: 44)")
    parser.add_argument("--fps", type=int, default=60, help="Target refresh rate (default: 60)")
    parser.add_argument("--mode", choices=["sprite", "procedural"], default="sprite", help="Render mode (default: sprite)")
    parser.add_argument("--cursor-ring", action="store_true", help="Draw subtle amber click-clarity ring around cursor")
    parser.add_argument("--no-sleep", action="store_true", help="Disable idle Zzz sleep mode")
    parser.add_argument("--duration", type=float, default=0.0, help="Auto-exit cleanly after N seconds (0 = run forever)")
    parser.add_argument("--self-test", action="store_true", help="Verify IPC socket, output geometry, and sprites then exit")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    sock = find_live_fht_socket()
    if not sock:
        print("Error: could not find a live fht-compositor IPC socket.", file=sys.stderr)
        return 1

    ipc = FhtIPC(sock)
    app = Gtk.Application(application_id="dev.snowmei.overlay")

    def on_activate(a: Gtk.Application) -> None:
        win = SnowmeiOverlayWindow(a, ipc, args)
        win.present()
        if args.duration > 0:
            GLib.timeout_add(int(args.duration * 1000), lambda: (a.quit(), False)[1])

    app.connect("activate", on_activate)
    signal.signal(signal.SIGINT, lambda *_: app.quit())
    signal.signal(signal.SIGTERM, lambda *_: app.quit())
    try:
        return app.run(None)
    finally:
        ipc.close()


if __name__ == "__main__":
    raise SystemExit(main())
