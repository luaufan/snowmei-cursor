//! Cairo compositing for the GLES sprite, click indicators and animated effects.
use crate::{
    ffi::bindings,
    gl::{Frame, Renderer},
};
use libc::{c_char, c_double, c_int};
use snowmei_core::{
    config::Config,
    rig::{self, Coat},
    state::{Marker, State},
};
use std::f64::consts::{PI, TAU};
use std::ffi::{CStr, CString};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::NonNull;

#[repr(C)]
pub struct CairoContext {
    _opaque: [u8; 0],
}
#[repr(C)]
pub struct CairoSurface {
    _opaque: [u8; 0],
}
#[repr(C)]
pub struct CairoRegion {
    _opaque: [u8; 0],
}
#[repr(C)]
pub struct CairoPattern {
    _opaque: [u8; 0],
}
type Cr = *mut CairoContext;
type Surf = *mut CairoSurface;

bindings! {
    pub struct Cairo(c"libcairo.so.2") {
        fn cairo_image_surface_create(c_int, c_int, c_int) -> Surf;
        fn cairo_image_surface_get_data(Surf) -> *mut u8;
        fn cairo_image_surface_get_stride(Surf) -> c_int;
        fn cairo_surface_status(Surf) -> c_int;
        fn cairo_surface_flush(Surf);
        fn cairo_surface_mark_dirty(Surf);
        fn cairo_surface_write_to_png(Surf, *const c_char) -> c_int;
        fn cairo_surface_destroy(Surf);
        fn cairo_create(Surf) -> Cr;
        fn cairo_destroy(Cr);
        fn cairo_status(Cr) -> c_int;
        fn cairo_region_create() -> *mut CairoRegion;
        fn cairo_region_status(*const CairoRegion) -> c_int;
        fn cairo_region_destroy(*mut CairoRegion);
        fn cairo_save(Cr);
        fn cairo_restore(Cr);
        fn cairo_translate(Cr, c_double, c_double);
        fn cairo_scale(Cr, c_double, c_double);
        fn cairo_rotate(Cr, c_double);
        fn cairo_set_source_surface(Cr, Surf, c_double, c_double);
        fn cairo_set_source(Cr, *mut CairoPattern);
        fn cairo_set_operator(Cr, c_int);
        fn cairo_set_source_rgba(Cr, c_double, c_double, c_double, c_double);
        fn cairo_pattern_create_linear(c_double, c_double, c_double, c_double) -> *mut CairoPattern;
        fn cairo_pattern_create_radial(c_double, c_double, c_double, c_double, c_double, c_double) -> *mut CairoPattern;
        fn cairo_pattern_add_color_stop_rgba(*mut CairoPattern, c_double, c_double, c_double, c_double, c_double);
        fn cairo_pattern_destroy(*mut CairoPattern);
        fn cairo_set_line_width(Cr, c_double);
        fn cairo_set_line_cap(Cr, c_int);
        fn cairo_new_path(Cr);
        fn cairo_close_path(Cr);
        fn cairo_move_to(Cr, c_double, c_double);
        fn cairo_line_to(Cr, c_double, c_double);
        fn cairo_curve_to(Cr, c_double, c_double, c_double, c_double, c_double, c_double);
        fn cairo_arc(Cr, c_double, c_double, c_double, c_double, c_double);
        fn cairo_rectangle(Cr, c_double, c_double, c_double, c_double);
        fn cairo_fill(Cr);
        fn cairo_fill_preserve(Cr);
        fn cairo_stroke(Cr);
        fn cairo_paint(Cr);
        fn cairo_paint_with_alpha(Cr, c_double);
        fn cairo_select_font_face(Cr, *const c_char, c_int, c_int);
        fn cairo_set_font_size(Cr, c_double);
        fn cairo_show_text(Cr, *const c_char);
    }
}

pub struct Surface<'a> {
    api: &'a Cairo,
    ptr: NonNull<CairoSurface>,
    width: i32,
    height: i32,
}
impl<'a> Surface<'a> {
    pub fn new(api: &'a Cairo, width: i32, height: i32) -> io::Result<Self> {
        // SAFETY: ARGB32 is format 0. The surface owns its image data.
        let ptr = NonNull::new(unsafe { (api.cairo_image_surface_create)(0, width, height) })
            .ok_or_else(|| io::Error::other("could not allocate Cairo surface"))?;
        let surface = Self {
            api,
            ptr,
            width,
            height,
        };
        check(unsafe { (api.cairo_surface_status)(ptr.as_ptr()) })?;
        Ok(surface)
    }

