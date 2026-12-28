use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub coat: String,
    pub size: f64,
    pub anchor: String,
    pub follow_mode: String,
    pub offset_x: f64,
    pub offset_y: f64,
    pub fps: u32,
    pub mode: String,
    pub sticker: bool,
    pub show_bones: bool,
    pub click_marker: String,
    pub marker_color: String,
    pub marker_size: f64,
    pub sound_enabled: bool,
    pub sound_volume: f64,
    pub paused: bool,
    pub idle_sleep_sec: f64,
    pub global_input: bool,
    pub rest_on_lock: bool,
    pub rest_corner: String,
    pub rest_on_video: bool,
    pub video_rest_position: String,
    pub video_idle_sec: f64,
    pub moves: Moves,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            coat: "snowmei".into(),
            size: 104.0,
            anchor: "paw".into(),
            follow_mode: "instant".into(),
            offset_x: 42.0,
            offset_y: 32.0,
            fps: 90,
            mode: "lit".into(),
            sticker: true,
            show_bones: false,
            click_marker: "paw".into(),
            marker_color: "#e9b53a".into(),
            marker_size: 1.0,
            sound_enabled: true,
            sound_volume: 0.65,
            paused: false,
            idle_sleep_sec: 18.0,
            global_input: true,
            rest_on_lock: true,
            rest_corner: "bottom-right".into(),
            rest_on_video: true,
            video_rest_position: "bottom-right".into(),
            video_idle_sec: 2.5,
            moves: Moves::default(),
            extra: Map::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Moves {
    pub walk_run: bool,
    pub click_swat: bool,
    pub drag_hold: bool,
    pub scroll_roll: bool,
    pub shake_tumble: bool,
    pub idle_sleep: bool,
    pub idle_flourish: bool,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Moves {
    fn default() -> Self {
        Self {
            walk_run: true,
            click_swat: true,
            drag_hold: true,
            scroll_roll: true,
            shake_tumble: true,
            idle_sleep: true,
            idle_flourish: true,
            extra: Map::new(),
        }
    }
}

fn xdg_path(var: &str, home_suffix: &str) -> PathBuf {
    std::env::var_os(var)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(home_suffix)
        })
        .join("snowmei-cursor")
}

pub fn config_path() -> PathBuf {
    xdg_path("XDG_CONFIG_HOME", ".config").join("config.json")
}
pub fn cache_dir() -> PathBuf {
    xdg_path("XDG_CACHE_HOME", ".cache")
}

impl Config {
    pub fn load(path: &Path) -> Self {
        let Some(Value::Object(raw)) = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        else {
            return Self::default();
        };
        // Fill omitted keys recursively and ignore ill-typed known values without
        // discarding the rest of the file. Preserve additional keys on save.
        fn merge(base: &mut Map<String, Value>, patch: Map<String, Value>) {
            for (key, value) in patch {
                match (base.get_mut(&key), value) {
                    (Some(Value::Object(base)), Value::Object(patch)) => merge(base, patch),
                    (Some(old @ Value::Number(_)), value @ Value::Number(_))
                        if key != "fps" || value.as_u64().is_some_and(|n| n <= u32::MAX.into()) =>
                    {
                        *old = value
                    }
                    (Some(old @ Value::String(_)), value @ Value::String(_))
                    | (Some(old @ Value::Bool(_)), value @ Value::Bool(_)) => *old = value,
                    (None, value) => {
                        base.insert(key, value);
                    }
                    _ => {}
                }
            }
        }
        let Value::Object(mut defaults) =
            serde_json::to_value(Self::default()).expect("serializable defaults")
        else {
            unreachable!()
        };
        merge(&mut defaults, raw);
        serde_json::from_value(Value::Object(defaults)).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        atomic_write(path, &bytes)
    }
}

pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let dir = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    loop {
        let temp = dir.join(format!(
            ".snowmei-{}-{}.tmp",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            result => result?,
        };
        let result = file.write_all(bytes).and_then(|()| fs::rename(&temp, path));
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        return result;
    }
}
