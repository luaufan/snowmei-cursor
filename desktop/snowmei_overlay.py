#!/usr/bin/env python3
"""Native Wayland click-through animated Snowmei desktop pet for fht-compositor.

Features:
  - Full 16-clip procedural 3D-projected Snowmei rig (Cairo, lit/flat + sticker outline)
  - Real global click swat + fading click marker (paw print / dot / ring)
  - Real global drag hold-on & scroll-wheel roll (via pointer-only /dev/input/event*)
  - Real mouse shake -> dizzy spin & fall
  - Idle lie down -> sleep (Zzz) -> wake-up yawn
  - Cozy idle flourishes (stretch, meow, purr 360°, *paws at you*)
  - Live PipeWire audio (meow, swat, purr, tumble, roll, yawn)
  - Hot-reloaded config (~/.config/snowmei-cursor/config.json) + Unix control socket
  - 100% click-through zwlr_layer_shell_v1 LAYER_OVERLAY (zero compositor restart)
"""

from __future__ import annotations

import argparse
import ctypes.util
import glob
import json
import math
import os
import random
import signal
import socket
import sys
import threading
import time
from pathlib import Path
from typing import Any, Optional


def _ensure_layer_shell_preloaded() -> None:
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

sys.path.insert(0, str(Path(__file__).resolve().parent))

import cairo
import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")
from gi.repository import Gdk, GLib, Gtk, Gtk4LayerShell

import snowmei_rig as rig
from input_listener import PointerListener
from snowmei_audio import SnowmeiAudio
from snowmei_config import CONFIG_PATH, CTL_SOCKET, config_mtime, load_config, save_config


SWAT_CLIPS = ("pawLeft", "pawRight", "pawBoth")


def _gl3d_pose_key(pose: rig.Pose, yaw: float, clip_t: float) -> tuple:
    # Quantize the visible shader inputs, not the animation clock. Slow breathing
    # and tail motion can reuse a frame while fast poses still update every draw.
    joints = (pose.pelvis, pose.chest, pose.head, pose.leg_fl, pose.leg_fr, pose.leg_bl, pose.leg_br)
    positions = (pose.root_x, pose.root_y, pose.root_z, *(v for joint in joints for v in joint[:3]))
    angles = (
        math.remainder(yaw, math.tau), pose.root_yaw, pose.root_pitch, pose.root_roll,
        pose.head_yaw, pose.head_pitch, pose.head_roll, pose.tail_lift, pose.tail_side,
        pose.tail_curl_up, pose.tail_curl_side,
    )
    details = (
        pose.root_squash, pose.tail_wave, *(leg[3] for leg in joints[3:]),
        pose.eye_open, pose.eye_happy, pose.eye_dizzy, pose.mouth_open, pose.eye_look_x, pose.eye_look_y,
    )
    return (
        tuple(round(v * 2) for v in positions),
        tuple(round(v * 50) for v in angles),
        tuple(round(v * 50) for v in details),
        round(pose.tail_phase * 6) if pose.tail_wave else 0,
        pose.tail_ground,
        # Keep discrete shader switches and the time-driven dizzy spirals exact.
        pose.eye_open > 0.14, pose.eye_happy > 0.45, pose.mouth_open > 0.12,
        tuple((leg[3] > 0.18, leg[3] < 0.35) for leg in joints[3:5]),
        clip_t if pose.eye_dizzy > 0.25 else None,
    )


def find_live_fht_socket() -> Optional[str]:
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
                if s.recv(1024):
                    return path
        except OSError:
            continue
    return None


class FhtIPC:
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
        return None

    def cursor_pos(self) -> Optional[tuple[float, float]]:
        res = self.query("cursor-position")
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


