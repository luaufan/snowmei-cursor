#!/usr/bin/env fish
# Launch, stop, or inspect the Snowmei click-through overlay on fht-compositor.
# Usage:
#   fish desktop/launch_overlay.fish start [--size 96] [--mode sprite|procedural] [--cursor-ring]
#   fish desktop/launch_overlay.fish stop
#   fish desktop/launch_overlay.fish status

set script_dir (path dirname (status -f))
set overlay_py "$script_dir/snowmei_overlay.py"
set pidfile /tmp/snowmei-overlay.pid

set cmd start
if test (count $argv) -gt 0
    set cmd $argv[1]
end

switch $cmd
    case stop
        if test -f $pidfile
            set pid (cat $pidfile)
            if kill -0 $pid 2>/dev/null
                kill $pid
                echo "Stopped Snowmei overlay (pid $pid)"
            end
            rm -f $pidfile
        else
            echo "Snowmei overlay is not running"
        end
    case status
        if test -f $pidfile
            set pid (cat $pidfile)
            if kill -0 $pid 2>/dev/null
                echo "Snowmei overlay running (pid $pid)"
                exit 0
            end
        end
        echo "Snowmei overlay stopped"
        exit 1
    case start
        if test -f $pidfile
            set old (cat $pidfile)
            if kill -0 $old 2>/dev/null
                echo "Snowmei overlay already running (pid $old)"
                exit 0
            end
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
        echo "Started Snowmei overlay (pid $pid) — logs: /tmp/snowmei-overlay.log"
    case '*'
        echo "Usage: fish desktop/launch_overlay.fish [start|stop|status] [overlay args...]"
        exit 1
end
