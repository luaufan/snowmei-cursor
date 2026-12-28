//! Offscreen GLES3 shader rendering. The live overlay and QA share this renderer.
use crate::ffi::bindings;
use libc::{c_char, c_int, c_void};
use snowmei_core::{
    rig::{self, Clip, Coat, EarStyle, Pose},
    shader::{FRAG_SHADER, VERT_SHADER},
};
use std::collections::HashMap;
use std::ffi::CStr;
use std::io;
use std::ptr::{null, null_mut};

// EGL opaque handles are pointers; EGLBoolean and EGLenum are unsigned int.
type Handle = *mut c_void;
bindings! {
    struct Egl(c"libEGL.so.1") {
        fn eglGetDisplay(Handle) -> Handle;
        fn eglGetPlatformDisplay(u32, Handle, *const isize) -> Handle;
        fn eglInitialize(Handle, *mut c_int, *mut c_int) -> u32;
        fn eglBindAPI(u32) -> u32;
        fn eglChooseConfig(Handle, *const c_int, *mut Handle, c_int, *mut c_int) -> u32;
        fn eglCreatePbufferSurface(Handle, Handle, *const c_int) -> Handle;
        fn eglCreateContext(Handle, Handle, Handle, *const c_int) -> Handle;
        fn eglMakeCurrent(Handle, Handle, Handle, Handle) -> u32;
        fn eglDestroyContext(Handle, Handle) -> u32;
        fn eglDestroySurface(Handle, Handle) -> u32;
        fn eglTerminate(Handle) -> u32;
        fn eglGetError() -> c_int;
    }
}

bindings! {
    struct Gles(c"libGLESv2.so.2") {
        fn glCreateShader(u32) -> u32;
        fn glShaderSource(u32, c_int, *const *const c_char, *const c_int);
        fn glCompileShader(u32);
        fn glGetShaderiv(u32, u32, *mut c_int);
        fn glGetShaderInfoLog(u32, c_int, *mut c_int, *mut c_char);
        fn glDeleteShader(u32);
        fn glCreateProgram() -> u32;
        fn glAttachShader(u32, u32);
        fn glLinkProgram(u32);
        fn glGetProgramiv(u32, u32, *mut c_int);
        fn glGetProgramInfoLog(u32, c_int, *mut c_int, *mut c_char);
        fn glUseProgram(u32);
        fn glGetUniformLocation(u32, *const c_char) -> c_int;
        fn glUniform1f(c_int, f32);
        fn glUniform2f(c_int, f32, f32);
        fn glUniform3f(c_int, f32, f32, f32);
        fn glUniform4f(c_int, f32, f32, f32, f32);
        fn glUniform3fv(c_int, c_int, *const f32);
        fn glUniformMatrix3fv(c_int, c_int, u8, *const f32);
        fn glGenVertexArrays(c_int, *mut u32);
        fn glBindVertexArray(u32);
        fn glViewport(c_int, c_int, c_int, c_int);
        fn glClearColor(f32, f32, f32, f32);
        fn glClear(u32);
        fn glDrawArrays(u32, c_int, c_int);
        fn glReadPixels(c_int, c_int, c_int, c_int, u32, u32, *mut c_void);
    }
}

const EGL_NONE: c_int = 0x3038;
const EGL_OPENGL_ES_API: u32 = 0x30a0;
const EGL_PLATFORM_SURFACELESS_MESA: u32 = 0x31dd;
const EGL_PBUFFER_BIT: c_int = 1;
const EGL_OPENGL_ES3_BIT: c_int = 0x0040;
const EGL_CONFIG_ATTRS: [c_int; 13] = [
    0x3033,
    EGL_PBUFFER_BIT,
    0x3040,
    EGL_OPENGL_ES3_BIT,
    0x3024,
    8,
    0x3023,
    8,
    0x3022,
    8,
    0x3021,
    8,
    EGL_NONE,
];
const GL_VERTEX_SHADER: u32 = 0x8b31;
const GL_FRAGMENT_SHADER: u32 = 0x8b30;
const GL_COMPILE_STATUS: u32 = 0x8b81;
const GL_LINK_STATUS: u32 = 0x8b82;
const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
const GL_TRIANGLES: u32 = 4;
const GL_RGBA: u32 = 0x1908;
const GL_UNSIGNED_BYTE: u32 = 0x1401;

