use crate::{
    gl::Frame,
    gtk::{self, Layer, Ui},
    input::PointerDevices,
    ipc::{Compositor, CursorPoll, Output},
    paint::{self, Cairo, CairoContext, Canvas, Scene, Sprite},
    Args,
};
use libc::{c_int, c_void};
use serde_json::{json, Value};
use snowmei_app::{
    control::{InstanceLock, Server},
    playback::Player,
};
use snowmei_core::{
    config::{config_path, Config},
    rig::Clip,
    state::{self, PointerEvent, State},
};
use std::{
    cell::RefCell,
    fs, io,
    path::PathBuf,
    ptr::null_mut,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type Ptr = *mut c_void;

pub fn run(args: Args) -> io::Result<()> {
    gtk::preload_layer_shell()?;
    let Some(_lock) = InstanceLock::acquire()? else {
        eprintln!("Snowmei overlay is already running.");
        return Ok(());
    };
    let mut backend = Compositor::discover();
    let backend_name = backend.name();
    let cursor_from_ipc = backend.supports_cursor();
    let pos = backend.cursor().ok();
    let output = backend.output_at(pos);
    let initial = pos.unwrap_or([
        output.origin[0] + output.size[0] / 2.0,
        output.origin[1] + output.size[1] / 2.0,
    ]);
    let path = config_path();
    let cfg = args.effective(Config::load(&path));
    let cairo = Cairo::load()?;
    let ui = Ui::new(true)?;
    let layer = Layer::load()?;
    if unsafe { (layer.gtk_layer_is_supported)() } == 0 {
        return Err(io::Error::other(
            "the Wayland compositor does not support layer shell",
        ));
    }
    let sprite = match Sprite::new(
        &cairo,
        (state::size(&cfg) * 2.1)
            .round_ties_even()
            .clamp(160.0, 320.0) as i32,
    ) {
        Ok(sprite) => Some(sprite),
        Err(err) => {
            eprintln!("[snowmei-cursor] GLES unavailable, using Cairo: {err}");
            None
        }
    };
    let pointer = cfg.global_input.then(PointerDevices::open);
    let now = Instant::now();
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let ctl = Server::bind()?;
    let poll = CursorPoll::start(backend, initial)?;
    let local_initial = output.local(initial);
    let state = State::new(local_initial, &cfg, seed);
    let window_ptr = unsafe { (ui.gtk.gtk_window_new)() };
    let area = unsafe { (ui.gtk.gtk_drawing_area_new)() };
    let mut data = Box::new(RefCell::new(Overlay {
        ui: &ui,
        cairo: &cairo,
        window: window_ptr,
        area,
        loop_ptr: null_mut(),
        args,
        backend_name,
        cursor_from_ipc,
        virtual_cursor: local_initial,
        output,
        cfg_path: path.clone(),
        mtime: mtime(&path),
        state,
        cfg,
        sprite,
        pointer,
        events: Vec::new(),
        player: Player::default(),
        ctl,
        poll,
        last_frame: now,
        next_frame: now,
        last_config_check: now,
        started: now,
        error: None,
    }));
    let mut window = ui.widget_loop(window_ptr);
    data.get_mut().loop_ptr = window.loop_ptr;
    let state = data.get_mut();
    let output = &state.output;
    ui.transparent_background();
    // SAFETY: all GTK objects were constructed on this thread; callback data
    // stays boxed until Window destroys the widgets and removes their sources.
    unsafe {
        let gtk = &ui.gtk;
        (layer.gtk_layer_init_for_window)(window_ptr);
        (layer.gtk_layer_set_namespace)(window_ptr, c"snowmei-cursor".as_ptr());
        (layer.gtk_layer_set_layer)(window_ptr, 3);
        (layer.gtk_layer_set_exclusive_zone)(window_ptr, -1);
        (layer.gtk_layer_set_keyboard_mode)(window_ptr, 0);
        for edge in 0..4 {
            (layer.gtk_layer_set_anchor)(window_ptr, edge, 1);
        }
        if let Some(monitor) = ui.monitor(&output.name) {
            (layer.gtk_layer_set_monitor)(window_ptr, monitor);
            (ui.object.g_object_unref)(monitor);
        }
        (gtk.gtk_window_set_title)(window_ptr, c"Snowmei Cursor".as_ptr());
        (gtk.gtk_window_set_default_size)(window_ptr, output.size[0] as i32, output.size[1] as i32);
        (gtk.gtk_window_set_decorated)(window_ptr, 0);
        (gtk.gtk_widget_set_focusable)(window_ptr, 0);
        (gtk.gtk_widget_add_css_class)(window_ptr, c"snowmei-overlay".as_ptr());
        (gtk.gtk_widget_set_hexpand)(area, 1);
        (gtk.gtk_widget_set_vexpand)(area, 1);
        (gtk.gtk_window_set_child)(window_ptr, area);
        let ptr = (&mut *data as *mut RefCell<Overlay<'_>>).cast();
        (gtk.gtk_drawing_area_set_draw_func)(area, Some(draw), ptr, None);
        for signal in [c"realize", c"map"] {
            ui.connect(
                window_ptr,
                signal,
                std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr), unsafe extern "C" fn()>(
                    click_through,
                ),
                ptr,
                None,
            );
        }
        window.every(8, tick, ptr);
    }
    window.signals();
    let state = data.borrow();
    println!(
        "[snowmei-cursor] Active on {} ({}x{}), backend={}, coat={}, size={}px, global_input={}",
        state.output.name,
        state.output.size[0],
        state.output.size[1],
        state.backend_name,
        state.cfg.coat,
        state.cfg.size,
        state.pointer.as_ref().is_some_and(PointerDevices::active)
    );
    drop(state);
    window.run();
    drop(window);
    match data.get_mut().error.take() {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

fn mtime(path: &std::path::Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

struct Overlay<'a> {
    ui: &'a Ui,
    cairo: &'a Cairo,
    window: Ptr,
    area: Ptr,
    loop_ptr: Ptr,
    args: Args,
    backend_name: &'static str,
    cursor_from_ipc: bool,
    virtual_cursor: [f64; 2],
    output: Output,
    cfg_path: PathBuf,
    mtime: Option<SystemTime>,
    cfg: Config,
    state: State,
    sprite: Option<Sprite<'a>>,
    pointer: Option<PointerDevices>,
    events: Vec<PointerEvent>,
    player: Player,
    ctl: Server,
    poll: CursorPoll,
    last_frame: Instant,
    next_frame: Instant,
    last_config_check: Instant,
    started: Instant,
    error: Option<io::Error>,
}

impl Overlay<'_> {
    fn queue_draw(&self) {
        unsafe {
            (self.ui.gtk.gtk_widget_queue_draw)(self.area);
        }
    }
    fn quit(&self) {
        unsafe {
            (self.ui.glib.g_main_loop_quit)(self.loop_ptr);
        }
    }
    fn reload(&mut self) {
        let stamp = mtime(&self.cfg_path);
        self.mtime = stamp;
        self.cfg = self.args.effective(Config::load(&self.cfg_path));
        self.next_frame = Instant::now();
        match (self.cfg.global_input, self.pointer.is_some()) {
            (true, false) => self.pointer = Some(PointerDevices::open()),
            (false, true) => {
                self.pointer = None;
                self.events.push(PointerEvent::LeftUp);
            }
            _ => {}
        }
        self.queue_draw();
    }
    fn command(&mut self, cmd: &str) -> (Value, bool) {
        let mut parts = cmd.split_whitespace();
        let command = parts.next().unwrap_or("");
        let reply = match command.to_ascii_lowercase().as_str() {
            "status" => {
                let resting_mode = if self.state.resting_corner {
                    Some("lock")
                } else if self.state.resting_video {
                    Some("video")
                } else {
                    None
                };
                json!({"ok": true, "paused": self.cfg.paused, "clip": self.state.clip.id(), "coat": self.cfg.coat,
                "size": self.cfg.size, "output": self.output.name, "backend": self.backend_name,
                "resting": self.state.resting_corner || self.state.resting_video,
                "resting_mode": resting_mode,
                "global_input": self.pointer.as_ref().is_some_and(PointerDevices::active)})
            }
            "reload" => {
                self.reload();
                json!({"ok": true})
            }
            "pause" | "resume" | "toggle" => {
                let paused = if command.eq_ignore_ascii_case("toggle") {
                    !self.cfg.paused
                } else {
                    command.eq_ignore_ascii_case("pause")
                };
                let mut disk = Config::load(&self.cfg_path);
                disk.paused = paused;
                match disk.save(&self.cfg_path) {
                    Ok(()) => {
                        self.reload();
                        json!({"ok": true, "paused": paused})
                    }
                    Err(err) => json!({"ok": false, "error": err.to_string()}),
                }
            }
            "trigger" => {
                let id = parts.next().unwrap_or("");
                if let Some(clip) = Clip::from_id(id) {
                    if let Some(sound) = self.state.trigger(clip) {
                        self.player.play(sound, &self.cfg);
                    }
                    json!({"ok": true, "clip": id})
                } else {
                    json!({"ok": false, "error": format!("unknown clip: {id}")})
                }
            }
            "quit" => return (json!({"ok": true}), true),
            "" => json!({"ok": false, "error": "empty"}),
            _ => json!({"ok": false, "error": format!("unknown cmd: {command}")}),
        };
        (reply, false)
    }

    fn tick(&mut self) {
        while let Ok(request) = self.ctl.requests.try_recv() {
            let (reply, quit) = self.command(&request.text);
            let _ = request.reply.send(reply);
            if quit {
                self.quit();
                return;
            }
        }
        let now = Instant::now();
        if self
            .args
            .duration
            .is_some_and(|seconds| self.started.elapsed().as_secs_f64() >= seconds)
        {
            self.quit();
            return;
        }
        if now.duration_since(self.last_config_check) >= Duration::from_millis(250) {
            self.last_config_check = now;
            if mtime(&self.cfg_path) != self.mtime {
                self.reload();
            }
        }
        let period = Duration::from_millis(
            (1000.0 / f64::from(self.cfg.fps.clamp(20, 120)))
                .round()
                .max(8.0) as u64,
        );
        if now < self.next_frame {
            return;
        }
        let dt = now.duration_since(self.last_frame);
        // Keep the fractional remainder, so an 11 ms target isn't rounded up
        // to every other iteration of the 8 ms GLib timer.
        let late = now.duration_since(self.next_frame);
        self.next_frame =
            now + period - Duration::from_nanos((late.as_nanos() % period.as_nanos()) as u64);
        self.last_frame = now;
        let (raw_motion, raw_delta) = if let Some(pointer) = &mut self.pointer {
            pointer.drain(now, &mut self.events);
            (pointer.take_rel_motion(), pointer.take_rel_delta())
        } else {
            (0.0, [0.0, 0.0])
        };
        let cursor = if self.cursor_from_ipc {
            self.output.local(self.poll.position())
        } else {
            self.virtual_cursor[0] =
                (self.virtual_cursor[0] + raw_delta[0]).clamp(0.0, self.output.size[0].max(1.0));
            self.virtual_cursor[1] =
                (self.virtual_cursor[1] + raw_delta[1]).clamp(0.0, self.output.size[1].max(1.0));
            self.virtual_cursor
        };
        let focused = self.poll.focused_window();
        if self.cursor_from_ipc {
            self.state.update_lock(
                cursor,
                raw_motion,
                focused.map(|w| w.id),
                self.output.size,
                &self.cfg,
            );
        }
        self.state.update_video_rest(
            cursor,
            focused.map(|w| w.id),
            focused.is_some_and(|w| w.fullscreen),
            &self.cfg,
        );
        let player = &mut self.player;
        self.state.tick(
            dt.as_secs_f64(),
            cursor,
            self.output.size,
            &self.cfg,
            self.events.drain(..),
            |sound| player.play(sound, &self.cfg),
        );
        player.reap();
        if !self.cfg.paused {
            self.queue_draw();
        }
    }
}

unsafe extern "C" fn tick(data: Ptr) -> c_int {
    if let Ok(mut state) = (&*data.cast::<RefCell<Overlay<'_>>>()).try_borrow_mut() {
        state.tick();
    }
    1
}
unsafe extern "C" fn draw(_area: Ptr, cr: *mut CairoContext, w: c_int, h: c_int, data: Ptr) {
    let Ok(mut state) = (&*data.cast::<RefCell<Overlay<'_>>>()).try_borrow_mut() else {
        return;
    };
    let state = &mut *state;
    if state.output.name == "default" && w > 0 && h > 0 {
        state.output.size = [f64::from(w), f64::from(h)];
    }
    if state.cfg.paused {
        return;
    }
    let canvas = Canvas::borrowed(state.cairo, cr);
    paint::markers(&canvas, &state.state, &state.cfg);
    let pose = state.state.pose(&state.cfg);
    let scene = Scene {
        frame: Frame {
            pose: &pose,
            clip: state.state.clip,
            time: state.state.clip_time,
            yaw: state.state.yaw,
            coat: paint::coat(&state.cfg),
            lit: state.cfg.mode != "flat",
            sticker: state.cfg.sticker,
        },
        at: state.state.cat,
        scale: state::scale(&state.cfg),
    };
    let mut changed = true;
    if let Some(sprite) = &mut state.sprite {
        match sprite.draw(
            &canvas,
            &scene.frame,
            scene.at,
            state::size(&state.cfg) * 1.48,
        ) {
            Ok(rendered) => changed = rendered,
            Err(err) => {
                eprintln!("[snowmei-cursor] GLES draw failed, using Cairo: {err}");
                state.sprite = None;
            }
        }
    }
    if state.sprite.is_none() {
        if let Err(err) = crate::fallback::draw(state.cairo, &canvas, &scene, false) {
            state.error = Some(err);
            state.quit();
            return;
        }
    }
    if changed {
        state.state.record_visible_pose(pose);
    }
    if state.cfg.show_bones {
        scene.bones(&canvas);
    }
    scene.effects(&canvas);
}
unsafe extern "C" fn click_through(_widget: Ptr, data: Ptr) {
    let Ok(state) = (&*data.cast::<RefCell<Overlay<'_>>>()).try_borrow() else {
        return;
    };
    let surface = (state.ui.gtk.gtk_native_get_surface)(state.window);
    if surface.is_null() {
        return;
    }
    let region = (state.cairo.cairo_region_create)();
    if (state.cairo.cairo_region_status)(region) == 0 {
        // GDK copies the empty region and applies it with wl_surface.set_input_region.
        (state.ui.gtk.gdk_surface_set_input_region)(surface, region);
    }
    (state.cairo.cairo_region_destroy)(region);
}
