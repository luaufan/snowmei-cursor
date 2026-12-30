//! Multi-compositor IPC backends run off the GTK thread so compositor restarts cannot stall drawing.
//! Supported: fht-compositor, Hyprland, Sway (i3-IPC), Niri, and a generic Wayland/evdev fallback.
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

#[derive(Debug, Clone, PartialEq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusedWindow {
    pub id: u64,
    pub fullscreen: bool,
}

pub enum Compositor {
    Fht(Fht),
    Hyprland(Hyprland),
    Sway(Sway),
    Niri(Niri),
    Generic,
}

impl Compositor {
    pub fn discover() -> Self {
        if let Ok(fht) = Fht::discover() {
            return Self::Fht(fht);
        }
        if let Ok(hypr) = Hyprland::discover() {
            return Self::Hyprland(hypr);
        }
        if let Ok(sway) = Sway::discover() {
            return Self::Sway(sway);
        }
        if let Ok(niri) = Niri::discover() {
            return Self::Niri(niri);
        }
        Self::Generic
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Fht(_) => "fht",
            Self::Hyprland(_) => "hyprland",
            Self::Sway(_) => "sway",
            Self::Niri(_) => "niri",
            Self::Generic => "generic",
        }
    }

    pub fn endpoint(&self) -> Option<&Path> {
        match self {
            Self::Fht(b) => Some(&b.path),
            Self::Hyprland(b) => Some(&b.path),
            Self::Sway(b) => Some(&b.path),
            Self::Niri(b) => Some(&b.path),
            Self::Generic => None,
        }
    }

    /// True when the compositor provides authoritative cursor coordinates over IPC.
    pub fn supports_cursor(&self) -> bool {
        matches!(self, Self::Fht(_) | Self::Hyprland(_))
    }

    pub fn cursor(&mut self) -> io::Result<[f64; 2]> {
        match self {
            Self::Fht(b) => b.cursor(),
            Self::Hyprland(b) => b.cursor(),
            Self::Sway(_) | Self::Niri(_) | Self::Generic => Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "backend uses evdev cursor tracking",
            )),
        }
    }

    pub fn focused_window(&mut self) -> io::Result<Option<FocusedWindow>> {
        match self {
            Self::Fht(b) => b.focused_window(),
            Self::Hyprland(b) => b.focused_window(),
            Self::Sway(b) => b.focused_window(),
            Self::Niri(b) => b.focused_window(),
            Self::Generic => Ok(None),
        }
    }

    pub fn outputs(&mut self) -> Vec<Output> {
        match self {
            Self::Fht(b) => b.outputs(),
            Self::Hyprland(b) => b.outputs(),
            Self::Sway(b) => b.outputs(),
            Self::Niri(b) => b.outputs(),
            Self::Generic => Vec::new(),
        }
    }

    pub fn primary_output(&mut self) -> Output {
        let mut outputs = self.outputs();
        if outputs.is_empty() {
            Output::default()
        } else {
            outputs.swap_remove(0)
        }
    }

    pub fn output_at(&mut self, cursor: Option<[f64; 2]>) -> Output {
        let outputs = self.outputs();
        pick_output(outputs, cursor)
    }
}

