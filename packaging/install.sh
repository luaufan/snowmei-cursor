#!/usr/bin/env sh
# User-local installer for Snowmei Cursor (POSIX sh: works in bash, zsh, dash).
# No root required.
#
# Usage:
#   sh packaging/install.sh                  # install app, CLI, desktop entry, icon, systemd unit
#   sh packaging/install.sh --with-xcursor   # also install the optional Snowmei XCursor theme
#   sh packaging/install.sh --enable-service # also enable & start systemd --user unit
#   sh packaging/install.sh --uninstall      # remove user-local installation

set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_DIR=$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)

SHARE_DIR="$HOME/.local/share/snowmei-cursor"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
XCURSOR_DST="$HOME/.local/share/icons/Snowmei"
UNIT_DIR="$HOME/.config/systemd/user"

WITH_XCURSOR=0
ENABLE_SERVICE=0
UNINSTALL=0

for arg in "$@"; do
    case "$arg" in
        --with-xcursor) WITH_XCURSOR=1 ;;
        --enable-service) ENABLE_SERVICE=1 ;;
        --uninstall) UNINSTALL=1 ;;
        -h|--help)
            echo "Usage: sh packaging/install.sh [--with-xcursor] [--enable-service] [--uninstall]"
            exit 0
            ;;
        *)
            echo "Unknown option: $arg" >&2
            exit 1
            ;;
    esac
done

if [ "$UNINSTALL" -eq 1 ]; then
    command -v systemctl >/dev/null 2>&1 && systemctl --user disable --now snowmei-cursor.service >/dev/null 2>&1 || true
    rm -rf "$SHARE_DIR"
    rm -f "$BIN_DIR/snowmei-cursor" "$BIN_DIR/snowmei-cursor-app" "$BIN_DIR/snowmei-cursor-ctl"
    rm -f "$APP_DIR/snowmei-cursor.desktop"
    rm -f "$ICON_DIR/snowmei-cursor.png"
    rm -f "$UNIT_DIR/snowmei-cursor.service"
    command -v systemctl >/dev/null 2>&1 && systemctl --user daemon-reload >/dev/null 2>&1 || true
    echo "Uninstalled Snowmei Cursor (user config at ~/.config/snowmei-cursor kept intact)."
    exit 0
fi

mkdir -p "$SHARE_DIR" "$BIN_DIR" "$APP_DIR" "$ICON_DIR" "$UNIT_DIR"

rm -rf "$SHARE_DIR/desktop"
cp -r "$REPO_DIR/desktop" "$SHARE_DIR/desktop"
rm -rf "$SHARE_DIR/desktop/__pycache__" "$SHARE_DIR/desktop/xcursor/_work"

# Install standalone wrappers pointing at ~/.local/share/snowmei-cursor/desktop
for entry in "snowmei-cursor:run_overlay" "snowmei-cursor-app:run_app" "snowmei-cursor-ctl:run_ctl"; do
    name=${entry%%:*}
    fn=${entry#*:}
    cat > "$BIN_DIR/$name" <<EOF
#!/usr/bin/env python3
import sys
sys.path.insert(0, "$SHARE_DIR/desktop")
from cli import $fn
$fn()
EOF
    chmod 755 "$BIN_DIR/$name"
done

cp "$REPO_DIR/assets/snowmei_sticker_hero.png" "$ICON_DIR/snowmei-cursor.png"
sed "s|^Exec=.*|Exec=$BIN_DIR/snowmei-cursor-app|" "$REPO_DIR/packaging/snowmei-cursor.desktop" > "$APP_DIR/snowmei-cursor.desktop"
sed "s|^ExecStart=.*|ExecStart=$BIN_DIR/snowmei-cursor|" "$REPO_DIR/packaging/snowmei-cursor.service" > "$UNIT_DIR/snowmei-cursor.service"

if [ "$WITH_XCURSOR" -eq 1 ]; then
    if [ -d "$REPO_DIR/desktop/xcursor/Snowmei" ]; then
        mkdir -p "$HOME/.local/share/icons"
        rm -rf "$XCURSOR_DST"
        cp -r "$REPO_DIR/desktop/xcursor/Snowmei" "$XCURSOR_DST"
        echo "Installed optional XCursor theme to $XCURSOR_DST"
    else
        echo "Warning: desktop/xcursor/Snowmei missing; skipping XCursor theme."
    fi
fi

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
command -v systemctl >/dev/null 2>&1 && systemctl --user daemon-reload >/dev/null 2>&1 || true

if [ "$ENABLE_SERVICE" -eq 1 ]; then
    systemctl --user enable --now snowmei-cursor.service
fi

echo "Installed Snowmei Cursor to $SHARE_DIR"
echo "Commands: snowmei-cursor-ctl [start|stop|toggle|status|app|trigger <clip>]"
echo "Desktop launcher: $APP_DIR/snowmei-cursor.desktop"
echo "Systemd user unit: $UNIT_DIR/snowmei-cursor.service"