struct Context {
    egl: Egl,
    display: Handle,
    surface: Handle,
    context: Handle,
}

impl Context {
    fn new(size: i32) -> io::Result<Self> {
        // Without EGL_PLATFORM=wayland, app launchers with DISPLAY set can route
        // eglGetDisplay(DEFAULT) through X11/Xwayland and fall back to llvmpipe.
        if std::env::var_os("EGL_PLATFORM").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_some()
        {
            std::env::set_var("EGL_PLATFORM", "wayland");
        }
        let egl = Egl::load()?;
        let mut this = Self {
            egl,
            display: null_mut(),
            surface: null_mut(),
            context: null_mut(),
        };
        let egl = &this.egl;
        // SAFETY: every attribute list is EGL_NONE-terminated. All output
        // pointers refer to initialized, correctly typed stack storage.
        unsafe {
            let display = (egl.eglGetDisplay)(null_mut());
            this.display = if !display.is_null()
                && (egl.eglInitialize)(display, null_mut(), null_mut()) != 0
            {
                display
            } else {
                let display =
                    (egl.eglGetPlatformDisplay)(EGL_PLATFORM_SURFACELESS_MESA, null_mut(), null());
                if display.is_null() || (egl.eglInitialize)(display, null_mut(), null_mut()) == 0 {
                    return Err(this.error("eglInitialize"));
                }
                display
            };
            if (egl.eglBindAPI)(EGL_OPENGL_ES_API) == 0 {
                return Err(this.error("eglBindAPI"));
            }
            let mut config = null_mut();
            let mut count = 0;
            if (egl.eglChooseConfig)(
                this.display,
                EGL_CONFIG_ATTRS.as_ptr(),
                &mut config,
                1,
                &mut count,
            ) == 0
                || count == 0
            {
                return Err(this.error("eglChooseConfig"));
            }
            let surface_attrs = [0x3057, size, 0x3056, size, EGL_NONE];
            this.surface =
                (egl.eglCreatePbufferSurface)(this.display, config, surface_attrs.as_ptr());
            if this.surface.is_null() {
                return Err(this.error("eglCreatePbufferSurface"));
            }
            let context_attrs = [0x3098, 3, EGL_NONE];
            this.context =
                (egl.eglCreateContext)(this.display, config, null_mut(), context_attrs.as_ptr());
            if this.context.is_null() {
                return Err(this.error("eglCreateContext"));
            }
        }
        this.make_current()?;
        Ok(this)
    }

    fn make_current(&self) -> io::Result<()> {
        if unsafe {
            (self.egl.eglMakeCurrent)(self.display, self.surface, self.surface, self.context)
        } == 0
        {
            return Err(self.error("eglMakeCurrent"));
        }
        Ok(())
    }

    fn error(&self, call: &str) -> io::Error {
        io::Error::other(format!("{call} failed (EGL 0x{:04x})", unsafe {
            (self.egl.eglGetError)()
        }))
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        if self.display.is_null() {
            return;
        }
        unsafe {
            if !self.context.is_null() {
                (self.egl.eglMakeCurrent)(self.display, null_mut(), null_mut(), null_mut());
                (self.egl.eglDestroyContext)(self.display, self.context);
            }
            if !self.surface.is_null() {
                (self.egl.eglDestroySurface)(self.display, self.surface);
            }
            (self.egl.eglTerminate)(self.display);
        }
    }
}

pub struct Frame<'a> {
    pub pose: &'a Pose,
    pub clip: Clip,
    pub time: f64,
    pub yaw: f64,
    pub coat: &'static Coat,
    pub lit: bool,
    pub sticker: bool,
}

