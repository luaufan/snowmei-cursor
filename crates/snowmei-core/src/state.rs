//! Cursor-following logic. All inputs, including elapsed time, come from the host.
use crate::audio::Sound;
use crate::config::Config;
use crate::rig::{self, Clip, Pose};
use std::collections::VecDeque;
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerEvent {
    LeftDown,
    LeftUp,
    RightDown,
    MiddleDown,
    ScrollUp,
    ScrollDown,
}

#[derive(Clone, Copy, Debug)]
pub struct Marker {
    pub position: [f64; 2],
    pub age: f64,
}
impl Marker {
    pub const LIFETIME: f64 = 0.68;
}

#[derive(Clone, Copy, Debug)]
struct Blend {
    from: Pose,
    elapsed: f64,
    duration: f64,
}

pub struct State {
    pub cursor: [f64; 2],
    pub cat: [f64; 2],
    pub yaw: f64,
    pub clip: Clip,
    pub clip_time: f64,
    pub idle_time: f64,
    pub markers: Vec<Marker>,
    pub orbit_settling: bool,
    pub resting_corner: bool,
    pub resting_video: bool,
    time: f64,
    next_flourish: f64,
    roll_until: f64,
    left_down: Option<f64>,
    dragging: bool,
    shake: VecDeque<(f64, f64)>,
    aim: Option<[f64; 2]>,
    velocity: [f64; 2],
    stop_hold: f64,
    orbit_angle: f64,
    blend: Option<Blend>,
    visible_pose: Option<Pose>,
    rng: u64,
    lock_raw_motion: f64,
    lock_window_start: f64,
    lock_anchor: [f64; 2],
    lock_focused_window: Option<u64>,
    last_focused_window: Option<u64>,
    video_idle_start: f64,
    video_anchor: [f64; 2],
    video_focused_window: Option<u64>,
    last_video_window: Option<u64>,
    corner_settled: bool,
}

impl State {
    pub fn new(cursor: [f64; 2], config: &Config, seed: u64) -> Self {
        let mut state = Self {
            cursor,
            cat: [cursor[0] + config.offset_x, cursor[1] + config.offset_y],
            yaw: 0.0,
            clip: Clip::Idle,
            clip_time: 0.0,
            idle_time: 0.0,
            markers: Vec::new(),
            orbit_settling: false,
            resting_corner: false,
            resting_video: false,
            time: 0.0,
            next_flourish: 0.0,
            roll_until: 0.0,
            left_down: None,
            dragging: false,
            shake: VecDeque::new(),
            aim: None,
            velocity: [0.0; 2],
            stop_hold: 0.0,
            orbit_angle: rest_angle(),
            blend: None,
            visible_pose: None,
            rng: seed,
            lock_raw_motion: 0.0,
            lock_window_start: 0.0,
            lock_anchor: cursor,
            lock_focused_window: None,
            last_focused_window: None,
            video_idle_start: 0.0,
            video_anchor: cursor,
            video_focused_window: None,
            last_video_window: None,
            corner_settled: false,
        };
        state.next_flourish = state.random_between(7.5, 13.0);
        state
    }

    fn random_between(&mut self, low: f64, high: f64) -> f64 {
        self.rng = self
            .rng
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        rig::lerp(low, high, (self.rng >> 32) as f64 / 4_294_967_296.0)
    }

    fn set_clip(&mut self, clip: Clip, time: f64) {
        if self.clip != clip {
            let duration = rig::transition_duration(self.clip, clip);
            self.blend = self.visible_pose.map(|from| Blend {
                from,
                elapsed: 0.0,
                duration,
            });
            self.clip = clip;
        }
        self.clip_time = time;
    }

    /// Trigger a move from the control panel or socket; swats without a click
    /// use the rig's preview target. Rolls get a full cycle even without scroll.
    pub fn trigger(&mut self, clip: Clip) -> Option<Sound> {
        self.aim = None;
        if clip.is_roll() {
            self.roll_until = self.time + 0.72;
        }
        self.trigger_move(clip, true)
    }

