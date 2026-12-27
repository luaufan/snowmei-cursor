//! GTK4, GDK, GLib and layer-shell C ABIs. All use is on the main thread.
use crate::{
    ffi::bindings,
    paint::{CairoContext, CairoRegion},
};
use libc::{c_char, c_int, c_uint, c_ulong, c_void};
use std::{
    ffi::{CStr, CString, OsStr, OsString},
    io,
    os::unix::process::CommandExt,
    process::Command,
    ptr::null_mut,
};

type Ptr = *mut c_void;
type Source = unsafe extern "C" fn(Ptr) -> c_int;
type Destroy = unsafe extern "C" fn(Ptr);
type Draw = unsafe extern "C" fn(Ptr, *mut CairoContext, c_int, c_int, Ptr);
type Callback = unsafe extern "C" fn();
type ClosureNotify = unsafe extern "C" fn(Ptr, Ptr);

bindings! {
    pub struct Gtk(c"libgtk-4.so.1") {
        fn gtk_init_check() -> c_int;
        fn gtk_window_new() -> Ptr;
        fn gtk_window_destroy(Ptr);
        fn gtk_window_set_child(Ptr, Ptr);
        fn gtk_window_set_title(Ptr, *const c_char);
        fn gtk_window_set_default_size(Ptr, c_int, c_int);
        fn gtk_window_set_decorated(Ptr, c_int);
        fn gtk_window_present(Ptr);
        fn gtk_native_get_surface(Ptr) -> Ptr;
        fn gtk_css_provider_new() -> Ptr;
        fn gtk_css_provider_load_from_data(Ptr, *const c_char, isize);
        fn gtk_style_context_add_provider_for_display(Ptr, Ptr, c_uint);
        fn gtk_drawing_area_new() -> Ptr;
        fn gtk_drawing_area_set_draw_func(Ptr, Option<Draw>, Ptr, Option<Destroy>);
        fn gtk_drawing_area_set_content_width(Ptr, c_int);
        fn gtk_drawing_area_set_content_height(Ptr, c_int);
        fn gtk_widget_set_hexpand(Ptr, c_int);
        fn gtk_widget_set_vexpand(Ptr, c_int);
        fn gtk_widget_set_focusable(Ptr, c_int);
        fn gtk_widget_set_size_request(Ptr, c_int, c_int);
        fn gtk_widget_set_margin_top(Ptr, c_int);
        fn gtk_widget_set_margin_bottom(Ptr, c_int);
        fn gtk_widget_set_margin_start(Ptr, c_int);
        fn gtk_widget_set_margin_end(Ptr, c_int);
        fn gtk_widget_add_css_class(Ptr, *const c_char);
        fn gtk_widget_queue_draw(Ptr);
        fn gtk_box_new(c_int, c_int) -> Ptr;
        fn gtk_box_append(Ptr, Ptr);
        fn gtk_frame_new(*const c_char) -> Ptr;
        fn gtk_frame_set_child(Ptr, Ptr);
        fn gtk_scrolled_window_new() -> Ptr;
        fn gtk_scrolled_window_set_child(Ptr, Ptr);
        fn gtk_label_new(*const c_char) -> Ptr;
        fn gtk_label_set_text(Ptr, *const c_char);
        fn gtk_label_set_xalign(Ptr, f32);
        fn gtk_label_set_wrap(Ptr, c_int);
        fn gtk_label_set_selectable(Ptr, c_int);
        fn gtk_button_new_with_label(*const c_char) -> Ptr;
        fn gtk_button_set_label(Ptr, *const c_char);
        fn gtk_flow_box_new() -> Ptr;
        fn gtk_flow_box_set_max_children_per_line(Ptr, c_uint);
        fn gtk_flow_box_set_selection_mode(Ptr, c_int);
        fn gtk_flow_box_set_row_spacing(Ptr, c_uint);
        fn gtk_flow_box_set_column_spacing(Ptr, c_uint);
        fn gtk_flow_box_append(Ptr, Ptr);
        fn gtk_drop_down_new_from_strings(*const *const c_char) -> Ptr;
        fn gtk_drop_down_set_selected(Ptr, c_uint);
        fn gtk_drop_down_get_selected(Ptr) -> c_uint;
        fn gtk_scale_new_with_range(c_int, f64, f64, f64) -> Ptr;
        fn gtk_scale_set_draw_value(Ptr, c_int);
        fn gtk_range_set_value(Ptr, f64);
        fn gtk_range_get_value(Ptr) -> f64;
        fn gtk_check_button_new_with_label(*const c_char) -> Ptr;
        fn gtk_check_button_set_active(Ptr, c_int);
        fn gtk_check_button_get_active(Ptr) -> c_int;
        fn gtk_grid_new() -> Ptr;
        fn gtk_grid_set_column_spacing(Ptr, c_uint);
        fn gtk_grid_set_row_spacing(Ptr, c_uint);
        fn gtk_grid_attach(Ptr, Ptr, c_int, c_int, c_int, c_int);
        fn gdk_display_get_default() -> Ptr;
        fn gdk_display_get_monitors(Ptr) -> Ptr;
        fn gdk_monitor_get_connector(Ptr) -> *const c_char;
        fn gdk_surface_set_input_region(Ptr, *mut CairoRegion);
    }
}

