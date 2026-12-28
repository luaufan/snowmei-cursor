# Snowmei Cursor

Native Rust Linux Wayland (`fht-compositor`) animated desktop cursor starring **Snowmei** the snow leopard. Renders a compact, sticker-outlined 3D figurine in real time via a GPU SDF raymarcher (EGL / GLES 3.0), follows the cursor with click-through Wayland layer-shell compositing, reacts to global clicks, drags, scroll direction, shakes, and idle time, and includes a GTK4 control panel plus an optional companion web playground.

![Snowmei Rust QA sheet](verification/snowmei_rust_qa.png)

## Features

- **Real-time 3D SDF raymarcher (`crates/snowmei-core/src/shader.rs`, `crates/snowmei-app/src/gl.rs`)**: Smooth-min metaball body, embedded glossy eyes, bone-local Snowmei markings (brow speckles, cheek stripes, open rosettes, ringed charcoal-tipped tail), 3D toe beans, subtle graphic creases, die-cut sticker outline, and soft ground shadow. Falls back to Cairo if EGL is unavailable.
- **17 procedural animations with smooth in-between blending (`crates/snowmei-core/src/rig.rs`)**: `idle`, `walk`, `run`, `sit`, `loading`, `lieDown`, `sleep`, `wakeUp`, `pawLeft`, `pawRight`, `pawBoth` (short shoulder-clamped slaps with body lunge), `spinFall` (dizzy freeze until recovery), `purr360`, `stretch`, `meow`, `roll` (scroll down: forward somersault), and `rollUp` (scroll up: backward flip), all cross-faded with shortest-arc angles.
- **Responsive cursor behavior (`crates/snowmei-core/src/state.rs`)**: Trails behind cursor motion, walks sideways along the upper semicircle to perch after settling, keeps following the cursor while rolling on scroll, wakes straight into pursuit on cursor movement, and reliably naps after `idle_sleep_sec`.
- **Global pointer-only reactions (`crates/snowmei-app/src/input.rs`)**: Opens only pointer `/dev/input/event*` devices (never keyboard-only devices) for left/right/middle click swats, drag hold-on, and opposite scroll rolls, plus shake-to-tumble from live `fht-compositor` IPC coordinates.
- **PipeWire synthesized sounds (`crates/snowmei-core/src/audio.rs`, `crates/snowmei-app/src/playback.rs`)**: Pure-Rust WAV synthesis cached in `~/.cache/snowmei-cursor/sounds/` and played via `pw-play` (muted cleanly via config).
- **Live GPUI + `gpuicn` settings app (`crates/snowmei-settings/src/main.rs`)**: Built with shadcn-styled [gpuicn](https://karyalabs.dev/gpuicn/) components on GPUI (Geist fonts, system light/dark theme, live GLES3 Snowmei preview), 7 coats (`Snowmei` default, plus `Obsidian`, `Bengal`, `Ragdoll`, `British Blue`, `Bobtail`, `Scottish Fold`), size, anchor, follow mode, shading, sticker outline, click marker, sound controls, move toggles, game cursor-lock corner rest, and one-click triggers hot-reloaded from `~/.config/snowmei-cursor/config.json`.
- **Click-through Wayland overlay (`crates/snowmei-app/src/overlay.rs`)**: Uses `zwlr_layer_shell_v1` `LAYER_OVERLAY` with an empty `wl_surface.set_input_region`, defaults `GSK_RENDERER=cairo` for low CPU on fullscreen transparent windows while keeping GLES3 SDF raymarching on the GPU, and auto-discovers the active `fhtc-*.socket` without restarting `fht-compositor`.
- **Minimal dependencies**: Only `libc`, `serde`, and `serde_json` in Cargo, with direct runtime FFI bindings to GTK4, `gtk4-layer-shell`, Cairo, EGL, and GLESv2.
- **Optional extras**: Static XCursor theme (`assets/xcursor/Snowmei/`) and companion web playground (`index.html`).

## Requirements

- Linux Wayland with `fht-compositor` (exposing `fhtc-*.socket` and `zwlr_layer_shell_v1`)
- Build toolchain: `rustc` / `cargo` (edition 2021)
- Runtime libraries (Debian/Ubuntu names): `libgtk-4-1`, `libgtk4-layer-shell0`, `libcairo2`, `libegl1`, `libgles2`
- Optional: `pipewire-bin` (`pw-play` for audio), `input` group membership (for global clicks/scroll via `/dev/input/event*`)

## Build & Install

### Option 1: User-local install (recommended, no root)

Works in `bash`, `zsh`, or any POSIX shell (a `fish` script is also included at `packaging/install.fish`):

```sh
sh packaging/install.sh
# Optional extras:
sh packaging/install.sh --with-xcursor --enable-service
```

Builds the release workspace and installs `snowmei-cursor`, `snowmei-cursor-ctl`, and `snowmei-cursor-app` into `~/.local/bin/`, plus a desktop launcher (`Snowmei Cursor`), icon, and `systemd --user` unit (`snowmei-cursor.service`). Uninstall anytime with `sh packaging/install.sh --uninstall`.

### Option 2: Debian/Ubuntu `.deb` package

```sh
sh packaging/build_deb.sh
sudo dpkg -i dist/snowmei-cursor_0.1.0_*.deb
```

### Option 3: Build & test from checkout

```sh
cargo test --workspace --locked
cargo build --release --workspace --locked
./target/release/snowmei-cursor --self-test
./target/release/snowmei-cursor --render-qa /tmp/snowmei-qa.png
./target/release/snowmei-cursor-ctl start
./target/release/snowmei-cursor-ctl app
```

## CLI Usage

```sh
snowmei-cursor-ctl start
snowmei-cursor-ctl app
snowmei-cursor-ctl status
snowmei-cursor-ctl toggle
snowmei-cursor-ctl trigger meow
snowmei-cursor-ctl trigger pawBoth
snowmei-cursor-ctl trigger rollUp
snowmei-cursor-ctl reload
snowmei-cursor-ctl stop
```

Optional `fht-compositor` keybind in `~/.config/fht/compositor.toml` (not modified automatically):

```toml
"Mod+Alt+C" = { run-command = ["snowmei-cursor-ctl", "toggle"] }
```

## Configuration

Settings persist to `~/.config/snowmei-cursor/config.json` and hot-reload automatically while the overlay runs. Defaults live in [crates/snowmei-core/src/config.rs](crates/snowmei-core/src/config.rs), including `coat`, `size`, `anchor` (`paw` or `beside`), `follow_mode`, `fps`, `mode` (`lit` or `flat`), `sticker`, `click_marker`, `sound_enabled`, `idle_sleep_sec`, and per-move toggles.

## License

MIT — see [LICENSE](LICENSE).