fn pick_output(outputs: Vec<Output>, cursor: Option<[f64; 2]>) -> Output {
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

fn fnv1a_64(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn connect_unix(path: &Path) -> io::Result<UnixStream> {
    let stream = UnixStream::connect(path)?;
    let timeout = Some(Duration::from_millis(150));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    Ok(stream)
}

fn is_socket(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_socket())
}

// --- fht-compositor ---------------------------------------------------------

pub struct Fht {
    pub path: PathBuf,
    stream: BufReader<UnixStream>,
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
        Ok(Self {
            path: path.into(),
            stream: BufReader::new(connect_unix(path)?),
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
        parse_fht_cursor(&self.query("cursor-position")?)
    }

    pub fn focused_window(&mut self) -> io::Result<Option<FocusedWindow>> {
        Ok(parse_fht_focused(&self.query("focused-window")?))
    }

    fn outputs(&mut self) -> Vec<Output> {
        self.query("outputs")
            .map(|reply| parse_fht_outputs(&reply))
            .unwrap_or_default()
    }
}

fn parse_fht_cursor(reply: &Value) -> io::Result<[f64; 2]> {
    let cp = &reply["cursor-position"];
    let number = |axis| {
        cp.get(axis)
            .and_then(Value::as_f64)
            .filter(|n| n.is_finite())
            .ok_or_else(|| io::Error::other("invalid cursor-position reply"))
    };
    Ok([number("x")?, number("y")?])
}

fn parse_fht_focused(reply: &Value) -> Option<FocusedWindow> {
    let win = reply.get("window")?;
    let id = win.get("id").and_then(Value::as_u64)?;
    let fullscreen = win
        .get("fullscreened")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Some(FocusedWindow { id, fullscreen })
}

fn parse_fht_outputs(reply: &Value) -> Vec<Output> {
    let Some(outputs) = reply.get("outputs").unwrap_or(reply).as_object() else {
        return Vec::new();
    };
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

// --- Hyprland ---------------------------------------------------------------

pub struct Hyprland {
    pub path: PathBuf,
}

impl Hyprland {
    pub fn discover() -> io::Result<Self> {
        let rt = crate::runtime_dir();
        let mut paths = Vec::new();
        if let Some(sig) = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE") {
            if !sig.is_empty() {
                paths.push(rt.join("hypr").join(sig).join(".socket.sock"));
            }
        }
        if paths.is_empty() {
            if let Ok(entries) = fs::read_dir(rt.join("hypr")) {
                for entry in entries.flatten() {
                    let candidate = entry.path().join(".socket.sock");
                    if is_socket(&candidate) {
                        paths.push(candidate);
                    }
                }
            }
        }
        for path in paths {
            let hypr = Self { path };
            if hypr.query("j/cursorpos").is_ok() {
                return Ok(hypr);
            }
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no live Hyprland IPC socket found",
        ))
    }

    fn query(&self, command: &str) -> io::Result<Value> {
        let mut stream = connect_unix(&self.path)?;
        stream.write_all(command.as_bytes())?;
        stream.flush()?;
        let mut buf = Vec::new();
        stream.take(1024 * 1024).read_to_end(&mut buf)?;
        Ok(serde_json::from_slice(&buf)?)
    }

    fn cursor(&self) -> io::Result<[f64; 2]> {
        parse_hypr_cursor(&self.query("j/cursorpos")?)
    }

    fn focused_window(&self) -> io::Result<Option<FocusedWindow>> {
        Ok(parse_hypr_focused(&self.query("j/activewindow")?))
    }

    fn outputs(&self) -> Vec<Output> {
        self.query("j/monitors")
            .map(|reply| parse_hypr_outputs(&reply))
            .unwrap_or_default()
    }
}

fn parse_hypr_cursor(reply: &Value) -> io::Result<[f64; 2]> {
    let number = |axis| {
        reply
            .get(axis)
            .and_then(Value::as_f64)
            .filter(|n| n.is_finite())
            .ok_or_else(|| io::Error::other("invalid Hyprland cursorpos reply"))
    };
    Ok([number("x")?, number("y")?])
}

fn parse_hypr_focused(reply: &Value) -> Option<FocusedWindow> {
    let addr = reply.get("address").and_then(Value::as_str)?;
    if addr.is_empty() || addr == "0x0" {
        return None;
    }
    let fullscreen = match reply.get("fullscreen") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) > 0,
        _ => false,
    };
    Some(FocusedWindow {
        id: fnv1a_64(addr),
        fullscreen,
    })
}

fn parse_hypr_outputs(reply: &Value) -> Vec<Output> {
    let Some(list) = reply.as_array() else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|m| {
            let name = m.get("name")?.as_str()?.to_string();
            let raw_w = m.get("width")?.as_f64()?;
            let raw_h = m.get("height")?.as_f64()?;
            let scale = m.get("scale").and_then(Value::as_f64).unwrap_or(1.0).max(0.1);
            let transform = m.get("transform").and_then(Value::as_i64).unwrap_or(0);
            let (lw, lh) = if transform % 2 == 1 {
                (raw_h / scale, raw_w / scale)
            } else {
                (raw_w / scale, raw_h / scale)
            };
            if lw <= 0.0 || lh <= 0.0 {
                return None;
            }
            let x = m.get("x").and_then(Value::as_f64).unwrap_or(0.0);
            let y = m.get("y").and_then(Value::as_f64).unwrap_or(0.0);
            Some(Output {
                name,
                origin: [x, y],
                size: [lw, lh],
            })
        })
        .collect()
}

