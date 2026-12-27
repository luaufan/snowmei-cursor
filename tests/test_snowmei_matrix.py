"""Headless checks of Snowmei's desktop animation and persistence paths."""

from copy import deepcopy
import importlib
import json
import math
import os
from pathlib import Path
import struct
import sys
import tempfile
from types import ModuleType, SimpleNamespace
import unittest
from unittest.mock import Mock, patch
import wave


def load_desktop_modules():
    """Import the production modules with only their native dependencies stubbed."""
    desktop = Path(__file__).resolve().parents[1] / "desktop"
    cairo = ModuleType("cairo")
    cairo.OPERATOR_SOURCE = 1
    cairo.OPERATOR_OVER = 2
    gi = ModuleType("gi")
    gi.require_version = Mock()
    repository = ModuleType("gi.repository")
    repository.Gtk = SimpleNamespace(ApplicationWindow=object)
    repository.Gdk = repository.GLib = repository.Gtk4LayerShell = SimpleNamespace()
    listener = ModuleType("input_listener")
    listener.PointerListener = object
    stubs = {"cairo": cairo, "gi": gi, "gi.repository": repository, "input_listener": listener}
    with (
        patch.dict(sys.modules, stubs),
        patch.object(sys, "path", [str(desktop), *sys.path]),
        patch.dict(os.environ, {"SNOWMEI_LS_PRELOADED": "1", "GDK_BACKEND": "headless"}),
    ):
        return tuple(importlib.import_module(name) for name in (
            "snowmei_rig", "snowmei_config", "snowmei_audio", "snowmei_overlay",
        ))


rig, config, audio, overlay = load_desktop_modules()


