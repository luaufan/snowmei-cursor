//! Native GTK settings window, using the same renderer and configuration as the overlay.
use crate::{
    gl::Frame,
    gtk::{cstring, Ui},
    paint::{self, Cairo, CairoContext, Canvas, Scene, Sprite},
};
use libc::{c_int, c_void};
use serde_json::{json, Value};
use snowmei_app::{control, playback::Player};
use snowmei_core::{
    audio::Sound,
    config::{config_path, Config},
    rig::{Clip, COATS},
};
use std::{
    cell::RefCell,
    ffi::CStr,
    io,
    path::PathBuf,
    process::Child,
    ptr::null_mut,
    time::{Duration, Instant},
};

type Ptr = *mut c_void;
type Callback = unsafe extern "C" fn();

struct Panel<'a> {
    ui: &'a Ui,
    cairo: &'a Cairo,
    preview: Ptr,
    status: Ptr,
    pause: Ptr,
    loop_ptr: Ptr,
    cfg: Config,
    path: PathBuf,
    sprite: Option<Sprite<'a>>,
    player: Player,
    overlay: Option<Child>,
    clip: Clip,
    time: f64,
    last: Instant,
    started: Instant,
    duration: Option<f64>,
    last_status: Instant,
    error: Option<io::Error>,
}

