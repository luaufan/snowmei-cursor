# Snowmei Cursor

A native Rust Wayland desktop companion starring **Snowmei** the snow leopard. Renders a sticker-outlined 3D figurine in real time (GLES 3.0 SDF raymarcher, Cairo fallback), follows your cursor through a click-through `zwlr_layer_shell_v1` overlay, reacts to clicks, drags, scrolls, shakes, games, and fullscreen videos, and ships with a [gpuicn](https://karyalabs.dev/gpuicn/) + GPUI settings app.

![Snowmei Rust QA sheet](verification/snowmei_rust_qa.png)

## Supported Compositors

Detected automatically at startup with no extra config:

| Compositor | Overlay | Cursor tracking | Monitor & fullscreen | Pointer-lock rest |
| --- | :---: | :---: | :---: | :---: |
| **fht-compositor** | ✓ | IPC | ✓ | ✓ |
| **Hyprland** | ✓ | IPC | ✓ | ✓ |
| **Sway** | ✓ | evdev | ✓ | — |
| **Niri** | ✓ | evdev | ✓ | — |
| **Other `zwlr_layer_shell_v1`** | ✓ | evdev | auto size | — |

Global clicks, drags, scroll rolls, and `evdev` cursor tracking require read access to pointer `/dev/input/event*` devices (usually the `input` group).

## Install

```sh
git clone https://github.com/luaufan/snowmei-cursor.git
cd snowmei-cursor
sh packaging/install.sh
```

This builds the release binaries and installs `snowmei-cursor`, `snowmei-cursor-ctl`, `snowmei-settings`, a desktop launcher, and a `systemd --user` unit into `~/.local/` (no root required).

- Start on login: `sh packaging/install.sh --enable-service`
- Include static XCursor theme: `sh packaging/install.sh --with-xcursor`
- Uninstall: `sh packaging/install.sh --uninstall`
- Build a `.deb` package: `sh packaging/build_deb.sh && sudo dpkg -i dist/snowmei-cursor_0.1.0_*.deb`

Fish equivalents live at `packaging/install.fish` and `packaging/build_deb.fish`.

### System Requirements

- Rust toolchain (`rustc` / `cargo`, edition 2021)
- Runtime libs (Debian/Ubuntu): `libgtk-4-1`, `libgtk4-layer-shell0`, `libcairo2`, `libegl1`, `libgles2`, `libfontconfig1`, `libxkbcommon0`, `libwayland-client0`
- Optional: `pipewire-bin` (`pw-play` for sound effects)

## Usage

```sh
snowmei-cursor-ctl start          # start the overlay
snowmei-cursor-ctl app            # open the settings app
snowmei-cursor-ctl toggle         # pause / resume
snowmei-cursor-ctl status         # show active backend, output, and clip
snowmei-cursor-ctl trigger meow   # play any of the 17 animations
snowmei-cursor-ctl stop           # stop the overlay
```

Check backend detection and GPU/input health anytime with `snowmei-cursor --self-test`.

## Features

- **Real-time 3D SDF character**: Smooth metaball body, bone-local snow leopard markings, glossy eyes, 3D toe beans, sticker outline, and soft shadow, with Cairo fallback.
- **17 blended animations**: `idle`, `walk`, `run`, `sit`, `loading`, `lieDown`, `sleep`, `wakeUp`, `pawLeft`, `pawRight`, `pawBoth`, `spinFall`, `purr360`, `stretch`, `meow`, `roll`, and `rollUp`.
- **Smart resting**: Sends Snowmei (and the cursor dot) to any of 9 screen positions (corners, edges, or center) during game pointer lock or fullscreen video idle, waking straight back into pursuit when you move or switch windows.
- **7 coats & live settings**: `Snowmei`, `Obsidian`, `Bengal`, `Ragdoll`, `British Blue`, `Bobtail`, and `Scottish Fold`, plus size, follow speed, shading, click markers, sound toggles/volume, move toggles, and `Reset to defaults`, all hot-reloaded from `~/.config/snowmei-cursor/config.json`.
- **Pure-Rust audio**: Synthesizes WAV effects cached in `~/.cache/snowmei-cursor/sounds/` and plays them via `pw-play`.

## Development

```sh
cargo test --workspace --locked
cargo build --release --workspace --locked
./target/release/snowmei-cursor --render-qa /tmp/snowmei-qa.png
```

## License

MIT — see [LICENSE](LICENSE).
