//! Linux evdev input restricted to devices advertising relative motion and BTN_LEFT.
//! Check the sysfs capabilities before opening, and verify them again via ioctl.
use snowmei_core::state::PointerEvent;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const EV_KEY: usize = 1;
const EV_REL: usize = 2;
const BTN_LEFT: usize = 0x110;
const BTN_RIGHT: usize = 0x111;
const BTN_MIDDLE: usize = 0x112;
const REL_X: usize = 0;
const REL_Y: usize = 1;
const REL_WHEEL: usize = 8;
const EVENT_SIZE: usize = 2 * std::mem::size_of::<libc::c_long>() + 8;

fn sysfs_bit(value: &str, bit: usize) -> bool {
    let width = usize::BITS as usize;
    value
        .split_whitespace()
        .rev()
        .nth(bit / width)
        .and_then(|word| usize::from_str_radix(word, 16).ok())
        .is_some_and(|word| word & (1 << (bit % width)) != 0)
}

fn sysfs_pointer(name: &std::ffi::OsStr) -> bool {
    let caps = Path::new("/sys/class/input")
        .join(name)
        .join("device/capabilities");
    let events = fs::read_to_string(caps.join("ev")).unwrap_or_default();
    if !sysfs_bit(&events, EV_KEY) || !sysfs_bit(&events, EV_REL) {
        return false;
    }
    let keys = fs::read_to_string(caps.join("key")).unwrap_or_default();
    sysfs_bit(&keys, BTN_LEFT)
}

fn ioctl_bits<const N: usize>(file: &File, event: usize, buf: &mut [u8; N]) -> bool {
    // EVIOCGBIT(event, len) is _IOC(_IOC_READ, 'E', 0x20 + event, len).
    let request = libc::_IOR::<[u8; N]>(u32::from(b'E'), (0x20 + event) as u32);
    // SAFETY: the encoded output size is exactly the array's length.
    unsafe { libc::ioctl(file.as_raw_fd(), request, buf.as_mut_ptr()) >= 0 }
}

fn has_bit(bytes: &[u8], bit: usize) -> bool {
    bytes[bit / 8] & (1 << (bit % 8)) != 0
}
fn verified_pointer(file: &File) -> bool {
    let mut ev = [0; 8];
    let mut keys = [0; 96];
    ioctl_bits(file, 0, &mut ev)
        && has_bit(&ev, EV_KEY)
        && has_bit(&ev, EV_REL)
        && ioctl_bits(file, EV_KEY, &mut keys)
        && has_bit(&keys, BTN_LEFT)
}

#[derive(Default)]
pub struct PointerDevices {
    files: Vec<(PathBuf, File)>,
    next_scan: Option<Instant>,
    rel_motion: f64,
    rel_delta: [f64; 2],
}
impl PointerDevices {
    fn refresh(&mut self) {
        let Ok(entries) = fs::read_dir("/dev/input") else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            if !name.to_str().is_some_and(|s| {
                s.strip_prefix("event")
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            }) {
                continue;
            }
            let path = entry.path();
            if self.files.iter().any(|(existing, _)| *existing == path) || !sysfs_pointer(&name) {
                continue;
            }
            if let Ok(file) = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
                .open(&path)
            {
                if verified_pointer(&file) {
                    self.files.push((path, file));
                }
            }
        }
    }
    pub fn open() -> Self {
        let mut devices = Self::default();
        devices.refresh();
        devices.next_scan = Some(Instant::now() + Duration::from_secs(2));
        devices
    }
    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.files.iter().map(|(path, _)| path.as_path())
    }
    pub fn active(&self) -> bool {
        !self.files.is_empty()
    }

    pub fn take_rel_motion(&mut self) -> f64 {
        std::mem::take(&mut self.rel_motion)
    }

    pub fn take_rel_delta(&mut self) -> [f64; 2] {
        std::mem::take(&mut self.rel_delta)
    }

    pub fn drain(&mut self, now: Instant, events: &mut Vec<PointerEvent>) {
        let mut rel_dx = 0.0_f64;
        let mut rel_dy = 0.0_f64;
        self.files.retain_mut(|(_, file)| {
            let mut buf = [0; EVENT_SIZE * 32];
            for _ in 0..8 {
                let n = match file.read(&mut buf) {
                    Ok(0) => return false,
                    Ok(n) => n,
                    Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                    Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => return false,
                };
                for raw in buf[..n].as_chunks::<EVENT_SIZE>().0 {
                    let raw = &raw[EVENT_SIZE - 8..];
                    let kind = u16::from_ne_bytes(raw[0..2].try_into().unwrap()) as usize;
                    let code = u16::from_ne_bytes(raw[2..4].try_into().unwrap()) as usize;
                    let value = i32::from_ne_bytes(raw[4..8].try_into().unwrap());
                    let event = match (kind, code, value) {
                        (EV_REL, REL_X, n) => {
                            rel_dx += f64::from(n);
                            continue;
                        }
                        (EV_REL, REL_Y, n) => {
                            rel_dy += f64::from(n);
                            continue;
                        }
                        (EV_KEY, BTN_LEFT, 1) => PointerEvent::LeftDown,
                        (EV_KEY, BTN_LEFT, 0) => PointerEvent::LeftUp,
                        (EV_KEY, BTN_RIGHT, 1) => PointerEvent::RightDown,
                        (EV_KEY, BTN_MIDDLE, 1) => PointerEvent::MiddleDown,
                        (EV_REL, REL_WHEEL, n) if n > 0 => PointerEvent::ScrollUp,
                        (EV_REL, REL_WHEEL, n) if n < 0 => PointerEvent::ScrollDown,
                        _ => continue,
                    };
                    events.push(event);
                }
            }
            true
        });
        self.rel_motion += rel_dx.hypot(rel_dy);
        self.rel_delta[0] += rel_dx;
        self.rel_delta[1] += rel_dy;
        if self.next_scan.is_none_or(|time| now >= time) {
            self.refresh();
            self.next_scan = Some(now + Duration::from_secs(2));
        }
    }
}