enum Action {
    Start,
    Pause,
    Stop,
    Trigger(Clip),
    Sound(Sound),
    Choice(&'static str, Vec<&'static str>),
    Number(&'static str, f64),
    Flag(&'static str),
    Move(&'static str),
}
struct Binding<'a> {
    panel: *const RefCell<Panel<'a>>,
    action: Action,
}

pub fn run(duration: Option<f64>) -> io::Result<()> {
    let ui = Ui::new(false)?;
    let cairo = Cairo::load()?;
    let sprite = match Sprite::new(&cairo, 320) {
        Ok(sprite) => Some(sprite),
        Err(err) => {
            eprintln!("[snowmei-app] GLES unavailable, using Cairo: {err}");
            None
        }
    };
    let path = config_path();
    let cfg = Config::load(&path);
    let now = Instant::now();
    let gtk = &ui.gtk;
    // SAFETY: widgets and callbacks are confined to the GTK thread. The Window
    // is destroyed and its sources removed before the boxed Panel is dropped.
    unsafe {
        let win = (gtk.gtk_window_new)();
        let preview = (gtk.gtk_drawing_area_new)();
        let status = label(&ui, c"Checking overlay…");
        let pause = (gtk.gtk_button_new_with_label)(c"Pause".as_ptr());
        let mut panel = Box::new(RefCell::new(Panel {
            ui: &ui,
            cairo: &cairo,
            preview,
            status,
            pause,
            loop_ptr: null_mut(),
            cfg,
            path,
            sprite,
            player: Player::default(),
            overlay: None,
            clip: Clip::Idle,
            time: 0.0,
            last: now,
            started: now,
            duration,
            last_status: now,
            error: None,
        }));
        let mut window = ui.widget_loop(win);
        panel.get_mut().loop_ptr = window.loop_ptr;
        let ptr = (&mut *panel as *mut RefCell<Panel<'_>>).cast();
        (gtk.gtk_window_set_title)(win, c"Snowmei Cursor".as_ptr());
        (gtk.gtk_window_set_default_size)(win, 760, 680);
        let root = (gtk.gtk_box_new)(0, 18);
        (gtk.gtk_widget_set_margin_top)(root, 18);
        (gtk.gtk_widget_set_margin_bottom)(root, 18);
        (gtk.gtk_widget_set_margin_start)(root, 18);
        (gtk.gtk_widget_set_margin_end)(root, 18);
        (gtk.gtk_window_set_child)(win, root);

        let left = (gtk.gtk_box_new)(1, 12);
        (gtk.gtk_widget_set_size_request)(left, 290, -1);
        (gtk.gtk_box_append)(root, left);
        let frame = (gtk.gtk_frame_new)(null_mut());
        (gtk.gtk_drawing_area_set_content_width)(preview, 280);
        (gtk.gtk_drawing_area_set_content_height)(preview, 260);
        (gtk.gtk_drawing_area_set_draw_func)(preview, Some(draw), ptr, None);
        (gtk.gtk_frame_set_child)(frame, preview);
        (gtk.gtk_box_append)(left, frame);
        (gtk.gtk_box_append)(left, status);

        let controls = (gtk.gtk_box_new)(0, 8);
        let start = (gtk.gtk_button_new_with_label)(c"Start".as_ptr());
        let stop = (gtk.gtk_button_new_with_label)(c"Stop".as_ptr());
        for (button, action) in [
            (start, Action::Start),
            (pause, Action::Pause),
            (stop, Action::Stop),
        ] {
            (gtk.gtk_widget_set_hexpand)(button, 1);
            bind(&panel, button, c"clicked", action);
            (gtk.gtk_box_append)(controls, button);
        }
        (gtk.gtk_box_append)(left, controls);
        heading(&ui, left, c"Try a move on your desktop");
        let flow = (gtk.gtk_flow_box_new)();
        (gtk.gtk_flow_box_set_max_children_per_line)(flow, 3);
        (gtk.gtk_flow_box_set_selection_mode)(flow, 0);
        (gtk.gtk_flow_box_set_row_spacing)(flow, 6);
        (gtk.gtk_flow_box_set_column_spacing)(flow, 6);
        for (clip, text) in [
            (Clip::PawRight, c"Paw swat"),
            (Clip::PawBoth, c"Both paws"),
            (Clip::Meow, c"Meow"),
            (Clip::Purr360, c"Purr 360°"),
            (Clip::Stretch, c"Stretch"),
            (Clip::Roll, c"Roll down"),
            (Clip::RollUp, c"Roll up"),
            (Clip::SpinFall, c"Spin & fall"),
            (Clip::LieDown, c"Nap"),
            (Clip::Loading, c"Loading"),
        ] {
            let button = (gtk.gtk_button_new_with_label)(text.as_ptr());
            bind(&panel, button, c"clicked", Action::Trigger(clip));
            (gtk.gtk_flow_box_append)(flow, button);
        }
        (gtk.gtk_box_append)(left, flow);
        let tip = label(
            &ui,
            c"fht-compositor hotkey snippet:\nMod+Alt+C = \"snowmei-cursor-ctl toggle\"",
        );
        (gtk.gtk_label_set_wrap)(tip, 1);
        (gtk.gtk_label_set_selectable)(tip, 1);
        (gtk.gtk_widget_add_css_class)(tip, c"dim-label".as_ptr());
        (gtk.gtk_box_append)(left, tip);

        let scroll = (gtk.gtk_scrolled_window_new)();
        (gtk.gtk_widget_set_hexpand)(scroll, 1);
        (gtk.gtk_widget_set_vexpand)(scroll, 1);
        (gtk.gtk_box_append)(root, scroll);
        let form = (gtk.gtk_box_new)(1, 14);
        (gtk.gtk_widget_set_margin_end)(form, 6);
        (gtk.gtk_scrolled_window_set_child)(scroll, form);
        form_fields(&panel, form);

        window.every(33, tick, ptr);
        window.signals();
        panel.borrow_mut().refresh_status();
        window.run();
        drop(window);
        match panel.get_mut().error.take() {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }
}

unsafe fn label(ui: &Ui, text: &CStr) -> Ptr {
    let label = (ui.gtk.gtk_label_new)(text.as_ptr());
    (ui.gtk.gtk_label_set_xalign)(label, 0.0);
    label
}
unsafe fn heading(ui: &Ui, parent: Ptr, text: &CStr) {
    let label = label(ui, text);
    (ui.gtk.gtk_widget_add_css_class)(label, c"heading".as_ptr());
    (ui.gtk.gtk_box_append)(parent, label);
}

unsafe fn form_fields(panel: &RefCell<Panel<'_>>, form: Ptr) {
    let p = panel.borrow();
    let cfg = &p.cfg;
    let gtk = &p.ui.gtk;
    heading(p.ui, form, c"Coat / Character");
    choose(
        panel,
        form,
        "coat",
        &cfg.coat,
        COATS
            .iter()
            .map(|c| (c.id, format!("{} ({})", c.label, c.subtitle))),
    );
    heading(p.ui, form, c"Appearance, Alignment & Speed");
    let align = (gtk.gtk_box_new)(0, 10);
    (gtk.gtk_box_append)(form, align);
    choose(
        panel,
        align,
        "anchor",
        &cfg.anchor,
        [("paw", "Paw tip at cursor"), ("beside", "Beside cursor")],
    );
    choose(
        panel,
        align,
        "follow_mode",
        &cfg.follow_mode,
        [
            ("instant", "Instant follow"),
            ("snappy", "Snappy"),
            ("relaxed", "Relaxed"),
        ],
    );
    for spec in [
        Slider(c"Size (px)", "size", 48.0, 180.0, 2.0, cfg.size, 1.0),
        Slider(
            c"Offset X",
            "offset_x",
            -140.0,
            140.0,
            2.0,
            cfg.offset_x,
            1.0,
        ),
        Slider(
            c"Offset Y",
            "offset_y",
            -140.0,
            140.0,
            2.0,
            cfg.offset_y,
            1.0,
        ),
    ] {
        slider(panel, form, spec);
    }
    let toggles = (gtk.gtk_box_new)(0, 12);
    (gtk.gtk_box_append)(form, toggles);
    for (text, key, value) in [
        (c"Flat shading", "mode", cfg.mode == "flat"),
        (c"Sticker outline", "sticker", cfg.sticker),
        (c"Show bones", "show_bones", cfg.show_bones),
    ] {
        (gtk.gtk_box_append)(toggles, checkbox(panel, text, value, Action::Flag(key)));
    }
    heading(p.ui, form, c"Click Pointer Clarity");
    let markers = (gtk.gtk_box_new)(0, 10);
    (gtk.gtk_box_append)(form, markers);
    choose(
        panel,
        markers,
        "click_marker",
        &cfg.click_marker,
        [
            ("paw", "Paw print"),
            ("dot", "Dot"),
            ("ring", "Ring"),
            ("none", "Off"),
        ],
    );
    choose(
        panel,
        markers,
        "marker_color",
        &cfg.marker_color,
        [
            ("#e9b53a", "Amber"),
            ("#7ea2bf", "Ice"),
            ("#18181b", "Charcoal"),
            ("#e06c7f", "Rose"),
        ],
    );
    heading(p.ui, form, c"Sounds");
    let sound = (gtk.gtk_box_new)(0, 10);
    (gtk.gtk_box_append)(form, sound);
    (gtk.gtk_box_append)(
        sound,
        checkbox(
            panel,
            c"Enable sounds",
            cfg.sound_enabled,
            Action::Flag("sound_enabled"),
        ),
    );
    for (name, effect) in [(c"Test meow", Sound::Meow), (c"Test purr", Sound::Purr)] {
        let button = (gtk.gtk_button_new_with_label)(name.as_ptr());
        (gtk.gtk_box_append)(sound, button);
        bind(panel, button, c"clicked", Action::Sound(effect));
    }
    slider(
        panel,
        form,
        Slider(
            c"Volume %",
            "sound_volume",
            0.0,
            100.0,
            5.0,
            cfg.sound_volume * 100.0,
            0.01,
        ),
    );
    heading(p.ui, form, c"Enabled Moves");
    let grid = (gtk.gtk_grid_new)();
    (gtk.gtk_grid_set_column_spacing)(grid, 18);
    (gtk.gtk_grid_set_row_spacing)(grid, 6);
    (gtk.gtk_box_append)(form, grid);
    for (i, (key, text, enabled)) in [
        ("walk_run", c"Walk & run", cfg.moves.walk_run),
        ("click_swat", c"Click swat", cfg.moves.click_swat),
        ("drag_hold", c"Drag hold-on", cfg.moves.drag_hold),
        ("scroll_roll", c"Scroll roll", cfg.moves.scroll_roll),
        ("shake_tumble", c"Shake tumble", cfg.moves.shake_tumble),
        ("idle_sleep", c"Idle sleep (Zzz)", cfg.moves.idle_sleep),
        ("idle_flourish", c"Idle flourishes", cfg.moves.idle_flourish),
    ]
    .into_iter()
    .enumerate()
    {
        let check = checkbox(panel, text, enabled, Action::Move(key));
        (gtk.gtk_grid_attach)(grid, check, (i % 2) as i32, (i / 2) as i32, 1, 1);
    }
    slider(
        panel,
        form,
        Slider(
            c"Sleep after (s)",
            "idle_sleep_sec",
            6.0,
            120.0,
            2.0,
            cfg.idle_sleep_sec,
            1.0,
        ),
    );
    let lock_row = (gtk.gtk_box_new)(0, 10);
    (gtk.gtk_box_append)(form, lock_row);
    (gtk.gtk_box_append)(
        lock_row,
        checkbox(
            panel,
            c"Rest in corner on cursor lock",
            cfg.rest_on_lock,
            Action::Flag("rest_on_lock"),
        ),
    );
    choose(
        panel,
        lock_row,
        "rest_corner",
        &cfg.rest_corner,
        [
            ("bottom-right", "Bottom right"),
            ("bottom-left", "Bottom left"),
        ],
    );
}

unsafe fn choose(
    panel: &RefCell<Panel<'_>>,
    parent: Ptr,
    key: &'static str,
    current: &str,
    options: impl IntoIterator<Item = (&'static str, impl AsRef<str>)>,
) {
    let p = panel.borrow();
    let gtk = &p.ui.gtk;
    let (ids, labels): (Vec<_>, Vec<_>) = options
        .into_iter()
        .map(|(id, label)| (id, cstring(label.as_ref())))
        .unzip();
    let mut entries: Vec<_> = labels.iter().map(|label| label.as_ptr()).collect();
    entries.push(std::ptr::null());
    let dd = (gtk.gtk_drop_down_new_from_strings)(entries.as_ptr());
    let index = ids.iter().position(|id| *id == current).unwrap_or_default();
    (gtk.gtk_drop_down_set_selected)(dd, index as u32);
    (gtk.gtk_widget_set_hexpand)(dd, 1);
    (gtk.gtk_box_append)(parent, dd);
    bind(panel, dd, c"notify::selected", Action::Choice(key, ids));
}

struct Slider(&'static CStr, &'static str, f64, f64, f64, f64, f64);
unsafe fn slider(
    panel: &RefCell<Panel<'_>>,
    parent: Ptr,
    Slider(text, key, min, max, step, current, factor): Slider,
) {
    let p = panel.borrow();
    let gtk = &p.ui.gtk;
    let row = (gtk.gtk_box_new)(0, 10);
    let heading = label(p.ui, text);
    (gtk.gtk_widget_set_size_request)(heading, 112, -1);
    let scale = (gtk.gtk_scale_new_with_range)(0, min, max, step);
    (gtk.gtk_range_set_value)(scale, current);
    (gtk.gtk_scale_set_draw_value)(scale, 1);
    (gtk.gtk_widget_set_hexpand)(scale, 1);
    (gtk.gtk_box_append)(row, heading);
    (gtk.gtk_box_append)(row, scale);
    (gtk.gtk_box_append)(parent, row);
    bind(panel, scale, c"value-changed", Action::Number(key, factor));
}

unsafe fn checkbox(panel: &RefCell<Panel<'_>>, text: &CStr, active: bool, action: Action) -> Ptr {
    let p = panel.borrow();
    let widget = (p.ui.gtk.gtk_check_button_new_with_label)(text.as_ptr());
    (p.ui.gtk.gtk_check_button_set_active)(widget, i32::from(active));
    bind(panel, widget, c"toggled", action);
    widget
}

unsafe fn bind(panel: &RefCell<Panel<'_>>, widget: Ptr, signal: &CStr, action: Action) {
    let callback = if matches!(action, Action::Choice(..)) {
        std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr, Ptr), Callback>(notify)
    } else {
        std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr), Callback>(activate)
    };
    let binding = Box::into_raw(Box::new(Binding { panel, action }));
    panel
        .borrow()
        .ui
        .connect(widget, signal, callback, binding.cast(), Some(free_binding));
}
unsafe extern "C" fn free_binding(data: Ptr, _closure: Ptr) {
    drop(Box::from_raw(data.cast::<Binding<'_>>()));
}
unsafe extern "C" fn notify(widget: Ptr, _param: Ptr, data: Ptr) {
    activate(widget, data);
}
unsafe extern "C" fn activate(widget: Ptr, data: Ptr) {
    let binding = &*data.cast::<Binding<'_>>();
    let Ok(mut panel) = (&*binding.panel).try_borrow_mut() else {
        return;
    };
    if let Err(err) = panel.action(widget, &binding.action) {
        eprintln!("snowmei settings: {err}");
    }
}

impl Panel<'_> {
    fn action(&mut self, widget: Ptr, action: &Action) -> io::Result<()> {
        let gtk = &self.ui.gtk;
        match action {
            Action::Start => {
                if control::request("status").is_err() && self.overlay.is_none() {
                    let (child, _) = control::start(&std::env::current_exe()?, &[])?;
                    self.overlay = Some(child);
                }
            }
            Action::Pause => {
                if let Some(paused) = control::request("toggle")
                    .ok()
                    .and_then(|reply| reply["paused"].as_bool())
                {
                    self.cfg.paused = paused;
                } else {
                    self.set("paused", json!(!self.cfg.paused), false)?;
                }
                self.refresh_status();
            }
            Action::Stop => {
                control::stop();
                self.refresh_status();
            }
            Action::Trigger(clip) => {
                self.clip = *clip;
                self.time = 0.0;
                if control::request(&format!("trigger {}", clip.id())).is_err() {
                    let sound = match clip {
                        Clip::Meow => Some(Sound::Meow),
                        Clip::Purr360 => Some(Sound::Purr),
                        clip if clip.is_swat() => Some(Sound::Swat),
                        _ => None,
                    };
                    if let Some(sound) = sound {
                        self.player.play(sound, &self.cfg);
                    }
                }
            }
            Action::Sound(sound) => {
                let mut cfg = self.cfg.clone();
                cfg.sound_enabled = true;
                self.player.play(*sound, &cfg);
            }
            Action::Choice(key, ids) => {
                if let Some(id) =
                    ids.get(unsafe { (gtk.gtk_drop_down_get_selected)(widget) } as usize)
                {
                    self.set(key, json!(id), false)?;
                }
            }
            Action::Number(key, factor) => self.set(
                key,
                json!(unsafe { (gtk.gtk_range_get_value)(widget) } * factor),
                false,
            )?,
            Action::Flag(key) => {
                let active = unsafe { (gtk.gtk_check_button_get_active)(widget) } != 0;
                let value = if *key == "mode" {
                    json!(if active { "flat" } else { "lit" })
                } else {
                    json!(active)
                };
                self.set(key, value, false)?;
            }
            Action::Move(key) => self.set(
                key,
                json!(unsafe { (gtk.gtk_check_button_get_active)(widget) } != 0),
                true,
            )?,
        }
        Ok(())
    }

    fn set(&mut self, key: &str, value: Value, moves: bool) -> io::Result<()> {
        let mut config = serde_json::to_value(Config::load(&self.path))?;
        if moves {
            config["moves"][key] = value;
        } else {
            config[key] = value;
        }
        let cfg: Config = serde_json::from_value(config)?;
        cfg.save(&self.path)?;
        self.cfg = cfg;
        // The overlay checks for atomic file replacement every 250 ms.
        unsafe {
            (self.ui.gtk.gtk_widget_queue_draw)(self.preview);
        }
        Ok(())
    }

    fn refresh_status(&mut self) {
        let state = control::request("status")
            .ok()
            .filter(|status| status["ok"] == true);
        let (text, button) = if let Some(status) = state {
            let paused = status["paused"] == true;
            let state = if paused {
                "Paused".into()
            } else {
                format!("Running ({})", status["clip"].as_str().unwrap_or("idle"))
            };
            let input = if status["global_input"] == true {
                "clicks/scroll active"
            } else {
                "motion only"
            };
            (
                format!(
                    "Overlay: {state} · {} · {input}",
                    status["output"].as_str().unwrap_or("default")
                ),
                if paused { c"Resume" } else { c"Pause" },
            )
        } else {
            (
                "Overlay: stopped (press Start to launch on fht-compositor)".into(),
                c"Pause",
            )
        };
        unsafe {
            (self.ui.gtk.gtk_label_set_text)(self.status, cstring(&text).as_ptr());
            (self.ui.gtk.gtk_button_set_label)(self.pause, button.as_ptr());
        }
    }

    fn quit(&self) {
        unsafe {
            (self.ui.glib.g_main_loop_quit)(self.loop_ptr);
        }
    }
}

unsafe extern "C" fn tick(data: Ptr) -> c_int {
    let Ok(mut panel) = (&*data.cast::<RefCell<Panel<'_>>>()).try_borrow_mut() else {
        return 1;
    };
    let now = Instant::now();
    if panel
        .duration
        .is_some_and(|s| now.duration_since(panel.started).as_secs_f64() >= s)
    {
        panel.quit();
        return 1;
    }
    let dt = now
        .duration_since(panel.last)
        .as_secs_f64()
        .clamp(0.001, 0.06);
    panel.last = now;
    panel.time += dt;
    let def = panel.clip.def();
    if def.looping {
        panel.time %= def.duration;
    } else if panel.time >= def.duration {
        panel.clip = def.next;
        panel.time = 0.0;
    }
    if let Some(child) = &mut panel.overlay {
        if !matches!(child.try_wait(), Ok(None)) {
            panel.overlay = None;
        }
    }
    panel.player.reap();
    if now.duration_since(panel.last_status) >= Duration::from_secs(1) {
        panel.last_status = now;
        panel.refresh_status();
    }
    (panel.ui.gtk.gtk_widget_queue_draw)(panel.preview);
    1
}

unsafe extern "C" fn draw(
    _widget: Ptr,
    cr: *mut CairoContext,
    width: c_int,
    height: c_int,
    data: Ptr,
) {
    let Ok(mut panel) = (&*data.cast::<RefCell<Panel<'_>>>()).try_borrow_mut() else {
        return;
    };
    let panel = &mut *panel;
    let canvas = Canvas::borrowed(panel.cairo, cr);
    canvas.color([0.92, 0.92, 0.915], 1.0);
    canvas.paint();
    let p = panel.clip.pose(panel.time);
    let size = f64::from(width.min(height));
    let scene = Scene {
        frame: Frame {
            pose: &p,
            clip: panel.clip,
            time: panel.time,
            yaw: if panel.clip.is_gait() || panel.clip.is_roll() || panel.clip == Clip::Stretch {
                -0.85
            } else {
                -0.16
            },
            coat: paint::coat(&panel.cfg),
            lit: panel.cfg.mode != "flat",
            sticker: panel.cfg.sticker,
        },
        at: [f64::from(width) * 0.5, f64::from(height) * 0.74],
        scale: size / 136.0,
    };
    if let Some(sprite) = &mut panel.sprite {
        if let Err(err) = sprite.draw(&canvas, &scene.frame, scene.at, size) {
            eprintln!("[snowmei-app] GLES draw failed, using Cairo: {err}");
            panel.sprite = None;
        }
    }
    if panel.sprite.is_none() {
        if let Err(err) = crate::fallback::draw(panel.cairo, &canvas, &scene, true) {
            panel.error = Some(err);
            panel.quit();
            return;
        }
    }
    if panel.cfg.show_bones {
        scene.bones(&canvas);
    }
    scene.effects(&canvas);
}