    fn trigger_move(&mut self, clip: Clip, reset_idle: bool) -> Option<Sound> {
        if clip.is_swat() {
            self.orbit_settling = false;
            self.stop_hold = 0.0;
        }
        self.set_clip(clip, 0.0);
        if reset_idle && !matches!(clip, Clip::Sleep | Clip::LieDown) {
            self.reset_idle();
        }
        match clip {
            Clip::Meow => Some(Sound::Meow),
            clip if clip.is_swat() => Some(Sound::Swat),
            Clip::Purr360 => Some(Sound::Purr),
            Clip::SpinFall => Some(Sound::Tumble),
            Clip::WakeUp => Some(Sound::Yawn),
            clip if clip.is_roll() => Some(Sound::Roll),
            _ => None,
        }
    }

    fn reset_idle(&mut self) {
        self.idle_time = 0.0;
        self.next_flourish = self.random_between(7.5, 12.0);
    }

    /// Detect pointer lock from raw evdev motion while the compositor cursor stays pinned.
    pub fn update_lock(
        &mut self,
        cursor: [f64; 2],
        raw_motion: f64,
        focused_window: Option<u64>,
        bounds: [f64; 2],
        cfg: &Config,
    ) {
        if !cfg.rest_on_lock {
            self.resting_corner = false;
            self.corner_settled = false;
            self.lock_raw_motion = 0.0;
            self.last_focused_window = focused_window;
            return;
        }
        let focus_changed = self.last_focused_window != focused_window;
        self.last_focused_window = focused_window;
        let [dx, dy] = delta(cursor, self.lock_anchor);
        let drift = dx.hypot(dy);
        if self.resting_corner {
            if drift >= 4.0 || focused_window != self.lock_focused_window {
                self.resting_corner = false;
                self.corner_settled = false;
                self.lock_raw_motion = 0.0;
                self.lock_anchor = cursor;
                self.lock_window_start = self.time;
                self.idle_time = 0.0;
                if matches!(self.clip, Clip::Sleep | Clip::LieDown | Clip::WakeUp) {
                    self.set_clip(Clip::Run, 0.0);
                }
            }
            return;
        }
        // Ignore screen-edge pushing so resting against a bezel never triggers lock rest.
        let near_edge = cursor[0] <= 10.0
            || cursor[0] >= bounds[0] - 10.0
            || cursor[1] <= 10.0
            || cursor[1] >= bounds[1] - 10.0;
        if near_edge || drift >= 2.0 || focus_changed {
            self.lock_anchor = cursor;
            self.lock_raw_motion = 0.0;
            self.lock_window_start = self.time;
            return;
        }
        if self.time - self.lock_window_start > 0.65 {
            self.lock_window_start = self.time;
            self.lock_raw_motion = 0.0;
        }
        self.lock_raw_motion += raw_motion;
        if self.lock_raw_motion >= 30.0 && self.time - self.lock_window_start >= 0.14 {
            self.resting_corner = true;
            self.corner_settled = false;
            self.lock_anchor = cursor;
            self.lock_focused_window = focused_window;
            self.lock_raw_motion = 0.0;
            self.orbit_settling = false;
            self.aim = None;
            self.shake.clear();
            self.roll_until = 0.0;
            self.left_down = None;
            self.dragging = false;
            self.stop_hold = 0.0;
        }
    }

