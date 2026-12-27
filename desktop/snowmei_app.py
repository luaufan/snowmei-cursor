#!/usr/bin/env python3
"""Native GTK4 Control Panel for the Snowmei desktop cursor app.

Gives live animated preview, coat switcher, size/offset/shading/sticker controls,
click-marker customization, PipeWire sound controls, per-move toggles, and
one-click Start/Stop/Pause/Trigger buttons synced live with the desktop overlay.
"""

from __future__ import annotations

import ctypes
import json
import os
import signal
import socket
import subprocess
import sys
import time
from pathlib import Path
from typing import Any, Optional

if not os.environ.get("GDK_BACKEND") and os.environ.get("WAYLAND_DISPLAY"):
    os.environ["GDK_BACKEND"] = "wayland"

sys.path.insert(0, str(Path(__file__).resolve().parent))

import cairo
import gi

gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk

import snowmei_rig as rig
from snowmei_audio import SnowmeiAudio
from snowmei_config import CONFIG_PATH, CTL_SOCKET, load_config, save_config

HERE = Path(__file__).resolve().parent


def ctl_send(cmd: str) -> Optional[dict[str, Any]]:
    if not CTL_SOCKET.exists():
        return None
    try:
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(0.5)
            s.connect(str(CTL_SOCKET))
            s.sendall((cmd + "\n").encode("utf-8"))
            raw = s.recv(4096).decode("utf-8", "replace")
            return json.loads(raw)
    except (OSError, json.JSONDecodeError, ValueError):
        return None