    fn update(&mut self, renderer: &Renderer) {
        assert_eq!(
            (self.width, self.height),
            (renderer.size(), renderer.size())
        );
        // SAFETY: Cairo owns a valid ARGB32 buffer for these dimensions. The
        // surface is fresh and unshared; old GTK snapshots keep their own surface.
        unsafe {
            let ptr = self.ptr.as_ptr();
            (self.api.cairo_surface_flush)(ptr);
            let stride = (self.api.cairo_image_surface_get_stride)(ptr) as usize;
            let bytes = std::slice::from_raw_parts_mut(
                (self.api.cairo_image_surface_get_data)(ptr),
                stride * self.height as usize,
            );
            for (dst, src) in bytes.chunks_exact_mut(stride).zip(renderer.argb_rows()) {
                for (pixel, argb) in dst.as_chunks_mut::<4>().0.iter_mut().zip(src) {
                    pixel.copy_from_slice(&argb);
                }
            }
            (self.api.cairo_surface_mark_dirty)(ptr);
        }
    }

    pub fn draw(&self, draw: impl FnOnce(&Canvas<'_>) -> io::Result<()>) -> io::Result<()> {
        let cr = unsafe { (self.api.cairo_create)(self.ptr.as_ptr()) };
        let context = OwnedContext(self.api, cr);
        check(unsafe { (self.api.cairo_status)(cr) })?;
        draw(&Canvas {
            api: self.api,
            cr: context.1,
        })?;
        check(unsafe { (self.api.cairo_status)(cr) })
    }

    pub fn write(&self, path: &Path) -> io::Result<()> {
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ppm"))
        {
            let mut file = io::BufWriter::new(std::fs::File::create(path)?);
            writeln!(file, "P6\n{} {}\n255", self.width, self.height)?;
            unsafe {
                (self.api.cairo_surface_flush)(self.ptr.as_ptr());
                let stride = (self.api.cairo_image_surface_get_stride)(self.ptr.as_ptr()) as usize;
                let data = std::slice::from_raw_parts(
                    (self.api.cairo_image_surface_get_data)(self.ptr.as_ptr()),
                    stride * self.height as usize,
                );
                let mut rgb = Vec::with_capacity(self.width as usize * 3);
                for row in data.chunks_exact(stride) {
                    for px in row.as_chunks::<4>().0.iter().take(self.width as usize) {
                        let [_, r, g, b] = u32::from_ne_bytes(*px).to_be_bytes();
                        rgb.extend([r, g, b]);
                    }
                    file.write_all(&rgb)?;
                    rgb.clear();
                }
            }
            return file.flush();
        }
        let filename = CString::new(path.as_os_str().as_bytes())?;
        check(unsafe {
            (self.api.cairo_surface_write_to_png)(self.ptr.as_ptr(), filename.as_ptr())
        })
    }
}
impl Drop for Surface<'_> {
    fn drop(&mut self) {
        unsafe {
            (self.api.cairo_surface_destroy)(self.ptr.as_ptr());
        }
    }
}
struct OwnedContext<'a>(&'a Cairo, Cr);
impl Drop for OwnedContext<'_> {
    fn drop(&mut self) {
        unsafe {
            (self.0.cairo_destroy)(self.1);
        }
    }
}
fn check(status: i32) -> io::Result<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!("Cairo status {status}")))
    }
}