    /// Detect fullscreen video/media playback where the player auto-hides an idle cursor.
    pub fn update_video_rest(
        &mut self,
        cursor: [f64; 2],
        focused_window: Option<u64>,
        fullscreen: bool,
        cfg: &Config,
    ) {
        if !cfg.rest_on_video {
            self.resting_video = false;
            self.last_video_window = focused_window;
            return;
        }
        let focus_changed = self.last_video_window != focused_window;
        self.last_video_window = focused_window;
        let [dx, dy] = delta(cursor, self.video_anchor);
        let drift = dx.hypot(dy);
        if self.resting_video {
            if !fullscreen || drift >= 4.0 || focused_window != self.video_focused_window {
                self.resting_video = false;
                if !self.resting_corner {
                    self.corner_settled = false;
                    self.idle_time = 0.0;
                    if matches!(self.clip, Clip::Sleep | Clip::LieDown | Clip::WakeUp) {
                        self.set_clip(Clip::Run, 0.0);
                    }
                }
                self.video_anchor = cursor;
                self.video_idle_start = self.time;
            }
            return;
        }
        if !fullscreen || drift >= 2.0 || focus_changed {
            self.video_anchor = cursor;
            self.video_idle_start = self.time;
            return;
        }
        let delay = cfg.video_idle_sec.clamp(0.5, 30.0);
        if self.time - self.video_idle_start >= delay {
            self.resting_video = true;
            self.corner_settled = false;
            self.video_focused_window = focused_window;
            self.orbit_settling = false;
            self.aim = None;
            self.shake.clear();
            self.roll_until = 0.0;
            self.left_down = None;
            self.dragging = false;
            self.stop_hold = 0.0;
        }
    }