class SnowmeiAppWindow(Gtk.ApplicationWindow):
    def __init__(self, app: Gtk.Application) -> None:
        super().__init__(application=app, title="Snowmei Cursor")
        self.set_default_size(760, 680)
        self.cfg = load_config()
        self.audio = SnowmeiAudio()
        self.preview_clip = "idle"
        self.preview_t = 0.0
        self.last_tick = time.monotonic()
        self._preview_closed = False
        self._preview_renderer = None
        self._preview_buffer = None

        root = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=18)
        root.set_margin_top(18)
        root.set_margin_bottom(18)
        root.set_margin_start(18)
        root.set_margin_end(18)
        self.set_child(root)

        # Left column: live Snowmei preview + overlay controls + quick move triggers
        left = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        left.set_size_request(290, -1)
        root.append(left)

        preview_frame = Gtk.Frame()
        self.preview = Gtk.DrawingArea()
        self.preview.set_content_width(280)
        self.preview.set_content_height(260)
        self.preview.set_draw_func(self.on_draw_preview)
        preview_frame.set_child(self.preview)
        left.append(preview_frame)

        self.status_lbl = Gtk.Label(label="Checking overlay…")
        self.status_lbl.set_xalign(0.0)
        left.append(self.status_lbl)

        ctl_row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        self.btn_start = Gtk.Button(label="Start")
        self.btn_start.connect("clicked", self.on_start)
        self.btn_pause = Gtk.Button(label="Pause")
        self.btn_pause.connect("clicked", self.on_toggle_pause)
        self.btn_stop = Gtk.Button(label="Stop")
        self.btn_stop.connect("clicked", self.on_stop)
        for b in (self.btn_start, self.btn_pause, self.btn_stop):
            b.set_hexpand(True)
            ctl_row.append(b)
        left.append(ctl_row)

        trig_lbl = Gtk.Label(label="Try a move on your desktop")
        trig_lbl.set_xalign(0.0)
        trig_lbl.add_css_class("heading")
        left.append(trig_lbl)

        trig_grid = Gtk.FlowBox()
        trig_grid.set_max_children_per_line(3)
        trig_grid.set_selection_mode(Gtk.SelectionMode.NONE)
        trig_grid.set_row_spacing(6)
        trig_grid.set_column_spacing(6)
        for cid, label in (
            ("pawRight", "Paw swat"),
            ("pawBoth", "Both paws"),
            ("meow", "Meow"),
            ("purr360", "Purr 360°"),
            ("stretch", "Stretch"),
            ("roll", "Roll down"),
            ("rollUp", "Roll up"),
            ("spinFall", "Spin & fall"),
            ("lieDown", "Nap"),
            ("loading", "Loading"),
        ):
            b = Gtk.Button(label=label)
            b.connect("clicked", lambda _btn, cid=cid: self.on_trigger(cid))
            trig_grid.append(b)
        left.append(trig_grid)

        # Hotkey tip
        tip = Gtk.Label(label="fht-compositor hotkey snippet:\nMod+Alt+C = \"fish .../desktop/launch.fish toggle\"")
        tip.set_wrap(True)
        tip.set_xalign(0.0)
        tip.add_css_class("dim-label")
        tip.set_selectable(True)
        left.append(tip)

        # Right column: scrollable settings notebook
        scroll = Gtk.ScrolledWindow()
        scroll.set_hexpand(True)
        scroll.set_vexpand(True)
        root.append(scroll)

        form = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=14)
        form.set_margin_end(6)
        scroll.set_child(form)

        # Coat selector
        form.append(self._section_label("Coat / Character"))
        coat_model = Gtk.StringList.new([f"{c['label']} ({c['subtitle']})" for c in rig.COATS])
        self.coat_dd = Gtk.DropDown(model=coat_model)
        ids = [c["id"] for c in rig.COATS]
        self.coat_dd.set_selected(ids.index(self.cfg["coat"]) if self.cfg["coat"] in ids else 0)
        self.coat_dd.connect("notify::selected", self.on_coat_changed)
        form.append(self.coat_dd)

        # Size & offsets
        form.append(self._section_label("Appearance, Alignment & Speed"))
        align_row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=10)
        anc_opts = [("paw", "Paw tip at cursor"), ("beside", "Beside cursor")]
        self.anc_dd = Gtk.DropDown(model=Gtk.StringList.new([l for _, l in anc_opts]))
        anc_ids = [k for k, _ in anc_opts]
        self.anc_dd.set_selected(anc_ids.index(self.cfg.get("anchor", "paw")) if self.cfg.get("anchor", "paw") in anc_ids else 0)
        self.anc_dd.connect("notify::selected", lambda dd, _p: self._set("anchor", anc_ids[dd.get_selected()]))
        self.anc_dd.set_hexpand(True)
        align_row.append(self.anc_dd)

        fm_opts = [("instant", "Instant follow"), ("snappy", "Snappy"), ("relaxed", "Relaxed")]
        self.fm_dd = Gtk.DropDown(model=Gtk.StringList.new([l for _, l in fm_opts]))
        fm_ids = [k for k, _ in fm_opts]
        self.fm_dd.set_selected(fm_ids.index(self.cfg.get("follow_mode", "instant")) if self.cfg.get("follow_mode", "instant") in fm_ids else 0)
        self.fm_dd.connect("notify::selected", lambda dd, _p: self._set("follow_mode", fm_ids[dd.get_selected()]))
        align_row.append(self.fm_dd)
        form.append(align_row)

        form.append(self._slider_row("Size (px)", 48, 180, 2, self.cfg["size"], lambda v: self._set("size", int(v))))
        form.append(self._slider_row("Offset X", -140, 140, 2, self.cfg["offset_x"], lambda v: self._set("offset_x", int(v))))
        form.append(self._slider_row("Offset Y", -140, 140, 2, self.cfg["offset_y"], lambda v: self._set("offset_y", int(v))))

        toggles_row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=12)
        self.chk_flat = Gtk.CheckButton(label="Flat shading")
        self.chk_flat.set_active(self.cfg["mode"] == "flat")
        self.chk_flat.connect("toggled", lambda b: self._set("mode", "flat" if b.get_active() else "lit"))
        self.chk_sticker = Gtk.CheckButton(label="Sticker outline")
        self.chk_sticker.set_active(bool(self.cfg["sticker"]))
        self.chk_sticker.connect("toggled", lambda b: self._set("sticker", b.get_active()))
        self.chk_bones = Gtk.CheckButton(label="Show bones")
        self.chk_bones.set_active(bool(self.cfg["show_bones"]))
        self.chk_bones.connect("toggled", lambda b: self._set("show_bones", b.get_active()))
        for w in (self.chk_flat, self.chk_sticker, self.chk_bones):
            toggles_row.append(w)
        form.append(toggles_row)

        # Click clarity marker
        form.append(self._section_label("Click Pointer Clarity"))
        mk_row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=10)
        mk_opts = [("paw", "Paw print"), ("dot", "Dot"), ("ring", "Ring"), ("none", "Off")]
        self.mk_dd = Gtk.DropDown(model=Gtk.StringList.new([l for _, l in mk_opts]))
        mk_ids = [k for k, _ in mk_opts]
        self.mk_dd.set_selected(mk_ids.index(self.cfg["click_marker"]) if self.cfg["click_marker"] in mk_ids else 0)
        self.mk_dd.connect("notify::selected", lambda dd, _p: self._set("click_marker", mk_ids[dd.get_selected()]))
        self.mk_dd.set_hexpand(True)
        mk_row.append(self.mk_dd)

        col_opts = [("#e9b53a", "Amber"), ("#7ea2bf", "Ice"), ("#18181b", "Charcoal"), ("#e06c7f", "Rose")]
        self.col_dd = Gtk.DropDown(model=Gtk.StringList.new([l for _, l in col_opts]))
        col_ids = [k for k, _ in col_opts]
        self.col_dd.set_selected(col_ids.index(self.cfg["marker_color"]) if self.cfg["marker_color"] in col_ids else 0)
        self.col_dd.connect("notify::selected", lambda dd, _p: self._set("marker_color", col_ids[dd.get_selected()]))
        mk_row.append(self.col_dd)
        form.append(mk_row)

        # Sound controls
        form.append(self._section_label("Sounds"))
        snd_row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=10)
        self.chk_sound = Gtk.CheckButton(label="Enable sounds")
        self.chk_sound.set_active(bool(self.cfg["sound_enabled"]))
        self.chk_sound.connect("toggled", lambda b: self._set("sound_enabled", b.get_active()))
        snd_row.append(self.chk_sound)
        b_meow = Gtk.Button(label="Test meow")
        b_meow.connect("clicked", lambda _b: self.audio.play("meow", self.cfg["sound_volume"], True))
        b_purr = Gtk.Button(label="Test purr")
        b_purr.connect("clicked", lambda _b: self.audio.play("purr", self.cfg["sound_volume"], True))
        snd_row.append(b_meow)
        snd_row.append(b_purr)
        form.append(snd_row)
        form.append(self._slider_row("Volume %", 0, 100, 5, int(self.cfg["sound_volume"] * 100), lambda v: self._set("sound_volume", round(v / 100.0, 2))))

        # Moves toggles
        form.append(self._section_label("Enabled Moves"))
        mv_grid = Gtk.Grid(column_spacing=18, row_spacing=6)
        mv_defs = [
            ("walk_run", "Walk & run"),
            ("click_swat", "Click swat"),
            ("drag_hold", "Drag hold-on"),
            ("scroll_roll", "Scroll roll"),
            ("shake_tumble", "Shake tumble"),
            ("idle_sleep", "Idle sleep (Zzz)"),
            ("idle_flourish", "Idle flourishes"),
        ]
        for idx, (key, label) in enumerate(mv_defs):
            cb = Gtk.CheckButton(label=label)
            cb.set_active(bool(self.cfg["moves"].get(key, True)))
            cb.connect("toggled", lambda b, k=key: self._set_move(k, b.get_active()))
            mv_grid.attach(cb, idx % 2, idx // 2, 1, 1)
        form.append(mv_grid)

        form.append(self._slider_row("Sleep after (s)", 6, 120, 2, int(self.cfg["idle_sleep_sec"]), lambda v: self._set("idle_sleep_sec", float(v))))

        self.connect("unrealize", self._on_preview_close)
        self.connect("destroy", self._on_preview_close)
        try:
            from snowmei_gl3d import SnowmeiGL3DRenderer

            self._preview_renderer = SnowmeiGL3DRenderer(320, 320)
        except Exception as exc:
            print(f"[snowmei-app] GL3D preview unavailable, using Cairo: {exc}", file=sys.stderr)

        GLib.timeout_add(33, self.on_tick)
        GLib.timeout_add(1000, self.refresh_status)
        self.refresh_status()

    def _section_label(self, text: str) -> Gtk.Label:
        l = Gtk.Label(label=text)
        l.set_xalign(0.0)
        l.add_css_class("heading")
        return l

    def _slider_row(self, title: str, lo: float, hi: float, step: float, val: float, cb) -> Gtk.Box:
        row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=10)
        lbl = Gtk.Label(label=title)
        lbl.set_size_request(112, -1)
        lbl.set_xalign(0.0)
        sc = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, lo, hi, step)
        sc.set_value(val)
        sc.set_draw_value(True)
        sc.set_hexpand(True)
        sc.connect("value-changed", lambda s: cb(s.get_value()))
        row.append(lbl)
        row.append(sc)
        return row

    def _save_and_push(self) -> None:
        save_config(self.cfg)
        ctl_send("reload")

    def _set(self, key: str, value: Any) -> None:
        self.cfg[key] = value
        self._save_and_push()

    def _set_move(self, key: str, enabled: bool) -> None:
        self.cfg.setdefault("moves", {})[key] = enabled
        self._save_and_push()

    def on_coat_changed(self, dd: Gtk.DropDown, _p: object) -> None:
        idx = dd.get_selected()
        if 0 <= idx < len(rig.COATS):
            self._set("coat", rig.COATS[idx]["id"])

    def on_trigger(self, cid: str) -> None:
        self.preview_clip = cid
        self.preview_t = 0.0
        resp = ctl_send(f"trigger {cid}")
        if not resp:
            if cid == "meow":
                self.audio.play("meow", self.cfg["sound_volume"], self.cfg["sound_enabled"])
            elif cid == "purr360":
                self.audio.play("purr", self.cfg["sound_volume"], self.cfg["sound_enabled"])
            elif cid in ("pawRight", "pawBoth"):
                self.audio.play("swat", self.cfg["sound_volume"], self.cfg["sound_enabled"])

    def on_start(self, _b: Gtk.Button) -> None:
        if ctl_send("status"):
            return
        env = os.environ.copy()
        env.pop("FHTC_SOCKET_PATH", None)
        subprocess.Popen(
            [sys.executable, str(HERE / "snowmei_overlay.py")],
            env=env,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            start_new_session=True,
        )
        GLib.timeout_add(700, self.refresh_status)

    def on_stop(self, _b: Gtk.Button) -> None:
        ctl_send("quit")
        my_pid = os.getpid()
        for proc_dir in Path("/proc").iterdir():
            if not proc_dir.name.isdigit() or int(proc_dir.name) == my_pid:
                continue
            try:
                if b"snowmei_overlay.py" in (proc_dir / "cmdline").read_bytes() and proc_dir.stat().st_uid == os.getuid():
                    os.kill(int(proc_dir.name), signal.SIGTERM)
            except OSError:
                pass
        GLib.timeout_add(400, self.refresh_status)

    def on_toggle_pause(self, _b: Gtk.Button) -> None:
        resp = ctl_send("toggle")
        if resp and "paused" in resp:
            self.cfg["paused"] = bool(resp["paused"])
        else:
            self._set("paused", not self.cfg.get("paused"))
        self.refresh_status()

    def refresh_status(self) -> bool:
        if self._preview_closed:
            return False
        st = ctl_send("status")
        if st and st.get("ok"):
            state_txt = "Paused" if st.get("paused") else f"Running ({st.get('clip')})"
            inp_txt = "clicks/scroll active" if st.get("global_input") else "motion only"
            self.status_lbl.set_text(f"Overlay: {state_txt} · {st.get('output')} · {inp_txt}")
            self.btn_pause.set_label("Resume" if st.get("paused") else "Pause")
        else:
            self.status_lbl.set_text("Overlay: stopped (press Start to launch on fht-compositor)")
            self.btn_pause.set_label("Pause")
        return True

    def on_tick(self) -> bool:
        if self._preview_closed:
            return False
        now = time.monotonic()
        dt = min(0.06, max(0.001, now - self.last_tick))
        self.last_tick = now
        clip_def = rig.CLIPS.get(self.preview_clip, rig.CLIPS["idle"])
        self.preview_t += dt
        if not clip_def["loop"] and self.preview_t >= clip_def["duration"]:
            self.preview_clip = clip_def.get("next", "idle")
            self.preview_t = 0.0
        elif clip_def["loop"]:
            self.preview_t %= clip_def["duration"]
        self.preview.queue_draw()
        return True

    def _close_preview_renderer(self) -> None:
        renderer = self._preview_renderer
        self._preview_renderer = None
        self._preview_buffer = None
        if renderer is not None:
            # The renderer's close() needs pointer-sized EGL handles on 64-bit systems.
            renderer._egl.eglDestroyContext.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
            renderer._egl.eglDestroySurface.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
            renderer._egl.eglTerminate.argtypes = [ctypes.c_void_p]
            renderer.close()

    def _on_preview_close(self, _window: Gtk.Window) -> None:
        self._preview_closed = True
        self._close_preview_renderer()

    def on_draw_preview(self, _area: Gtk.DrawingArea, cr: cairo.Context, w: int, h: int) -> None:
        cr.set_source_rgb(0.92, 0.92, 0.915)
        cr.paint()
        clip_def = rig.CLIPS.get(self.preview_clip, rig.CLIPS["idle"])
        pose = clip_def["pose"](self.preview_t)
        yaw = -0.85 if self.preview_clip in ("walk", "run", "stretch", "roll", "rollUp") else -0.16
        cx, cy = w * 0.5, h * 0.74
        draw_size = min(w, h)
        scale = draw_size / 136.0
        coat_id = str(self.cfg.get("coat", "snowmei"))
        mode = str(self.cfg.get("mode", "lit"))
        sticker = bool(self.cfg.get("sticker", True))
        show_bones = bool(self.cfg.get("show_bones", False))

        renderer = self._preview_renderer
        if renderer is not None:
            try:
                # Keep a fresh, writable buffer alive for each Cairo surface.
                self._preview_buffer = renderer.render_bgra_premul(
                    pose=pose, yaw=yaw, coat_id=coat_id, mode=mode, sticker=sticker,
                    frame_scale=1.12, time_s=self.preview_t,
                )
                surface = cairo.ImageSurface.create_for_data(
                    self._preview_buffer, cairo.FORMAT_ARGB32,
                    renderer.width, renderer.height, renderer.width * 4,
                )
            except Exception as exc:
                print(f"[snowmei-app] GL3D preview failed, using Cairo: {exc}", file=sys.stderr)
                self._close_preview_renderer()
            else:
                cr.save()
                cr.translate(cx - draw_size * 0.5, cy - draw_size * 0.65)
                cr.scale(draw_size / renderer.width, draw_size / renderer.height)
                cr.set_source_surface(surface, 0, 0)
                cr.paint()
                cr.restore()

                coat = rig.COAT_BY_ID.get(coat_id, rig.COATS[0])

                def project(pt: tuple[float, float, float]) -> tuple[float, float, float, float]:
                    return rig._proj(rig._apply_root(pt, pose), cx, cy, scale, yaw)

                if show_bones:
                    tail = [(project((x, y, z)), r, f) for x, y, z, r, f in rig._compute_tail(pose, coat)]
                    rig._draw_bones(cr, pose, tail, project)
                rig._draw_fx(cr, pose, coat, cx, cy, scale, project)
                return

        rig.draw_cat(
            cr,
            cx=cx,
            cy=cy,
            scale=scale,
            yaw=yaw,
            pose=pose,
            coat_id=coat_id,
            mode=mode,
            sticker=sticker,
            shadow=True,
            show_bones=show_bones,
            disc=True,
        )


def main() -> int:
    app = Gtk.Application(application_id="dev.snowmei.cursor.app")
    app.connect("activate", lambda a: SnowmeiAppWindow(a).present())
    signal.signal(signal.SIGINT, lambda *_: app.quit())
    return app.run(None)


if __name__ == "__main__":
    raise SystemExit(main())
