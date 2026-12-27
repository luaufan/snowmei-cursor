#!/usr/bin/env python3
"""Command-line entry points for packaged Snowmei Cursor."""

from __future__ import annotations

import json
import os
import signal
import socket
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CTL_SOCKET = Path(os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")) / "snowmei-cursor.ctl"
PID_FILE = Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp")) / "snowmei-overlay.pid"


def _send_ctl(payload: str) -> tuple[int, str]:
    if not CTL_SOCKET.exists():
        return 2, "Snowmei overlay stopped"
    try:
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(0.8)
            s.connect(str(CTL_SOCKET))
            s.sendall((payload + "\n").encode("utf-8"))
            resp = s.recv(4096).decode("utf-8", "replace").strip()
            return 0, resp
    except OSError as exc:
        return 1, f"Control socket error: {exc}"


def _overlay_env() -> dict[str, str]:
    env = os.environ.copy()
    env.pop("FHTC_SOCKET_PATH", None)
    if not env.get("GDK_BACKEND") and env.get("WAYLAND_DISPLAY"):
        env["GDK_BACKEND"] = "wayland"
    if env.get("SNOWMEI_LS_PRELOADED") != "1" and "libgtk4-layer-shell" not in env.get("LD_PRELOAD", ""):
        for cand in (
            "/usr/lib/x86_64-linux-gnu/libgtk4-layer-shell.so.0",
            "/lib/x86_64-linux-gnu/libgtk4-layer-shell.so.0",
            "/usr/lib/libgtk4-layer-shell.so.0",
        ):
            if os.path.exists(cand):
                cur = env.get("LD_PRELOAD", "")
                env["LD_PRELOAD"] = f"{cand}:{cur}" if cur else cand
                env["SNOWMEI_LS_PRELOADED"] = "1"
                break
    return env


def run_overlay() -> None:
    """Exec the live Wayland overlay in the foreground (great for systemd --user)."""
    env = _overlay_env()
    script = str(HERE / "snowmei_overlay.py")
    os.execvpe(sys.executable, [sys.executable, script, *sys.argv[1:]], env)


def run_app() -> None:
    """Exec the GTK4 control panel."""
    env = os.environ.copy()
    env.pop("FHTC_SOCKET_PATH", None)
    if not env.get("GDK_BACKEND") and env.get("WAYLAND_DISPLAY"):
        env["GDK_BACKEND"] = "wayland"
    script = str(HERE / "snowmei_app.py")
    os.execvpe(sys.executable, [sys.executable, script, *sys.argv[1:]], env)


def run_ctl() -> None:
    """Control a running Snowmei overlay (start|stop|toggle|status|app|trigger <clip>|reload)."""
    args = sys.argv[1:]
    cmd = args[0] if args else "status"

    if cmd == "status":
        rc, out = _send_ctl("status")
        print(out)
        raise SystemExit(rc)

    if cmd == "toggle":
        rc, out = _send_ctl("toggle")
        if rc == 0:
            print(out)
            raise SystemExit(0)
        cmd = "start"
        args = ["start"]

    if cmd == "reload":
        rc, out = _send_ctl("reload")
        print(out)
        raise SystemExit(rc)

    if cmd == "trigger":
        if len(args) < 2:
            print("Usage: snowmei-cursor-ctl trigger <clip>", file=sys.stderr)
            raise SystemExit(1)
        rc, out = _send_ctl(f"trigger {args[1]}")
        print(out)
        raise SystemExit(rc)

    if cmd == "stop":
        _send_ctl("quit")
        for pf in (PID_FILE, Path("/tmp/snowmei-overlay.pid")):
            if pf.exists():
                try:
                    pid = int(pf.read_text(encoding="utf-8").strip())
                    os.kill(pid, signal.SIGTERM)
                except (OSError, ValueError):
                    pass
                try:
                    pf.unlink()
                except OSError:
                    pass
        # Sweep any stray overlay instances (e.g. started directly from the app or before lock existed)
        my_pid = os.getpid()
        for proc_dir in Path("/proc").iterdir():
            if not proc_dir.name.isdigit():
                continue
            pid = int(proc_dir.name)
            if pid == my_pid:
                continue
            try:
                cmd_raw = (proc_dir / "cmdline").read_bytes()
                if b"snowmei_overlay.py" in cmd_raw and proc_dir.stat().st_uid == os.getuid():
                    os.kill(pid, signal.SIGTERM)
            except OSError:
                pass
        print("Stopped Snowmei overlay")
        raise SystemExit(0)

    if cmd == "start":
        rc, out = _send_ctl("status")
        if rc == 0:
            print("Snowmei overlay already running")
            print(out)
            raise SystemExit(0)
        log_path = Path("/tmp/snowmei-overlay.log")
        with open(log_path, "ab") as log:
            proc = subprocess.Popen(
                [sys.executable, str(HERE / "snowmei_overlay.py"), *args[1:]],
                env=_overlay_env(),
                stdin=subprocess.DEVNULL,
                stdout=log,
                stderr=log,
                start_new_session=True,
            )
        PID_FILE.write_text(f"{proc.pid}\n", encoding="utf-8")
        print(json.dumps({"ok": True, "pid": proc.pid, "log": str(log_path)}))
        raise SystemExit(0)

    if cmd == "app":
        log_path = Path("/tmp/snowmei-app.log")
        env = os.environ.copy()
        env.pop("FHTC_SOCKET_PATH", None)
        with open(log_path, "ab") as log:
            proc = subprocess.Popen(
                [sys.executable, str(HERE / "snowmei_app.py")],
                env=env,
                stdin=subprocess.DEVNULL,
                stdout=log,
                stderr=log,
                start_new_session=True,
            )
        print(json.dumps({"ok": True, "pid": proc.pid, "log": str(log_path)}))
        raise SystemExit(0)

    print("Usage: snowmei-cursor-ctl [start|stop|toggle|status|reload|app|trigger <clip>]", file=sys.stderr)
    raise SystemExit(1)


if __name__ == "__main__":
    run_ctl()