class SnowmeiOverlayWindow(Gtk.ApplicationWindow):
    def __init__(self, app: Gtk.Application, ipc: FhtIPC, cfg: dict[str, Any], cli_args: argparse.Namespace) -> None:
        super().__init__(application=app, title="Snowmei Cursor")
        self.app = app
        self.ipc = ipc
        self.cfg = cfg
        self.cfg_mtime = config_mtime()
        self.audio = SnowmeiAudio()
        self.rng = random.Random()

        out_name, ox, oy, ow, oh = ipc.primary_output()
        self.out_name, self.out_x, self.out_y, self.out_w, self.out_h = out_name, ox, oy, ow, oh

        # Click-through Wayland layer-shell overlay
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

        css = Gtk.CssProvider()
        css.load_from_data(b"window, drawingarea { background: transparent; background-color: rgba(0,0,0,0); }")
        Gtk.StyleContext.add_provider_for_display(
            Gdk.Display.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

        self.area = Gtk.DrawingArea()
        self.area.set_hexpand(True)
        self.area.set_vexpand(True)
        self.area.set_draw_func(self.on_draw)
        self.set_child(self.area)

        # Pointer-only global input listener (clicks, drag holds, scroll wheel)
        self.listener: Optional[PointerListener] = None
        self.input_active = False
        if not cli_args.no_input and cfg.get("global_input", True):
            pl = PointerListener()
            if pl.start():
                self.listener = pl
                self.input_active = True

        # Live animation & cursor state
        pos = ipc.cursor_pos() or (ow * 0.5, oh * 0.5)
        self.cursor_x, self.cursor_y = pos[0] - ox, pos[1] - oy
        self.last_cursor = (self.cursor_x, self.cursor_y)
        self.cat_x = self.cursor_x + float(cfg.get("offset_x", 54))
        self.cat_y = self.cursor_y + float(cfg.get("offset_y", 48))
        self.cat_yaw = 0.0
        self.clip = "idle"
        self.clip_t = 0.0
        self._blend_from: Optional[rig.Pose] = None
        self._blend_t = 0.0
        self._blend_dur = 0.0
        self._last_pose: Optional[rig.Pose] = None
        self.idle_sec = 0.0
        self.next_flourish_at = self.rng.uniform(7.5, 13.0)
        self.roll_until = 0.0
        self.dragging = False
        self.left_down_at = 0.0
        self.shake_samples: list[tuple[float, float]] = []
        self.click_markers: list[dict[str, float]] = []
        self.swat_screen: Optional[tuple[float, float]] = None
        self.ema_vx = 0.0
        self.ema_vy = 0.0
        self.ema_speed = 0.0
        self.stop_hold = 0.0
        self.orbit_angle = math.atan2(-4.0, 24.0)  # Default perch: snug right-and-up of click dot
        self.orbit_settling = False
        self.last_tick = time.monotonic()
        self.last_cfg_check = time.monotonic()

        self.connect("realize", self._apply_click_through)
        self.connect("map", self._apply_click_through)

        # Control socket server thread
        self._ctl_stop = threading.Event()
        self._start_ctl_server()

        fps = int(max(20, min(120, cfg.get("fps", 60))))
        GLib.timeout_add(max(8, int(round(1000.0 / fps))), self.on_tick)

        # Real-time RTX 3050 3D SDF raymarcher (falls back to Cairo only if EGL unavailable)
        self.gl3d = None
        self._gl3d_size = 0
        self._gl3d_surface: Optional[cairo.ImageSurface] = None
        self._gl3d_key: Optional[tuple] = None
        if not getattr(cli_args, "cairo_fallback", False):
            try:
                from snowmei_gl3d import SnowmeiGL3DRenderer
                sz = int(max(160, min(320, round(float(cfg.get("size", 108)) * 2.1))))
                self.gl3d = SnowmeiGL3DRenderer(sz, sz)
                self._gl3d_size = sz
            except Exception as exc:
                print(f"[snowmei-cursor] GL3D init failed, using Cairo fallback: {exc}", flush=True)

        print(
            f"[snowmei-cursor] Active on {out_name} ({ow}x{oh}), socket={ipc.sock_path}, "
            f"renderer={'GL3D-SDF (' + str(self._gl3d_size) + 'px)' if self.gl3d else 'Cairo'}, "
            f"coat={cfg.get('coat')}, size={cfg.get('size')}px, "
            f"global_input={'on (' + str(len(self.listener.devices)) + ' pointer devs)' if self.listener else 'off'}",
            flush=True,
        )

    def _apply_click_through(self, *_args: object) -> None:
        surface = self.get_surface()
        if surface is not None:
            surface.set_input_region(cairo.Region())
            self.area.queue_draw()

    def _start_ctl_server(self) -> None:
        try:
            if CTL_SOCKET.exists():
                CTL_SOCKET.unlink()
        except OSError:
            pass
        srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        srv.bind(str(CTL_SOCKET))
        srv.listen(4)
        srv.settimeout(0.4)
        self._ctl_srv = srv

        def loop() -> None:
            while not self._ctl_stop.is_set():
                try:
                    conn, _ = srv.accept()
                except socket.timeout:
                    continue
                except OSError:
                    break
                with conn:
                    try:
                        msg = conn.recv(4096).decode("utf-8", "replace").strip()
                        resp = self._handle_ctl_sync(msg)
                        conn.sendall((json.dumps(resp) + "\n").encode("utf-8"))
                    except OSError:
                        pass

        self._ctl_thread = threading.Thread(target=loop, name="snowmei-ctl", daemon=True)
        self._ctl_thread.start()

    def _handle_ctl_sync(self, msg: str) -> dict[str, Any]:
        parts = msg.split()
        if not parts:
            return {"ok": False, "error": "empty"}
        cmd = parts[0].lower()
        if cmd == "status":
            return {
                "ok": True,
                "paused": bool(self.cfg.get("paused")),
                "clip": self.clip,
                "coat": self.cfg.get("coat"),
                "size": self.cfg.get("size"),
                "output": self.out_name,
                "global_input": self.input_active,
            }
        if cmd == "reload":
            GLib.idle_add(self._reload_config)
            return {"ok": True}
        if cmd == "pause":
            GLib.idle_add(self._set_paused, True)
            return {"ok": True, "paused": True}
        if cmd == "resume":
            GLib.idle_add(self._set_paused, False)
            return {"ok": True, "paused": False}
        if cmd == "toggle":
            nxt = not bool(self.cfg.get("paused"))
            GLib.idle_add(self._set_paused, nxt)
            return {"ok": True, "paused": nxt}
        if cmd == "trigger" and len(parts) >= 2:
            clip = parts[1]
            if clip not in rig.CLIPS:
                return {"ok": False, "error": f"unknown clip: {clip}"}
            GLib.idle_add(self.trigger_clip, clip, True)
            return {"ok": True, "clip": clip}
        if cmd == "quit":
            GLib.idle_add(self.app.quit)
            return {"ok": True}
        return {"ok": False, "error": f"unknown cmd: {cmd}"}

    def _set_paused(self, paused: bool) -> bool:
        was_paused = bool(self.cfg.get("paused"))
        self.cfg["paused"] = paused
        save_config(self.cfg)
        self.cfg_mtime = config_mtime()
        if paused != was_paused:
            self.area.queue_draw()
        return False

    def _reload_config(self) -> bool:
        was_paused = bool(self.cfg.get("paused"))
        self.cfg = load_config()
        self.cfg_mtime = config_mtime()
        if not was_paused or not self.cfg.get("paused"):
            self.area.queue_draw()
        return False

    def _play_snd(self, name: str, min_gap: float = 0.09) -> None:
        self.audio.play(
            name,
            volume=float(self.cfg.get("sound_volume", 0.65)),
            enabled=bool(self.cfg.get("sound_enabled", True)),
            min_gap=min_gap,
        )

    def _set_clip(self, clip_id: str, new_t: float = 0.0) -> None:
        if clip_id == self.clip:
            self.clip_t = new_t
            return
        dur = rig.transition_duration(self.clip, clip_id)
        if dur > 0.0 and self._last_pose is not None:
            self._blend_from = rig.clone_pose(self._last_pose)
            self._blend_t = 0.0
            self._blend_dur = dur
        else:
            self._blend_from = None
            self._blend_t = 0.0
            self._blend_dur = 0.0
        self.clip = clip_id
        self.clip_t = new_t

    def trigger_clip(self, clip_id: str, with_sound: bool = True, reset_idle: bool = True) -> bool:
        if clip_id not in rig.CLIPS:
            return False
        if clip_id in SWAT_CLIPS:
            self.orbit_settling = False
            self.stop_hold = 0.0
        self._set_clip(clip_id, 0.0)
        if reset_idle and clip_id not in ("sleep", "lieDown"):
            self.idle_sec = 0.0
            self.next_flourish_at = self.rng.uniform(7.5, 12.0)
        if with_sound:
            if clip_id == "meow":
                self._play_snd("meow", 0.25)
            elif clip_id in SWAT_CLIPS:
                self._play_snd("swat", 0.08)
            elif clip_id == "purr360":
                self._play_snd("purr", 1.2)
            elif clip_id == "spinFall":
                self._play_snd("tumble", 0.6)
            elif clip_id == "wakeUp":
                self._play_snd("yawn", 0.8)
            elif clip_id in ("roll", "rollUp"):
                self._play_snd("roll", 0.25)
        return False

    def _add_click_marker(self, x: float, y: float) -> None:
        if self.cfg.get("click_marker", "paw") == "none":
            return
        self.click_markers.append({"x": x, "y": y, "age": 0.0, "max_age": 0.68})

    def _handle_pointer_events(self, now: float) -> None:
        if not self.listener:
            return
        moves = self.cfg.get("moves", {})
        for ev in self.listener.drain():
            if not ev:
                continue
            if ev == "left_down":
                self.left_down_at = now
                self.swat_screen = (self.cursor_x, self.cursor_y)
                self._add_click_marker(self.cursor_x, self.cursor_y)
                if moves.get("click_swat", True) and not self.cfg.get("paused"):
                    self.trigger_clip("pawLeft", with_sound=True)
            elif ev == "left_up":
                self.left_down_at = 0.0
                self.dragging = False
            elif ev == "right_down":
                self.swat_screen = (self.cursor_x, self.cursor_y)
                self._add_click_marker(self.cursor_x, self.cursor_y)
                if moves.get("click_swat", True) and not self.cfg.get("paused"):
                    self.trigger_clip("pawRight", with_sound=True)
            elif ev == "middle_down":
                self.swat_screen = (self.cursor_x, self.cursor_y)
                self._add_click_marker(self.cursor_x, self.cursor_y)
                if moves.get("click_swat", True) and not self.cfg.get("paused"):
                    self.trigger_clip("pawBoth", with_sound=True)
            elif ev in ("scroll_up", "scroll_down"):
                if moves.get("scroll_roll", True) and not self.cfg.get("paused"):
                    self.roll_until = now + 0.72
                    target_roll = "rollUp" if ev == "scroll_up" else "roll"
                    if self.clip != target_roll:
                        self.trigger_clip(target_roll, with_sound=True)

        if self.left_down_at > 0.0 and moves.get("drag_hold", True) and (now - self.left_down_at) > 0.18:
            self.dragging = True

    def on_tick(self) -> bool:
        now = time.monotonic()
        dt = min(0.06, max(0.001, now - self.last_tick))
        self.last_tick = now

        # Hot-reload config.json if modified by the settings app
        if now - self.last_cfg_check > 0.25:
            self.last_cfg_check = now
            mt = config_mtime()
            if mt > self.cfg_mtime:
                self._reload_config()

        if self.cfg.get("paused"):
            # Still drain pointer events so nothing piles up
            if self.listener and "left_up" in self.listener.drain():
                self.left_down_at = 0.0
                self.dragging = False
            return True

        # Update cursor coordinates from fht-compositor IPC (~0.12 ms)
        pos = self.ipc.cursor_pos()
        if pos is not None:
            self.cursor_x = pos[0] - self.out_x
            self.cursor_y = pos[1] - self.out_y

        cur_dx = self.cursor_x - self.last_cursor[0]
        cur_dy = self.cursor_y - self.last_cursor[1]
        moved = math.hypot(cur_dx, cur_dy)
        self.last_cursor = (self.cursor_x, self.cursor_y)

        self._handle_pointer_events(now)

        moves = self.cfg.get("moves", {})

        # Shake detection -> dizzy spinFall!
        if moves.get("shake_tumble", True) and moved > 1.0:
            self.shake_samples.append((self.cursor_x, now))
            while self.shake_samples and (now - self.shake_samples[0][1]) > 0.45:
                self.shake_samples.pop(0)
            flips = 0
            last_dir = 0
            for i in range(1, len(self.shake_samples)):
                dx_s = self.shake_samples[i][0] - self.shake_samples[i - 1][0]
                if abs(dx_s) > 16.0:
                    d = 1 if dx_s > 0 else -1
                    if last_dir and d != last_dir:
                        flips += 1
                    last_dir = d
            if flips >= 4 and self.clip != "spinFall":
                self.shake_samples.clear()
                self.trigger_clip("spinFall", with_sound=True)

        # Advance active clip clock and smooth in-between blend clock
        clip_def = rig.CLIPS.get(self.clip, rig.CLIPS["idle"])
        self.clip_t += dt
        if self._blend_from is not None:
            self._blend_t += dt
            if self._blend_t >= self._blend_dur:
                self._blend_from = None
                self._blend_dur = 0.0
        if self.clip in ("roll", "rollUp") and now >= self.roll_until:
            self._set_clip("idle", 0.0)
        elif not clip_def["loop"] and self.clip_t >= clip_def["duration"]:
            self._set_clip(clip_def.get("next", "idle"), 0.0)
        elif clip_def["loop"]:
            self.clip_t %= clip_def["duration"]

        # Follow target using trailing offset opposite cursor motion, then semicircle-orbit
        # back to the resting right-of-dot perch after ~0.9s of settling (facing the dot!).
        scale = float(self.cfg.get("size", 104)) / 82.0
        anchor_mode = str(self.cfg.get("anchor", "paw"))
        follow_mode = str(self.cfg.get("follow_mode", "instant"))
        rest_angle = math.atan2(-4.0, 24.0)
        rest_rad = math.hypot(24.0, 4.0) * scale
        move_rad = 31.0 * scale

        def _lerp_angle(cur: float, tgt: float, k: float) -> float:
            diff = math.atan2(math.sin(tgt - cur), math.cos(tgt - cur))
            return cur + diff * k

        def _upper_angle_diff(cur: float, tgt: float) -> float:
            diff = math.atan2(math.sin(tgt - cur), math.cos(tgt - cur))
            # If flipping nearly opposite sides across the dot, prefer arcing over the top (-pi/2)
            if abs(diff) > 2.2:
                mid = cur + diff * 0.5
                if math.sin(mid) > 0.0:
                    diff = diff - math.tau if diff > 0.0 else diff + math.tau
            return diff

        # Smooth cursor velocity first so discrete mouse ticks never spike into `run`
        vel_k = 1.0 - math.exp(-dt / 0.085)
        self.ema_vx += ((cur_dx / max(dt, 1e-3)) - self.ema_vx) * vel_k
        self.ema_vy += ((cur_dy / max(dt, 1e-3)) - self.ema_vy) * vel_k
        self.ema_speed = math.hypot(self.ema_vx, self.ema_vy)

        # Let slow renewed motion interrupt the sideways walk before gait selection.
        if self.orbit_settling and (moved > 1.5 or anchor_mode != "paw"):
            self.orbit_settling = False
            self.idle_sec = 0.0
            self.stop_hold = 0.0

        if anchor_mode == "paw":
            if self.ema_speed > 55.0:
                # Trail behind the moving cursor with a slight upward lift (moving right -> top-left!)
                tx_dir = -self.ema_vx / self.ema_speed
                ty_dir = (-self.ema_vy / self.ema_speed) - 0.35
                n_dir = math.hypot(tx_dir, ty_dir) or 1.0
                trail_ang = math.atan2(ty_dir / n_dir, tx_dir / n_dir)
                self.orbit_angle = _lerp_angle(self.orbit_angle, trail_ang, 1.0 - math.exp(-9.0 * dt))
                self.orbit_settling = False
                cur_rad = move_rad
            else:
                cur_rad = rest_rad if self.orbit_settling else rig.lerp(move_rad, rest_rad, rig.clamp(self.idle_sec / 0.6, 0.0, 1.0))
            tx = rig.clamp(self.cursor_x + math.cos(self.orbit_angle) * cur_rad, 28.0, self.out_w - 28.0)
            ty = rig.clamp(self.cursor_y + math.sin(self.orbit_angle) * cur_rad, 54.0, self.out_h - 12.0)
        else:
            ox = float(self.cfg.get("offset_x", 42))
            oy = float(self.cfg.get("offset_y", 32))
            if self.dragging:
                ox *= 0.40
                oy *= 0.45
            tx = rig.clamp(self.cursor_x + ox, 28.0, self.out_w - 28.0)
            ty = rig.clamp(self.cursor_y + oy, 54.0, self.out_h - 12.0)

        dx = tx - self.cat_x
        dy = ty - self.cat_y
        dist = math.hypot(dx, dy)

        locked = self.clip in (*SWAT_CLIPS, "meow", "purr360", "spinFall", "lieDown", "wakeUp", "roll", "rollUp")

        # Wake up immediately on cursor motion: for a real move, spring straight into
        # blended pursuit instead of waiting 2.8s in place for the yawn clip to finish.
        if self.clip in ("sleep", "lieDown") and (moved > 2.5 or dist > 14.0):
            self.idle_sec = 0.0
            self.next_flourish_at = self.rng.uniform(7.5, 12.0)
            self._play_snd("yawn", 0.8)
            if moves.get("walk_run", True) and (dist > 14.0 or self.ema_speed > 65.0):
                next_gait = "run" if (self.ema_speed > 780.0 or dist > 140.0 or self.dragging) else "walk"
                self._set_clip(next_gait, 0.0)
                locked = False
            else:
                self.trigger_clip("wakeUp", with_sound=False)
                locked = True
        elif self.clip == "wakeUp" and moves.get("walk_run", True) and (dist > 18.0 or self.ema_speed > 75.0):
            self.idle_sec = 0.0
            next_gait = "run" if (self.ema_speed > 780.0 or dist > 140.0 or self.dragging) else "walk"
            self._set_clip(next_gait, 0.0)
            locked = False

        def _switch_gait(target: str) -> None:
            if self.clip == target:
                return
            if self.clip in ("walk", "run") and target in ("walk", "run"):
                old_dur = rig.CLIPS[self.clip]["duration"]
                new_dur = rig.CLIPS[target]["duration"]
                phase = (self.clip_t / old_dur) % 1.0
                self._set_clip(target, phase * new_dur)
            else:
                self._set_clip(target, 0.0)

        rate = 34.0 if follow_mode == "instant" else 17.0 if follow_mode == "snappy" else 8.0
        alpha = 1.0 - math.exp(-rate * dt)
        if not locked and moves.get("walk_run", True):
            moving = self.clip in ("walk", "run")
            is_running = self.clip == "run"
            want_move = (dist > 8.0 or self.ema_speed > 55.0) if not moving else (dist > 3.2 or self.ema_speed > 40.0)
            if want_move and not self.orbit_settling:
                self.stop_hold = 0.0
                self.cat_x += dx * alpha
                self.cat_y += dy * alpha
                if is_running:
                    next_gait = "walk" if (self.ema_speed < 480.0 and dist < 90.0 and not self.dragging) else "run"
                else:
                    next_gait = "run" if (self.ema_speed > 780.0 or dist > 140.0 or self.dragging) else "walk"
                _switch_gait(next_gait)

                # Smooth heading from EMA velocity when gliding, else target vector
                if self.ema_speed > 45.0:
                    hx, hy = self.ema_vx, self.ema_vy
                else:
                    hx, hy = dx, dy
                if math.hypot(hx, hy) > 3.0:
                    target_yaw = math.atan2(hx, hy)
                    self.cat_yaw = _lerp_angle(self.cat_yaw, target_yaw, 1.0 - math.exp(-12.0 * dt))
                self.idle_sec = 0.0
            else:
                if moved > 1.5:
                    self.idle_sec = 0.0
                    self.orbit_settling = False
                else:
                    self.idle_sec += dt

                # After ~0.9s of settling, gracefully semicircle-walk around the cursor
                # while keeping Snowmei's body turned facing the click dot!
                ang_diff = _upper_angle_diff(self.orbit_angle, rest_angle) if anchor_mode == "paw" else 0.0
                if anchor_mode == "paw" and self.idle_sec >= 0.90 and (abs(ang_diff) > 0.06 or self.orbit_settling):
                    if self.ema_speed > 55.0:
                        self.orbit_settling = False
                    else:
                        self.orbit_settling = True
                        step = max(-2.5 * dt, min(2.5 * dt, ang_diff))
                        self.orbit_angle += step
                        tx = rig.clamp(self.cursor_x + math.cos(self.orbit_angle) * rest_rad, 28.0, self.out_w - 28.0)
                        ty = rig.clamp(self.cursor_y + math.sin(self.orbit_angle) * rest_rad, 54.0, self.out_h - 12.0)
                        self.cat_x += (tx - self.cat_x) * (1.0 - math.exp(-16.0 * dt))
                        self.cat_y += (ty - self.cat_y) * (1.0 - math.exp(-16.0 * dt))
                        _switch_gait("walk")
                        # Stay facing straight at the click dot while walking sideways in a 3D semicircle!
                        face_dot = math.atan2(self.cursor_x - self.cat_x, self.cursor_y - self.cat_y)
                        self.cat_yaw = _lerp_angle(self.cat_yaw, face_dot, 1.0 - math.exp(-9.0 * dt))
                        if step == ang_diff:
                            self.orbit_angle = rest_angle
                            if math.hypot(tx - self.cat_x, ty - self.cat_y) <= 3.2:
                                self.orbit_settling = False
                                self.stop_hold = 0.0
                                self._set_clip("idle", 0.0)
                elif moving:
                    self.stop_hold += dt
                    self.cat_x += dx * alpha
                    self.cat_y += dy * alpha
                    # Hold walk briefly so tiny gaps in slow mouse drags never flash to idle!
                    if self.stop_hold >= 0.16:
                        self.cat_x = tx
                        self.cat_y = ty
                        self._set_clip("idle", 0.0)
                        self.stop_hold = 0.0
                # Turn gently to watch the click dot while perched
                if not self.orbit_settling and self.idle_sec > 0.35:
                    if anchor_mode == "paw":
                        rest_yaw = math.atan2(self.cursor_x - self.cat_x, self.cursor_y - self.cat_y)
                    else:
                        rest_yaw = 0.0
                    self.cat_yaw = _lerp_angle(self.cat_yaw, rest_yaw, 1.0 - math.exp(-5.0 * dt))

                sleep_after = float(self.cfg.get("idle_sleep_sec", 18.0))
                if moves.get("idle_sleep", True) and self.clip in ("idle", "sit", "stretch") and self.idle_sec >= sleep_after:
                    self.trigger_clip("lieDown", with_sound=False, reset_idle=False)
                elif moves.get("idle_flourish", True) and self.clip == "idle" and not self.orbit_settling and self.idle_sec >= self.next_flourish_at and self.idle_sec < sleep_after - 3.5:
                    choice = self.rng.choice(("stretch", "meow", "purr360", "sit"))
                    self.next_flourish_at = self.idle_sec + self.rng.uniform(8.0, 14.0)
                    self.trigger_clip(choice, with_sound=True, reset_idle=False)
        elif locked:
            # Dizzy (spinFall) & nap/purr states STAY COMPLETELY STILL until recovery!
            if self.clip == "spinFall":
                self.shake_samples.clear()
            elif self.clip in (*SWAT_CLIPS, "meow"):
                if anchor_mode == "paw":
                    self.cat_x += dx * (1.0 - math.exp(-26.0 * dt))
                    self.cat_y += dy * (1.0 - math.exp(-26.0 * dt))
                    aim_x, aim_y = (
                        self.swat_screen
                        if (self.clip != "meow" and self.swat_screen is not None)
                        else (self.cursor_x, self.cursor_y)
                    )
                    if math.hypot(aim_x - self.cat_x, aim_y - self.cat_y) > 2.0:
                        rest_yaw = math.atan2(aim_x - self.cat_x, aim_y - self.cat_y)
                    else:
                        rest_yaw = self.cat_yaw
                else:
                    rest_yaw = 0.0
                self.cat_yaw = _lerp_angle(self.cat_yaw, rest_yaw, 1.0 - math.exp(-28.0 * dt))

        # Age fading click markers
        for i in range(len(self.click_markers) - 1, -1, -1):
            self.click_markers[i]["age"] += dt
            if self.click_markers[i]["age"] >= self.click_markers[i]["max_age"]:
                self.click_markers.pop(i)

        self.area.queue_draw()
        return True

    def on_draw(self, _area: Gtk.DrawingArea, cr: cairo.Context, _w: int, _h: int) -> None:
        # GTK4 snapshots each draw into a fresh transparent node.
        if self.cfg.get("paused"):
            return

        # Fading click markers right at exact cursor coordinates
        m_kind = str(self.cfg.get("click_marker", "paw"))
        m_col = str(self.cfg.get("marker_color", "#e9b53a"))
        m_size = float(self.cfg.get("marker_size", 1.0))
        for mk in self.click_markers:
            rig.draw_click_marker(cr, mk["x"], mk["y"], m_kind, m_col, mk["age"], mk["max_age"], m_size)

        # Crisp sticker-outlined click dot right at exact (cursor_x, cursor_y)
        # so the user always sees the exact click spot clear of Snowmei's body.
        if str(self.cfg.get("anchor", "paw")) == "paw" and m_kind != "none":
            cr.save()
            cr.set_source_rgb(0.99, 0.99, 0.98)
            cr.new_path()
            cr.arc(self.cursor_x, self.cursor_y, 7.5 * m_size, 0, math.tau)
            cr.fill()
            cr.set_source_rgb(0.06, 0.06, 0.08)
            cr.new_path()
            cr.arc(self.cursor_x, self.cursor_y, 4.8 * m_size, 0, math.tau)
            cr.fill()
            cr.restore()

        # Subtle live click-clarity ring when ring mode is selected
        if m_kind == "ring":
            r, g, b = rig.hex_rgb(m_col)
            cr.set_source_rgba(r, g, b, 0.55)
            cr.set_line_width(2.0)
            cr.new_path()
            cr.arc(self.cursor_x, self.cursor_y, 9.5 * m_size, 0, math.tau)
            cr.stroke()

        # Render full 3D-projected animated Snowmei
        scale = float(self.cfg.get("size", 108)) / 82.0
        clip_def = rig.CLIPS.get(self.clip, rig.CLIPS["idle"])
        pose = clip_def["pose"](self.clip_t)
        if self.clip in SWAT_CLIPS and self.swat_screen is not None:
            sdx = self.swat_screen[0] - self.cat_x
            sdy = self.swat_screen[1] - self.cat_y
            local_tgt = rig.screen_to_local_paw(sdx, sdy, scale, self.cat_yaw, y_target=4.0)
            # Also pass un-clamped local coordinates so the whole body lunges cleanly to the dot!
            sx, sy = sdx / max(scale, 1e-4), sdy / max(scale, 1e-4)
            rz = (4.0 * rig.CAM_COS + sy) / max(0.2, rig.CAM_SIN)
            cyw, syw = math.cos(self.cat_yaw), math.sin(self.cat_yaw)
            full_local = (sx * cyw - rz * syw, 4.0, sx * syw + rz * cyw)
            rig.apply_swat_target(pose, self.clip, self.clip_t, local_tgt, full_local=full_local)
        if self.clip != "sleep":
            pose.eye_look_x = rig.clamp((self.cursor_x - self.cat_x) / 180.0, -1.0, 1.0)
            pose.eye_look_y = rig.clamp((self.cursor_y - (self.cat_y - 42.0)) / 180.0, -1.0, 1.0)

        # Smooth cross-fade in-between animation between previous visible pose and target clip!
        if self._blend_from is not None and self._blend_dur > 0.0:
            blend_a = rig.smooth(self._blend_t / self._blend_dur)
            pose = rig.blend_pose(self._blend_from, pose, blend_a)
        if self.gl3d is not None:
            mode = str(self.cfg.get("mode", "lit"))
            sticker = bool(self.cfg.get("sticker", True))
            coat_id = str(self.cfg.get("coat", "snowmei"))
            # Markers, sprite position, and FX are composited live; they don't
            # invalidate the sprite unless the resulting pose (e.g. gaze) changes.
            key = (self.clip, coat_id, mode, sticker, _gl3d_pose_key(pose, self.cat_yaw, self.clip_t))
            if self._gl3d_surface is None:
                self._gl3d_surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, self._gl3d_size, self._gl3d_size)
            surf = self._gl3d_surface
            if key != self._gl3d_key:
                bgra = self.gl3d.render_bgra_premul(
                    pose=pose,
                    yaw=self.cat_yaw,
                    coat_id=coat_id,
                    mode=mode,
                    sticker=sticker,
                    frame_scale=1.12,
                    time_s=self.clip_t,
                )
                surf.flush()
                memoryview(surf.get_data()).cast("B")[:] = memoryview(bgra).cast("B")
                surf.mark_dirty()
                self._gl3d_key = key
                self._last_pose = rig.clone_pose(pose)
            # Align GL3D ground plane smoothly with (cat_x, cat_y)!
            draw_sz = float(self.cfg.get("size", 108)) * 1.48
            cr.save()
            cr.translate(self.cat_x - draw_sz * 0.5, self.cat_y - draw_sz * 0.65)
            cr.scale(draw_sz / self._gl3d_size, draw_sz / self._gl3d_size)
            cr.set_source_surface(surf, 0, 0)
            cr.rectangle(0, 0, self._gl3d_size, self._gl3d_size)
            cr.fill()
            cr.restore()

            # Draw crisp FX overlays (Zzz, hearts, stars, meow arc, impact rays, loading ring)
            coat = rig.COAT_BY_ID.get(coat_id, rig.COATS[0])
            def WP(pt: tuple[float, float, float]) -> tuple[float, float, float, float]:
                return rig._proj(rig._apply_root(pt, pose), self.cat_x, self.cat_y, scale, self.cat_yaw)
            rig._draw_fx(cr, pose, coat, self.cat_x, self.cat_y, scale, WP)
        else:
            self._last_pose = rig.clone_pose(pose)
            rig.draw_cat(
                cr,
                cx=self.cat_x,
                cy=self.cat_y,
                scale=scale,
                yaw=self.cat_yaw,
                pose=pose,
                coat_id=str(self.cfg.get("coat", "snowmei")),
                mode=str(self.cfg.get("mode", "lit")),
                sticker=bool(self.cfg.get("sticker", True)),
                shadow=True,
                show_bones=bool(self.cfg.get("show_bones", False)),
                disc=False,
            )

    def shutdown(self) -> None:
        self._ctl_stop.set()
        try:
            self._ctl_srv.close()
        except OSError:
            pass
        try:
            if CTL_SOCKET.exists():
                CTL_SOCKET.unlink()
        except OSError:
            pass
        if self.listener:
            self.listener.stop()
        if self.gl3d is not None:
            self.gl3d.close()
            self.gl3d = None


