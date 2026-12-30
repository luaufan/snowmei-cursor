#!/usr/bin/env sh
# User-local installer for Snowmei Cursor (no root required).
# Usage: sh packaging/install.sh [--with-xcursor] [--enable-service] [--uninstall]

set -eu

REPO_DIR=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
UNIT_DIR="$HOME/.config/systemd/user"
XCURSOR_DIR="$HOME/.local/share/icons/Snowmei"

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
        *) echo "Unknown option: $arg" >&2; exit 1 ;;
    esac
done

if [ "$UNINSTALL" -eq 1 ]; then
    command -v systemctl >/dev/null 2>&1 && systemctl --user disable --now snowmei-cursor.service >/dev/null 2>&1 || true
    rm -rf "$HOME/.local/share/snowmei-cursor" \
        "$BIN_DIR/snowmei-cursor" "$BIN_DIR/snowmei-cursor-ctl" \
        "$BIN_DIR/snowmei-cursor-app" "$BIN_DIR/snowmei-settings" \
        "$APP_DIR/snowmei-cursor.desktop" "$ICON_DIR/snowmei-cursor.png" \
        "$UNIT_DIR/snowmei-cursor.service"
    command -v systemctl >/dev/null 2>&1 && systemctl --user daemon-reload >/dev/null 2>&1 || true
    echo "Removed Snowmei Cursor (config at ~/.config/snowmei-cursor kept)."
    exit 0
fi

command -v cargo >/dev/null 2>&1 || { echo "Error: cargo not found." >&2; exit 1; }
cargo build --release --workspace --locked --manifest-path "$REPO_DIR/Cargo.toml"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR" "$UNIT_DIR"
rm -rf "$HOME/.local/share/snowmei-cursor"

install -m 755 "$REPO_DIR/target/release/snowmei-cursor" \
    "$REPO_DIR/target/release/snowmei-cursor-ctl" \
    "$REPO_DIR/target/release/snowmei-settings" \
    "$BIN_DIR/"

printf '#!/usr/bin/env sh\nexec "%s/snowmei-settings" "$@"\n' "$BIN_DIR" > "$BIN_DIR/snowmei-cursor-app"
chmod 755 "$BIN_DIR/snowmei-cursor-app"

cp "$REPO_DIR/assets/snowmei_sticker_hero.png" "$ICON_DIR/snowmei-cursor.png"
sed "s|^Exec=.*|Exec=$BIN_DIR/snowmei-cursor-app|" "$REPO_DIR/packaging/snowmei-cursor.desktop" > "$APP_DIR/snowmei-cursor.desktop"
sed "s|^ExecStart=.*|ExecStart=$BIN_DIR/snowmei-cursor|" "$REPO_DIR/packaging/snowmei-cursor.service" > "$UNIT_DIR/snowmei-cursor.service"

if [ "$WITH_XCURSOR" -eq 1 ] && [ -d "$REPO_DIR/assets/xcursor/Snowmei" ]; then
    mkdir -p "$HOME/.local/share/icons"
    rm -rf "$XCURSOR_DIR"
    cp -r "$REPO_DIR/assets/xcursor/Snowmei" "$XCURSOR_DIR"
fi

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
command -v systemctl >/dev/null 2>&1 && systemctl --user daemon-reload >/dev/null 2>&1 || true
[ "$ENABLE_SERVICE" -eq 1 ] && systemctl --user enable --now snowmei-cursor.service

echo "Installed to $BIN_DIR. Run: snowmei-cursor-ctl start"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "Note: add $BIN_DIR to your PATH." ;;
esac
