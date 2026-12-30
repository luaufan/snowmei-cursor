#!/usr/bin/env fish
# Build a rootless Debian/Ubuntu .deb package for the Rust binaries.
# Output: dist/snowmei-cursor_<version>_<arch>.deb
# Usage: fish packaging/build_deb.fish

set repo_dir (path dirname (path dirname (status -f)))
set pkg snowmei-cursor
set ver (awk -F'"' '/^version[[:space:]]*=/{print $2; exit}' "$repo_dir/Cargo.toml")
set arch (dpkg --print-architecture)
set stage "$repo_dir/build/deb-stage"
set out "$repo_dir/dist/"$pkg"_"$ver"_"$arch".deb"

cargo build --release --workspace --locked --manifest-path "$repo_dir/Cargo.toml"; or exit 1

rm -rf "$stage"
mkdir -p "$repo_dir/dist" \
    "$stage/DEBIAN" \
    "$stage/usr/bin" \
    "$stage/usr/share/applications" \
    "$stage/usr/share/icons/hicolor/256x256/apps" \
    "$stage/usr/lib/systemd/user"

install -m 755 "$repo_dir/target/release/snowmei-cursor" "$stage/usr/bin/snowmei-cursor"
install -m 755 "$repo_dir/target/release/snowmei-cursor-ctl" "$stage/usr/bin/snowmei-cursor-ctl"
install -m 755 "$repo_dir/target/release/snowmei-settings" "$stage/usr/bin/snowmei-settings"

printf '#!/usr/bin/env sh\nexec /usr/bin/snowmei-settings "$@"\n' > "$stage/usr/bin/snowmei-cursor-app"
chmod 755 "$stage/usr/bin/snowmei-cursor-app"

cp "$repo_dir/assets/snowmei_sticker_hero.png" "$stage/usr/share/icons/hicolor/256x256/apps/$pkg.png"
cp "$repo_dir/packaging/snowmei-cursor.desktop" "$stage/usr/share/applications/$pkg.desktop"
sed "s|^ExecStart=.*|ExecStart=/usr/bin/snowmei-cursor|" "$repo_dir/packaging/snowmei-cursor.service" > "$stage/usr/lib/systemd/user/$pkg.service"

if test -d "$repo_dir/assets/xcursor/Snowmei"
    mkdir -p "$stage/usr/share/icons"
    cp -r "$repo_dir/assets/xcursor/Snowmei" "$stage/usr/share/icons/Snowmei"
end

set control "Package: $pkg
Version: $ver
Section: x11
Priority: optional
Architecture: $arch
Maintainer: luaufan <cyclic@luau.software>
Depends: libc6, libgtk-4-1, libgtk4-layer-shell0, libcairo2, libegl1, libgles2, libfontconfig1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0
Recommends: pipewire-bin
Homepage: https://github.com/luaufan/snowmei-cursor
Description: Animated 3D SDF Snowmei desktop cursor for Wayland
 Native Rust click-through Wayland layer-shell desktop pet and GPUI settings
 app supporting fht-compositor, Hyprland, Sway, Niri, and other wlroots
 compositors.
"
printf "%s" "$control" > "$stage/DEBIAN/control"

dpkg-deb --build --root-owner-group "$stage" "$out"
echo "Built $out"