#[derive(PartialEq)]
struct FrameKey {
    clip: Clip,
    coat: &'static str,
    lit: bool,
    sticker: bool,
    positions: [[i32; 3]; 8],
    angles: [i32; 11],
    details: [i32; 12],
    tail_phase: i32,
    flags: [bool; 9],
    dizzy_time: Option<f64>,
}

impl FrameKey {
    fn new(f: &Frame<'_>) -> Self {
        let p = f.pose;
        let [fl, fr, bl, br] = [p.leg_fl, p.leg_fr, p.leg_bl, p.leg_br];
        let xyz = |[x, y, z, _, _]: [f64; 5]| [x, y, z];
        Self {
            clip: f.clip,
            coat: f.coat.id,
            lit: f.lit,
            sticker: f.sticker,
            positions: [
                [p.root_x, p.root_y, p.root_z],
                p.pelvis,
                p.chest,
                p.head,
                xyz(fl),
                xyz(fr),
                xyz(bl),
                xyz(br),
            ]
            .map(|v| v.map(|v| (v * 2.0).round_ties_even() as i32)),
            angles: [
                rig::lerp_angle(0.0, f.yaw, 1.0),
                p.root_yaw,
                p.root_pitch,
                p.root_roll,
                p.head_yaw,
                p.head_pitch,
                p.head_roll,
                p.tail_lift,
                p.tail_side,
                p.tail_curl_up,
                p.tail_curl_side,
            ]
            .map(|v| (v * 50.0).round_ties_even() as i32),
            details: [
                p.root_squash,
                p.tail_wave,
                fl[3],
                fr[3],
                bl[3],
                br[3],
                p.eye_open,
                p.eye_happy,
                p.eye_dizzy,
                p.mouth_open,
                p.eye_look_x,
                p.eye_look_y,
            ]
            .map(|v| (v * 50.0).round_ties_even() as i32),
            tail_phase: if p.tail_wave != 0.0 {
                (p.tail_phase * 6.0).round_ties_even() as i32
            } else {
                0
            },
            flags: [
                p.tail_ground,
                p.eye_open > 0.14,
                p.eye_happy > 0.45,
                p.mouth_open > 0.12,
                fl[3] > 0.18,
                fl[3] < 0.35,
                fr[3] > 0.18,
                fr[3] < 0.35,
                p.eye_dizzy > 0.25,
            ],
            dizzy_time: (p.eye_dizzy > 0.25).then_some(f.time),
        }
    }
}

pub struct Renderer {
    gl: Gles,
    context: Context,
    program: u32,
    vao: u32,
    size: i32,
    uniform: HashMap<&'static CStr, i32>,
    rgba: Vec<u8>,
    key: Option<FrameKey>,
}

impl Renderer {
    pub fn new(size: i32) -> io::Result<Self> {
        if !(1..=1024).contains(&size) {
            return Err(io::Error::other("invalid render dimensions"));
        }
        let context = Context::new(size)?;
        let gl = Gles::load()?;
        let vertex = compile(&gl, GL_VERTEX_SHADER, VERT_SHADER)?;
        let fragment = compile(&gl, GL_FRAGMENT_SHADER, FRAG_SHADER)?;
        let mut vao = 0;
        // SAFETY: the constructor made the ES3 context current on this thread.
        let program = unsafe {
            let program = (gl.glCreateProgram)();
            (gl.glAttachShader)(program, vertex);
            (gl.glAttachShader)(program, fragment);
            (gl.glLinkProgram)(program);
            (gl.glDeleteShader)(vertex);
            (gl.glDeleteShader)(fragment);
            let mut status = 0;
            (gl.glGetProgramiv)(program, GL_LINK_STATUS, &mut status);
            if status == 0 {
                return Err(info_log(|len, log| {
                    (gl.glGetProgramInfoLog)(program, len, null_mut(), log)
                }));
            }
            (gl.glGenVertexArrays)(1, &mut vao);
            program
        };
        Ok(Self {
            gl,
            context,
            program,
            vao,
            size,
            uniform: HashMap::new(),
            rgba: vec![0; size as usize * size as usize * 4],
            key: None,
        })
    }