    pub fn active_rest_position<'a>(&self, cfg: &'a Config) -> Option<&'a str> {
        if self.resting_corner {
            Some(&cfg.rest_corner)
        } else if self.resting_video {
            Some(&cfg.video_rest_position)
        } else {
            None
        }
    }

    fn pointer(&mut self, event: PointerEvent, cfg: &Config) -> Option<Sound> {
        use PointerEvent::*;
        if event == LeftUp {
            self.left_down = None;
            self.dragging = false;
        }
        if cfg.paused || self.resting_corner || self.resting_video {
            return None;
        }
        match event {
            LeftDown | RightDown | MiddleDown => {
                if event == LeftDown {
                    self.left_down = Some(self.time);
                }
                if cfg.click_marker != "none" {
                    self.markers.push(Marker {
                        position: self.cursor,
                        age: 0.0,
                    });
                }
                if cfg.moves.click_swat && self.clip != Clip::SpinFall {
                    self.aim = Some(self.cursor);
                    let clip = match event {
                        LeftDown => Clip::PawLeft,
                        RightDown => Clip::PawRight,
                        _ => Clip::PawBoth,
                    };
                    return self.trigger_move(clip, true);
                }
            }
            ScrollUp | ScrollDown if cfg.moves.scroll_roll && self.clip != Clip::SpinFall => {
                self.roll_until = self.time + 0.72;
                let roll = if event == ScrollUp {
                    Clip::RollUp
                } else {
                    Clip::Roll
                };
                if self.clip != roll {
                    return self.trigger_move(roll, true);
                }
            }
            _ => {}
        }
        None
    }

    pub fn tick(
        &mut self,
        dt: f64,
        cursor: [f64; 2],
        bounds: [f64; 2],
        cfg: &Config,
        events: impl IntoIterator<Item = PointerEvent>,
        mut play: impl FnMut(Sound),
    ) {
        if cfg.paused {
            for event in events {
                self.pointer(event, cfg);
            }
            return;
        }
        let dt = dt.clamp(0.001, 0.06);
        self.time += dt;
        let [cur_dx, cur_dy] = delta(cursor, self.cursor);
        let moved = cur_dx.hypot(cur_dy);
        self.cursor = cursor;
        for event in events {
            if let Some(sound) = self.pointer(event, cfg) {
                play(sound);
            }
        }
        self.dragging =
            cfg.moves.drag_hold && self.left_down.is_some_and(|down| self.time - down > 0.18);

        if cfg.moves.shake_tumble
            && !self.resting_corner
            && !self.resting_video
            && moved > 1.0
            && self.clip != Clip::SpinFall
            && self.detect_shake()
        {
            self.shake.clear();
            if let Some(sound) = self.trigger_move(Clip::SpinFall, true) {
                play(sound);
            }
        }
        self.advance_clip(dt);

        if let Some(rest_pos) = self.active_rest_position(cfg) {
            let corner = rest_spot_pos(bounds, rest_pos, cfg);
            let gap = delta(corner, self.cat);
            let dist = gap[0].hypot(gap[1]);
            let rate = match cfg.follow_mode.as_str() {
                "instant" => 24.0,
                "snappy" => 15.0,
                _ => 10.0,
            };
            if dist > 6.0 && !self.corner_settled {
                self.move_by(gap, response(rate, dt));
                self.switch_gait(if dist > 140.0 { Clip::Run } else { Clip::Walk });
                self.turn(gap[0].atan2(gap[1]), response(12.0, dt));
            } else {
                self.corner_settled = true;
                self.move_by(gap, response(16.0, dt));
                self.turn(rest_inward_yaw(rest_pos), response(6.0, dt));
                if !matches!(self.clip, Clip::LieDown | Clip::Sleep) {
                    self.trigger_move(Clip::LieDown, false);
                }
            }
            for marker in &mut self.markers {
                marker.age += dt;
            }
            self.markers.retain(|marker| marker.age < Marker::LIFETIME);
            return;
        }

        let [vx, vy] = &mut self.velocity;
        let vel_k = response(1.0 / 0.085, dt);
        *vx += (cur_dx / dt - *vx) * vel_k;
        *vy += (cur_dy / dt - *vy) * vel_k;
        let speed = vx.hypot(*vy);
        let paw = cfg.anchor == "paw";
        if self.orbit_settling && (moved > 1.5 || !paw) {
            self.orbit_settling = false;
            self.idle_time = 0.0;
            self.stop_hold = 0.0;
        }
        let scale = scale(cfg);
        let rest_radius = 24.0_f64.hypot(4.0) * scale;
        let move_radius = 31.0 * scale;
        let target = if paw {
            let radius = if speed > 55.0 && self.clip != Clip::SpinFall {
                let trail = (-*vy / speed - 0.35).atan2(-*vx / speed);
                self.orbit_angle = rig::lerp_angle(self.orbit_angle, trail, response(9.0, dt));
                self.orbit_settling = false;
                move_radius
            } else if self.orbit_settling {
                rest_radius
            } else {
                rig::lerp(
                    move_radius,
                    rest_radius,
                    (self.idle_time / 0.6).clamp(0.0, 1.0),
                )
            };
            self.perch(radius, bounds)
        } else {
            let x = cfg.offset_x * if self.dragging { 0.40 } else { 1.0 };
            let y = cfg.offset_y * if self.dragging { 0.45 } else { 1.0 };
            bounded([cursor[0] + x, cursor[1] + y], bounds)
        };
        let gap = delta(target, self.cat);
        let dist = gap[0].hypot(gap[1]);
        let mut locked = self.clip.is_swat()
            || self.clip.is_roll()
            || matches!(
                self.clip,
                Clip::Meow | Clip::Purr360 | Clip::SpinFall | Clip::LieDown | Clip::WakeUp
            );

        // An idle radius easing toward rest must not wake a stationary nap.
        if matches!(self.clip, Clip::Sleep | Clip::LieDown)
            && (moved > 2.5 || (speed > 40.0 && dist > 14.0))
        {
            self.reset_idle();
            play(Sound::Yawn);
            if cfg.moves.walk_run && (dist > 14.0 || speed > 65.0) {
                self.set_clip(self.pursuit_gait(speed, dist), 0.0);
                locked = false;
            } else {
                self.set_clip(Clip::WakeUp, 0.0);
                locked = true;
            }
        } else if self.clip == Clip::WakeUp && cfg.moves.walk_run && (dist > 18.0 || speed > 75.0) {
            self.idle_time = 0.0;
            self.set_clip(self.pursuit_gait(speed, dist), 0.0);
            locked = false;
        }

        let rate = match cfg.follow_mode.as_str() {
            "instant" => 34.0,
            "snappy" => 17.0,
            _ => 8.0,
        };
        let alpha = response(rate, dt);

        if locked {
            if self.clip == Clip::SpinFall {
                self.shake.clear();
            } else if self.clip.is_roll() {
                // Keep tumbling through the scroll clip while chasing the cursor.
                self.move_by(gap, alpha);
                let [hx, hy] = if speed > 45.0 { self.velocity } else { gap };
                if dist > 8.0 || speed > 55.0 {
                    self.idle_time = 0.0;
                    if hx.hypot(hy) > 3.0 {
                        self.turn(hx.atan2(hy), response(12.0, dt));
                    }
                } else if paw {
                    let [x, y] = delta(cursor, self.cat);
                    if x.hypot(y) > 2.0 {
                        self.turn(x.atan2(y), response(5.0, dt));
                    }
                }
            } else if self.clip.is_swat() || self.clip == Clip::Meow {
                let yaw = if paw {
                    self.move_by(gap, response(26.0, dt));
                    let aim = if self.clip.is_swat() {
                        self.aim.unwrap_or(cursor)
                    } else {
                        cursor
                    };
                    let [x, y] = delta(aim, self.cat);
                    if x.hypot(y) > 2.0 {
                        x.atan2(y)
                    } else {
                        self.yaw
                    }
                } else {
                    0.0
                };
                self.turn(yaw, response(28.0, dt));
            }
        } else {
            let moving = self.clip.is_gait();
            let want_move = if moving {
                dist > 3.2 || speed > 40.0
            } else {
                dist > 8.0 || speed > 55.0
            };
            if cfg.moves.walk_run && want_move && !self.orbit_settling && self.clip != Clip::Sleep {
                self.stop_hold = 0.0;
                self.move_by(gap, alpha);
                let next = if self.clip == Clip::Run {
                    if speed < 480.0 && dist < 90.0 && !self.dragging {
                        Clip::Walk
                    } else {
                        Clip::Run
                    }
                } else {
                    self.pursuit_gait(speed, dist)
                };
                self.switch_gait(next);
                let [hx, hy] = if speed > 45.0 { self.velocity } else { gap };
                if hx.hypot(hy) > 3.0 {
                    self.turn(hx.atan2(hy), response(12.0, dt));
                }
                self.idle_time = 0.0;
            } else if self.clip != Clip::Sleep {
                if moved > 1.5 {
                    self.idle_time = 0.0;
                    self.orbit_settling = false;
                } else {
                    self.idle_time += dt;
                }
                let arc = upper_angle_diff(self.orbit_angle, rest_angle());
                if cfg.moves.walk_run
                    && paw
                    && self.idle_time >= 0.90
                    && (arc.abs() > 0.06 || self.orbit_settling)
                    && speed <= 55.0
                {
                    self.orbit_settling = true;
                    let step = arc.clamp(-2.5 * dt, 2.5 * dt);
                    self.orbit_angle += step;
                    let target = self.perch(rest_radius, bounds);
                    self.move_by(delta(target, self.cat), response(16.0, dt));
                    self.switch_gait(Clip::Walk);
                    let [x, y] = delta(cursor, self.cat);
                    self.turn(x.atan2(y), response(9.0, dt));
                    if step == arc {
                        self.orbit_angle = rest_angle();
                        let [x, y] = delta(target, self.cat);
                        if x.hypot(y) <= 3.2 {
                            self.orbit_settling = false;
                            self.stop_hold = 0.0;
                            self.set_clip(Clip::Idle, 0.0);
                        }
                    }
                } else if moving {
                    self.stop_hold += dt;
                    self.move_by(gap, alpha);
                    if self.stop_hold >= 0.16 || !cfg.moves.walk_run {
                        self.cat = target;
                        self.set_clip(Clip::Idle, 0.0);
                        self.stop_hold = 0.0;
                    }
                } else if !cfg.moves.walk_run {
                    self.move_by(gap, alpha);
                }
                if !self.orbit_settling && self.idle_time > 0.35 {
                    let [x, y] = delta(cursor, self.cat);
                    self.turn(if paw { x.atan2(y) } else { 0.0 }, response(5.0, dt));
                }
                self.idle_moves(cfg, &mut play);
            }
        }

        for marker in &mut self.markers {
            marker.age += dt;
        }
        self.markers.retain(|marker| marker.age < Marker::LIFETIME);
    }

    fn advance_clip(&mut self, dt: f64) {
        self.clip_time += dt;
        if let Some(blend) = &mut self.blend {
            blend.elapsed += dt;
            if blend.elapsed >= blend.duration {
                self.blend = None;
            }
        }
        let def = self.clip.def();
        if self.clip.is_roll() && self.time >= self.roll_until {
            self.set_clip(Clip::Idle, 0.0);
        } else if def.looping {
            self.clip_time %= def.duration;
        } else if self.clip_time >= def.duration {
            self.set_clip(def.next, 0.0);
        }
    }

    fn idle_moves(&mut self, cfg: &Config, mut play: impl FnMut(Sound)) {
        if cfg.moves.idle_sleep
            && matches!(self.clip, Clip::Idle | Clip::Sit | Clip::Stretch)
            && self.idle_time >= cfg.idle_sleep_sec
        {
            self.trigger_move(Clip::LieDown, false);
        } else if cfg.moves.idle_flourish
            && self.clip == Clip::Idle
            && !self.orbit_settling
            && self.idle_time >= self.next_flourish
            && self.idle_time < cfg.idle_sleep_sec - 3.5
        {
            let index = self.random_between(0.0, 4.0) as usize;
            self.next_flourish = self.idle_time + self.random_between(8.0, 14.0);
            if let Some(sound) = self.trigger_move(
                [Clip::Stretch, Clip::Meow, Clip::Purr360, Clip::Sit][index],
                false,
            ) {
                play(sound);
            }
        }
    }

    fn detect_shake(&mut self) -> bool {
        self.shake.push_back((self.cursor[0], self.time));
        while self
            .shake
            .front()
            .is_some_and(|&(_, time)| self.time - time > 0.45)
        {
            self.shake.pop_front();
        }
        let mut direction = 0.0;
        let mut flips = 0;
        for (a, b) in self.shake.iter().zip(self.shake.iter().skip(1)) {
            let dx = b.0 - a.0;
            if dx.abs() > 16.0 {
                if direction != 0.0 && direction != dx.signum() {
                    flips += 1;
                }
                direction = dx.signum();
            }
        }
        flips >= 4
    }

    fn pursuit_gait(&self, speed: f64, distance: f64) -> Clip {
        if speed > 780.0 || distance > 140.0 || self.dragging {
            Clip::Run
        } else {
            Clip::Walk
        }
    }

    fn switch_gait(&mut self, clip: Clip) {
        if self.clip == clip {
            return;
        }
        let time = if self.clip.is_gait() && clip.is_gait() {
            (self.clip_time / self.clip.def().duration) % 1.0 * clip.def().duration
        } else {
            0.0
        };
        self.set_clip(clip, time);
    }

    fn perch(&self, radius: f64, bounds: [f64; 2]) -> [f64; 2] {
        bounded(
            [
                self.cursor[0] + radius * self.orbit_angle.cos(),
                self.cursor[1] + radius * self.orbit_angle.sin(),
            ],
            bounds,
        )
    }

    fn move_by(&mut self, [x, y]: [f64; 2], alpha: f64) {
        self.cat[0] += x * alpha;
        self.cat[1] += y * alpha;
    }

    fn turn(&mut self, yaw: f64, alpha: f64) {
        self.yaw = rig::lerp_angle(self.yaw, yaw, alpha);
    }

    pub fn pose(&self, cfg: &Config) -> Pose {
        let mut pose = self.clip.pose(self.clip_time);
        if let Some(aim) = self.aim.filter(|_| self.clip.is_swat()) {
            let [dx, dy] = delta(aim, self.cat);
            let local = rig::screen_to_local_paw(dx, dy, scale(cfg), self.yaw, 4.0);
            let full = rig::screen_to_local_unclamped(dx, dy, scale(cfg), self.yaw, 4.0);
            rig::apply_swat_target(
                &mut pose,
                self.clip,
                self.clip_time,
                Some(local),
                Some(full),
            );
        }
        if self.clip != Clip::Sleep {
            pose.eye_look_x = ((self.cursor[0] - self.cat[0]) / 180.0).clamp(-1.0, 1.0);
            pose.eye_look_y = ((self.cursor[1] - (self.cat[1] - 42.0)) / 180.0).clamp(-1.0, 1.0);
        }
        if let Some(blend) = self.blend {
            pose = rig::blend_pose(
                &blend.from,
                &pose,
                rig::smooth(blend.elapsed / blend.duration),
            );
        }
        pose
    }

    pub fn record_visible_pose(&mut self, pose: Pose) {
        self.visible_pose = Some(pose);
    }
}