bindings! {
    pub struct Layer(c"libgtk4-layer-shell.so.0") {
        fn gtk_layer_is_supported() -> c_int;
        fn gtk_layer_init_for_window(Ptr);
        fn gtk_layer_set_namespace(Ptr, *const c_char);
        fn gtk_layer_set_layer(Ptr, c_int);
        fn gtk_layer_set_exclusive_zone(Ptr, c_int);
        fn gtk_layer_set_keyboard_mode(Ptr, c_int);
        fn gtk_layer_set_anchor(Ptr, c_int, c_int);
        fn gtk_layer_set_monitor(Ptr, Ptr);
    }
}

bindings! {
    pub struct Glib(c"libglib-2.0.so.0") {
        fn g_main_loop_new(Ptr, c_int) -> Ptr;
        fn g_main_loop_run(Ptr);
        fn g_main_loop_quit(Ptr);
        fn g_main_loop_unref(Ptr);
        fn g_timeout_add_full(c_int, c_uint, Option<Source>, Ptr, Option<Destroy>) -> c_uint;
        fn g_unix_signal_add_full(c_int, c_int, Option<Source>, Ptr, Option<Destroy>) -> c_uint;
        fn g_source_remove(c_uint) -> c_int;
    }
}
bindings! {
    pub struct GObject(c"libgobject-2.0.so.0") {
        fn g_signal_connect_data(Ptr, *const c_char, Option<Callback>, Ptr, Option<ClosureNotify>, c_uint) -> c_ulong;
        fn g_object_unref(Ptr);
    }
}
bindings! {
    pub struct Gio(c"libgio-2.0.so.0") {
        fn g_list_model_get_n_items(Ptr) -> c_uint;
        fn g_list_model_get_item(Ptr, c_uint) -> Ptr;
    }
}

pub struct Ui {
    pub gtk: Gtk,
    pub glib: Glib,
    pub object: GObject,
    pub gio: Gio,
}
impl Ui {
    pub fn new(wayland_only: bool) -> io::Result<Self> {
        if wayland_only && std::env::var_os("GDK_BACKEND").is_none() {
            std::env::set_var("GDK_BACKEND", "wayland");
        }
        // Fullscreen transparent layer-shell DrawingAreas spin CPU under GTK4's
        // GPU swapchain backends on NVIDIA; Cairo SHM drops idle CPU ~7x while
        // keeping offscreen GLES3 SDF rendering on the GPU.
        if wayland_only && std::env::var_os("GSK_RENDERER").is_none() {
            std::env::set_var("GSK_RENDERER", "cairo");
        }
        let gtk = Gtk::load()?;
        // SAFETY: initialization happens once on the main thread before constructing GTK widgets.
        if unsafe { (gtk.gtk_init_check)() } == 0 {
            return Err(io::Error::other("GTK could not open a display"));
        }
        Ok(Self {
            gtk,
            glib: Glib::load()?,
            object: GObject::load()?,
            gio: Gio::load()?,
        })
    }
    pub fn widget_loop(&self, window: Ptr) -> Window<'_> {
        let loop_ptr = unsafe { (self.glib.g_main_loop_new)(null_mut(), 0) };
        Window {
            ui: self,
            window,
            loop_ptr,
            sources: Vec::new(),
            quit: Box::new(Quit {
                loop_ptr,
                call: self.glib.g_main_loop_quit,
            }),
        }
    }
    pub fn monitor(&self, name: &str) -> Option<Ptr> {
        unsafe {
            let display = (self.gtk.gdk_display_get_default)();
            if display.is_null() {
                return None;
            }
            let list = (self.gtk.gdk_display_get_monitors)(display);
            for i in 0..(self.gio.g_list_model_get_n_items)(list) {
                let monitor = (self.gio.g_list_model_get_item)(list, i);
                if monitor.is_null() {
                    continue;
                }
                let connector = (self.gtk.gdk_monitor_get_connector)(monitor);
                if !connector.is_null() && CStr::from_ptr(connector).to_bytes() == name.as_bytes() {
                    return Some(monitor);
                }
                (self.object.g_object_unref)(monitor);
            }
            None
        }
    }
    pub fn transparent_background(&self) {
        let css = c"window.snowmei-overlay, window.snowmei-overlay drawingarea { background: transparent; background-color: rgba(0,0,0,0); }";
        unsafe {
            let provider = (self.gtk.gtk_css_provider_new)();
            (self.gtk.gtk_css_provider_load_from_data)(provider, css.as_ptr(), -1);
            (self.gtk.gtk_style_context_add_provider_for_display)(
                (self.gtk.gdk_display_get_default)(),
                provider,
                600,
            );
            (self.object.g_object_unref)(provider);
        }
    }

    /// The caller must keep the signal data alive until the widget is destroyed.
    pub unsafe fn connect(
        &self,
        widget: Ptr,
        signal: &CStr,
        callback: Callback,
        data: Ptr,
        destroy: Option<ClosureNotify>,
    ) {
        (self.object.g_signal_connect_data)(
            widget,
            signal.as_ptr(),
            Some(callback),
            data,
            destroy,
            0,
        );
    }
}