pub struct Canvas<'a> {
    api: &'a Cairo,
    cr: Cr,
}
macro_rules! canvas_methods {
    ($(fn $name:ident($($arg:ident: $type:ty),*) = $native:ident;)*) => {$ (
        pub fn $name(&self, $($arg: $type),*) { unsafe { (self.api.$native)(self.cr, $($arg),*); } }
    )*};
}
impl<'a> Canvas<'a> {
    /// # Safety
    /// `cr` is borrowed from a live Cairo drawing callback for `'a`.
    pub unsafe fn borrowed(api: &'a Cairo, cr: Cr) -> Self {
        Self { api, cr }
    }
    canvas_methods! {
        fn save() = cairo_save;
        fn restore() = cairo_restore;
        fn translate(x: f64, y: f64) = cairo_translate;
        fn scale(x: f64, y: f64) = cairo_scale;
        fn rotate(angle: f64) = cairo_rotate;
        fn paint() = cairo_paint;
        fn paint_alpha(alpha: f64) = cairo_paint_with_alpha;
        fn operator(operator: i32) = cairo_set_operator;
        fn width(w: f64) = cairo_set_line_width;
        fn cap(cap: i32) = cairo_set_line_cap;
        fn path() = cairo_new_path;
        fn close() = cairo_close_path;
        fn move_to(x: f64, y: f64) = cairo_move_to;
        fn line_to(x: f64, y: f64) = cairo_line_to;
        fn curve_to(x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) = cairo_curve_to;
        fn arc(x: f64, y: f64, r: f64, start: f64, end: f64) = cairo_arc;
        fn rect(x: f64, y: f64, w: f64, h: f64) = cairo_rectangle;
        fn fill() = cairo_fill;
        fn fill_preserve() = cairo_fill_preserve;
        fn stroke() = cairo_stroke;
    }
    pub fn color(&self, [r, g, b]: [f64; 3], a: f64) {
        unsafe {
            (self.api.cairo_set_source_rgba)(self.cr, r, g, b, a);
        }
    }
    pub fn circle(&self, x: f64, y: f64, radius: f64) {
        self.path();
        self.arc(x, y, radius, 0.0, TAU);
    }
    pub fn font(&self, size: f64, bold: bool) {
        unsafe {
            (self.api.cairo_select_font_face)(self.cr, c"Sans".as_ptr(), 0, i32::from(bold));
            (self.api.cairo_set_font_size)(self.cr, size);
        }
    }
    pub fn text(&self, value: &CStr) {
        unsafe {
            (self.api.cairo_show_text)(self.cr, value.as_ptr());
        }
    }
    pub fn image(&self, surface: &Surface<'_>, x: f64, y: f64) {
        unsafe {
            (self.api.cairo_set_source_surface)(self.cr, surface.ptr.as_ptr(), x, y);
        }
    }
    pub fn linear(&self, [x0, y0, x1, y1]: [f64; 4], stops: &[(f64, [f64; 3], f64)]) {
        unsafe {
            self.gradient(
                (self.api.cairo_pattern_create_linear)(x0, y0, x1, y1),
                stops,
            );
        }
    }
    pub fn radial(&self, [x0, y0, r0, x1, y1, r1]: [f64; 6], stops: &[(f64, [f64; 3], f64)]) {
        unsafe {
            self.gradient(
                (self.api.cairo_pattern_create_radial)(x0, y0, r0, x1, y1, r1),
                stops,
            );
        }
    }
    unsafe fn gradient(&self, pattern: *mut CairoPattern, stops: &[(f64, [f64; 3], f64)]) {
        for &(offset, [r, g, b], a) in stops {
            (self.api.cairo_pattern_add_color_stop_rgba)(pattern, offset, r, g, b, a);
        }
        (self.api.cairo_set_source)(self.cr, pattern);
        (self.api.cairo_pattern_destroy)(pattern);
    }
    fn place(&self, image: &Surface<'_>, [x, y]: [f64; 2], size: f64) {
        self.save();
        self.translate(x - size * 0.5, y - size * 0.65);
        self.scale(
            size / f64::from(image.width),
            size / f64::from(image.height),
        );
        unsafe {
            (self.api.cairo_set_source_surface)(self.cr, image.ptr.as_ptr(), 0.0, 0.0);
        }
        self.rect(0.0, 0.0, f64::from(image.width), f64::from(image.height));
        self.fill();
        self.restore();
    }
}

pub struct Sprite<'a> {
    api: &'a Cairo,
    renderer: Renderer,
    image: Option<Surface<'a>>,
}
impl<'a> Sprite<'a> {
    pub fn new(api: &'a Cairo, size: i32) -> io::Result<Self> {
        Ok(Self {
            api,
            renderer: Renderer::new(size)?,
            image: None,
        })
    }
    pub fn draw(
        &mut self,
        canvas: &Canvas<'_>,
        frame: &Frame<'_>,
        at: [f64; 2],
        size: f64,
    ) -> io::Result<bool> {
        let changed = self.renderer.render(frame)?;
        if changed || self.image.is_none() {
            let size = self.renderer.size();
            let mut surface = Surface::new(self.api, size, size)?;
            surface.update(&self.renderer);
            self.image = Some(surface);
        }
        canvas.place(self.image.as_ref().unwrap(), at, size);
        Ok(changed)
    }
}

