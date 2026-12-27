#!/usr/bin/env sh
# Build a rootless Debian/Ubuntu .deb package (POSIX sh: works in bash, zsh, dash).
# Output: dist/snowmei-cursor_<version>_all.deb
#
# Usage: sh packaging/build_deb.sh

set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_DIR=$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)
PKG="snowmei-cursor"
VER=$(python3 -c 'import pathlib, sys, tomllib; print(tomllib.loads(pathlib.Path(sys.argv[1]).read_text())["project"]["version"])' "$REPO_DIR/pyproject.toml")
STAGE="$REPO_DIR/build/deb-stage"
OUT="$REPO_DIR/dist/${PKG}_${VER}_all.deb"

rm -rf "$STAGE"
mkdir -p "$REPO_DIR/dist" \
    "$STAGE/DEBIAN" \
    "$STAGE/usr/share/$PKG/desktop" \
    "$STAGE/usr/bin" \
    "$STAGE/usr/share/applications" \
    "$STAGE/usr/share/icons/hicolor/256x256/apps" \
    "$STAGE/usr/lib/systemd/user"

cp "$REPO_DIR"/desktop/*.py "$STAGE/usr/share/$PKG/desktop/"
cp "$REPO_DIR"/desktop/*.fish "$STAGE/usr/share/$PKG/desktop/"
chmod 755 "$STAGE/usr/share/$PKG/desktop/"*.fish

for entry in "snowmei-cursor:run_overlay" "snowmei-cursor-app:run_app" "snowmei-cursor-ctl:run_ctl"; do
    name=${entry%%:*}
    fn=${entry#*:}
    cat > "$STAGE/usr/bin/$name" <<EOF
#!/usr/bin/env python3
import sys
sys.path.insert(0, "/usr/share/$PKG/desktop")
from cli import $fn
$fn()
EOF
    chmod 755 "$STAGE/usr/bin/$name"
done

cp "$REPO_DIR/assets/snowmei_sticker_hero.png" "$STAGE/usr/share/icons/hicolor/256x256/apps/$PKG.png"
cp "$REPO_DIR/packaging/snowmei-cursor.desktop" "$STAGE/usr/share/applications/$PKG.desktop"
sed "s|^ExecStart=.*|ExecStart=/usr/bin/snowmei-cursor|" "$REPO_DIR/packaging/snowmei-cursor.service" > "$STAGE/usr/lib/systemd/user/$PKG.service"

if [ -d "$REPO_DIR/desktop/xcursor/Snowmei" ]; then
    mkdir -p "$STAGE/usr/share/icons"
    cp -r "$REPO_DIR/desktop/xcursor/Snowmei" "$STAGE/usr/share/icons/Snowmei"
fi

cat > "$STAGE/DEBIAN/control" <<EOF
Package: $PKG
Version: $VER
Section: x11
Priority: optional
Architecture: all
Maintainer: luaufan <cyclic@luau.software>
Depends: python3 (>= 3.10), python3-gi, python3-cairo, python3-numpy, python3-pil, gir1.2-gtk-4.0, gir1.2-gtk4layershell-1.0, libgtk4-layer-shell0, libegl1, libgles2
Recommends: pipewire-bin
Homepage: https://github.com/luaufan/snowmei-cursor
Description: Animated 3D SDF Snowmei desktop cursor for fht-compositor
 Click-through Wayland layer-shell desktop pet and GTK4 settings panel
 featuring 17 smooth procedural animations, global click/drag/scroll
 reactions, PipeWire sound effects, and an optional XCursor theme.
EOF

dpkg-deb --build --root-owner-group "$STAGE" "$OUT"
echo "Built $OUT"