// --- Sway (i3-IPC) ----------------------------------------------------------

const I3_IPC_MAGIC: &[u8; 6] = b"i3-ipc";
const I3_GET_OUTPUTS: u32 = 3;
const I3_GET_TREE: u32 = 4;

pub struct Sway {
    pub path: PathBuf,
}

impl Sway {
    pub fn discover() -> io::Result<Self> {
        let mut paths = Vec::new();
        if let Some(sock) = std::env::var_os("SWAYSOCK") {
            if !sock.is_empty() {
                paths.push(PathBuf::from(sock));
            }
        }
        if paths.is_empty() {
            if let Ok(entries) = fs::read_dir(crate::runtime_dir()) {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let Some(s) = name.to_str() else { continue };
                    if s.starts_with("sway-ipc.")
                        && s.ends_with(".sock")
                        && entry.file_type().is_ok_and(|t| t.is_socket())
                    {
                        paths.push(entry.path());
                    }
                }
            }
        }
        for path in paths {
            let sway = Self { path };
            if sway.query(I3_GET_OUTPUTS).is_ok() {
                return Ok(sway);
            }
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no live Sway IPC socket found",
        ))
    }

    fn query(&self, msg_type: u32) -> io::Result<Value> {
        let mut stream = connect_unix(&self.path)?;
        let mut header = [0_u8; 14];
        header[..6].copy_from_slice(I3_IPC_MAGIC);
        header[6..10].copy_from_slice(&0_u32.to_le_bytes());
        header[10..14].copy_from_slice(&msg_type.to_le_bytes());
        stream.write_all(&header)?;
        stream.flush()?;
        let mut reply_hdr = [0_u8; 14];
        stream.read_exact(&mut reply_hdr)?;
        if &reply_hdr[..6] != I3_IPC_MAGIC {
            return Err(io::Error::other("invalid i3-ipc header"));
        }
        let len = u32::from_le_bytes(reply_hdr[6..10].try_into().unwrap()) as usize;
        if len > 4 * 1024 * 1024 {
            return Err(io::Error::other("i3-ipc reply too large"));
        }
        let mut payload = vec![0_u8; len];
        stream.read_exact(&mut payload)?;
        Ok(serde_json::from_slice(&payload)?)
    }

    fn focused_window(&self) -> io::Result<Option<FocusedWindow>> {
        Ok(parse_sway_focused(&self.query(I3_GET_TREE)?))
    }

    fn outputs(&self) -> Vec<Output> {
        self.query(I3_GET_OUTPUTS)
            .map(|reply| parse_sway_outputs(&reply))
            .unwrap_or_default()
    }
}

fn parse_sway_focused(node: &Value) -> Option<FocusedWindow> {
    if node.get("focused").and_then(Value::as_bool) == Some(true) {
        let id = node.get("id").and_then(Value::as_u64)?;
        let fullscreen = node
            .get("fullscreen_mode")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            > 0;
        return Some(FocusedWindow { id, fullscreen });
    }
    for key in ["nodes", "floating_nodes"] {
        if let Some(children) = node.get(key).and_then(Value::as_array) {
            for child in children {
                if let Some(hit) = parse_sway_focused(child) {
                    return Some(hit);
                }
            }
        }
    }
    None
}

fn parse_sway_outputs(reply: &Value) -> Vec<Output> {
    let Some(list) = reply.as_array() else {
        return Vec::new();
    };
    list.iter()
        .filter(|o| o.get("active").and_then(Value::as_bool).unwrap_or(true))
        .filter_map(|o| {
            let name = o.get("name")?.as_str()?.to_string();
            let rect = o.get("rect")?;
            let w = rect.get("width")?.as_f64()?;
            let h = rect.get("height")?.as_f64()?;
            if w <= 0.0 || h <= 0.0 {
                return None;
            }
            let x = rect.get("x").and_then(Value::as_f64).unwrap_or(0.0);
            let y = rect.get("y").and_then(Value::as_f64).unwrap_or(0.0);
            Some(Output {
                name,
                origin: [x, y],
                size: [w, h],
            })
        })
        .collect()
}

// --- Niri -------------------------------------------------------------------

pub struct Niri {
    pub path: PathBuf,
}

