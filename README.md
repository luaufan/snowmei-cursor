# Snowmei Cursor

Full interactive recreation of Cat Cursor (`playground`, `#sheet` sprite sheet inspector, `1:1` square post mode, and `#showcase` landing page) starring **Snowmei** (the snow leopard Mei Mei), plus a **real native Linux `fht-compositor` Wayland click-through overlay** and generated **Snowmei XCursor theme**.

## Project Layout

- `index.html`, `styles.css`, `rig.js`, `audio.js`, `app.js` — Zero-dependency interactive web app with procedural 3D-projected Snowmei rig (`lit` figurine + `flat` toon modes, die-cut white sticker outline, 16 animations, 7 coat presets, Web Audio synth, `#sheet` inspector & PNG/JSON export, 1:1 square post mode, and `#showcase`).
- `assets/` — Real Baku / Blender 5.3 Cycles renders (`snow_leopard_hero.png`, `snow_leopard_turnaround.png`), transparent RGBA cutouts, sticker-outlined sprites, and `snowmei_pointer.png`.
- `desktop/snowmei_overlay.py` — Native GTK4 + `Gtk4LayerShell` (`zwlr_layer_shell_v1`) click-through Wayland overlay for `fht-compositor`. Auto-discovers the active `fhtc-*.socket`, polls `cursor-position` over raw Unix socket (~0.12 ms/call), and supports both Cycles sprite mode and procedural Cairo mode.
- `desktop/xcursor/Snowmei/` — Generated Linux XCursor theme (`left_ptr`, `pointer`, animated `wait`, plus standard aliases).
- `desktop/launch_overlay.fish` & `desktop/install_xcursor.fish` — Ready-to-run fish shell launchers.
- `tools/render_baku_sprites.js` & `tools/export_xcursor.py` — Asset regeneration scripts.

## Quick Start (Web App)

```fish
cd /home/cyclic/OpenBot/Shared/snowmei-cursor
python3 -m http.server 8765
```

Open:
- Playground: `http://localhost:8765/#play`
- Sprite Sheet & Rig Inspector: `http://localhost:8765/#sheet`
- Product Showcase: `http://localhost:8765/#showcase`

## Quick Start (Real `fht-compositor` Desktop Overlay)

Does **not** modify `compositor.toml` or restart `fht-compositor`. Uses `zwlr_layer_shell_v1` `LAYER_OVERLAY` with an empty `cairo.Region` input region so every click passes cleanly through to windows underneath.

```fish
cd /home/cyclic/OpenBot/Shared/snowmei-cursor

# Start Snowmei following your desktop pointer (real Cycles sticker sprites)
fish desktop/launch_overlay.fish start --size 96 --cursor-ring

# Or use the procedural Cairo rig
fish desktop/launch_overlay.fish start --mode procedural --size 100

# Check status / stop
fish desktop/launch_overlay.fish status
fish desktop/launch_overlay.fish stop
```

## Optional: Snowmei XCursor Theme

```fish
cd /home/cyclic/OpenBot/Shared/snowmei-cursor
fish desktop/install_xcursor.fish
```

Preview inside any app with `set -gx XCURSOR_THEME Snowmei` (does not alter compositor config automatically).