pub fn size(cfg: &Config) -> f64 {
    cfg.size.clamp(1.0, 2048.0)
}
pub const REST_POSITIONS: [(&str, &str); 9] = [
    ("top-left", "Top left"),
    ("top-center", "Top center"),
    ("top-right", "Top right"),
    ("middle-left", "Middle left"),
    ("center", "Center"),
    ("middle-right", "Middle right"),
    ("bottom-left", "Bottom left"),
    ("bottom-center", "Bottom center"),
    ("bottom-right", "Bottom right"),
];

pub fn rest_spot_pos([w, h]: [f64; 2], pos: &str, cfg: &Config) -> [f64; 2] {
    let mx = (size(cfg) * 0.62).max(52.0);
    let my_top = (size(cfg) * 0.85).max(76.0);
    let my_bot = (size(cfg) * 0.42).max(38.0);
    let left = mx.min(w * 0.5);
    let right = (w - mx).max(w * 0.5);
    let top = my_top.min(h * 0.5);
    let bottom = (h - my_bot).max(h * 0.5);
    let x = if pos.ends_with("left") {
        left
    } else if pos.ends_with("right") {
        right
    } else {
        w * 0.5
    };
    let y = if pos.starts_with("top") {
        top
    } else if pos.starts_with("bottom") {
        bottom
    } else {
        h * 0.5
    };
    [x, y]
}