impl Niri {
    pub fn discover() -> io::Result<Self> {
        let mut paths = Vec::new();
        if let Some(sock) = std::env::var_os("NIRI_SOCKET") {
            if !sock.is_empty() {
                paths.push(PathBuf::from(sock));
            }
        }
        if paths.is_empty() {
            if let Ok(entries) = fs::read_dir(crate::runtime_dir()) {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let Some(s) = name.to_str() else { continue };
                    if s.starts_with("niri.")
                        && s.ends_with(".sock")
                        && entry.file_type().is_ok_and(|t| t.is_socket())
                    {
                        paths.push(entry.path());
                    }
                }
            }
        }
        for path in paths {
            let niri = Self { path };
            if niri.query("Outputs").is_ok() {
                return Ok(niri);
            }
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no live Niri IPC socket found",
        ))
    }

    fn query(&self, request: &str) -> io::Result<Value> {
        let mut stream = connect_unix(&self.path)?;
        writeln!(stream, "\"{request}\"")?;
        stream.flush()?;
        let mut line = Vec::new();
        BufReader::new(stream)
            .take(1024 * 1024)
            .read_until(b'\n', &mut line)?;
        Ok(serde_json::from_slice(&line)?)
    }

    fn focused_window(&self) -> io::Result<Option<FocusedWindow>> {
        Ok(parse_niri_focused(&self.query("FocusedWindow")?))
    }

    fn outputs(&self) -> Vec<Output> {
        self.query("Outputs")
            .map(|reply| parse_niri_outputs(&reply))
            .unwrap_or_default()
    }
}

fn parse_niri_focused(reply: &Value) -> Option<FocusedWindow> {
    let win = reply.get("Ok")?.get("FocusedWindow")?;
    let id = win.get("id").and_then(Value::as_u64)?;
    let fullscreen = win
        .get("is_fullscreen")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| win.get("sizing_mode").and_then(Value::as_u64) == Some(2));
    Some(FocusedWindow { id, fullscreen })
}

fn parse_niri_outputs(reply: &Value) -> Vec<Output> {
    let Some(outputs) = reply.get("Ok").and_then(|v| v.get("Outputs")).and_then(Value::as_object)
    else {
        return Vec::new();
    };
    outputs
        .iter()
        .filter_map(|(name, info)| {
            let logical = info.get("logical")?;
            let w = logical.get("width")?.as_f64()?;
            let h = logical.get("height")?.as_f64()?;
            if w <= 0.0 || h <= 0.0 {
                return None;
            }
            let x = logical.get("x").and_then(Value::as_f64).unwrap_or(0.0);
            let y = logical.get("y").and_then(Value::as_f64).unwrap_or(0.0);
            Some(Output {
                name: name.clone(),
                origin: [x, y],
                size: [w, h],
            })
        })
        .collect()
}

// --- Background poller ------------------------------------------------------

