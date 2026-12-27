#!/usr/bin/env fish
# Build a rootless Debian/Ubuntu .deb package at dist/snowmei-cursor_<version>_all.deb.
# Usage: fish packaging/build_deb.fish

set repo_dir (path dirname (path dirname (status -f)))
set pkg snowmei-cursor
set ver (python3 -c 'import tomllib, pathlib; print(tomllib.loads(pathlib.Path("'$repo_dir'/pyproject.toml").read_text())["project"]["version"])')
set stage "$repo_dir/build/deb-stage"
set out "$repo_dir/dist/"$pkg"_"$ver"_all.deb"

rm -rf "$stage"
mkdir -p "$repo_dir/dist" \
    "$stage/DEBIAN" \
    "$stage/usr/share/$pkg/desktop" \
    "$stage/usr/bin" \
    "$stage/usr/share/applications" \
    "$stage/usr/share/icons/hicolor/256x256/apps" \
    "$stage/usr/lib/systemd/user"

cp "$repo_dir"/desktop/*.py "$stage/usr/share/$pkg/desktop/"
cp "$repo_dir"/desktop/*.fish "$stage/usr/share/$pkg/desktop/"
chmod 755 "$stage/usr/share/$pkg/desktop/"*.fish

for entry in "snowmei-cursor:run_overlay" "snowmei-cursor-app:run_app" "snowmei-cursor-ctl:run_ctl"
    set name (string split ":" $entry)[1]
    set fn (string split ":" $entry)[2]
    printf '#!/usr/bin/env python3\nimport sys\nsys.path.insert(0, "/usr/share/%s/desktop")\nfrom cli import %s\n%s()\n' "$pkg" "$fn" "$fn" > "$stage/usr/bin/$name"
    chmod 755 "$stage/usr/bin/$name"
end

cp "$repo_dir/assets/snowmei_sticker_hero.png" "$stage/usr/share/icons/hicolor/256x256/apps/$pkg.png"
cp "$repo_dir/packaging/snowmei-cursor.desktop" "$stage/usr/share/applications/$pkg.desktop"
sed "s|^ExecStart=.*|ExecStart=/usr/bin/snowmei-cursor|" "$repo_dir/packaging/snowmei-cursor.service" > "$stage/usr/lib/systemd/user/$pkg.service"

if test -d "$repo_dir/desktop/xcursor/Snowmei"
    mkdir -p "$stage/usr/share/icons"
    cp -r "$repo_dir/desktop/xcursor/Snowmei" "$stage/usr/share/icons/Snowmei"
end

set control "Package: $pkg
Version: $ver
Section: x11
Priority: optional
Architecture: all
Maintainer: luaufan <cyclic@luau.software>
Depends: python3 (>= 3.10), python3-gi, python3-cairo, python3-numpy, python3-pil, gir1.2-gtk-4.0, gir1.2-gtk4layershell-1.0, libgtk4-layer-shell0, libegl1, libgles2
Recommends: pipewire-bin, fish
Homepage: https://github.com/luaufan/snowmei-cursor
Description: Animated 3D SDF Snowmei desktop cursor for fht-compositor
 Click-through Wayland layer-shell desktop pet and GTK4 settings panel
 featuring 17 smooth procedural animations, global click/drag/scroll
 reactions, PipeWire sound effects, and an optional XCursor theme.
"
printf "%s" "$control" > "$stage/DEBIAN/control"

dpkg-deb --build --root-owner-group "$stage" "$out"
echo "Built $out"
