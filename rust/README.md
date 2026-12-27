# Snowmei Cursor in Rust

From `rust/`:

```sh
cargo build --release --locked
cargo test --locked -p snowmei-core
./target/release/snowmei-cursor --self-test
./target/release/snowmei-cursor --render-qa /tmp/snowmei-qa.png
./target/release/snowmei-cursor-ctl start
./target/release/snowmei-cursor-ctl app
```

- `snowmei-core` contains the rig (17 clips, seven coats), the original GLSL ES shader sources, cursor state, JSON configuration and WAV synthesis. Its tests need no desktop or native graphics libraries.
- `snowmei-cursor` runs the click-through overlay. `--app` opens the GTK settings panel and animated preview. `--render-qa PATH` renders all coats and clips through EGL/GLES3 without GTK or fht IPC; use `.ppm` for PPM and `.png` for PNG. Run `--help` for rendering and input overrides.
- `snowmei-cursor-ctl` supports `start`, `stop`, `status`, `toggle`, `pause`, `resume`, `reload`, `trigger <clip>` and `app`. It expects both binaries in the same directory. The control socket, instance lock and controller log are under `$XDG_RUNTIME_DIR`.

The Linux app loads GTK4, GLib/GObject/GIO, Cairo, EGL, GLESv2 and gtk4-layer-shell at runtime (`.so` sonames in the bindings). It re-execs the live overlay with gtk4-layer-shell preloaded before initializing GTK; on x86-64 Debian-style systems it prefers `/usr/lib/x86_64-linux-gnu/libgtk4-layer-shell.so.0`. The overlay uses the fht-compositor IPC socket (or `FHTC_SOCKET_PATH`), evdev pointer permissions when global input is enabled, and `pw-play` for PipeWire audio. EGL/GLES initialization failures fall back to Cairo in the overlay and settings preview. The QA command reports EGL failures directly.

The existing `$XDG_CONFIG_HOME/snowmei-cursor/config.json` and `$XDG_CACHE_HOME/snowmei-cursor/sounds/v2-*.wav` are shared with the Python desktop app (`~/.config` and `~/.cache` by default). The only external Cargo dependencies are `serde` with `derive`, `serde_json`, and `libc` (Linux app only).