class RigTests(unittest.TestCase):
    def test_all_clips_have_valid_metadata_and_finite_geometry(self):
        looping = {"idle", "walk", "run", "sit", "loading", "sleep", "stretch", "roll", "rollUp"}
        one_shots = {
            "lieDown": "sleep", "wakeUp": "idle", "pawLeft": "idle", "pawRight": "idle",
            "pawBoth": "idle", "spinFall": "idle", "purr360": "idle", "meow": "idle",
        }
        expected = looping | one_shots.keys()
        self.assertEqual(set(rig.CLIPS), expected)
        self.assertCountEqual(rig.CLIP_ORDER, expected)

        for name, clip in rig.CLIPS.items():
            with self.subTest(clip=name):
                duration = clip["duration"]
                self.assertTrue(math.isfinite(duration) and duration > 0)
                self.assertIs(clip["loop"], name in looping)
                self.assertTrue(clip["label"].strip())
                if name in one_shots:
                    self.assertEqual(clip["next"], one_shots[name])
                if "next" in clip:
                    self.assertIn(clip["next"], rig.CLIPS)

                for step in range(65):
                    t = duration * (step / 64)
                    pose = clip["pose"](t)
                    self.assertIsInstance(pose, rig.Pose)
                    self.assertIn(pose.active_paw, ("center", "left", "right", "both"))
                    for field, value in vars(pose).items():
                        if field in ("active_paw", "tail_ground"):
                            continue
                        values = value if isinstance(value, (list, tuple)) else (value,)
                        self.assertTrue(all(map(math.isfinite, values)), f"{field} at t={t}")
                    for field in ("pelvis", "chest", "head"):
                        self.assertEqual(len(getattr(pose, field)), 3)
                    for field in ("leg_fl", "leg_fr", "leg_bl", "leg_br"):
                        self.assertEqual(len(getattr(pose, field)), 5)
                    paw = rig.paw_screen_offset(pose, 1.25, math.pi / 4)
                    self.assertTrue(all(map(math.isfinite, paw)), f"projected paw at t={t}")
                    tail = rig._compute_tail(pose, rig.COAT_BY_ID["snowmei"])
                    self.assertGreater(len(tail), 1)
                    self.assertTrue(all(all(map(math.isfinite, point)) for point in tail), f"tail at t={t}")

    def test_all_coats_have_valid_colors_and_style(self):
        ids = {"snowmei", "black", "ginger", "ragdoll", "british", "calico", "fold"}
        self.assertCountEqual([coat["id"] for coat in rig.COATS], ids)
        self.assertEqual(set(rig.COAT_BY_ID), ids)
        colors = (
            "fur", "furShade", "furHighlight", "rim", "earInner", "earOuter", "eyeOuter",
            "eyeInner", "eyeRing", "nose", "mouth", "tongue", "pad", "tailTip", "sticker", "accent",
        )
        for coat in rig.COATS:
            with self.subTest(coat=coat["id"]):
                self.assertEqual(rig.COAT_BY_ID[coat["id"]], coat)
                for key in colors:
                    self.assertRegex(coat[key], r"\A#[0-9a-fA-F]{6}\Z", key)
                self.assertEqual(len(coat["spin"]), 2)
                for color in coat["spin"]:
                    self.assertRegex(color, r"\A#[0-9a-fA-F]{6}\Z")
                if coat["pupil"] is not None:
                    self.assertRegex(coat["pupil"], r"\A#[0-9a-fA-F]{6}\Z")
                self.assertIn(coat["earStyle"], ("round", "pointy", "fold"))
                for key in ("tailRings", "speckles", "rosettes", "cheekStripes", "noseBridge"):
                    self.assertIsInstance(coat[key], bool, key)
                for key in ("eyeScale", "tailThick"):
                    self.assertTrue(math.isfinite(coat[key]) and coat[key] > 0, key)
                for key in ("label", "subtitle"):
                    self.assertTrue(coat[key].strip(), key)

    def test_scroll_rolls_pitch_in_opposite_directions_with_distinct_paws_and_tails(self):
        def at_phase(name, phase):
            clip = rig.CLIPS[name]
            return clip["pose"](clip["duration"] * phase)

        for phase in (0.125, 0.25, 0.5, 0.75, 1.0):
            with self.subTest(phase=phase):
                down, up = at_phase("roll", phase), at_phase("rollUp", phase)
                self.assertGreaterEqual(down.root_pitch, 0.0); self.assertLessEqual(down.root_pitch, math.tau)
                self.assertLessEqual(up.root_pitch, 0.0); self.assertGreaterEqual(up.root_pitch, -math.tau)
                for field in ("leg_fl", "leg_fr", "leg_bl", "leg_br"):
                    self.assertGreater(math.dist(getattr(down, field)[:3], getattr(up, field)[:3]), 0.5)
                coat = rig.COAT_BY_ID["snowmei"]
                down_tip = rig._compute_tail(down, coat)[-1][:3]
                up_tip = rig._compute_tail(up, coat)[-1][:3]
                self.assertGreater(math.dist(down_tip, up_tip), 1.0)

    def test_blend_interpolates_geometry_and_clamps_endpoints(self):
        start = rig.Pose(root_x=-4.0, head=[0.0, 30.0, 6.0], eye_open=1.0)
        end = rig.Pose(root_x=8.0, head=[2.0, 38.0, 10.0], eye_open=0.0)
        for alpha in (0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0):
            with self.subTest(alpha=alpha):
                pose = rig.blend_pose(start, end, alpha)
                self.assertAlmostEqual(pose.root_x, -4.0 + 12.0 * alpha)
                self.assertAlmostEqual(pose.eye_open, 1.0 - alpha)
                for actual, expected in zip(pose.head, (2 * alpha, 30 + 8 * alpha, 6 + 4 * alpha)):
                    self.assertAlmostEqual(actual, expected)
        for alpha, endpoint in ((-1.0, start), (2.0, end)):
            pose = rig.blend_pose(start, end, alpha)
            self.assertEqual(pose, endpoint)
            self.assertIsNot(pose.head, endpoint.head)

    def test_blend_angles_use_the_shortest_arc_across_wraps(self):
        eps = 0.08
        for start, end, arc in (
            (math.tau - eps, eps, 2 * eps), (eps, math.tau - eps, -2 * eps),
            (0.0, math.tau, 0.0), (math.tau, 0.0, 0.0), (3 * math.tau, 0.0, 0.0),
        ):
            for alpha in (0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0):
                with self.subTest(start=start, end=end, alpha=alpha):
                    a = rig.Pose(root_yaw=start, root_pitch=start, head_roll=start, tail_side=start)
                    b = rig.Pose(root_yaw=end, root_pitch=end, head_roll=end, tail_side=end)
                    pose = rig.blend_pose(a, b, alpha)
                    for field in ("root_yaw", "root_pitch", "head_roll", "tail_side"):
                        angle = getattr(pose, field)
                        self.assertAlmostEqual(math.remainder(angle - start, math.tau), arc * alpha, msg=field)

    def test_tail_side_sweeps_into_sleep_without_a_jump(self):
        lie_down = rig.CLIPS["lieDown"]
        end = rig.CLIPS["sleep"]["pose"](0.0)
        self.assertTrue(end.tail_ground)
        starts = {"idle": rig.CLIPS["idle"]["pose"](0.0), "lieDown": lie_down["pose"](lie_down["duration"])}
        for name, start in starts.items():
            with self.subTest(from_clip=name):
                self.assertGreater(abs(end.tail_side), 0.5)
                samples = [rig.blend_pose(start, end, step / 100).tail_side for step in range(101)]
                self.assertAlmostEqual(samples[0], start.tail_side)
                self.assertAlmostEqual(samples[-1], end.tail_side)
                self.assertLessEqual(abs(samples[25] - end.tail_side), abs(start.tail_side - end.tail_side))
                self.assertLessEqual(abs(samples[50] - end.tail_side), abs(start.tail_side - end.tail_side))
                sweep = end.tail_side - start.tail_side
                for previous, current in zip(samples, samples[1:]):
                    self.assertGreaterEqual((current - previous) * (1 if sweep >= 0 else -1) + 1e-12, 0.0)
                    self.assertLessEqual(abs(current - previous), max(0.05, abs(sweep) * 0.05))

    def test_swat_paw_stays_within_short_arm_reach_for_far_clicks(self):
        far_targets = [
            (0.0, 4.0, 100.0),
            (-80.0, 4.0, 80.0),
            (80.0, 4.0, 80.0),
            (0.0, 4.0, -60.0),
            (60.0, 4.0, 20.0),
            (-60.0, 4.0, 20.0),
        ]
        for clip_id in ("pawLeft", "pawRight", "pawBoth"):
            dur = rig.CLIPS[clip_id]["duration"]
            for target in far_targets:
                for step in range(25):
                    t = dur * (step / 24)
                    pose = rig.CLIPS[clip_id]["pose"](t)
                    rig.apply_swat_target(pose, clip_id, t, target, full_local=target)
                    for paw_side, name in ((-1.0, "leg_fl"), (1.0, "leg_fr")):
                        paw = getattr(pose, name)
                        shoulder = (pose.chest[0] + paw_side * 4.6, pose.chest[1] - 3.5, pose.chest[2] + 0.65)
                        dist = math.dist(paw[:3], shoulder)
                        self.assertLessEqual(
                            dist,
                            13.05,
                            f"{clip_id} {name} target={target} t={t:.3f} dist={dist:.2f} paw={paw[:3]}",
                        )
                        self.assertGreaterEqual(paw[1], 1.99)


