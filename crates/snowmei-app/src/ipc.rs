//! fht cursor queries run off the GTK thread so a compositor restart cannot stall drawing.
use serde_json::Value;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::{fs::FileTypeExt, net::UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Output {
    pub name: String,
    pub origin: [f64; 2],
    pub size: [f64; 2],
}
impl Default for Output {
    fn default() -> Self {
        Self {
            name: "default".into(),
            origin: [0.0; 2],
            size: [1920.0, 1080.0],
        }
    }
}
impl Output {
    pub fn local(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [x - self.origin[0], y - self.origin[1]]
    }
}

pub struct Fht {
    pub path: PathBuf,
    stream: BufReader<UnixStream>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusedWindow {
    pub id: u64,
    pub fullscreen: bool,
}

impl Fht {
    pub fn discover() -> io::Result<Self> {
        let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-1".into());
        let suffix = format!("-{display}.socket");
        let mut candidates = fs::read_dir(crate::runtime_dir())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name();
                let name = name.to_str()?;
                if !name.starts_with("fhtc-")
                    || !name.ends_with(".socket")
                    || !entry.file_type().ok()?.is_socket()
                {
                    return None;
                }
                Some((
                    name.ends_with(&suffix),
                    entry.metadata().ok().and_then(|m| m.modified().ok()),
                    entry.path(),
                ))
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|entry| std::cmp::Reverse((entry.0, entry.1)));
        let paths = std::env::var_os("FHTC_SOCKET_PATH")
            .map(PathBuf::from)
            .into_iter()
            .chain(candidates.into_iter().map(|(_, _, path)| path));
        for path in paths {
            if let Ok(mut fht) = Self::connect(&path) {
                if fht.query_once("version").is_ok() {
                    return Ok(fht);
                }
            }
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no live fht-compositor IPC socket found",
        ))
    }

    fn connect(path: &Path) -> io::Result<Self> {
        let stream = UnixStream::connect(path)?;
        let timeout = Some(Duration::from_millis(150));
        stream.set_read_timeout(timeout)?;
        stream.set_write_timeout(timeout)?;
        Ok(Self {
            path: path.into(),
            stream: BufReader::new(stream),
        })
    }

    fn query_once(&mut self, req: &str) -> io::Result<Value> {
        writeln!(self.stream.get_mut(), "\"{req}\"")?;
        let mut line = Vec::new();
        self.stream
            .by_ref()
            .take(1024 * 1024)
            .read_until(b'\n', &mut line)?;
        Ok(serde_json::from_slice(&line)?)
    }

    fn query(&mut self, req: &str) -> io::Result<Value> {
        self.query_once(req).or_else(|_| {
            *self = Self::connect(&self.path).or_else(|_| Self::discover())?;
            self.query_once(req)
        })
    }

    pub fn cursor(&mut self) -> io::Result<[f64; 2]> {
        let reply = self.query("cursor-position")?;
        let cp = &reply["cursor-position"];
        let number = |axis| {
            cp.get(axis)
                .and_then(Value::as_f64)
                .filter(|n| n.is_finite())
                .ok_or_else(|| io::Error::other("invalid cursor-position reply"))
        };
        Ok([number("x")?, number("y")?])
    }

    pub fn focused_window(&mut self) -> io::Result<Option<FocusedWindow>> {
        let reply = self.query("focused-window")?;
        let Some(win) = reply.get("window") else {
            return Ok(None);
        };
        let Some(id) = win.get("id").and_then(Value::as_u64) else {
            return Ok(None);
        };
        let fullscreen = win
            .get("fullscreened")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Ok(Some(FocusedWindow { id, fullscreen }))
    }

    pub fn primary_output(&mut self) -> Output {
        let mut output = self.outputs();
        if output.is_empty() {
            Output::default()
        } else {
            output.swap_remove(0)
        }
    }

    fn outputs(&mut self) -> Vec<Output> {
        let Ok(reply) = self.query("outputs") else {
            return Vec::new();
        };
        let Some(outputs) = reply.get("outputs").unwrap_or(&reply).as_object() else {
            return Vec::new();
        };
        // The Python implementation selects the first output in wire order. JSON
        // objects have no semantic order; match the cursor's actual output where possible.
        outputs
            .iter()
            .filter_map(|(name, info)| {
                let pair = |key: &str| -> Option<[f64; 2]> {
                    let value = info.get(key)?;
                    Some([value.get(0)?.as_f64()?, value.get(1)?.as_f64()?])
                };
                let size = pair("size")?;
                if size[0] <= 0.0 || size[1] <= 0.0 {
                    return None;
                }
                Some(Output {
                    name: name.clone(),
                    origin: pair("position").unwrap_or_default(),
                    size,
                })
            })
            .collect()
    }

    pub fn output_at(&mut self, cursor: Option<[f64; 2]>) -> Output {
        let outputs = self.outputs();
        cursor
            .and_then(|cursor| {
                outputs.iter().find(|output| {
                    let [x, y] = output.local(cursor);
                    x >= 0.0 && y >= 0.0 && x < output.size[0] && y < output.size[1]
                })
            })
            .or_else(|| outputs.first())
            .cloned()
            .unwrap_or_default()
    }
}

pub struct CursorPoll {
    latest: Arc<Mutex<[f64; 2]>>,
    focused: Arc<Mutex<Option<FocusedWindow>>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}
impl CursorPoll {
    pub fn start(mut fht: Fht, first: [f64; 2]) -> io::Result<Self> {
        let latest = Arc::new(Mutex::new(first));
        let focused = Arc::new(Mutex::new(fht.focused_window().ok().flatten()));
        let stop = Arc::new(AtomicBool::new(false));
        let (worker_latest, worker_focused, worker_stop) =
            (latest.clone(), focused.clone(), stop.clone());
        let worker = thread::Builder::new()
            .name("snowmei-fht".into())
            .spawn(move || {
                let mut connected = true;
                let mut polls = 0u32;
                while !worker_stop.load(Ordering::Relaxed) {
                    if !connected {
                        if let Ok(live) = Fht::discover() {
                            fht = live;
                        } else {
                            thread::park_timeout(Duration::from_millis(350));
                            continue;
                        }
                    }
                    connected = match fht.cursor() {
                        Ok(pos) => {
                            *worker_latest.lock().unwrap() = pos;
                            polls = polls.wrapping_add(1);
                            if polls % 30 == 0 {
                                if let Ok(win) = fht.focused_window() {
                                    *worker_focused.lock().unwrap() = win;
                                }
                            }
                            true
                        }
                        Err(_) => false,
                    };
                    thread::park_timeout(Duration::from_millis(if connected { 8 } else { 200 }));
                }
            })?;
        Ok(Self {
            latest,
            focused,
            stop,
            worker: Some(worker),
        })
    }
    pub fn position(&self) -> [f64; 2] {
        *self.latest.lock().unwrap()
    }
    pub fn focused_window(&self) -> Option<FocusedWindow> {
        *self.focused.lock().unwrap()
    }
}
impl Drop for CursorPoll {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            drop(worker);
        }
    }
}