    pub fn size(&self) -> i32 {
        self.size
    }

    pub fn render(&mut self, frame: &Frame<'_>) -> io::Result<bool> {
        let key = FrameKey::new(frame);
        if self.key.as_ref() == Some(&key) {
            return Ok(false);
        }
        self.context.make_current()?;
        self.upload_and_draw(frame);
        self.key = Some(key);
        Ok(true)
    }

    fn location(&mut self, name: &'static CStr) -> i32 {
        *self.uniform.entry(name).or_insert_with(|| unsafe {
            (self.gl.glGetUniformLocation)(self.program, name.as_ptr())
        })
    }

    fn upload_and_draw(&mut self, f: &Frame<'_>) {
        let p = f.pose;
        let c = f.coat;
        // SAFETY: uniform names have static C string storage; all vectors and
        // matrices have the lengths required by their corresponding GLES calls.
        unsafe {
            (self.gl.glViewport)(0, 0, self.size, self.size);
            (self.gl.glUseProgram)(self.program);
            (self.gl.glBindVertexArray)(self.vao);
            (self.gl.glClearColor)(0.0, 0.0, 0.0, 0.0);
            (self.gl.glClear)(GL_COLOR_BUFFER_BIT);
            (self.gl.glUniform2f)(self.location(c"uRes"), self.size as f32, self.size as f32);
            let ear_style = match c.ear_style {
                EarStyle::Round => 0.0,
                EarStyle::Pointy => 1.0,
                EarStyle::Fold => 2.0,
            };
            for (name, value) in [
                (c"uScale", 1.12),
                (c"uYaw", f.yaw),
                (c"uLit", flag(f.lit)),
                (c"uSticker", flag(f.sticker)),
                (c"uEarStyle", ear_style),
                (c"uHasSpeckles", flag(c.speckles)),
                (c"uHasRosettes", flag(c.rosettes)),
                (c"uHasCheeks", flag(c.cheek_stripes)),
                (c"uHasTailRings", flag(c.tail_rings)),
                (c"uHasBridge", flag(c.nose_bridge)),
                (c"uHasPupil", flag(c.pupil.is_some())),
                (c"uEyeScale", c.eye_scale),
                (c"uTailThick", c.tail_thick),
                (c"uRootSquash", p.root_squash),
                (c"uEyeOpen", p.eye_open),
                (c"uEyeHappy", p.eye_happy),
                (c"uEyeDizzy", p.eye_dizzy),
                (c"uMouthOpen", p.mouth_open),
                (c"uTime", f.time),
            ] {
                (self.gl.glUniform1f)(self.location(name), value as f32);
            }
            for (name, hex) in [
                (c"uFurColor", c.fur),
                (c"uFurShade", c.fur_shade),
                (c"uEarOuter", c.ear_outer),
                (c"uEarInner", c.ear_inner),
                (c"uMarkColor", c.rim),
                (c"uEyeOuter", c.eye_outer),
                (c"uEyeInner", c.eye_inner),
                (c"uNoseColor", c.nose),
                (c"uPadColor", c.pad),
                (c"uTailTip", c.tail_tip),
                (c"uStickerCol", c.sticker),
                (c"uTongueCol", c.tongue),
            ] {
                let [r, g, b] = rig::hex_rgb(hex).map(|v| v as f32);
                (self.gl.glUniform3f)(self.location(name), r, g, b);
            }
            for (name, v) in [
                (c"uPelvis", p.pelvis),
                (c"uChest", p.chest),
                (c"uHead", p.head),
                (c"uRootPos", [p.root_x, p.root_y, p.root_z]),
            ] {
                let [x, y, z] = v.map(|v| v as f32);
                (self.gl.glUniform3f)(self.location(name), x, y, z);
            }
            for (name, [yaw, pitch, roll]) in [
                (c"uHeadRot", [p.head_yaw, p.head_pitch, p.head_roll]),
                (c"uRootRotInv", [p.root_yaw, p.root_pitch, p.root_roll]),
            ] {
                let matrix = rig::mat3_head_inv(yaw, pitch, roll).map(|v| v as f32);
                (self.gl.glUniformMatrix3fv)(self.location(name), 1, 0, matrix.as_ptr());
            }
            for (name, leg) in [
                (c"uLegFL", p.leg_fl),
                (c"uLegFR", p.leg_fr),
                (c"uLegBL", p.leg_bl),
                (c"uLegBR", p.leg_br),
            ] {
                let [x, y, z, pad, _] = leg.map(|v| v as f32);
                (self.gl.glUniform4f)(self.location(name), x, y, z, pad);
            }
            let tail = rig::compute_tail(p, c);
            let controls = [0, 2, 5, 7, 10, 12]
                .map(|i| [tail[i][0] as f32, tail[i][1] as f32, tail[i][2] as f32]);
            (self.gl.glUniform3fv)(self.location(c"uTail"), 6, controls.as_ptr().cast());
            (self.gl.glUniform2f)(
                self.location(c"uEyeLook"),
                p.eye_look_x as f32,
                p.eye_look_y as f32,
            );
            (self.gl.glDrawArrays)(GL_TRIANGLES, 0, 3);
            // Buffer is exactly width * height * RGBA8, with 4-byte aligned rows.
            (self.gl.glReadPixels)(
                0,
                0,
                self.size,
                self.size,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                self.rgba.as_mut_ptr().cast(),
            );
        }
    }