class OverlayTests(unittest.TestCase):
    FRAME = 1 / 60
    DOT = (400.0, 300.0)

    def setUp(self):
        self.now = 100.0
        clock = SimpleNamespace(monotonic=lambda: self.now)
        patches = (patch.object(overlay, "time", clock), patch.object(overlay, "config_mtime", return_value=0.0))
        for replacement in patches:
            replacement.start()
            self.addCleanup(replacement.stop)

    def make_window(self, idle_sec=0.0, orbit_angle=None):
        window_type = overlay.SnowmeiOverlayWindow
        # Start at a known perch without opening a GTK window, input device, or socket.
        window = window_type.__new__(window_type)
        window.cfg = deepcopy(config.DEFAULTS)
        window.cfg["click_marker"] = "dot"
        window.cfg_mtime = 0.0
        window.area = SimpleNamespace(queue_draw=Mock())
        window.ipc = SimpleNamespace(cursor_pos=Mock(return_value=self.DOT))
        window.audio = SimpleNamespace(play=Mock())
        window.rng = SimpleNamespace(choice=Mock(), uniform=Mock(return_value=8.0))
        window.out_x = window.out_y = 0
        window.out_w, window.out_h = 800, 600
        window.cursor_x, window.cursor_y = window.last_cursor = self.DOT
        window.idle_sec, window.next_flourish_at = idle_sec, 8.0
        window.orbit_angle = math.atan2(-4.0, 24.0) if orbit_angle is None else orbit_angle
        window.orbit_settling = False
        scale = window.cfg["size"] / 82
        radius = (math.hypot(24.0, 4.0) if idle_sec >= 0.6 else 31.0) * scale
        window.cat_x = self.DOT[0] + radius * math.cos(window.orbit_angle)
        window.cat_y = self.DOT[1] + radius * math.sin(window.orbit_angle)
        window.cat_yaw = self.aim_yaw(window, self.DOT)
        window.clip, window.clip_t = "idle", 0.0
        window._blend_from = window._last_pose = None
        window._blend_t = window._blend_dur = 0.0
        window.ema_vx = window.ema_vy = window.ema_speed = window.stop_hold = 0.0
        window.roll_until = window.left_down_at = 0.0
        window.dragging = False
        window.shake_samples, window.click_markers = [], []
        window.swat_screen = window.listener = window.gl3d = None
        window.last_tick = window.last_cfg_check = self.now
        return window

    @staticmethod
    def aim_yaw(window, dot):
        return math.atan2(dot[0] - window.cat_x, dot[1] - window.cat_y)

    def tick(self, window):
        self.now += self.FRAME
        self.assertTrue(window.on_tick())

    def test_each_idle_flourish_eventually_lies_down_and_sleeps(self):
        for flourish in ("stretch", "meow", "purr360", "sit"):
            with self.subTest(flourish=flourish):
                window = self.make_window()
                window.rng.choice.return_value = flourish
                started = self.now
                transitions = [window.clip]
                sleep_after = window.cfg["idle_sleep_sec"]
                # Allow the longest flourish to pause the idle clock plus time to lie down.
                deadline = sleep_after + rig.CLIPS["purr360"]["duration"] + rig.CLIPS["lieDown"]["duration"] + 1
                while self.now - started < deadline:
                    self.tick(window)
                    if window.clip != transitions[-1]:
                        transitions.append(window.clip)
                    if window.clip == "sleep":
                        break

                self.assertIn(flourish, transitions, transitions)
                offered = window.rng.choice.call_args.args[0]
                self.assertIn(flourish, offered)
                self.assertEqual(transitions[-2:], ["lieDown", "sleep"], transitions)
                for _ in range(12):
                    self.tick(window)
                    self.assertEqual(window.clip, "sleep")

    def test_cursor_motion_interrupts_sleep_lie_down_and_yawn_on_the_next_tick(self):
        for starting_clip in ("sleep", "lieDown", "wakeUp"):
            for distance, gait in ((40.0, "walk"), (220.0, "run")):
                with self.subTest(starting_clip=starting_clip, distance=distance):
                    window = self.make_window(idle_sec=config.DEFAULTS["idle_sleep_sec"])
                    window.trigger_clip(starting_clip, with_sound=False, reset_idle=False)
                    window.clip_t = 0.4
                    self.tick(window)
                    self.assertEqual(window.clip, starting_clip)
                    self.assertLess(window.clip_t + self.FRAME, rig.CLIPS["wakeUp"]["duration"])
                    window._last_pose = rig.CLIPS[starting_clip]["pose"](window.clip_t)
                    start_x = window.cat_x
                    window.ipc.cursor_pos.return_value = (self.DOT[0] + distance, self.DOT[1])

                    self.tick(window)

                    self.assertEqual(window.clip, gait)
                    self.assertGreater(window.cat_x, start_x)
                    self.assertEqual(window.idle_sec, 0.0)
                    self.assertIsNotNone(window._blend_from)
                    self.assertGreater(window._blend_dur, 0.0)

    def test_click_slap_aims_forward_from_all_eight_compass_directions(self):
        # The compass vectors describe where the click is relative to the cat.
        directions = {
            "N": (0, -1), "NE": (1, -1), "E": (1, 0), "SE": (1, 1),
            "S": (0, 1), "SW": (-1, 1), "W": (-1, 0), "NW": (-1, -1),
        }
        buttons = {"left_down": "pawLeft", "right_down": "pawRight", "middle_down": "pawBoth"}
        for direction, (x, y) in directions.items():
            for button, clip in buttons.items():
                with self.subTest(direction=direction, clip=clip):
                    window = self.make_window(orbit_angle=math.atan2(-y, -x))
                    window.cat_yaw += 0.7  # Exercise the heading correction after the click.
                    window.listener = SimpleNamespace(drain=Mock(side_effect=[[button]] + [[]] * 11))
                    for _ in range(12):
                        self.tick(window)

                    self.assertEqual(window.clip, clip)
                    self.assertEqual(window.swat_screen, self.DOT)
                    marker, = window.click_markers
                    self.assertEqual((marker["x"], marker["y"]), self.DOT)
                    expected_yaw = self.aim_yaw(window, self.DOT)
                    self.assertAlmostEqual(math.remainder(window.cat_yaw - expected_yaw, math.tau), 0.0, delta=0.01)

                    # Observe the real draw path up to the final Cairo rendering calls.
                    with (
                        patch.object(rig, "draw_click_marker"),
                        patch.object(rig, "draw_cat") as draw_cat,
                        patch.object(rig, "apply_swat_target", wraps=rig.apply_swat_target) as swat,
                    ):
                        window.on_draw(window.area, Mock(), window.out_w, window.out_h)
                    self.assertGreaterEqual(swat.call_count, 1)
                    self.assertGreater(swat.call_args.kwargs["full_local"][2], 0.0)
                    pose = draw_cat.call_args.kwargs["pose"]
                    self.assertGreater(pose.root_z, 0.0)
                    self.assertEqual(pose.active_paw, {"pawLeft": "left", "pawRight": "right", "pawBoth": "both"}[clip])


