use snowmei_core::{
    audio::{Sound, SAMPLE_RATE},
    config::Config,
    rig::{self, Clip, Pose},
    state::{Marker, PointerEvent, State},
};
use std::f64::consts::{PI, TAU};

const DOT: [f64; 2] = [400.0, 400.0];
const SCREEN: [f64; 2] = [1200.0, 900.0];

fn settled(cfg: &Config) -> State {
    let mut state = State::new(DOT, cfg, 42);
    state.cat = if cfg.anchor == "paw" {
        let scale = snowmei_core::state::scale(cfg);
        [DOT[0] + 24.0 * scale, DOT[1] - 4.0 * scale]
    } else {
        [DOT[0] + cfg.offset_x, DOT[1] + cfg.offset_y]
    };
    state
}
fn step(state: &mut State, spot: [f64; 2], cfg: &Config) {
    state.tick(0.01, spot, SCREEN, cfg, [], |_| {});
    state.record_visible_pose(state.pose(cfg));
}

#[test]
fn cursor_lock_sends_snowmei_to_rest_in_corner_and_unlock_wakes_her() {
    for corner in ["bottom-right", "bottom-left"] {
        let cfg = Config {
            rest_on_lock: true,
            rest_corner: corner.into(),
            ..Config::default()
        };
        let mut state = settled(&cfg);
        let center = [600.0, 450.0];
        state.cursor = center;
        state.cat = center;
        // Raw evdev motion while compositor cursor stays pinned triggers lock rest.
        for _ in 0..18 {
            state.update_lock(center, 6.0, Some(7), SCREEN, &cfg);
            step(&mut state, center, &cfg);
        }
        assert!(state.resting_corner, "expected lock rest for {corner}");
        // Game clicks and scrolls should be ignored while locked.
        state.tick(
            0.01,
            center,
            SCREEN,
            &cfg,
            [PointerEvent::LeftDown, PointerEvent::ScrollDown],
            |_| {},
        );
        assert!(state.resting_corner);
        assert!(state.markers.is_empty());

        let target = snowmei_core::state::rest_corner_pos(SCREEN, &cfg);
        for _ in 0..240 {
            state.update_lock(center, 0.0, Some(7), SCREEN, &cfg);
            step(&mut state, center, &cfg);
        }
        assert!(
            (state.cat[0] - target[0]).hypot(state.cat[1] - target[1]) < 4.0,
            "{corner}: expected near {target:?}, got {:?}",
            state.cat
        );
        assert!(matches!(state.clip, Clip::LieDown | Clip::Sleep));

        // Moving the unlocked cursor wakes her straight back into pursuit.
        let unlocked = [center[0] + 25.0, center[1]];
        state.update_lock(unlocked, 25.0, Some(7), SCREEN, &cfg);
        step(&mut state, unlocked, &cfg);
        assert!(!state.resting_corner);
        assert!(state.clip.is_gait());

        // Switching focused window also exits lock rest immediately.
        for _ in 0..18 {
            state.update_lock(unlocked, 6.0, Some(7), SCREEN, &cfg);
            step(&mut state, unlocked, &cfg);
        }
        assert!(state.resting_corner);
        state.update_lock(unlocked, 0.0, Some(9), SCREEN, &cfg);
        assert!(!state.resting_corner);
    }
}

#[test]
fn cursor_lock_ignores_bezel_edge_pushing() {
    let cfg = Config::default();
    let mut state = settled(&cfg);
    let edge = [SCREEN[0] - 2.0, 450.0];
    state.cursor = edge;
    for _ in 0..10 {
        state.update_lock(edge, 40.0, Some(7), SCREEN, &cfg);
        step(&mut state, edge, &cfg);
    }
    assert!(!state.resting_corner);
}

#[test]
fn fullscreen_video_rests_at_any_screen_position_and_exits_cleanly() {
    for (pos_id, _) in snowmei_core::state::REST_POSITIONS {
        let cfg = Config {
            rest_on_video: true,
            video_rest_position: pos_id.into(),
            video_idle_sec: 1.0,
            ..Config::default()
        };
        let mut state = settled(&cfg);
        let spot = [600.0, 450.0];
        state.cursor = spot;
        state.cat = spot;
        // Non-fullscreen idle does not trigger video rest.
        for _ in 0..120 {
            state.update_video_rest(spot, Some(5), false, &cfg);
            step(&mut state, spot, &cfg);
        }
        assert!(!state.resting_video, "{pos_id}: non-fullscreen triggered");

        // Fullscreen idle triggers video rest after video_idle_sec.
        for _ in 0..120 {
            state.update_video_rest(spot, Some(5), true, &cfg);
            step(&mut state, spot, &cfg);
        }
        assert!(state.resting_video, "{pos_id}: fullscreen did not rest");
        assert_eq!(state.active_rest_position(&cfg), Some(pos_id));

        let target = snowmei_core::state::rest_spot_pos(SCREEN, pos_id, &cfg);
        assert!(target[0] > 0.0 && target[0] < SCREEN[0]);
        assert!(target[1] > 0.0 && target[1] < SCREEN[1]);
        for _ in 0..240 {
            state.update_video_rest(spot, Some(5), true, &cfg);
            step(&mut state, spot, &cfg);
        }
        assert!(
            (state.cat[0] - target[0]).hypot(state.cat[1] - target[1]) < 4.0,
            "{pos_id}: expected near {target:?}, got {:?}",
            state.cat
        );
        assert!(matches!(state.clip, Clip::LieDown | Clip::Sleep));

        // Leaving fullscreen wakes immediately.
        state.update_video_rest(spot, Some(5), false, &cfg);
        assert!(!state.resting_video);
        assert!(state.clip.is_gait());
    }
}