pub fn rest_inward_yaw(pos: &str) -> f64 {
    if pos.ends_with("left") {
        0.42
    } else if pos.ends_with("right") {
        -0.42
    } else {
        0.0
    }
}

pub fn rest_dot_offset(pos: &str, scale: f64) -> [f64; 2] {
    let sign = if pos.ends_with("left") { 1.0 } else { -1.0 };
    [sign * 24.0 * scale, 4.0 * scale]
}

pub fn rest_corner_pos(bounds: [f64; 2], cfg: &Config) -> [f64; 2] {
    rest_spot_pos(bounds, &cfg.rest_corner, cfg)
}
pub fn scale(cfg: &Config) -> f64 {
    size(cfg) / 82.0
}
fn rest_angle() -> f64 {
    (-4.0_f64).atan2(24.0)
}
fn response(rate: f64, dt: f64) -> f64 {
    1.0 - (-rate * dt).exp()
}
fn delta(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn bounded([x, y]: [f64; 2], [w, h]: [f64; 2]) -> [f64; 2] {
    [
        x.clamp(28.0, (w - 28.0).max(28.0)),
        y.clamp(54.0, (h - 12.0).max(54.0)),
    ]
}
fn upper_angle_diff(current: f64, target: f64) -> f64 {
    let mut diff = rig::lerp_angle(current, target, 1.0) - current;
    if diff.abs() > 2.2 && (current + diff * 0.5).sin() > 0.0 {
        diff -= TAU.copysign(diff);
    }
    diff
}
