#!/usr/bin/env fish
# User-local installer for Snowmei Cursor (no root required).
# Builds the native Rust binaries with Cargo and installs them into ~/.local/bin.
# Usage:
#   fish packaging/install.fish                  # build & install binaries, desktop entry, icon, systemd unit
#   fish packaging/install.fish --with-xcursor   # also install the optional Snowmei XCursor theme
#   fish packaging/install.fish --enable-service # also enable & start systemd --user unit
#   fish packaging/install.fish --uninstall      # remove user-local installation

set repo_dir (path dirname (path dirname (status -f)))
set share_dir "$HOME/.local/share/snowmei-cursor"
set bin_dir "$HOME/.local/bin"
set app_dir "$HOME/.local/share/applications"
set icon_dir "$HOME/.local/share/icons/hicolor/256x256/apps"
set xcursor_dst "$HOME/.local/share/icons/Snowmei"
set unit_dir "$HOME/.config/systemd/user"

set with_xcursor 0
set enable_service 0
set uninstall 0
for arg in $argv
    switch $arg
        case --with-xcursor
            set with_xcursor 1
        case --enable-service
            set enable_service 1
        case --uninstall
            set uninstall 1
        case -h --help
            echo "Usage: fish packaging/install.fish [--with-xcursor] [--enable-service] [--uninstall]"
            exit 0
        case '*'
            echo "Unknown option: $arg" >&2
            exit 1
    end
end

if test $uninstall -eq 1
    systemctl --user disable --now snowmei-cursor.service 2>/dev/null; or true
    rm -rf "$share_dir"
    rm -f "$bin_dir/snowmei-cursor" "$bin_dir/snowmei-cursor-app" "$bin_dir/snowmei-cursor-ctl" "$bin_dir/snowmei-settings"
    rm -f "$app_dir/snowmei-cursor.desktop"
    rm -f "$icon_dir/snowmei-cursor.png"
    rm -f "$unit_dir/snowmei-cursor.service"
    systemctl --user daemon-reload 2>/dev/null; or true
    echo "Uninstalled Snowmei Cursor (user config at ~/.config/snowmei-cursor kept intact)."
    exit 0
end

if not command -q cargo
    echo "Error: cargo is required to build Snowmei Cursor." >&2
    exit 1
end

cargo build --release --workspace --locked --manifest-path "$repo_dir/Cargo.toml"; or exit 1

mkdir -p "$bin_dir" "$app_dir" "$icon_dir" "$unit_dir"
rm -rf "$share_dir"

install -m 755 "$repo_dir/target/release/snowmei-cursor" "$bin_dir/snowmei-cursor"
install -m 755 "$repo_dir/target/release/snowmei-cursor-ctl" "$bin_dir/snowmei-cursor-ctl"
install -m 755 "$repo_dir/target/release/snowmei-settings" "$bin_dir/snowmei-settings"

printf '#!/usr/bin/env sh\nexec "%s/snowmei-settings" "$@"\n' "$bin_dir" > "$bin_dir/snowmei-cursor-app"
chmod 755 "$bin_dir/snowmei-cursor-app"

cp "$repo_dir/assets/snowmei_sticker_hero.png" "$icon_dir/snowmei-cursor.png"
sed "s|^Exec=.*|Exec=$bin_dir/snowmei-cursor-app|" "$repo_dir/packaging/snowmei-cursor.desktop" > "$app_dir/snowmei-cursor.desktop"
sed "s|^ExecStart=.*|ExecStart=$bin_dir/snowmei-cursor|" "$repo_dir/packaging/snowmei-cursor.service" > "$unit_dir/snowmei-cursor.service"

if test $with_xcursor -eq 1
    if test -d "$repo_dir/assets/xcursor/Snowmei"
        mkdir -p "$HOME/.local/share/icons"
        rm -rf "$xcursor_dst"
        cp -r "$repo_dir/assets/xcursor/Snowmei" "$xcursor_dst"
        echo "Installed optional XCursor theme to $xcursor_dst"
    else
        echo "Warning: assets/xcursor/Snowmei missing; skipping XCursor theme."
    end
end

if command -q update-desktop-database
    update-desktop-database "$app_dir" 2>/dev/null; or true
end
if command -q systemctl
    systemctl --user daemon-reload 2>/dev/null; or true
end

if test $enable_service -eq 1
    systemctl --user enable --now snowmei-cursor.service
end

echo "Installed Snowmei Cursor (Rust) to $bin_dir"
echo "Commands: snowmei-cursor-ctl [start|stop|toggle|status|app|trigger <clip>]"
echo "Desktop launcher: $app_dir/snowmei-cursor.desktop"
echo "Systemd user unit: $unit_dir/snowmei-cursor.service"