#[test]
fn roll_up_and_down_turn_in_opposite_directions() {
    let forward = Clip::Roll.pose(0.32);
    let backward = Clip::RollUp.pose(0.32);
    assert!(forward.root_pitch > 3.0 && backward.root_pitch < -3.0);
    assert!(backward.root_y > forward.root_y);
}

#[test]
fn scrolling_rolls_keep_following_the_cursor() {
    for (event, clip) in [
        (PointerEvent::ScrollDown, Clip::Roll),
        (PointerEvent::ScrollUp, Clip::RollUp),
    ] {
        let cfg = Config::default();
        let mut state = settled(&cfg);
        let start = state.cat;
        let moved = [DOT[0] + 220.0, DOT[1] + 80.0];
        state.tick(0.01, moved, SCREEN, &cfg, [event], |_| {});
        assert_eq!(state.clip, clip);
        for _ in 0..20 {
            step(&mut state, moved, &cfg);
        }
        assert_eq!(state.clip, clip);
        assert!(
            state.cat[0] > start[0] + 100.0 && state.cat[1] > start[1] + 30.0,
            "{clip:?} failed to follow cursor: start={start:?}, cat={:?}",
            state.cat
        );
    }
}

#[test]
fn blend_angles_cross_the_wrap_on_the_short_arc() {
    let a = Pose {
        root_yaw: 170.0 * rig::DEG,
        head_roll: -170.0 * rig::DEG,
        ..Pose::default()
    };
    let b = Pose {
        root_yaw: -170.0 * rig::DEG,
        head_roll: 170.0 * rig::DEG,
        ..Pose::default()
    };
    let mid = rig::blend_pose(&a, &b, 0.5);
    assert!((mid.root_yaw - PI).abs() < 1e-12);
    assert!((mid.head_roll + PI).abs() < 1e-12);
    assert_eq!(rig::blend_pose(&a, &b, 0.0), a);
    assert_eq!(rig::blend_pose(&a, &b, 1.0), b);
}

#[test]
fn waking_from_any_nap_stage_blends_straight_into_pursuit() {
    for clip in [Clip::Sleep, Clip::LieDown, Clip::WakeUp] {
        let cfg = Config::default();
        let mut state = settled(&cfg);
        state.trigger(clip);
        state.record_visible_pose(state.pose(&cfg));
        let mut sounds = Vec::new();
        state.tick(0.01, [610.0, DOT[1]], SCREEN, &cfg, [], |sound| {
            sounds.push(sound)
        });
        assert!(state.clip.is_gait(), "blocked in {:?}", state.clip);
        assert_eq!(sounds.contains(&Sound::Yawn), clip != Clip::WakeUp);
        assert!(state.cat[0] > DOT[0] + 24.0);
    }
}

#[test]
fn all_four_random_flourishes_preserve_idle_time_until_sleep() {
    let cfg = Config {
        anchor: "beside".into(),
        idle_sleep_sec: 16.0,
        ..Config::default()
    };
    let mut seen = std::collections::HashSet::new();
    for seed in 0..32 {
        let mut state = State::new(DOT, &cfg, seed);
        let mut prev = 0.0;
        let mut slept = false;
        for _ in 0..2700 {
            step(&mut state, DOT, &cfg);
            if matches!(
                state.clip,
                Clip::Stretch | Clip::Sit | Clip::Meow | Clip::Purr360
            ) {
                seen.insert(state.clip);
                assert!(state.idle_time >= prev);
            }
            prev = state.idle_time;
            slept |= state.clip == Clip::Sleep;
        }
        assert!(slept, "seed {seed} ended at {:?}", state.clip);
        assert_eq!(state.clip, Clip::Sleep);
    }
    assert_eq!(
        seen,
        [Clip::Stretch, Clip::Sit, Clip::Meow, Clip::Purr360].into()
    );
}

#[test]
fn rightward_motion_trails_upper_left_then_orbits_over_the_cursor() {
    let cfg = Config::default();
    let mut state = settled(&cfg);
    let mut dot = DOT;
    for _ in 0..100 {
        dot[0] += 3.0;
        step(&mut state, dot, &cfg);
    }
    assert!(state.cat[0] < dot[0] && state.cat[1] < dot[1]);
    let mut orbited = false;
    for _ in 0..400 {
        step(&mut state, dot, &cfg);
        if state.orbit_settling {
            assert!(state.idle_time >= 0.90);
            assert!(state.cat[1] < dot[1]);
            assert_eq!(state.clip, Clip::Walk);
            orbited = true;
        }
    }
    assert!(orbited);
    assert!(state.cat[0] > dot[0] && state.cat[1] < dot[1]);
    let yaw = (dot[0] - state.cat[0]).atan2(dot[1] - state.cat[1]);
    assert!((rig::lerp_angle(state.yaw, yaw, 1.0) - state.yaw).abs() < 0.04);
}