def send_ctl(cmd: str) -> Optional[dict[str, Any]]:
    if not CTL_SOCKET.exists():
        return None
    try:
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(0.8)
            s.connect(str(CTL_SOCKET))
            s.sendall((cmd + "\n").encode("utf-8"))
            raw = s.recv(4096).decode("utf-8", "replace")
            return json.loads(raw)
    except (OSError, json.JSONDecodeError, ValueError):
        return None


def run_self_test() -> int:
    sock = find_live_fht_socket()
    if not sock:
        print("FAIL: no live fht-compositor socket found", file=sys.stderr)
        return 1
    ipc = FhtIPC(sock)
    pos = ipc.cursor_pos()
    out = ipc.primary_output()
    ipc.close()
    from input_listener import discover_pointer_devices
    devs = discover_pointer_devices()
    print(json.dumps({
        "status": "ok",
        "socket": sock,
        "output": {"name": out[0], "size": [out[3], out[4]]},
        "cursor_position": pos,
        "clips_available": len(rig.CLIPS),
        "coats_available": len(rig.COATS),
        "pointer_devices": devs,
        "config_path": str(CONFIG_PATH),
    }, indent=2))
    return 0 if pos is not None else 1


def main() -> int:
    parser = argparse.ArgumentParser(description="Animated Snowmei desktop cursor companion for fht-compositor")
    parser.add_argument("--size", type=float, default=None, help="Override figurine size in px")
    parser.add_argument("--coat", type=str, default=None, help="Override coat preset id")
    parser.add_argument("--mode", choices=["lit", "flat"], default=None, help="Override shading mode")
    parser.add_argument("--no-input", action="store_true", help="Disable global /dev/input click/scroll listener")
    parser.add_argument("--no-sound", action="store_true", help="Mute audio for this run")
    parser.add_argument("--bones", action="store_true", help="Show skeleton bone overlay")
    parser.add_argument("--duration", type=float, default=0.0, help="Auto-exit cleanly after N seconds")
    parser.add_argument("--self-test", action="store_true", help="Verify socket, clips, pointer devices then exit")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    # Enforce a single live overlay instance across CLI, app, systemd, and fish launchers.
    import fcntl
    lock_path = Path(os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")) / "snowmei-cursor.lock"
    lock_fh = open(lock_path, "a+")
    try:
        fcntl.flock(lock_fh.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        print("Snowmei overlay is already running.", file=sys.stderr)
        return 0
    lock_fh.seek(0)
    lock_fh.truncate()
    lock_fh.write(f"{os.getpid()}\n")
    lock_fh.flush()

    sock = find_live_fht_socket()
    if not sock:
        print("Error: could not find a live fht-compositor IPC socket.", file=sys.stderr)
        return 1

    cfg = load_config()
    if args.size is not None:
        cfg["size"] = args.size
    if args.coat is not None:
        cfg["coat"] = args.coat
    if args.mode is not None:
        cfg["mode"] = args.mode
    if args.no_sound:
        cfg["sound_enabled"] = False
    if args.bones:
        cfg["show_bones"] = True

    ipc = FhtIPC(sock)
    app = Gtk.Application(application_id="dev.snowmei.cursor.overlay")
    holder: dict[str, SnowmeiOverlayWindow] = {}

    def on_activate(a: Gtk.Application) -> None:
        win = SnowmeiOverlayWindow(a, ipc, cfg, args)
        holder["win"] = win
        win.present()
        if args.duration > 0:
            GLib.timeout_add(int(args.duration * 1000), lambda: (a.quit(), False)[1])

    app.connect("activate", on_activate)
    signal.signal(signal.SIGINT, lambda *_: app.quit())
    signal.signal(signal.SIGTERM, lambda *_: app.quit())
    try:
        return app.run(None)
    finally:
        if "win" in holder:
            holder["win"].shutdown()
        ipc.close()


if __name__ == "__main__":
    raise SystemExit(main())
