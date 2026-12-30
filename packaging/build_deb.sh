#!/usr/bin/env sh
# Build a rootless Debian/Ubuntu .deb package for the Rust binaries.
# Output: dist/snowmei-cursor_<version>_<arch>.deb
#
# Usage: sh packaging/build_deb.sh

set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_DIR=$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)
PKG="snowmei-cursor"
VER=$(awk -F'"' '/^version[[:space:]]*=/{print $2; exit}' "$REPO_DIR/Cargo.toml")
ARCH=$(dpkg --print-architecture)
STAGE="$REPO_DIR/build/deb-stage"
OUT="$REPO_DIR/dist/${PKG}_${VER}_${ARCH}.deb"

cargo build --release --workspace --locked --manifest-path "$REPO_DIR/Cargo.toml"

rm -rf "$STAGE"
mkdir -p "$REPO_DIR/dist" \
    "$STAGE/DEBIAN" \
    "$STAGE/usr/bin" \
    "$STAGE/usr/share/applications" \
    "$STAGE/usr/share/icons/hicolor/256x256/apps" \
    "$STAGE/usr/lib/systemd/user"

install -m 755 "$REPO_DIR/target/release/snowmei-cursor" "$STAGE/usr/bin/snowmei-cursor"
install -m 755 "$REPO_DIR/target/release/snowmei-cursor-ctl" "$STAGE/usr/bin/snowmei-cursor-ctl"
install -m 755 "$REPO_DIR/target/release/snowmei-settings" "$STAGE/usr/bin/snowmei-settings"

cat > "$STAGE/usr/bin/snowmei-cursor-app" <<EOF
#!/usr/bin/env sh
exec /usr/bin/snowmei-settings "\$@"
EOF
chmod 755 "$STAGE/usr/bin/snowmei-cursor-app"

cp "$REPO_DIR/assets/snowmei_sticker_hero.png" "$STAGE/usr/share/icons/hicolor/256x256/apps/$PKG.png"
cp "$REPO_DIR/packaging/snowmei-cursor.desktop" "$STAGE/usr/share/applications/$PKG.desktop"
sed "s|^ExecStart=.*|ExecStart=/usr/bin/snowmei-cursor|" "$REPO_DIR/packaging/snowmei-cursor.service" > "$STAGE/usr/lib/systemd/user/$PKG.service"

if [ -d "$REPO_DIR/assets/xcursor/Snowmei" ]; then
    mkdir -p "$STAGE/usr/share/icons"
    cp -r "$REPO_DIR/assets/xcursor/Snowmei" "$STAGE/usr/share/icons/Snowmei"
fi

cat > "$STAGE/DEBIAN/control" <<EOF
Package: $PKG
Version: $VER
Section: x11
Priority: optional
Architecture: $ARCH
Maintainer: luaufan <cyclic@luau.software>
Depends: libc6, libgtk-4-1, libgtk4-layer-shell0, libcairo2, libegl1, libgles2, libfontconfig1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0
Recommends: pipewire-bin
Homepage: https://github.com/luaufan/snowmei-cursor
Description: Animated 3D SDF Snowmei desktop cursor for Wayland
 Native Rust click-through Wayland layer-shell desktop pet and GPUI settings
 app supporting fht-compositor, Hyprland, Sway, Niri, and other wlroots
 compositors.
EOF

dpkg-deb --build --root-owner-group "$STAGE" "$OUT"
echo "Built $OUT"