    pub fn bgra_pixels(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.rgba.len());
        for row in self.rgba.chunks_exact(self.size as usize * 4).rev() {
            for px in row.as_chunks::<4>().0 {
                // GPUI RenderImage expects straight-alpha BGRA bytes in top-down order.
                out.extend([px[2], px[1], px[0], px[3]]);
            }
        }
        out
    }

    pub fn argb_rows(
        &self,
    ) -> impl DoubleEndedIterator<Item = impl Iterator<Item = [u8; 4]> + '_> + '_ {
        self.rgba
            .chunks_exact(self.size as usize * 4)
            .rev()
            .map(|row| {
                row.as_chunks::<4>().0.iter().map(|px| {
                    let a = u32::from(px[3]);
                    let premultiply = |channel| u32::from(channel) * a / 255;
                    ((a << 24)
                        | (premultiply(px[0]) << 16)
                        | (premultiply(px[1]) << 8)
                        | premultiply(px[2]))
                    .to_ne_bytes()
                })
            })
    }
}

fn flag(v: bool) -> f64 {
    if v {
        1.0
    } else {
        0.0
    }
}

fn compile(gl: &Gles, kind: u32, source: &str) -> io::Result<u32> {
    // SAFETY: source remains live for the call and its explicit length is in bytes.
    unsafe {
        let shader = (gl.glCreateShader)(kind);
        let length = source.len() as c_int;
        (gl.glShaderSource)(shader, 1, &source.as_ptr().cast(), &length);
        (gl.glCompileShader)(shader);
        let mut status = 0;
        (gl.glGetShaderiv)(shader, GL_COMPILE_STATUS, &mut status);
        if status == 0 {
            return Err(info_log(|len, log| {
                (gl.glGetShaderInfoLog)(shader, len, null_mut(), log)
            }));
        }
        Ok(shader)
    }
}

fn info_log(read: impl FnOnce(c_int, *mut c_char)) -> io::Error {
    let mut bytes = [0_u8; 8192];
    read(bytes.len() as c_int, bytes.as_mut_ptr().cast());
    io::Error::other(
        String::from_utf8_lossy(bytes.split(|&b| b == 0).next().unwrap_or_default()).into_owned(),
    )
}
