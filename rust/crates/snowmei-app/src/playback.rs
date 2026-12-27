use snowmei_core::{
    audio::Sound,
    config::{cache_dir, Config},
};
use std::collections::HashMap;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Player {
    last: HashMap<Sound, Instant>,
    children: Vec<Child>,
}
impl Player {
    pub fn play(&mut self, sound: Sound, cfg: &Config) {
        if !cfg.sound_enabled || cfg.sound_volume <= 0.01 {
            return;
        }
        let now = Instant::now();
        let gap = Duration::from_secs_f64(sound.min_gap());
        if self
            .last
            .get(&sound)
            .is_some_and(|last| now.duration_since(*last) < gap)
        {
            return;
        }
        self.last.insert(sound, now);
        let Ok(path) = sound.cache(&cache_dir()) else {
            return;
        };
        let volume = cfg.sound_volume.clamp(0.0, 1.0);
        for (program, arg) in [
            ("pw-play", Some(format!("--volume={volume:.2}"))),
            (
                "paplay",
                Some(format!("--volume={}", (volume * 65536.0) as u32)),
            ),
            ("aplay", None),
        ] {
            let mut cmd = Command::new(program);
            cmd.args(arg)
                .arg(&path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Ok(child) = cmd.spawn() {
                self.children.push(child);
                break;
            }
        }
    }
    pub fn reap(&mut self) {
        self.children
            .retain_mut(|child| matches!(child.try_wait(), Ok(None)));
    }
}
