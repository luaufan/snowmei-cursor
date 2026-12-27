# Snowmei Cursor

Native Linux Wayland (`fht-compositor`) animated desktop cursor starring **Snowmei** the snow leopard. Renders a compact, sticker-outlined 3D figurine in real time via a GPU SDF raymarcher (EGL / GLES 3.0), follows the cursor with click-through Wayland layer-shell compositing, reacts to global clicks, drags, scroll direction, shakes, and idle time, and includes a GTK4 control panel plus an optional companion web playground.

![Snowmei 15-pose QA sheet](verification/snowmei_simple_qa.png)

![Scroll roll directions and smooth in-between pose transitions](verification/snowmei_rolls_blend_qa.png)

## Features

- **Real-time 3D SDF raymarcher (`desktop/snowmei_gl3d.py`)**: Smooth-min metaball body, embedded glossy eyes, bone-local Snowmei markings (speckles, cheek stripes, rosettes, ringed charcoal-tipped tail), 3D toe beans, subtle graphic separation creases, die-cut sticker outline, and soft ground shadow (`~1.25 ms/frame` on an RTX 3050). Falls back to Cairo if EGL is unavailable.
- **17 procedural animations with smooth in-between blending (`desktop/snowmei_rig.py`)**: `idle`, `walk`, `run`, `sit` (raised toe-bean paw), `loading`, `lieDown`, `sleep` (`Zzz`), `wakeUp` (yawn), `pawLeft`, `pawRight`, `pawBoth`, `spinFall` (dizzy freeze until recovery), `purr360`, `stretch`, `meow`, `roll` (scroll down: forward somersault), and `rollUp` (scroll up: springy backward flip with toe beans). Every clip switch cross-fades from the exact pose on screen using shortest-arc angles.
- **Natural idle sleep**: Optional idle flourishes (`stretch`, `meow`, `purr360`, `sit`) play without resetting the sleep timer, so Snowmei reliably curls up (`lieDown` -> `sleep`) after `idle_sleep_sec` and wakes up as soon as the cursor moves.
- **Global pointer-only reactions (`desktop/input_listener.py`)**: Opens only pointer `/dev/input/event*` devices (never keyboard-only devices) for left/right/middle click swats, drag hold-on, and opposite scroll rolls, plus shake-to-tumble from live `fht-compositor` IPC coordinates.
- **PipeWire synthesized sounds (`desktop/snowmei_audio.py`)**: Pure-stdlib WAV effects cached in `~/.cache/snowmei-cursor/sounds/` and played via `pw-play` (muted cleanly via config).
- **Live GTK4 settings panel (`desktop/snowmei_app.py`)**: Animated preview, 7 coats (`Snowmei` default, plus `Obsidian`, `Bengal`, `Ragdoll`, `British Blue`, `Bobtail`, `Scottish Fold`), size, anchor, follow mode, shading, sticker outline, click marker, sound controls, move toggles, and one-click triggers hot-reloaded from `~/.config/snowmei-cursor/config.json`.
- **Click-through Wayland overlay (`desktop/snowmei_overlay.py`)**: Uses `zwlr_layer_shell_v1` `LAYER_OVERLAY` with an empty `wl_surface.set_input_region` and auto-discovers the active `fhtc-*.socket` without restarting `fht-compositor`.
- **Optional extras**: Static XCursor theme (`desktop/xcursor/Snowmei/`) and interactive companion web playground (`index.html`).

## Requirements

- Linux Wayland with `fht-compositor` (exposing `fhtc-*.socket` and `zwlr_layer_shell_v1`)
- System packages (Debian/Ubuntu names):
  `python3`, `python3-gi`, `python3-cairo`, `python3-numpy`, `python3-pil`, `gir1.2-gtk-4.0`, `gir1.2-gtk4layershell-1.0`, `libgtk4-layer-shell0`, `libegl1`, `libgles2`
- Optional: `pipewire-bin` (`pw-play` for audio), `fish` (for `.fish` launchers), `input` group membership (for global clicks/scroll via `/dev/input/event*`)

## Install

### Option 1: User-local install (recommended, no root)

Works in `bash`, `zsh`, or any POSIX shell (a `fish` script is also included at `packaging/install.fish`):

```sh
sh packaging/install.sh
# Optional extras:
sh packaging/install.sh --with-xcursor --enable-service
```

Installs commands into `~/.local/bin/`, runtime files into `~/.local/share/snowmei-cursor/`, a desktop launcher (`Snowmei Cursor`), an app icon, and a `systemd --user` unit (`snowmei-cursor.service`). Uninstall anytime with `sh packaging/install.sh --uninstall`.

### Option 2: Debian/Ubuntu `.deb` package

```sh
sh packaging/build_deb.sh
sudo dpkg -i dist/snowmei-cursor_0.1.0_all.deb
```

### Option 3: Python wheel / sdist

```sh
uv build
```

Builds a pure-Python wheel and source tarball in `dist/` (system GTK4/PyGObject/EGL packages are still required at runtime).

### Option 4: Run directly from checkout

```sh
python3 desktop/cli.py start
python3 desktop/cli.py app
python3 desktop/cli.py status
python3 desktop/cli.py stop
```

(Or use `fish desktop/launch.fish [start|stop|toggle|app|status|trigger <clip>]` if you use fish.)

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

Settings persist to `~/.config/snowmei-cursor/config.json` and hot-reload automatically while the overlay runs. Key defaults live in [desktop/snowmei_config.py](desktop/snowmei_config.py), including `coat`, `size`, `anchor` (`paw` or `beside`), `follow_mode`, `fps`, `mode` (`lit` or `flat`), `sticker`, `click_marker`, `sound_enabled`, `idle_sleep_sec`, and per-move toggles.

## License

MIT — see [LICENSE](LICENSE).