pub struct CursorPoll {
    latest: Arc<Mutex<[f64; 2]>>,
    focused: Arc<Mutex<Option<FocusedWindow>>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl CursorPoll {
    pub fn start(mut backend: Compositor, first: [f64; 2]) -> io::Result<Self> {
        let latest = Arc::new(Mutex::new(first));
        let focused = Arc::new(Mutex::new(backend.focused_window().ok().flatten()));
        let stop = Arc::new(AtomicBool::new(false));
        let worker = if matches!(backend, Compositor::Generic) {
            None
        } else {
            let (worker_latest, worker_focused, worker_stop) =
                (latest.clone(), focused.clone(), stop.clone());
            Some(
                thread::Builder::new()
                    .name("snowmei-ipc".into())
                    .spawn(move || {
                        let mut connected = true;
                        let mut has_cursor = backend.supports_cursor();
                        let mut polls = 0u32;
                        while !worker_stop.load(Ordering::Relaxed) {
                            if !connected {
                                let fresh = Compositor::discover();
                                if matches!(fresh, Compositor::Generic) {
                                    thread::park_timeout(Duration::from_millis(500));
                                    continue;
                                }
                                has_cursor = fresh.supports_cursor();
                                backend = fresh;
                            }
                            if has_cursor {
                                connected = match backend.cursor() {
                                    Ok(pos) => {
                                        *worker_latest.lock().unwrap() = pos;
                                        polls = polls.wrapping_add(1);
                                        if polls % 30 == 0 {
                                            if let Ok(win) = backend.focused_window() {
                                                *worker_focused.lock().unwrap() = win;
                                            }
                                        }
                                        true
                                    }
                                    Err(_) => false,
                                };
                                thread::park_timeout(Duration::from_millis(if connected {
                                    8
                                } else {
                                    250
                                }));
                            } else {
                                connected = match backend.focused_window() {
                                    Ok(win) => {
                                        *worker_focused.lock().unwrap() = win;
                                        true
                                    }
                                    Err(_) => false,
                                };
                                thread::park_timeout(Duration::from_millis(240));
                            }
                        }
                    })?,
            )
        };
        Ok(Self {
            latest,
            focused,
            stop,
            worker,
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_fht_replies() {
        let cur = parse_fht_cursor(&json!({"cursor-position": {"x": 120.5, "y": 340.0}})).unwrap();
        assert_eq!(cur, [120.5, 340.0]);
        let win = parse_fht_focused(&json!({"window": {"id": 9, "fullscreened": true}}));
        assert_eq!(
            win,
            Some(FocusedWindow {
                id: 9,
                fullscreen: true
            })
        );
        let outs = parse_fht_outputs(
            &json!({"outputs": {"DP-2": {"position": [0, 0], "size": [2560, 1440]}}}),
        );
        assert_eq!(outs[0].name, "DP-2");
        assert_eq!(outs[0].size, [2560.0, 1440.0]);
    }

    #[test]
    fn parses_hyprland_replies() {
        assert_eq!(
            parse_hypr_cursor(&json!({"x": 400, "y": 250})).unwrap(),
            [400.0, 250.0]
        );
        let win = parse_hypr_focused(&json!({"address": "0xabc123", "fullscreen": 2})).unwrap();
        assert!(win.fullscreen);
        assert_eq!(parse_hypr_focused(&json!({})), None);
        let outs = parse_hypr_outputs(&json!([
            {"name": "eDP-1", "x": 100, "y": 0, "width": 2880, "height": 1800, "scale": 1.5, "transform": 0},
            {"name": "DP-1", "x": 0, "y": 0, "width": 1920, "height": 1080, "scale": 1.0, "transform": 1}
        ]));
        assert_eq!(outs[0].size, [1920.0, 1200.0]);
        assert_eq!(outs[1].size, [1080.0, 1920.0]);
    }

    #[test]
    fn parses_sway_replies() {
        let tree = json!({
            "id": 1,
            "nodes": [
                {"id": 2, "focused": false, "nodes": [
                    {"id": 77, "focused": true, "fullscreen_mode": 1}
                ]}
            ],
            "floating_nodes": []
        });
        assert_eq!(
            parse_sway_focused(&tree),
            Some(FocusedWindow {
                id: 77,
                fullscreen: true
            })
        );
        let outs = parse_sway_outputs(&json!([
            {"name": "HDMI-1", "active": true, "rect": {"x": 0, "y": 0, "width": 1920, "height": 1080}},
            {"name": "OFF-1", "active": false, "rect": {"x": 0, "y": 0, "width": 1920, "height": 1080}}
        ]));
        assert_eq!(outs.len(), 1);
        assert_eq!(outs[0].name, "HDMI-1");
    }

    #[test]
    fn parses_niri_replies() {
        let win = parse_niri_focused(&json!({"Ok": {"FocusedWindow": {"id": 55, "sizing_mode": 2}}}));
        assert_eq!(
            win,
            Some(FocusedWindow {
                id: 55,
                fullscreen: true
            })
        );
        let outs = parse_niri_outputs(&json!({
            "Ok": {"Outputs": {"DP-3": {"logical": {"x": 0, "y": 0, "width": 3440, "height": 1440}}}}
        }));
        assert_eq!(outs[0].name, "DP-3");
        assert_eq!(outs[0].size, [3440.0, 1440.0]);
    }

    #[test]
    fn pick_output_matches_cursor_monitor() {
        let outs = vec![
            Output {
                name: "A".into(),
                origin: [0.0, 0.0],
                size: [1920.0, 1080.0],
            },
            Output {
                name: "B".into(),
                origin: [1920.0, 0.0],
                size: [2560.0, 1440.0],
            },
        ];
        assert_eq!(pick_output(outs.clone(), Some([2200.0, 400.0])).name, "B");
        assert_eq!(pick_output(outs, Some([100.0, 100.0])).name, "A");
    }
}
