#!/usr/bin/env fish
# Convenience wrapper delegating to desktop/launch.fish
set script_dir (path dirname (status -f))
exec fish "$script_dir/launch.fish" $argv