#[test]
fn swat_body_lunges_toward_all_eight_compass_clicks() {
    for i in 0..8 {
        let angle = f64::from(i) * TAU / 8.0;
        let [dx, dy] = [angle.cos() * 32.0, angle.sin() * 32.0];
        for (event, clip) in [
            (PointerEvent::LeftDown, Clip::PawLeft),
            (PointerEvent::RightDown, Clip::PawRight),
            (PointerEvent::MiddleDown, Clip::PawBoth),
        ] {
            let cfg = Config::default();
            let mut state = settled(&cfg);
            state.cat = [DOT[0] - dx, DOT[1] - dy];
            state.tick(0.01, DOT, SCREEN, &cfg, [event], |_| {});
            for _ in 0..16 {
                step(&mut state, DOT, &cfg);
            }
            assert_eq!(state.clip, clip);
            let [x, y] = [DOT[0] - state.cat[0], DOT[1] - state.cat[1]];
            let aim = x.atan2(y);
            assert!(
                (rig::lerp_angle(state.yaw, aim, 1.0) - state.yaw).abs() < 0.25,
                "direction {i} {clip:?}"
            );
            let pose = state.pose(&cfg);
            assert!(pose.root_x.hypot(pose.root_z) > 0.1);
            let full = rig::screen_to_local_unclamped(
                x,
                y,
                snowmei_core::state::scale(&cfg),
                state.yaw,
                4.0,
            );
            assert!(pose.root_x * full[0] + pose.root_z * full[2] > 0.0);
        }
    }
}

#[test]
fn shake_locks_translation_and_heading_and_click_markers_expire() {
    let mut cfg = Config::default();
    let mut state = settled(&cfg);
    for i in 0..7 {
        step(
            &mut state,
            [DOT[0] + if i % 2 == 0 { 50.0 } else { -50.0 }, DOT[1]],
            &cfg,
        );
    }
    assert_eq!(state.clip, Clip::SpinFall);
    let lock = (state.cat, state.yaw);
    state.tick(0.01, DOT, SCREEN, &cfg, [PointerEvent::RightDown], |_| {});
    assert_eq!(state.clip, Clip::SpinFall);
    assert_eq!(state.markers[0].position, DOT);
    assert!(state.markers[0].age < Marker::LIFETIME);
    cfg.click_marker = "none".into();
    for _ in 0..75 {
        step(&mut state, [DOT[0], DOT[1] + 40.0], &cfg);
    }
    assert_eq!(lock, (state.cat, state.yaw));
    assert!(state.markers.is_empty());
}

#[test]
fn config_deep_merges_and_roundtrips_unknown_fields() {
    let dir = std::env::temp_dir().join(format!("snowmei-config-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.json");
    std::fs::write(&path, r#"{"coat":"ragdoll","size":122,"fps":"wrong","future":42,"moves":{"click_swat":false,"future_move":true}}"#).unwrap();
    let cfg = Config::load(&path);
    assert_eq!(cfg.coat, "ragdoll");
    assert_eq!(cfg.size, 122.0);
    assert_eq!(cfg.fps, 90);
    assert!(cfg.moves.walk_run && !cfg.moves.click_swat);
    assert_eq!(cfg.extra["future"], 42);
    assert_eq!(cfg.moves.extra["future_move"], true);
    cfg.save(&path).unwrap();
    assert_eq!(Config::load(&path), cfg);
    for sound in Sound::ALL {
        assert!(sound
            .cache(&dir)
            .unwrap()
            .ends_with(format!("v2-{}.wav", sound.name())));
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn six_wavs_have_pcm_headers_and_soft_peaks() {
    for (sound, expected_len) in Sound::ALL
        .into_iter()
        .zip([17640, 3748, 63945, 20286, 7056, 25578])
    {
        let wav = sound.wav();
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(&wav[20..24], &[1, 0, 1, 0]);
        assert_eq!(&wav[24..28], &SAMPLE_RATE.to_le_bytes());
        assert_eq!(&wav[34..40], b"\x10\0data");
        assert_eq!(wav.len(), 44 + expected_len * 2, "{}", sound.name());
        let samples: Vec<_> = wav[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(i16::from_le_bytes)
            .collect();
        let peak = f64::from(samples.iter().map(|s| s.unsigned_abs()).max().unwrap()) / 32767.0;
        assert!(
            (0.05..0.92).contains(&peak),
            "{} peaked at {peak}",
            sound.name()
        );
        assert_eq!(samples.first(), Some(&0));
        assert_eq!(samples.last(), Some(&0));
    }
}
