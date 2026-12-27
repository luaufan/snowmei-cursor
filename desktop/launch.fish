#!/usr/bin/env fish
# Unified launcher for the Snowmei Cursor desktop app on fht-compositor.
# Usage:
#   fish desktop/launch.fish start [overlay args...]
#   fish desktop/launch.fish stop
#   fish desktop/launch.fish toggle
#   fish desktop/launch.fish app
#   fish desktop/launch.fish status
#   fish desktop/launch.fish trigger <clip>   (e.g. meow, pawRight, pawBoth, purr360, stretch, roll, spinFall, lieDown)

set script_dir (path dirname (status -f))
set overlay_py "$script_dir/snowmei_overlay.py"
set app_py "$script_dir/snowmei_app.py"
set pidfile /tmp/snowmei-overlay.pid

set cmd start
if test (count $argv) -gt 0
    set cmd $argv[1]
end

function _send_ctl --argument-names payload
    python3 -c 'import os, socket, sys
p = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "snowmei-cursor.ctl")
if not os.path.exists(p):
    sys.exit(2)
with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
    s.settimeout(0.8)
    s.connect(p)
    s.sendall((sys.argv[1] + "\n").encode())
    print(s.recv(4096).decode().strip())' $payload
end

switch $cmd
    case app
        env -u FHTC_SOCKET_PATH setsid nohup python3 $app_py >/tmp/snowmei-app.log 2>&1 &
        echo "Opened Snowmei Cursor settings app (logs: /tmp/snowmei-app.log)"
    case stop
        _send_ctl quit >/dev/null 2>&1
        if test -f $pidfile
            set pid (cat $pidfile)
            if kill -0 $pid 2>/dev/null
                kill $pid 2>/dev/null
            end
            rm -f $pidfile
        end
        pkill -TERM -u (id -u) -f "snowmei_overlay\.py" 2>/dev/null; or true
        echo "Stopped Snowmei overlay"
    case toggle
        _send_ctl toggle
        or begin
            echo "Overlay not running; starting it now."
            fish (status -f) start
        end
    case status
        _send_ctl status
        or begin
            echo "Snowmei overlay stopped"
            exit 1
        end
    case trigger
        if test (count $argv) -lt 2
            echo "Usage: fish desktop/launch.fish trigger <clip>"
            exit 1
        end
        _send_ctl "trigger $argv[2]"
    case start
        if _send_ctl status >/dev/null 2>&1
            echo "Snowmei overlay already running"
            _send_ctl status
            exit 0
        end
        set extra $argv[2..-1]
        set ls_lib /usr/lib/x86_64-linux-gnu/libgtk4-layer-shell.so.0
        if test -f $ls_lib
            env -u FHTC_SOCKET_PATH LD_PRELOAD=$ls_lib SNOWMEI_LS_PRELOADED=1 setsid nohup python3 $overlay_py $extra >/tmp/snowmei-overlay.log 2>&1 &
        else
            env -u FHTC_SOCKET_PATH setsid nohup python3 $overlay_py $extra >/tmp/snowmei-overlay.log 2>&1 &
        end
        set pid $last_pid
        echo $pid > $pidfile
        echo "Started Snowmei animated overlay (pid $pid) — logs: /tmp/snowmei-overlay.log"
    case '*'
        echo "Usage: fish desktop/launch.fish [start|stop|toggle|app|status|trigger <clip>]"
        exit 1
end