pub fn markers(cr: &Canvas<'_>, state: &State, cfg: &Config) {
    let kind = cfg.click_marker.as_str();
    if kind == "none" {
        return;
    }
    let rgb = rig::hex_rgb(&cfg.marker_color);
    let size = cfg.marker_size.clamp(0.1, 10.0);
    for marker in &state.markers {
        let [x, y] = marker.position;
        let u = (marker.age / Marker::LIFETIME).clamp(0.0, 1.0);
        cr.save();
        cr.translate(x, y);
        cr.color(rgb, (1.0 - u) * 0.88);
        match kind {
            "dot" => {
                cr.circle(0.0, 0.0, (6.0 + u * 10.0) * size);
                cr.fill();
            }
            "ring" => {
                cr.width(1.5_f64.max(2.5 * (1.0 - u * 0.4)));
                cr.circle(0.0, 0.0, (8.0 + u * 18.0) * size);
                cr.stroke();
            }
            _ => {
                let r = (7.5 + u * 7.0) * size;
                cr.save();
                cr.translate(0.0, 2.8 * size);
                cr.scale(r * 0.65, r * 0.50);
                cr.circle(0.0, 0.0, 1.0);
                cr.fill();
                cr.restore();
                for (tx, ty) in [(-0.65, -0.35), (-0.22, -0.68), (0.22, -0.68), (0.65, -0.35)] {
                    cr.save();
                    cr.translate(tx * r, ty * r);
                    cr.rotate(tx * 0.35);
                    cr.scale(r * 0.24, r * 0.32);
                    cr.circle(0.0, 0.0, 1.0);
                    cr.fill();
                    cr.restore();
                }
            }
        }
        cr.restore();
    }
    let [x, y] = if state.resting_corner {
        let sign = if cfg.rest_corner == "bottom-left" {
            1.0
        } else {
            -1.0
        };
        let scale = snowmei_core::state::scale(cfg);
        [
            state.cat[0] + sign * 24.0 * scale,
            state.cat[1] + 4.0 * scale,
        ]
    } else {
        state.cursor
    };
    if cfg.anchor == "paw" {
        cr.color([0.99, 0.99, 0.98], 1.0);
        cr.circle(x, y, 7.5 * size);
        cr.fill();
        cr.color([0.06, 0.06, 0.08], 1.0);
        cr.circle(x, y, 4.8 * size);
        cr.fill();
    }
    if kind == "ring" {
        cr.color(rgb, 0.55);
        cr.width(2.0);
        cr.circle(x, y, 9.5 * size);
        cr.stroke();
    }
}

