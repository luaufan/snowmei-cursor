#!/usr/bin/env fish
# User-local installer for Snowmei Cursor (no root required).
# Usage: fish packaging/install.fish [--with-xcursor] [--enable-service] [--uninstall]

set repo_dir (path dirname (path dirname (status -f)))
set bin_dir "$HOME/.local/bin"
set app_dir "$HOME/.local/share/applications"
set icon_dir "$HOME/.local/share/icons/hicolor/256x256/apps"
set unit_dir "$HOME/.config/systemd/user"
set xcursor_dir "$HOME/.local/share/icons/Snowmei"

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
    command -q systemctl; and systemctl --user disable --now snowmei-cursor.service 2>/dev/null; or true
    rm -rf "$HOME/.local/share/snowmei-cursor" \
        "$bin_dir/snowmei-cursor" "$bin_dir/snowmei-cursor-ctl" \
        "$bin_dir/snowmei-cursor-app" "$bin_dir/snowmei-settings" \
        "$app_dir/snowmei-cursor.desktop" "$icon_dir/snowmei-cursor.png" \
        "$unit_dir/snowmei-cursor.service"
    command -q systemctl; and systemctl --user daemon-reload 2>/dev/null; or true
    echo "Removed Snowmei Cursor (config at ~/.config/snowmei-cursor kept)."
    exit 0
end

command -q cargo; or begin
    echo "Error: cargo not found." >&2
    exit 1
end
cargo build --release --workspace --locked --manifest-path "$repo_dir/Cargo.toml"; or exit 1

mkdir -p "$bin_dir" "$app_dir" "$icon_dir" "$unit_dir"
rm -rf "$HOME/.local/share/snowmei-cursor"

install -m 755 "$repo_dir/target/release/snowmei-cursor" \
    "$repo_dir/target/release/snowmei-cursor-ctl" \
    "$repo_dir/target/release/snowmei-settings" \
    "$bin_dir/"

printf '#!/usr/bin/env sh\nexec "%s/snowmei-settings" "$@"\n' "$bin_dir" > "$bin_dir/snowmei-cursor-app"
chmod 755 "$bin_dir/snowmei-cursor-app"

cp "$repo_dir/assets/snowmei_sticker_hero.png" "$icon_dir/snowmei-cursor.png"
sed "s|^Exec=.*|Exec=$bin_dir/snowmei-cursor-app|" "$repo_dir/packaging/snowmei-cursor.desktop" > "$app_dir/snowmei-cursor.desktop"
sed "s|^ExecStart=.*|ExecStart=$bin_dir/snowmei-cursor|" "$repo_dir/packaging/snowmei-cursor.service" > "$unit_dir/snowmei-cursor.service"

if test $with_xcursor -eq 1 -a -d "$repo_dir/assets/xcursor/Snowmei"
    mkdir -p "$HOME/.local/share/icons"
    rm -rf "$xcursor_dir"
    cp -r "$repo_dir/assets/xcursor/Snowmei" "$xcursor_dir"
end

command -q update-desktop-database; and update-desktop-database "$app_dir" 2>/dev/null; or true
command -q systemctl; and systemctl --user daemon-reload 2>/dev/null; or true
test $enable_service -eq 1; and systemctl --user enable --now snowmei-cursor.service

echo "Installed to $bin_dir. Run: snowmei-cursor-ctl start"
contains -- "$bin_dir" $PATH; or echo "Note: add $bin_dir to your PATH."
