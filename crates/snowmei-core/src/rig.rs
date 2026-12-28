//! Procedural desktop rig and projection math.
use std::f64::consts::{PI, TAU};

pub const DEG: f64 = PI / 180.0;
pub const CAM_SIN: f64 = 0.374606593415912;
pub const CAM_COS: f64 = 0.9271838545667874;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarStyle {
    Round,
    Pointy,
    Fold,
}
#[derive(Clone, Copy, Debug)]
pub struct Coat {
    pub id: &'static str,
    pub label: &'static str,
    pub subtitle: &'static str,
    pub fur: &'static str,
    pub fur_shade: &'static str,
    pub fur_highlight: &'static str,
    pub rim: &'static str,
    pub ear_inner: &'static str,
    pub ear_outer: &'static str,
    pub ear_style: EarStyle,
    pub eye_outer: &'static str,
    pub eye_inner: &'static str,
    pub eye_ring: &'static str,
    pub eye_scale: f64,
    pub pupil: Option<&'static str>,
    pub nose: &'static str,
    pub mouth: &'static str,
    pub tongue: &'static str,
    pub pad: &'static str,
    pub tail_tip: &'static str,
    pub tail_rings: bool,
    pub tail_thick: f64,
    pub speckles: bool,
    pub rosettes: bool,
    pub cheek_stripes: bool,
    pub nose_bridge: bool,
    pub sticker: &'static str,
    pub accent: &'static str,
    pub spin: [&'static str; 2],
    pub mask: Option<&'static str>,
    pub patch_a: Option<&'static str>,
    pub patch_b: Option<&'static str>,
}
pub const COATS: [Coat; 7] = [
    Coat {
        id: "snowmei",
        label: "Snowmei",
        subtitle: "Snow leopard",
        fur: "#f4f5f7",
        fur_shade: "#c3c8d1",
        fur_highlight: "#ffffff",
        rim: "#494d56",
        ear_inner: "#e3cfd1",
        ear_outer: "#666a73",
        ear_style: EarStyle::Round,
        eye_outer: "#191110",
        eye_inner: "#3c261d",
        eye_ring: "#0f0a09",
        eye_scale: 1.08,
        pupil: None,
        nose: "#2b2b30",
        mouth: "#1c1c20",
        tongue: "#de7f89",
        pad: "#17171a",
        tail_tip: "#26282e",
        tail_rings: true,
        tail_thick: 1.24,
        speckles: true,
        rosettes: true,
        cheek_stripes: true,
        nose_bridge: true,
        sticker: "#fcfcfa",
        accent: "#7ea2bf",
        spin: ["#18181b", "#7e8694"],
        mask: None,
        patch_a: None,
        patch_b: None,
    },
    Coat {
        id: "black",
        label: "Obsidian",
        subtitle: "Black cat",
        fur: "#1d1e22",
        fur_shade: "#0b0b0e",
        fur_highlight: "#44464f",
        rim: "#3a3b42",
        ear_inner: "#563b40",
        ear_outer: "#151518",
        ear_style: EarStyle::Pointy,
        eye_outer: "#eab73c",
        eye_inner: "#f8d46d",
        eye_ring: "#050505",
        eye_scale: 0.96,
        pupil: Some("#0b0b0e"),
        nose: "#3f383b",
        mouth: "#a32a38",
        tongue: "#cc5260",
        pad: "#2c2729",
        tail_tip: "#121215",
        tail_rings: false,
        tail_thick: 0.92,
        speckles: false,
        rosettes: false,
        cheek_stripes: false,
        nose_bridge: false,
        sticker: "#f8f8f5",
        accent: "#eab73c",
        spin: ["#eab73c", "#4d4d52"],
        mask: None,
        patch_a: None,
        patch_b: None,
    },
    Coat {
        id: "ginger",
        label: "Bengal",
        subtitle: "Golden spotted",
        fur: "#e2a258",
        fur_shade: "#b47028",
        fur_highlight: "#f9cf90",
        rim: "#6e4118",
        ear_inner: "#ebb3a5",
        ear_outer: "#8d5320",
        ear_style: EarStyle::Pointy,
        eye_outer: "#6dae4d",
        eye_inner: "#a2d679",
        eye_ring: "#1f1712",
        eye_scale: 0.96,
        pupil: Some("#15120f"),
        nose: "#5a3525",
        mouth: "#3e2318",
        tongue: "#dc7478",
        pad: "#5e3c31",
        tail_tip: "#5d3719",
        tail_rings: true,
        tail_thick: 0.94,
        speckles: false,
        rosettes: true,
        cheek_stripes: true,
        nose_bridge: false,
        sticker: "#faf9f5",
        accent: "#dfa055",
        spin: ["#dfa055", "#6f4219"],
        mask: None,
        patch_a: None,
        patch_b: None,
    },
    Coat {
        id: "ragdoll",
        label: "Ragdoll",
        subtitle: "Cream point",
        fur: "#f4eee4",
        fur_shade: "#ccc0af",
        fur_highlight: "#ffffff",
        rim: "#6f5b4f",
        ear_inner: "#dfc4c0",
        ear_outer: "#6c564a",
        ear_style: EarStyle::Pointy,
        eye_outer: "#4590d6",
        eye_inner: "#7abaf0",
        eye_ring: "#1a2029",
        eye_scale: 1.02,
        pupil: Some("#0c121b"),
        nose: "#5d4942",
        mouth: "#4a3833",
        tongue: "#df828c",
        pad: "#6b534c",
        tail_tip: "#6b5548",
        tail_rings: false,
        tail_thick: 1.15,
        speckles: false,
        rosettes: false,
        cheek_stripes: false,
        nose_bridge: true,
        sticker: "#fafaf7",
        accent: "#4590d6",
        spin: ["#4590d6", "#6c5548"],
        mask: Some("#6c5548"),
        patch_a: None,
        patch_b: None,
    },
    Coat {
        id: "british",
        label: "British Blue",
        subtitle: "Shorthair",
        fur: "#7e8b9d",
        fur_shade: "#535f70",
        fur_highlight: "#aab6c6",
        rim: "#3f4957",
        ear_inner: "#b99ca5",
        ear_outer: "#5d697a",
        ear_style: EarStyle::Round,
        eye_outer: "#ea9e36",
        eye_inner: "#f7c164",
        eye_ring: "#1d1c1a",
        eye_scale: 1.02,
        pupil: Some("#15120f"),
        nose: "#464d59",
        mouth: "#2e333c",
        tongue: "#cf747f",
        pad: "#4a4e57",
        tail_tip: "#5a6576",
        tail_rings: false,
        tail_thick: 1.04,
        speckles: false,
        rosettes: false,
        cheek_stripes: false,
        nose_bridge: false,
        sticker: "#fafaf7",
        accent: "#ea9e36",
        spin: ["#ea9e36", "#566273"],
        mask: None,
        patch_a: None,
        patch_b: None,
    },
    Coat {
        id: "calico",
        label: "Bobtail",
        subtitle: "Calico",
        fur: "#f5efe6",
        fur_shade: "#d0c3b2",
        fur_highlight: "#ffffff",
        rim: "#3c342e",
        ear_inner: "#e7c1b8",
        ear_outer: "#2d2825",
        ear_style: EarStyle::Pointy,
        eye_outer: "#b8943a",
        eye_inner: "#dfbe64",
        eye_ring: "#1a1714",
        eye_scale: 0.98,
        pupil: Some("#110f0d"),
        nose: "#d6938c",
        mouth: "#443530",
        tongue: "#de7882",
        pad: "#d89b94",
        tail_tip: "#d97a36",
        tail_rings: false,
        tail_thick: 0.78,
        speckles: false,
        rosettes: false,
        cheek_stripes: false,
        nose_bridge: false,
        sticker: "#fafaf7",
        accent: "#d97a36",
        spin: ["#d97a36", "#2a2623"],
        mask: None,
        patch_a: Some("#2a2623"),
        patch_b: Some("#d97a36"),
    },
    Coat {
        id: "fold",
        label: "Scottish Fold",
        subtitle: "Silver tabby",
        fur: "#aeb5be",
        fur_shade: "#7a828d",
        fur_highlight: "#d4dae1",
        rim: "#484f59",
        ear_inner: "#c8aeb3",
        ear_outer: "#6e7682",
        ear_style: EarStyle::Fold,
        eye_outer: "#84c254",
        eye_inner: "#b2df84",
        eye_ring: "#17191c",
        eye_scale: 1.04,
        pupil: Some("#101215"),
        nose: "#4b5059",
        mouth: "#2f343b",
        tongue: "#d87a83",
        pad: "#555861",
        tail_tip: "#4d545e",
        tail_rings: true,
        tail_thick: 0.98,
        speckles: false,
        rosettes: false,
        cheek_stripes: true,
        nose_bridge: false,
        sticker: "#fafaf7",
        accent: "#84c254",
        spin: ["#84c254", "#555d69"],
        mask: None,
        patch_a: None,
        patch_b: None,
    },
];
pub fn coat(id: &str) -> Option<&'static Coat> {
    COATS.iter().find(|coat| coat.id == id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paw {
    Center,
    Left,
    Right,
    Both,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub root_x: f64,
    pub root_y: f64,
    pub root_z: f64,
    pub root_yaw: f64,
    pub root_pitch: f64,
    pub root_roll: f64,
    pub root_squash: f64,
    pub pelvis: [f64; 3],
    pub chest: [f64; 3],
    pub head: [f64; 3],
    pub head_yaw: f64,
    pub head_pitch: f64,
    pub head_roll: f64,
    pub ear_l_pitch: f64,
    pub ear_r_pitch: f64,
    pub ear_l_splay: f64,
    pub ear_r_splay: f64,
    pub leg_fl: [f64; 5],
    pub leg_fr: [f64; 5],
    pub leg_bl: [f64; 5],
    pub leg_br: [f64; 5],
    pub tail_lift: f64,
    pub tail_side: f64,
    pub tail_curl_up: f64,
    pub tail_curl_side: f64,
    pub tail_wave: f64,
    pub tail_phase: f64,
    pub tail_ground: bool,
    pub eye_open: f64,
    pub eye_look_x: f64,
    pub eye_look_y: f64,
    pub eye_happy: f64,
    pub eye_dizzy: f64,
    pub eye_phase: f64,
    pub mouth_open: f64,
    pub spinner_alpha: f64,
    pub spinner_phase: f64,
    pub shadow_alpha: f64,
    pub shadow_scale: f64,
    pub fx_zzz: f64,
    pub fx_hearts: f64,
    pub fx_stars: f64,
    pub fx_impact_l: f64,
    pub fx_impact_r: f64,
    pub fx_meow: f64,
    pub fx_purr: f64,
    pub fx_phase: f64,
    pub active_paw: Paw,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            root_x: 0.0,
            root_y: 0.0,
            root_z: 0.0,
            root_yaw: 0.0,
            root_pitch: 0.0,
            root_roll: 0.0,
            root_squash: 1.0,
            pelvis: [0.0, 14.5, -6.8],
            chest: [0.0, 16.5, 5.6],
            head: [0.0, 34.0, 7.4],
            head_yaw: 0.0,
            head_pitch: 0.0,
            head_roll: 0.0,
            ear_l_pitch: 0.0,
            ear_r_pitch: 0.0,
            ear_l_splay: 0.0,
            ear_r_splay: 0.0,
            leg_fl: [-5.8, 3.2, 6.2, 0.0, 0.0],
            leg_fr: [5.8, 3.2, 6.2, 0.0, 0.0],
            leg_bl: [-6.2, 3.2, -6.6, 0.0, 0.0],
            leg_br: [6.2, 3.2, -6.6, 0.0, 0.0],
            tail_lift: 52.0 * DEG,
            tail_side: 0.0,
            tail_curl_up: 34.0 * DEG,
            tail_curl_side: 0.0,
            tail_wave: 0.0,
            tail_phase: 0.0,
            tail_ground: false,
            eye_open: 1.0,
            eye_look_x: 0.0,
            eye_look_y: 0.0,
            eye_happy: 0.0,
            eye_dizzy: 0.0,
            eye_phase: 0.0,
            mouth_open: 0.0,
            spinner_alpha: 0.0,
            spinner_phase: 0.0,
            shadow_alpha: 1.0,
            shadow_scale: 1.0,
            fx_zzz: 0.0,
            fx_hearts: 0.0,
            fx_stars: 0.0,
            fx_impact_l: 0.0,
            fx_impact_r: 0.0,
            fx_meow: 0.0,
            fx_purr: 0.0,
            fx_phase: 0.0,
            active_paw: Paw::Center,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Clip {
    #[default]
    Idle,
    Walk,
    Run,
    Sit,
    Loading,
    LieDown,
    Sleep,
    WakeUp,
    PawLeft,
    PawRight,
    PawBoth,
    SpinFall,
    Purr360,
    Stretch,
    Meow,
    Roll,
    RollUp,
}

#[derive(Clone, Copy, Debug)]
pub struct ClipDef {
    pub id: &'static str,
    pub label: &'static str,
    pub duration: f64,
    pub looping: bool,
    pub next: Clip,
    pose: fn(f64) -> Pose,
}
pub const CLIPS: [Clip; 17] = [
    Clip::Idle,
    Clip::Walk,
    Clip::Run,
    Clip::Sit,
    Clip::Loading,
    Clip::LieDown,
    Clip::Sleep,
    Clip::WakeUp,
    Clip::PawLeft,
    Clip::PawRight,
    Clip::PawBoth,
    Clip::SpinFall,
    Clip::Purr360,
    Clip::Stretch,
    Clip::Meow,
    Clip::Roll,
    Clip::RollUp,
];
impl Clip {
    pub fn def(self) -> ClipDef {
        match self {
            Self::Idle => ClipDef {
                id: "idle",
                label: "Idle",
                duration: 4.0,
                looping: true,
                next: Self::Idle,
                pose: pose_idle,
            },
            Self::Walk => ClipDef {
                id: "walk",
                label: "Walk",
                duration: 0.72,
                looping: true,
                next: Self::Idle,
                pose: pose_walk,
            },
            Self::Run => ClipDef {
                id: "run",
                label: "Run",
                duration: 0.44,
                looping: true,
                next: Self::Idle,
                pose: pose_run,
            },
            Self::Sit => ClipDef {
                id: "sit",
                label: "Sit",
                duration: 4.0,
                looping: true,
                next: Self::Idle,
                pose: pose_sit,
            },
            Self::Loading => ClipDef {
                id: "loading",
                label: "Loading",
                duration: 3.2,
                looping: true,
                next: Self::Idle,
                pose: pose_loading,
            },
            Self::LieDown => ClipDef {
                id: "lieDown",
                label: "Lie down",
                duration: 2.1,
                looping: false,
                next: Self::Sleep,
                pose: pose_lie_down,
            },
            Self::Sleep => ClipDef {
                id: "sleep",
                label: "Sleep",
                duration: 3.6,
                looping: true,
                next: Self::Idle,
                pose: pose_sleep,
            },
            Self::WakeUp => ClipDef {
                id: "wakeUp",
                label: "Wake up",
                duration: 2.8,
                looping: false,
                next: Self::Idle,
                pose: pose_wake_up,
            },
            Self::PawLeft => ClipDef {
                id: "pawLeft",
                label: "Left paw",
                duration: 0.42,
                looping: false,
                next: Self::Idle,
                pose: pose_paw_left,
            },
            Self::PawRight => ClipDef {
                id: "pawRight",
                label: "Right paw",
                duration: 0.42,
                looping: false,
                next: Self::Idle,
                pose: pose_paw_right,
            },
            Self::PawBoth => ClipDef {
                id: "pawBoth",
                label: "Both paws",
                duration: 0.52,
                looping: false,
                next: Self::Idle,
                pose: pose_paw_both,
            },
            Self::SpinFall => ClipDef {
                id: "spinFall",
                label: "Spin & fall",
                duration: 3.6,
                looping: false,
                next: Self::Idle,
                pose: pose_spin_fall,
            },
            Self::Purr360 => ClipDef {
                id: "purr360",
                label: "Purr 360°",
                duration: 2.6,
                looping: false,
                next: Self::Idle,
                pose: pose_purr360,
            },
            Self::Stretch => ClipDef {
                id: "stretch",
                label: "Stretch",
                duration: 2.8,
                looping: true,
                next: Self::Idle,
                pose: pose_stretch,
            },
            Self::Meow => ClipDef {
                id: "meow",
                label: "Meow",
                duration: 1.1,
                looping: false,
                next: Self::Idle,
                pose: pose_meow,
            },
            Self::Roll => ClipDef {
                id: "roll",
                label: "Roll down",
                duration: 0.64,
                looping: true,
                next: Self::Idle,
                pose: pose_roll,
            },
            Self::RollUp => ClipDef {
                id: "rollUp",
                label: "Roll up",
                duration: 0.64,
                looping: true,
                next: Self::Idle,
                pose: pose_roll_up,
            },
        }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        CLIPS.into_iter().find(|clip| clip.id() == id)
    }
    pub fn id(self) -> &'static str {
        self.def().id
    }
    pub fn pose(self, time: f64) -> Pose {
        (self.def().pose)(time)
    }
    pub fn is_swat(self) -> bool {
        matches!(self, Self::PawLeft | Self::PawRight | Self::PawBoth)
    }
    pub fn is_roll(self) -> bool {
        matches!(self, Self::Roll | Self::RollUp)
    }
    pub fn is_gait(self) -> bool {
        matches!(self, Self::Walk | Self::Run)
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn smooth(t: f64) -> f64 {
    let x = clamp(t, 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn ease_out_back(t: f64) -> f64 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    let x = clamp(t, 0.0, 1.0) - 1.0;
    1.0 + c3 * x * x * x + c1 * x * x
}

pub fn ease_in_out(t: f64) -> f64 {
    let x = clamp(t, 0.0, 1.0);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}

fn blink_at(t: f64, period: f64, at: f64) -> f64 {
    let u = t.rem_euclid(period);
    let d = (u - at).abs();
    if d > 0.12 {
        return 1.0;
    }
    smooth(d / 0.12)
}

fn apply_sit(p: &mut Pose, breath: f64, phase: f64) {
    p.pelvis = [0.0, 12.0 + breath * 0.35, -5.8];
    p.chest = [0.0, 23.2 + breath * 0.65, 2.4];
    p.head = [0.0, 39.8 + breath * 0.85, 4.8];
    p.head_pitch = 0.03 * breath;
    p.head_roll = 0.025 * phase.sin();
    p.leg_bl = [-7.6, 3.6, -5.8, 0.0, 0.0];
    p.leg_br = [7.6, 3.6, -5.8, 0.0, 0.0];
    p.leg_fl = [-5.8, 3.2, 7.2, 0.0, 0.0];
    p.leg_fr = [5.8, 3.2, 7.2, 0.0, 0.0];
    p.tail_lift = -0.27;
    p.tail_side = -1.05 + 0.04 * phase.sin();
    p.tail_curl_side = -1.35 + 0.06 * (phase - 0.6).sin();
    p.tail_curl_up = 0.22;
    p.tail_wave = 0.035;
    p.tail_phase = phase;
    p.tail_ground = true;
}

fn pose_idle(t: f64) -> Pose {
    let mut p = Pose::default();
    let ph = t / 4.0 * TAU;
    let breath = ph.sin() + 0.14 * (2.0 * ph).sin();
    p.pelvis[1] += 0.22 * breath;
    p.chest[1] += 0.58 * breath;
    p.chest[2] += 0.22 * breath;
    p.head[1] += 0.38 * (ph - 0.32).sin();
    p.head_yaw = 0.045 * (ph - 0.42).sin();
    p.head_pitch = 0.018 * (ph - 0.32).sin();
    p.head_roll = 0.015 * (ph + 0.6).sin();
    // Sleek upright curving flag tail with clear daylight behind the ears.
    p.tail_lift = 0.84 + 0.05 * (ph * 1.5).sin();
    p.tail_side = 0.08 * ph.sin();
    p.tail_curl_up = 0.56 + 0.06 * ph.cos();
    p.tail_curl_side = 0.05 * (ph - 0.8).sin();
    p.tail_wave = 0.08;
    p.tail_phase = ph;
    // Two brief, independent flicks per loop, with a quicker attack than release.
    let u = t.rem_euclid(4.0);
    let left = smooth((u - 1.12) / 0.06) * (1.0 - smooth((u - 1.18) / 0.15));
    let right = smooth((u - 2.93) / 0.05) * (1.0 - smooth((u - 2.98) / 0.13));
    p.ear_l_pitch = -0.085 * left;
    p.ear_r_pitch = -0.07 * right;
    p.ear_l_splay = 0.05 * left;
    p.ear_r_splay = 0.045 * right;
    p.eye_open = blink_at(t, 4.0, 2.2).min(blink_at(t, 4.0, 3.65));
    p.eye_phase = ph;
    p
}

fn pose_walk(t: f64) -> Pose {
    let mut p = Pose::default();
    let cycle = t / 0.72;
    let ph = cycle * TAU;
    let twist = ph.sin();
    let beat = 2.0 * ph;
    p.pelvis = [-0.4 * twist, 14.5 - 0.45 * (beat + 0.3).cos(), -6.8];
    p.chest = [0.45 * twist, 16.4 - 0.48 * (beat - 0.15).cos(), 5.7];
    p.head = [0.16 * twist, 33.8 - 0.38 * (beat - 0.65).cos(), 8.0];
    p.head_pitch = 0.024 * (beat - 0.48).sin();
    p.head_yaw = -0.032 * twist;
    p.root_roll = 0.024 * twist;
    p.head_roll = -0.018 * twist;
    let (sin_roll, cos_roll) = (p.root_roll.sin(), p.root_roll.cos());
    // Diagonal contacts overlap slightly; hind paws follow their front partners.
    let stance = 0.56;
    for (leg, offset, half_stride, height) in [
        (&mut p.leg_fl, 0.0, 4.6, 3.5),
        (&mut p.leg_br, -0.025, 4.2, 2.9),
        (&mut p.leg_fr, 0.5, 4.6, 3.5),
        (&mut p.leg_bl, 0.475, 4.2, 2.9),
    ] {
        let step = (cycle + offset).rem_euclid(1.0);
        let (travel, lift) = if step < stance {
            (1.0 - 2.0 * step / stance, 0.0)
        } else {
            let swing = (step - stance) / (1.0 - stance);
            let lift = (PI * swing).sin().powi(2);
            // Match the backward stance velocity at toe-off and touchdown.
            let tangent = swing * (1.0 - swing) * (1.0 - 2.0 * swing);
            let travel = lerp(-1.0, 1.0, smooth(swing)) - 2.0 * (1.0 - stance) / stance * tangent;
            (travel, lift)
        };
        leg[1] = 18.0 + (3.2 + height * lift - 18.0 - leg[0] * sin_roll) / cos_roll;
        leg[2] += half_stride * travel;
    }
    p.tail_lift = 0.91 + 0.045 * (beat - 0.75).sin();
    p.tail_side = 0.19 * (ph - 0.75).sin();
    p.tail_curl_up = 0.49;
    p.tail_curl_side = 0.13 * (ph - 1.35).sin();
    p.tail_wave = 0.11;
    p.tail_phase = ph;
    p
}

fn pose_run(t: f64) -> Pose {
    let mut p = Pose::default();
    let u = (t / 0.44).rem_euclid(1.0);
    let ph = u * TAU;
    let extension = smooth(u / 0.34) * (1.0 - smooth((u - 0.49) / 0.4));
    let air = clamp((u - 0.14) / 0.69, 0.0, 1.0);
    let arc = (PI * air).sin();
    p.root_y = 6.3 * arc.powi(2);
    p.root_pitch = -0.064 * arc * (TAU * air).sin();
    p.root_squash = 1.0 - 0.045 * (1.0 - extension);
    p.pelvis = [
        0.0,
        lerp(13.8, 13.0, extension),
        lerp(-6.6, -10.8, extension),
    ];
    p.chest = [0.0, lerp(15.8, 13.8, extension), lerp(5.1, 7.8, extension)];
    p.head = [0.0, lerp(32.5, 30.4, extension), lerp(8.0, 12.2, extension)];
    p.head_pitch = -0.035 - 0.09 * extension - 0.5 * p.root_pitch;
    // Forepaws reach and lower for landing while the hind paws are still folding in.
    for (leg, x, delay) in [(&mut p.leg_fl, -5.4, 0.0), (&mut p.leg_fr, 5.4, 0.035)] {
        let reach = smooth((u - 0.09 - delay) / 0.39) * (1.0 - smooth((u - 0.74 - delay) / 0.22));
        let lower = smooth((u - 0.45 - delay) / 0.3) * (1.0 - smooth((u - 0.82 - delay) / 0.14));
        *leg = [x, lerp(7.3, 3.25, lower), lerp(6.4, 13.4, reach), 0.0, 0.0];
    }
    // The backward kick persists through the glide; tuck lifts the toes on recovery.
    for (leg, x, delay, end_z) in [
        (&mut p.leg_bl, -5.4, 0.0, -25.8),
        (&mut p.leg_br, 5.4, 0.025, -24.4),
    ] {
        let kick = smooth((u - delay) / 0.32) * (1.0 - smooth((u - 0.5 - delay) / 0.43));
        let flick = smooth((u - 0.17 - delay) / 0.21) * (1.0 - smooth((u - 0.65 - delay) / 0.29));
        *leg = [x, 3.3 + 4.3 * flick, lerp(-4.8, end_z, kick), 0.0, 0.0];
    }
    // The upright flag trails the push and recovers after the torso.
    let drag = smooth((u - 0.1) / 0.32) * (1.0 - smooth((u - 0.58) / 0.4));
    p.tail_lift = 1.38 - 0.2 * drag;
    p.tail_side = 0.09 * (ph - 0.85).sin();
    p.tail_curl_up = 0.31 - 0.05 * drag;
    p.tail_curl_side = 0.1 * (ph - 1.4).sin();
    p.tail_wave = 0.15;
    p.tail_phase = ph;
    p.shadow_scale = 1.05 - p.root_y * 0.015;
    p.shadow_alpha = 1.0 - p.root_y * 0.022;
    p.ear_r_pitch = -0.1 - 0.1 * drag;
    p.ear_l_pitch = p.ear_r_pitch;
    p
}

fn pose_sit(t: f64) -> Pose {
    let mut p = Pose::default();
    let ph = t / 4.0 * TAU;
    apply_sit(&mut p, ph.sin(), ph);
    // Keep the beans forward of the chest and the tail low off the haunch.
    p.leg_fr = [4.8, 16.8 + 0.65 * ph.sin(), 18.0, 1.0, 0.9];
    p.head_pitch = 0.035 * ph.sin();
    p.eye_open = blink_at(t, 4.0, 1.9);
    p.active_paw = Paw::Right;
    p
}

fn pose_loading(t: f64) -> Pose {
    let mut p = Pose::default();
    let ph = t / 3.2 * TAU;
    apply_sit(&mut p, (ph * 2.0).sin(), ph);
    p.head_roll = 0.24 * ph.sin();
    p.head_yaw = 0.22 * ph.cos();
    p.eye_look_x = ph.cos() * 0.72;
    p.eye_look_y = ph.sin() * 0.56;
    p.spinner_alpha = 1.0;
    p.spinner_phase = ph * 2.0;
    p.leg_fr = [5.6, 13.8 + (ph * 2.0).sin() * 2.0, 13.8, 0.9, 1.0];
    p.active_paw = Paw::Right;
    p
}

fn pose_lie_down(t: f64) -> Pose {
    let u = clamp(t / 2.1, 0.0, 1.0);
    let s = ease_in_out(u);
    let mut p = Pose::default();
    apply_sit(&mut p, (u * PI).sin(), u * TAU);
    let nap = pose_sleep(0.0);
    p = blend_pose(&p, &nap, s);
    p.eye_open = lerp(1.0, nap.eye_open, smooth((u - 0.35) / 0.6));
    p.fx_zzz = smooth((u - 0.84) / 0.16);
    p
}

fn pose_sleep(t: f64) -> Pose {
    let mut p = Pose::default();
    let ph = t / 3.6 * TAU;
    let br = ph.sin();
    p.pelvis = [0.0, 9.6 + br * 0.45, -6.8];
    p.chest = [0.0, 10.6 + br * 0.75, 5.2];
    p.head = [0.0, 20.4 + br * 0.65, 10.4];
    p.head_yaw = 0.26;
    p.head_pitch = 0.26;
    p.head_roll = 0.2;
    p.leg_fl = [-5.8, 3.2, 10.8, 0.0, 0.0];
    p.leg_fr = [5.8, 3.2, 10.8, 0.0, 0.0];
    p.leg_bl = [-7.6, 3.4, -6.2, 0.0, 0.0];
    p.leg_br = [7.6, 3.4, -6.2, 0.0, 0.0];
    p.tail_lift = -0.23;
    p.tail_side = -1.22;
    p.tail_curl_side = -2.35;
    p.tail_curl_up = 0.18;
    p.tail_wave = 0.018;
    p.tail_phase = ph;
    p.tail_ground = true;
    p.eye_open = 0.03;
    p.fx_zzz = 1.0;
    p.fx_phase = (t / 3.6).rem_euclid(1.0);
    p.shadow_scale = 1.06;
    p
}

fn pose_wake_up(t: f64) -> Pose {
    let u = clamp(t / 2.8, 0.0, 1.0);
    let s = ease_out_back(clamp((u - 0.12) / 0.72, 0.0, 1.0));
    let nap = pose_sleep(0.0);
    let mut sit = Pose::default();
    apply_sit(&mut sit, 0.0, 0.0);
    let mut p = blend_pose(&nap, &sit, smooth(u / 0.84));
    p.chest[1] = lerp(nap.chest[1], sit.chest[1], clamp(s, 0.0, 1.06));
    p.head[1] = lerp(nap.head[1], sit.head[1], clamp(s, 0.0, 1.08));
    p.head_pitch = lerp(nap.head_pitch, -0.08, smooth(u / 0.5)) * (1.0 - smooth((u - 0.5) / 0.34));
    p.eye_open = lerp(nap.eye_open, 1.0, smooth((u - 0.28) / 0.48));
    p.fx_zzz = 1.0 - smooth(u / 0.22);
    p.mouth_open = (clamp((u - 0.18) / 0.44, 0.0, 1.0) * PI).sin() * 0.8;
    p.ear_l_pitch = 0.2 * (u * PI).sin();
    p.ear_r_pitch = 0.2 * (u * PI).sin();
    p
}

fn pose_paw_left(t: f64) -> Pose {
    let mut p = Pose::default();
    apply_swat_target(&mut p, Clip::PawLeft, t, None, None);
    p
}

fn pose_paw_right(t: f64) -> Pose {
    let mut p = Pose::default();
    apply_swat_target(&mut p, Clip::PawRight, t, None, None);
    p
}

fn pose_paw_both(t: f64) -> Pose {
    let mut p = Pose::default();
    apply_swat_target(&mut p, Clip::PawBoth, t, None, None);
    p
}

fn pose_spin_fall(t: f64) -> Pose {
    let u = clamp(t / 3.6, 0.0, 1.0);
    let mut p = Pose::default();
    apply_sit(&mut p, 0.0, u * TAU);
    if u < 0.36 {
        let s = u / 0.36;
        p.root_yaw = ease_in_out(s) * TAU * 3.0;
        p.root_y = (s * PI).sin() * 18.0;
        p.eye_dizzy = 1.0;
        p.fx_stars = s;
    } else if u < 0.72 {
        let s = (u - 0.36) / 0.36;
        p.root_yaw = TAU * 3.0;
        p.root_roll = ((1.0_f64).min(s * 1.4) * PI * 0.5).sin() * 1.38;
        p.root_y = (s * TAU).sin().abs() * 6.0 * (1.0 - s);
        p.eye_dizzy = 1.0;
        p.fx_stars = 1.0;
    } else {
        let s = ease_out_back((u - 0.72) / 0.28);
        p.root_roll = lerp(1.38, 0.0, s);
        p.eye_dizzy = 1.0 - smooth((u - 0.72) / 0.25);
        p.fx_stars = 1.0 - smooth((u - 0.72) / 0.25);
    }
    let tail_drag = smooth((u - 0.36) / 0.26) * (1.0 - smooth((u - 0.72) / 0.28));
    p.tail_lift += 0.13 * tail_drag;
    p.tail_side += 0.2 * tail_drag;
    p.eye_phase = t * 6.0;
    p.fx_phase = t;
    p.shadow_scale = 1.0 - p.root_y * 0.012;
    p
}

fn pose_purr360(t: f64) -> Pose {
    let u = clamp(t / 2.6, 0.0, 1.0);
    let mut p = Pose::default();
    apply_sit(&mut p, (u * PI * 4.0).sin() * 0.75, u * TAU);
    p.root_yaw = ease_in_out(u) * TAU;
    p.root_y = (u * PI).sin() * 6.5;
    p.eye_happy = (u * PI).sin();
    // Keep front paw cleanly tucked in front of chest (no clipping through body during spin!)
    p.leg_fr = [5.8, 12.5, 11.8, 0.9, 0.8];
    p.tail_lift = 1.05;
    p.tail_curl_up = 0.48;
    p.tail_side = (u * TAU * 2.0).sin() * 0.34;
    p.tail_curl_side = -0.24 * (u * TAU * 2.0 - 0.8).sin();
    p.tail_ground = false;
    p.fx_hearts = 1.0;
    p.fx_purr = (u * PI).sin();
    p.fx_phase = u;
    p.active_paw = Paw::Right;
    p
}

fn pose_stretch(t: f64) -> Pose {
    let u = (t / 2.8).rem_euclid(1.0);
    let ph = u * TAU;
    let reach = smooth(u / 0.34) * (1.0 - smooth((u - 0.6) / 0.34));
    let bow = smooth((u - 0.055) / 0.32) * (1.0 - smooth((u - 0.55) / 0.35));
    let rump = smooth((u - 0.08) / 0.33) * (1.0 - smooth((u - 0.61) / 0.32));
    let head = smooth((u - 0.09) / 0.32) * (1.0 - smooth((u - 0.54) / 0.35));
    let flag = smooth((u - 0.12) / 0.33) * (1.0 - smooth((u - 0.63) / 0.34));
    let mut p = Pose::default();
    // Reach into the bow, breathe through the hold, then let the rump follow up.
    let breath = 0.2 * bow * (2.0 * ph).sin();
    p.pelvis = [0.0, lerp(14.5, 20.0, rump), lerp(-6.8, -10.0, rump)];
    p.chest = [0.0, lerp(16.5, 10.4, bow) + breath, lerp(5.6, 9.1, bow)];
    p.head = [0.0, lerp(34.0, 21.6, head) + breath, lerp(7.4, 15.3, head)];
    p.head_pitch = -0.18 * head;
    p.leg_fr[2] = lerp(6.2, 17.8, reach);
    p.leg_fl[2] = p.leg_fr[2];
    p.leg_br[2] = lerp(-6.6, -10.0, rump);
    p.leg_bl[2] = p.leg_br[2];
    p.tail_lift = lerp(0.58, 1.14, flag);
    p.tail_side = lerp(0.42, 0.16, flag) + 0.08 * (ph - 0.6).sin();
    p.tail_curl_up = lerp(0.4, 0.83, flag);
    p.tail_curl_side = 0.22 + 0.18 * flag;
    p.tail_wave = 0.1;
    p.tail_phase = ph;
    p.eye_happy = 0.9 * head;
    p
}

fn pose_meow(t: f64) -> Pose {
    let u = clamp(t / 1.1, 0.0, 1.0);
    let m = (u * PI).sin();
    let mut p = Pose::default();
    apply_sit(&mut p, m * 0.85, u * TAU);
    p.head[1] += m * 2.8;
    p.head_pitch = -0.2 * m;
    p.mouth_open = (clamp((u - 0.1) / 0.7, 0.0, 1.0) * PI).sin();
    p.leg_fr = [5.4, 15.8 + m * 2.4, 14.5, 1.0, 1.0];
    p.ear_l_splay = 0.16 * m;
    p.ear_r_splay = 0.16 * m;
    p.fx_meow = m;
    p.fx_phase = u;
    p.active_paw = Paw::Right;
    p
}

fn pose_roll(t: f64) -> Pose {
    let u = (t / 0.64).rem_euclid(1.0);
    let turn = smooth((u - 0.08) / 0.84);
    let tuck = (PI * turn).sin();
    let mut p = Pose::default();
    p.root_y = 4.5 + 12.0 * tuck;
    p.root_pitch = TAU * turn;
    p.root_roll = 0.08 * p.root_pitch.sin();
    let landing = 1.0 - smooth(u / 0.08) + smooth((u - 0.92) / 0.08);
    p.root_squash = 1.0 - 0.08 * tuck - 0.04 * landing;
    p.pelvis = [0.0, 12.2, -5.2];
    p.chest = [0.0, 14.8, 5.0];
    p.head = [0.0, 28.0 - 2.8 * tuck, 7.0 - tuck];
    p.head_pitch = 0.1 + 0.22 * tuck;
    p.leg_fl = [-5.8, 3.2 + 5.0 * tuck, 7.0, 0.22 * tuck, tuck];
    p.leg_fr = [5.8, 3.2 + 5.0 * tuck, 7.0, 0.22 * tuck, tuck];
    p.leg_bl = [-6.4, 3.2 + 4.2 * tuck, -6.5 + 2.8 * tuck, 0.0, tuck];
    p.leg_br = [6.4, 3.2 + 4.2 * tuck, -6.5 + 2.8 * tuck, 0.0, tuck];
    p.tail_lift = 0.03;
    p.tail_curl_up = 0.32;
    p.tail_side = -1.0;
    p.tail_curl_side = -2.85;
    p.shadow_scale = 1.0 - 0.13 * tuck;
    p.eye_happy = 0.85;
    p
}

fn pose_roll_up(t: f64) -> Pose {
    let u = (t / 0.64).rem_euclid(1.0);
    let turn = smooth((u - 0.12) / 0.76);
    let jump = smooth(u / 0.43) * (1.0 - smooth((u - 0.54) / 0.46));
    let tuck = smooth((u - 0.09) / 0.24) * (1.0 - smooth((u - 0.68) / 0.3));
    let spring = (TAU * u).sin();
    let mut p = Pose::default();
    p.root_y = 4.0 + 21.0 * jump;
    p.root_pitch = -TAU * turn;
    p.root_roll = -0.1 * spring;
    p.root_squash = 0.95 + 0.05 * jump + 0.09 * (0.0_f64).max(spring) * (1.0 - tuck);
    p.pelvis = [0.0, 13.0, -4.8];
    p.chest = [0.0, 16.0, 4.6];
    p.head = [0.0, 31.0 - 4.0 * tuck, 6.2 - 1.2 * tuck];
    p.head_pitch = -0.24 * jump;
    p.ear_r_pitch = -0.22 * jump;
    p.ear_l_pitch = p.ear_r_pitch;
    p.leg_fl = [-6.2, 3.2 + 7.4 * tuck, 7.6 + 4.2 * tuck, tuck, tuck];
    p.leg_fr = [6.2, 3.2 + 7.4 * tuck, 7.6 + 4.2 * tuck, tuck, tuck];
    p.leg_bl = [-6.6, 3.2 + 4.0 * tuck, -7.2 + 2.0 * tuck, 0.0, tuck];
    p.leg_br = [6.6, 3.2 + 4.0 * tuck, -7.2 + 2.0 * tuck, 0.0, tuck];
    p.tail_lift = 0.25 + 0.22 * jump;
    p.tail_curl_up = 0.44;
    p.tail_side = 1.12 + 0.22 * spring;
    p.tail_curl_side = 2.45;
    p.tail_wave = 0.12 * jump;
    p.tail_phase = TAU * u;
    p.shadow_scale = 1.0 - 0.23 * jump;
    p.eye_happy = 0.3 + 0.42 * tuck;
    p
}

pub fn lerp_angle(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a).sin().atan2((b - a).cos()) * t
}

pub fn blend_pose(a: &Pose, b: &Pose, alpha: f64) -> Pose {
    let t = alpha.clamp(0.0, 1.0);
    if t == 0.0 {
        return *a;
    }
    if t == 1.0 {
        return *b;
    }
    let (mut tail_height, mut tail_sweep) = (t, t);
    if a.tail_ground != b.tail_ground {
        // Lower before curling in; uncurl before lifting on the way back out.
        let into_ground = if b.tail_ground { t } else { 1.0 - t };
        tail_height = smooth(into_ground / 0.72);
        tail_sweep = smooth((into_ground - 0.22) / 0.78);
        if a.tail_ground {
            tail_height = 1.0 - tail_height;
            tail_sweep = 1.0 - tail_sweep;
        }
    }
    Pose {
        root_x: lerp(a.root_x, b.root_x, t),
        root_y: lerp(a.root_y, b.root_y, t),
        root_z: lerp(a.root_z, b.root_z, t),
        root_yaw: lerp_angle(a.root_yaw, b.root_yaw, t),
        root_pitch: lerp_angle(a.root_pitch, b.root_pitch, t),
        root_roll: lerp_angle(a.root_roll, b.root_roll, t),
        root_squash: lerp(a.root_squash, b.root_squash, t),
        pelvis: std::array::from_fn(|i| lerp(a.pelvis[i], b.pelvis[i], t)),
        chest: std::array::from_fn(|i| lerp(a.chest[i], b.chest[i], t)),
        head: std::array::from_fn(|i| lerp(a.head[i], b.head[i], t)),
        head_yaw: lerp_angle(a.head_yaw, b.head_yaw, t),
        head_pitch: lerp_angle(a.head_pitch, b.head_pitch, t),
        head_roll: lerp_angle(a.head_roll, b.head_roll, t),
        ear_l_pitch: lerp_angle(a.ear_l_pitch, b.ear_l_pitch, t),
        ear_r_pitch: lerp_angle(a.ear_r_pitch, b.ear_r_pitch, t),
        ear_l_splay: lerp(a.ear_l_splay, b.ear_l_splay, t),
        ear_r_splay: lerp(a.ear_r_splay, b.ear_r_splay, t),
        leg_fl: std::array::from_fn(|i| lerp(a.leg_fl[i], b.leg_fl[i], t)),
        leg_fr: std::array::from_fn(|i| lerp(a.leg_fr[i], b.leg_fr[i], t)),
        leg_bl: std::array::from_fn(|i| lerp(a.leg_bl[i], b.leg_bl[i], t)),
        leg_br: std::array::from_fn(|i| lerp(a.leg_br[i], b.leg_br[i], t)),
        tail_lift: lerp_angle(a.tail_lift, b.tail_lift, tail_height),
        tail_side: lerp_angle(a.tail_side, b.tail_side, tail_sweep),
        tail_curl_up: lerp(a.tail_curl_up, b.tail_curl_up, tail_height),
        tail_curl_side: lerp(a.tail_curl_side, b.tail_curl_side, tail_sweep),
        tail_wave: lerp(a.tail_wave, b.tail_wave, t),
        tail_phase: 0.5 * lerp_angle(2.0 * a.tail_phase, 2.0 * b.tail_phase, t),
        tail_ground: a.tail_ground || b.tail_ground,
        eye_open: lerp(a.eye_open, b.eye_open, t),
        eye_look_x: lerp(a.eye_look_x, b.eye_look_x, t),
        eye_look_y: lerp(a.eye_look_y, b.eye_look_y, t),
        eye_happy: lerp(a.eye_happy, b.eye_happy, t),
        eye_dizzy: lerp(a.eye_dizzy, b.eye_dizzy, t),
        eye_phase: b.eye_phase,
        mouth_open: lerp(a.mouth_open, b.mouth_open, t),
        spinner_alpha: lerp(a.spinner_alpha, b.spinner_alpha, t),
        spinner_phase: lerp_angle(a.spinner_phase, b.spinner_phase, t),
        shadow_alpha: lerp(a.shadow_alpha, b.shadow_alpha, t),
        shadow_scale: lerp(a.shadow_scale, b.shadow_scale, t),
        fx_zzz: lerp(a.fx_zzz, b.fx_zzz, t),
        fx_hearts: lerp(a.fx_hearts, b.fx_hearts, t),
        fx_stars: lerp(a.fx_stars, b.fx_stars, t),
        fx_impact_l: lerp(a.fx_impact_l, b.fx_impact_l, t),
        fx_impact_r: lerp(a.fx_impact_r, b.fx_impact_r, t),
        fx_meow: lerp(a.fx_meow, b.fx_meow, t),
        fx_purr: lerp(a.fx_purr, b.fx_purr, t),
        fx_phase: b.fx_phase,
        active_paw: if t >= 0.5 { b.active_paw } else { a.active_paw },
    }
}

pub fn transition_duration(from: Clip, to: Clip) -> f64 {
    use Clip::*;
    if from == to {
        return 0.0;
    }
    if to.is_swat() {
        return 0.045;
    }
    if to.is_roll() {
        return if from.is_roll() { 0.09 } else { 0.11 };
    }
    if from.is_roll() {
        return 0.18;
    }
    match (from, to) {
        (LieDown, Sleep) | (Sleep, WakeUp) => 0.16,
        (Idle | Walk | Run, Idle | Walk | Run) => 0.14,
        (LieDown | WakeUp | Sleep | Stretch | Sit, _)
        | (_, LieDown | WakeUp | Sleep | Stretch | Sit) => 0.24,
        _ => 0.16,
    }
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.clamp(lo, hi)
}

pub fn hex_rgb(hex: &str) -> [f64; 3] {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    let rgb = u32::from_str_radix(hex, 16)
        .ok()
        .filter(|_| hex.len() == 6)
        .unwrap_or(0xe9b53a);
    [16, 8, 0].map(|shift| f64::from((rgb >> shift) & 255) / 255.0)
}

pub fn lerp_rgb(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|i| lerp(a[i], b[i], t))
}

pub fn rot_pt([x, y, z]: [f64; 3], yaw: f64, pitch: f64, roll: f64) -> [f64; 3] {
    let (sp, cp) = pitch.sin_cos();
    let (y, z) = (y * cp - z * sp, y * sp + z * cp);
    let (sr, cr) = roll.sin_cos();
    let (x, y) = (x * cr - y * sr, x * sr + y * cr);
    let (sy, cy) = yaw.sin_cos();
    [x * cy + z * sy, y, -x * sy + z * cy]
}

/// Inverse rotation in the column-major order expected by GLSL.
pub fn mat3_head_inv(yaw: f64, pitch: f64, roll: f64) -> [f64; 9] {
    let cols =
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|v| rot_pt(v, yaw, pitch, roll));
    std::array::from_fn(|i| cols[i % 3][i / 3])
}

pub fn apply_root([x, y, z]: [f64; 3], p: &Pose) -> [f64; 3] {
    let [x, y, z] = rot_pt(
        [x, (y - 18.0) * p.root_squash, z],
        p.root_yaw,
        p.root_pitch,
        p.root_roll,
    );
    [x + p.root_x, y + (p.root_y + 18.0), z + p.root_z]
}

pub fn proj([x, y, z]: [f64; 3], cx: f64, cy: f64, scale: f64, yaw: f64) -> [f64; 4] {
    let (sin, cos) = yaw.sin_cos();
    let rx = x * cos + z * sin;
    let rz = -x * sin + z * cos;
    let vy = y * CAM_COS - rz * CAM_SIN;
    let vz = y * CAM_SIN + rz * CAM_COS;
    let k = 380.0 / (380.0 - vz * 0.42);
    [cx + rx * scale * k, cy - vy * scale * k, vz, scale * k]
}

pub fn screen_to_local_unclamped(dx: f64, dy: f64, scale: f64, yaw: f64, y: f64) -> [f64; 3] {
    let scale = scale.max(1e-4);
    let rx = dx / scale;
    let rz = (y * CAM_COS + dy / scale) / CAM_SIN.max(0.2);
    let (sin, cos) = yaw.sin_cos();
    [rx * cos - rz * sin, y, rx * sin + rz * cos]
}

pub fn screen_to_local_paw(dx: f64, dy: f64, scale: f64, yaw: f64, y: f64) -> [f64; 3] {
    if scale <= 1e-4 {
        return [0.0, y, 18.0];
    }
    let [x, y, z] = screen_to_local_unclamped(dx, dy, scale, yaw, y);
    let dist = x.hypot(z - 6.0);
    if dist <= 22.0 {
        return [x, y, z];
    }
    let k = 22.0 / dist;
    [x * k, y, 6.0 + (z - 6.0) * k]
}

pub fn apply_swat_target(
    p: &mut Pose,
    clip: Clip,
    t: f64,
    target: Option<[f64; 3]>,
    full_local: Option<[f64; 3]>,
) {
    if !clip.is_swat() {
        return;
    }
    let both = clip == Clip::PawBoth;
    let side = match clip {
        Clip::PawLeft => -1.0,
        Clip::PawRight => 1.0,
        _ => 0.0,
    };
    let u = (t / clip.def().duration).clamp(0.0, 1.0);
    let [tx, ty, tz] = full_local.or(target).unwrap_or([7.8 * side, 5.0, 21.0]);
    let whip = smooth((u - 0.22) / 0.18);
    let coil = smooth(u / 0.22) * (1.0 - whip);
    let reach = whip * (1.0 - smooth((u - 0.49) / 0.42));
    let arc = 4.0 * whip * (1.0 - whip);
    let impact = smooth((u - 0.37) / 0.03) * (1.0 - smooth((u - 0.44) / 0.16));
    let rebound = smooth((u - 0.43) / 0.13) * (1.0 - smooth((u - 0.56) / 0.19));
    let settle = smooth((u - 0.59) / 0.12) * (1.0 - smooth((u - 0.71) / 0.29));

    let travel = 0.62_f64.min(24.0 / tx.hypot(tz).max(1.0));
    let lunge = reach - 0.18 * coil - 0.09 * rebound;
    p.root_x = tx * travel * lunge;
    p.root_z = tz * travel * lunge;
    p.root_y = (if both { 7.0 } else { 3.8 }) * arc + 1.5 * rebound;
    p.root_pitch = 0.17 * reach - 0.12 * coil - 0.07 * rebound;
    p.root_yaw = side * (0.19 * reach - 0.34 * coil);
    p.root_roll = side * (0.13 * reach - 0.12 * coil - 0.04 * rebound);
    p.root_squash =
        1.0 - 0.07 * coil + 0.04 * arc - 0.12 * impact + 0.055 * rebound - 0.018 * settle;
    p.pelvis = [0.0, 14.5 - 1.5 * coil, -6.8];
    p.chest = [0.0, 16.5 - 1.8 * coil, 5.6 + 1.4 * reach];
    p.head = [0.0, 34.0 - 2.0 * coil - 1.4 * impact, 7.4 + reach];
    p.head_yaw = (tx * 0.018).clamp(-0.30, 0.30) * (coil + reach) - p.root_yaw * 0.55;
    p.head_pitch = 0.08 * reach - 0.09 * coil;
    p.ear_l_pitch = -0.20 * coil - 0.12 * impact;
    p.ear_r_pitch = p.ear_l_pitch;
    p.tail_lift = 0.76 - 0.30 * coil - 0.24 * reach;
    p.tail_side = side * (0.54 * coil - 0.36 * reach + 0.22 * rebound);
    p.tail_curl_up = 0.64;
    p.tail_wave = 0.08 + 0.16 * rebound;
    p.tail_phase = u * TAU;
    p.eye_happy = if both { 0.55 * impact } else { 0.0 };
    p.shadow_scale = 1.0 - 0.11 * arc + 0.07 * impact;

    // Invert the root transform to keep the paw planted through twist and recoil.
    let gap = [tx - p.root_x, ty - p.root_y - 18.0, tz - p.root_z];
    let gap = rot_pt(gap, -p.root_yaw, 0.0, 0.0);
    let gap = rot_pt(gap, 0.0, 0.0, -p.root_roll);
    let [x, y, z] = rot_pt(gap, 0.0, -p.root_pitch, 0.0);
    let y = y / p.root_squash + 18.0;
    for (paw_side, leg) in [(-1.0, &mut p.leg_fl), (1.0, &mut p.leg_fr)] {
        *leg = if both || side == paw_side {
            // Match the front-leg shoulder in the SDF. Keep the full click
            // vector for the body lunge, but limit reach in local rig space.
            let shoulder = [
                p.chest[0] + paw_side * 4.6,
                p.chest[1] - 3.5,
                p.chest[2] + 0.65,
            ];
            let paw_x = lerp(
                paw_side * (5.8 + 2.1 * coil),
                x + if both { 3.6 * paw_side } else { 0.0 },
                reach,
            );
            let paw_y =
                lerp(3.2 + 15.0 * coil, y, reach) + 5.5 * arc + 4.0 * rebound * (1.0 - reach);
            let paw_z = lerp(6.2 - 3.0 * coil, z, reach);
            let dx = (paw_x - shoulder[0]).clamp(-9.5, 9.5);
            let dy = (paw_y - shoulder[1]).clamp(-11.0, 8.0);
            let dz = (paw_z - shoulder[2]).clamp(-5.0, 9.5);
            let shrink = 13.0 / dx.hypot(dy).hypot(dz).max(13.0);
            let pad = (0.72 * coil + reach).clamp(0.0, 1.0);
            [
                shoulder[0] + dx * shrink,
                (shoulder[1] + dy * shrink).max(2.0),
                shoulder[2] + dz * shrink,
                pad,
                pad,
            ]
        } else {
            [paw_side * (5.8 + coil), 3.2, 6.2 - 1.5 * reach, 0.0, 0.0]
        };
    }
    p.fx_impact_l = if side <= 0.0 { impact } else { 0.0 };
    p.fx_impact_r = if side >= 0.0 { impact } else { 0.0 };
    p.fx_phase = u;
    p.active_paw = if both {
        Paw::Both
    } else if side < 0.0 {
        Paw::Left
    } else {
        Paw::Right
    };
}

pub fn paw_screen_offset(p: &Pose, scale: f64, yaw: f64) -> [f64; 2] {
    let point = match p.active_paw {
        Paw::Left => [p.leg_fl[0], p.leg_fl[1], p.leg_fl[2]],
        Paw::Right => [p.leg_fr[0], p.leg_fr[1], p.leg_fr[2]],
        Paw::Both => std::array::from_fn(|i| (p.leg_fl[i] + p.leg_fr[i]) * 0.5),
        Paw::Center => [0.0, 2.0, (p.leg_fl[2] + p.leg_fr[2]) * 0.5 + 3.0],
    };
    let [x, y, _, _] = proj(apply_root(point, p), 0.0, 0.0, scale, yaw);
    [x, y]
}

/// Thirteen samples of the tail curve as `[x, y, z, radius, fraction]`.
pub fn compute_tail(p: &Pose, coat: &Coat) -> [[f64; 5]; 13] {
    const SEGS: usize = 12;
    let step = 3.1 * if coat.id == "calico" { 0.45 } else { 1.0 };
    let radii: [f64; SEGS + 1] = std::array::from_fn(|i| {
        let f = i as f64 / SEGS as f64;
        lerp(5.4, 5.92, f) * coat.tail_thick * (1.0 - 0.29 * smooth((f - 0.70) / 0.30))
    });
    // Use the lower of the Cairo and GLES pivots for ground clearance.
    let (sin_pitch, cos_pitch) = p.root_pitch.sin_cos();
    let (sin_roll, cos_roll) = p.root_roll.sin_cos();
    let (up_x, up_y, up_z) = (sin_roll, cos_roll * cos_pitch, -cos_roll * sin_pitch);
    let squash = p.root_squash;
    let floor_offset = p.root_y + (14.0 * (1.0 - up_y * squash)).min(18.0 * (1.0 - up_y * squash));
    let radius_scale = (up_x.powi(2) + (up_y * squash).powi(2) + up_z.powi(2)).sqrt();
    let [mut x, mut y, mut z] = [p.pelvis[0], p.pelvis[1] + 1.5, p.pelvis[2] - 7.8];
    std::array::from_fn(|i| {
        let f = i as f64 / SEGS as f64;
        let r = radii[i];
        let neighbor_radius = r
            .max(radii[i.saturating_sub(1)])
            .max(radii[(i + 1).min(SEGS)]);
        let clearance = neighbor_radius * radius_scale.max(1.0) + 0.45;
        let clearance = if p.tail_ground {
            clearance.max(4.0)
        } else {
            clearance
        };
        let gap = clearance - (floor_offset + up_x * x + up_y * squash * y + up_z * z);
        // Keep the floor correction outside integration to avoid kinks.
        let lift = gap.max(0.0) + 0.25 * (1.0 - gap.abs()).max(0.0).powi(2);
        let point = [
            x + up_x * lift,
            y + up_y * lift / squash,
            z + up_z * lift,
            r,
            f,
        ];
        let mid = (i as f64 + 0.5) / SEGS as f64;
        let bend = mid * (0.64 + 0.36 * mid);
        let wave = p.tail_wave * mid * (p.tail_phase - 3.6 * mid).sin();
        let yaw = PI + p.tail_side + p.tail_curl_side * bend + wave;
        let pitch = p.tail_lift + p.tail_curl_up * bend + 0.32 * wave;
        x += yaw.sin() * pitch.cos() * step;
        z += yaw.cos() * pitch.cos() * step;
        y += pitch.sin() * step;
        point
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_click_never_stretches_the_swat_paw_past_the_shoulder_limit() {
        for i in 0..8 {
            let angle = f64::from(i) * TAU / 8.0;
            let [dx, dy] = [100.0 * angle.cos(), 100.0 * angle.sin()];
            for yaw in [0.0, dx.atan2(dy)] {
                let local = screen_to_local_paw(dx, dy, 1.27, yaw, 4.0);
                let full = screen_to_local_unclamped(dx, dy, 1.27, yaw, 4.0);
                for clip in [Clip::PawLeft, Clip::PawRight, Clip::PawBoth] {
                    for phase in 0..=100 {
                        let time = clip.def().duration * f64::from(phase) / 100.0;
                        let mut p = Pose::default();
                        apply_swat_target(&mut p, clip, time, Some(local), Some(full));
                        for (side, leg, active) in [
                            (-1.0, p.leg_fl, clip != Clip::PawRight),
                            (1.0, p.leg_fr, clip != Clip::PawLeft),
                        ] {
                            if !active {
                                continue;
                            }
                            let shoulder =
                                [p.chest[0] + side * 4.6, p.chest[1] - 3.5, p.chest[2] + 0.65];
                            let [x, y, z] = std::array::from_fn(|axis| leg[axis] - shoulder[axis]);
                            let length = x.hypot(y).hypot(z);
                            assert!(
                                length <= 13.0 + 1e-9,
                                "{clip:?} compass {i} phase {phase}: {length}"
                            );
                            assert!(leg[1] >= 1.99, "{clip:?} paw dropped below floor: {}", leg[1]);
                        }
                        if phase == 45 {
                            let travel_toward_click =
                                (p.root_x * full[0] + p.root_z * full[2]) / full[0].hypot(full[2]);
                            assert!(travel_toward_click > 10.0, "body should close the gap");
                        }
                    }
                }
            }
        }
    }
}