pub struct Scene<'a> {
    pub frame: Frame<'a>,
    pub at: [f64; 2],
    pub scale: f64,
}
impl Scene<'_> {
    fn project(&self, point: [f64; 3]) -> [f64; 4] {
        rig::proj(
            rig::apply_root(point, self.frame.pose),
            self.at[0],
            self.at[1],
            self.scale,
            self.frame.yaw,
        )
    }

    pub fn effects(&self, cr: &Canvas<'_>) {
        let p = self.frame.pose;
        let [cx, cy] = self.at;
        let s = self.scale;
        cr.save();
        if p.fx_zzz > 0.1 {
            cr.font(10.0_f64.max(13.5 * s), true);
            for i in 0..3 {
                let u = (p.fx_phase + f64::from(i) * 0.33).rem_euclid(1.0);
                cr.color([0.30, 0.32, 0.38], (u * PI).sin() * 0.88);
                cr.move_to(cx + (18.0 + u * 20.0) * s, cy - (42.0 + u * 34.0) * s);
                cr.text(if i == 1 { c"Z" } else { c"z" });
            }
        }
        if p.fx_hearts > 0.1 {
            for i in 0..3 {
                let u = (p.fx_phase + f64::from(i) * 0.28).rem_euclid(1.0);
                let x = cx + (u * TAU + f64::from(i)).sin() * 24.0 * s;
                let y = cy - (56.0 + u * 36.0) * s;
                let r = (5.2 + f64::from(i % 2) * 2.0) * s;
                let rgb = if i == 1 {
                    [0.92, 0.42, 0.48]
                } else {
                    [0.95, 0.58, 0.63]
                };
                cr.color(rgb, (u * PI).sin() * 0.92);
                cr.path();
                cr.move_to(x, y + r * 0.45);
                cr.curve_to(x - r, y - r * 0.4, x - r * 0.4, y - r, x, y - r * 0.35);
                cr.curve_to(x + r * 0.4, y - r, x + r, y - r * 0.4, x, y + r * 0.45);
                cr.fill();
            }
        }
        if p.fx_stars > 0.1 {
            cr.color([0.91, 0.71, 0.23], p.fx_stars);
            for i in 0..3 {
                let angle = p.fx_phase * 5.0 + f64::from(i) * (TAU / 3.0);
                let x = cx + angle.cos() * 26.0 * s;
                let y = cy - (66.0 + angle.sin() * 7.0) * s;
                cr.path();
                for k in 0..8 {
                    let r = 4.2 * s * if k % 2 == 0 { 1.0 } else { 0.38 };
                    let a = f64::from(k) / 8.0 * TAU;
                    if k == 0 {
                        cr.move_to(x + a.cos() * r, y + a.sin() * r);
                    } else {
                        cr.line_to(x + a.cos() * r, y + a.sin() * r);
                    }
                }
                cr.close();
                cr.fill();
            }
        }
        for (right, impact, [x, y, z, _, _]) in [
            (false, p.fx_impact_l, p.leg_fl),
            (true, p.fx_impact_r, p.leg_fr),
        ] {
            if impact <= 0.08 {
                continue;
            }
            let [x, y, _, _] = self.project([x, y, z]);
            cr.color([0.91, 0.71, 0.23], impact * 0.92);
            cr.width(1.5_f64.max(2.1 * s));
            cr.cap(1);
            for k in 0..5 {
                let angle = f64::from(k - 2) * 0.48 + if right { 0.45 } else { PI - 0.45 };
                let r0 = 11.0 * s;
                let r1 = (16.0 + (1.0 - impact) * 8.0) * s;
                cr.path();
                cr.move_to(x + angle.cos() * r0, y + angle.sin() * r0);
                cr.line_to(x + angle.cos() * r1, y + angle.sin() * r1);
                cr.stroke();
            }
        }
        if p.fx_meow > 0.1 {
            cr.color(rig::hex_rgb(self.frame.coat.accent), p.fx_meow * 0.85);
            cr.width(1.5_f64.max(2.0 * s));
            cr.cap(1);
            cr.path();
            cr.arc(
                cx + 20.0 * s,
                cy - 64.0 * s,
                (14.0 + p.fx_phase * 22.0) * s,
                -0.7,
                0.7,
            );
            cr.stroke();
        }
        if p.spinner_alpha > 0.05 {
            let [light, dark] = self.frame.coat.spin.map(rig::hex_rgb);
            cr.translate(cx, cy - 40.0 * s);
            cr.width(2.0_f64.max(3.2 * s));
            cr.color(dark, 0.25 * p.spinner_alpha);
            cr.circle(0.0, 0.0, 46.0 * s);
            cr.stroke();
            cr.color(light, p.spinner_alpha);
            cr.cap(1);
            cr.path();
            cr.arc(
                0.0,
                0.0,
                46.0 * s,
                p.spinner_phase,
                p.spinner_phase + PI * 0.72,
            );
            cr.stroke();
        }
        cr.restore();
    }

    pub fn bones(&self, cr: &Canvas<'_>) {
        let p = self.frame.pose;
        let [pelvis, chest, head] = [p.pelvis, p.chest, p.head].map(|pt| self.project(pt));
        let s = head[3];
        let red = [0.88, 0.33, 0.24];
        let green = [0.17, 0.62, 0.42];
        let gold = [0.72, 0.46, 0.11];
        let line = |a: [f64; 4], b: [f64; 4], rgb| {
            cr.color(rgb, 1.0);
            cr.width(1.4_f64.max(1.8 * s));
            cr.move_to(a[0], a[1]);
            cr.line_to(b[0], b[1]);
            cr.stroke();
        };
        let joint = |p: [f64; 4], rgb, radius| {
            cr.color(rgb, 1.0);
            cr.circle(p[0], p[1], 2.3_f64.max(radius * s));
            cr.fill_preserve();
            cr.color([1.0; 3], 1.0);
            cr.width(0.9_f64.max(0.85 * s));
            cr.stroke();
        };
        cr.save();
        cr.cap(1);
        line(pelvis, chest, red);
        line(chest, head, red);
        let tail =
            rig::compute_tail(p, self.frame.coat).map(|[x, y, z, _, _]| self.project([x, y, z]));
        for pair in tail.windows(2) {
            line(pair[0], pair[1], [0.30, 0.48, 0.91]);
        }
        for ([x, y, z], [px, py, pz, pad, _], ox, rgb) in [
            (p.chest, p.leg_fl, -7.8, green),
            (p.chest, p.leg_fr, 7.8, green),
            (p.pelvis, p.leg_bl, -9.2, gold),
            (p.pelvis, p.leg_br, 9.2, gold),
        ] {
            let base = self.project([x + ox, y - 2.0, z]);
            let paw = self.project([px, py, pz]);
            line(base, paw, rgb);
            joint(base, rgb, 2.3);
            joint(paw, if pad > 0.35 { [0.09, 0.09, 0.11] } else { rgb }, 2.6);
        }
        for (point, radius) in [(pelvis, 3.0), (chest, 3.0), (head, 3.3)] {
            joint(point, red, radius);
        }
        cr.restore();
    }
}

pub fn coat(cfg: &Config) -> &'static Coat {
    rig::coat(&cfg.coat).unwrap_or(&rig::COATS[0])
}
