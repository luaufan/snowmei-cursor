//! Native Snowmei Cursor overlay and settings panel.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[cfg(target_os = "linux")]
mod fallback;
#[cfg(target_os = "linux")]
mod gtk;
#[cfg(target_os = "linux")]
mod input;
#[cfg(target_os = "linux")]
mod ipc;
#[cfg(target_os = "linux")]
mod overlay;
#[cfg(target_os = "linux")]
mod paint;
#[cfg(target_os = "linux")]
mod panel;
#[cfg(target_os = "linux")]
mod qa;
#[cfg(target_os = "linux")]
use snowmei_app::{ffi, gl, runtime_dir};

#[cfg(target_os = "linux")]
use snowmei_core::config::{config_path, Config};
#[cfg(target_os = "linux")]
use std::{ffi::OsString, io, path::PathBuf, process::ExitCode};

#[cfg(target_os = "linux")]
#[derive(Default)]
struct Args {
    app: bool,
    help: bool,
    self_test: bool,
    qa: Option<PathBuf>,
    size: Option<f64>,
    coat: Option<String>,
    mode: Option<String>,
    no_input: bool,
    no_sound: bool,
    bones: bool,
    duration: Option<f64>,
}
#[cfg(target_os = "linux")]
impl Args {
    fn parse(args: impl IntoIterator<Item = OsString>) -> io::Result<Self> {
        let mut args = args.into_iter();
        let mut out = Self::default();
        while let Some(raw) = args.next() {
            let text = raw.to_string_lossy();
            let (option, inline) = text
                .split_once('=')
                .map_or((text.as_ref(), None), |(k, v)| (k, Some(v)));
            let mut value = || {
                inline
                    .map(OsString::from)
                    .or_else(|| args.next())
                    .ok_or_else(|| io::Error::other(format!("{option} needs a value")))
            };
            let number = |value: OsString| {
                value
                    .to_str()
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .ok_or_else(|| io::Error::other(format!("invalid {option} value")))
            };
            match option {
                "--help" | "-h" => out.help = true,
                "--app" => out.app = true,
                "--self-test" => out.self_test = true,
                "--render-qa" => out.qa = Some(value()?.into()),
                "--size" => out.size = Some(number(value()?)?.max(1.0)),
                "--duration" => {
                    out.duration = Some(number(value()?)?.min(365.0 * 86400.0)).filter(|v| *v > 0.0)
                }
                "--coat" => {
                    let id = value()?.to_string_lossy().into_owned();
                    if snowmei_core::rig::coat(&id).is_none() {
                        return Err(io::Error::other(format!("unknown coat: {id}")));
                    }
                    out.coat = Some(id);
                }
                "--mode" => {
                    let mode = value()?.to_string_lossy().into_owned();
                    if !matches!(mode.as_str(), "lit" | "flat") {
                        return Err(io::Error::other("--mode must be lit or flat"));
                    }
                    out.mode = Some(mode);
                }
                "--no-input" => out.no_input = true,
                "--no-sound" => out.no_sound = true,
                "--bones" => out.bones = true,
                _ => return Err(io::Error::other(format!("unknown option: {option}"))),
            }
        }
        Ok(out)
    }

    fn effective(&self, mut cfg: Config) -> Config {
        if let Some(size) = self.size {
            cfg.size = size;
        }
        if let Some(coat) = &self.coat {
            cfg.coat.clone_from(coat);
        }
        if let Some(mode) = &self.mode {
            cfg.mode.clone_from(mode);
        }
        if self.no_input {
            cfg.global_input = false;
        }
        if self.no_sound {
            cfg.sound_enabled = false;
        }
        if self.bones {
            cfg.show_bones = true;
        }
        cfg
    }
}

#[cfg(target_os = "linux")]
fn run() -> io::Result<bool> {
    let args = Args::parse(std::env::args_os().skip(1))?;
    if args.help {
        println!("Snowmei Cursor — animated Wayland desktop companion\n\nUsage: snowmei-cursor [--app | --self-test | --render-qa PATH] [--coat ID] [--size PX]\n                      [--mode lit|flat] [--no-input] [--no-sound] [--bones] [--duration SECONDS]");
        return Ok(true);
    }
    if args.self_test {
        let mut backend = ipc::Compositor::discover();
        let position = backend.cursor().ok();
        let out = backend.primary_output();
        let devices = if args.no_input {
            input::PointerDevices::default()
        } else {
            input::PointerDevices::open()
        };
        let ok = position.is_some() || (!backend.supports_cursor() && devices.active());
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "status": if ok { "ok" } else { "error" },
                "backend": backend.name(),
                "cursor_source": if backend.supports_cursor() { "ipc" } else { "evdev" },
                "socket": backend.endpoint(),
                "output": {"name": out.name, "size": out.size},
                "cursor_position": position,
                "clips_available": snowmei_core::rig::CLIPS.len(),
                "coats_available": snowmei_core::rig::COATS.len(),
                "pointer_devices": devices.paths().collect::<Vec<_>>(),
                "config_path": config_path(),
            }))?
        );
        return Ok(ok);
    }
    if let Some(path) = &args.qa {
        let cfg = args.effective(Config::load(&config_path()));
        qa::render(path, &cfg)?;
        println!("Rendered {}", path.display());
    } else if args.app {
        panel::run(args.duration)?;
    } else {
        overlay::run(args)?;
    }
    Ok(true)
}

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("snowmei-cursor: {err}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("snowmei-cursor requires Linux; snowmei-core is portable");
}