class PersistenceTests(unittest.TestCase):
    def test_config_deep_merge_preserves_siblings_and_round_trips(self):
        defaults = deepcopy(config.DEFAULTS)
        overrides = {"size": 128, "marker_color": "#123abc", "moves": {"idle_sleep": False}}
        expected = deepcopy(defaults)
        expected.update(size=128, marker_color="#123abc")
        expected["moves"]["idle_sleep"] = False
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp) / "snowmei-cursor"
            path = directory / "config.json"
            with patch.multiple(config, CONFIG_DIR=directory, CONFIG_PATH=path):
                self.assertEqual(config.load_config(), defaults)
                config.save_config(overrides)
                self.assertEqual(json.loads(path.read_text(encoding="utf-8")), overrides)
                merged = config.load_config()
                self.assertEqual(merged, expected)
                self.assertEqual(config.DEFAULTS, defaults)

                merged["moves"]["scroll_roll"] = False
                merged["sound_volume"] = 0.25
                config.save_config(merged)
                self.assertEqual(config.load_config(), merged)
                self.assertGreater(config.config_mtime(), 0.0)
                self.assertFalse(path.with_suffix(".json.tmp").exists())

    def test_all_sounds_generate_valid_mono_wavs_without_clipping(self):
        sounds = {"meow", "swat", "purr", "tumble", "roll", "yawn"}
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp) / "sounds"
            with patch.object(audio, "SOUND_DIR", directory):
                pack = audio.ensure_sound_pack()
            self.assertEqual(set(pack), sounds)

            for name, path in pack.items():
                with self.subTest(sound=name):
                    self.assertIn(name, path.name); self.assertEqual(path.parent, directory)
                    with wave.open(str(path), "rb") as wav:
                        self.assertEqual(wav.getnchannels(), 1)
                        self.assertEqual(wav.getsampwidth(), 2)
                        self.assertEqual(wav.getframerate(), 44100)
                        self.assertEqual(wav.getcomptype(), "NONE")
                        frames = wav.getnframes()
                        self.assertGreater(frames, 0)
                        pcm = wav.readframes(frames)
                    self.assertEqual(len(pcm), frames * 2)
                    peak = max(abs(sample) for (sample,) in struct.iter_unpack("<h", pcm)) / 32767
                    self.assertGreater(peak, 0.0, "silent WAV")
                    self.assertLessEqual(peak, 0.99, "WAV exceeds peak headroom")


if __name__ == "__main__":
    unittest.main()
