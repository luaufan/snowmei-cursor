#!/usr/bin/env fish
# Install the generated Snowmei XCursor theme into ~/.local/share/icons/Snowmei.
# Does NOT modify ~/.config/fht/compositor.toml or restart fht-compositor.

set script_dir (path dirname (status -f))
set src "$script_dir/xcursor/Snowmei"
set dst "$HOME/.local/share/icons/Snowmei"

if not test -d $src
    echo "XCursor build missing — generating now..."
    python3 "$script_dir/../tools/export_xcursor.py"
    or exit 1
end

mkdir -p "$HOME/.local/share/icons"
rm -rf $dst
cp -r $src $dst
echo "Installed Snowmei XCursor theme to $dst"
echo "Preview in apps with: set -gx XCURSOR_THEME Snowmei"
echo "To apply session-wide later, set cursor theme 'Snowmei' in your desktop settings."