struct Quit {
    loop_ptr: Ptr,
    call: unsafe extern "C" fn(Ptr),
}
pub struct Window<'a> {
    ui: &'a Ui,
    pub window: Ptr,
    pub loop_ptr: Ptr,
    sources: Vec<c_uint>,
    quit: Box<Quit>,
}
impl Window<'_> {
    pub unsafe fn every(&mut self, millis: u32, callback: Source, data: Ptr) {
        self.sources.push((self.ui.glib.g_timeout_add_full)(
            0,
            millis,
            Some(callback),
            data,
            None,
        ));
    }
    pub fn signals(&mut self) {
        unsafe {
            let data = (&mut *self.quit as *mut Quit).cast();
            self.ui.connect(
                self.window,
                c"close-request",
                std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr) -> c_int, Callback>(close),
                data,
                None,
            );
            for signal in [libc::SIGINT, libc::SIGTERM] {
                self.sources.push((self.ui.glib.g_unix_signal_add_full)(
                    0,
                    signal,
                    Some(quit_signal),
                    data,
                    None,
                ));
            }
        }
    }
    pub fn run(&self) {
        unsafe {
            (self.ui.gtk.gtk_window_present)(self.window);
            (self.ui.glib.g_main_loop_run)(self.loop_ptr);
        }
    }
}
impl Drop for Window<'_> {
    fn drop(&mut self) {
        unsafe {
            for id in self.sources.drain(..) {
                (self.ui.glib.g_source_remove)(id);
            }
            (self.ui.gtk.gtk_window_destroy)(self.window);
            (self.ui.glib.g_main_loop_unref)(self.loop_ptr);
        }
    }
}
unsafe extern "C" fn quit_signal(data: Ptr) -> c_int {
    let quit = &*data.cast::<Quit>();
    (quit.call)(quit.loop_ptr);
    1 // Removed by Window once the loop exits.
}
unsafe extern "C" fn close(_widget: Ptr, data: Ptr) -> c_int {
    quit_signal(data)
}

pub fn preload_layer_shell() -> io::Result<()> {
    let current = std::env::var_os("LD_PRELOAD").unwrap_or_default();
    let present = current
        .to_string_lossy()
        .split(|ch: char| ch == ':' || ch.is_whitespace())
        .any(|part| {
            std::path::Path::new(part).file_name() == Some(OsStr::new("libgtk4-layer-shell.so.0"))
        });
    if present {
        return Ok(());
    }
    let paths = [
        "/usr/lib/x86_64-linux-gnu/libgtk4-layer-shell.so.0",
        "/lib/x86_64-linux-gnu/libgtk4-layer-shell.so.0",
        "/usr/lib/aarch64-linux-gnu/libgtk4-layer-shell.so.0",
        "/usr/lib/libgtk4-layer-shell.so.0",
        "/usr/lib64/libgtk4-layer-shell.so.0",
    ];
    let layer = paths
        .into_iter()
        .find(|p| std::path::Path::new(p).is_file())
        .unwrap_or("libgtk4-layer-shell.so.0");
    let mut preload = OsString::from(layer);
    if !current.is_empty() {
        preload.push(":");
        preload.push(current);
    }
    Err(Command::new(std::env::current_exe()?)
        .args(std::env::args_os().skip(1))
        .env("LD_PRELOAD", preload)
        .exec())
}

pub fn cstring(value: &str) -> CString {
    CString::new(value.replace('\0', "�")).expect("interior NUL stripped")
}
