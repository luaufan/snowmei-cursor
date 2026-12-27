use crate::runtime_dir;
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::{
    ffi::OsStrExt,
    fs::{FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    net::{UnixListener, UnixStream},
    process::CommandExt,
};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc,
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const SOCKET: &str = "snowmei-cursor.ctl";
const MAX_LINE: u64 = 4096;

pub fn request(cmd: &str) -> io::Result<Value> {
    exchange(cmd).map(|(reply, _)| reply)
}

fn exchange(cmd: &str) -> io::Result<(Value, Option<libc::pid_t>)> {
    let mut stream = UnixStream::connect(runtime_dir().join(SOCKET))?;
    let peer = if cmd == "quit" {
        let mut credentials: libc::ucred = unsafe { std::mem::zeroed() };
        let mut size = std::mem::size_of_val(&credentials) as libc::socklen_t;
        // SO_PEERCRED returns the kernel's credentials for this connected socket.
        let result = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_PEERCRED,
                (&mut credentials as *mut libc::ucred).cast(),
                &mut size,
            )
        };
        (result == 0).then_some(credentials.pid)
    } else {
        None
    };
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_millis(800)))?;
    writeln!(stream, "{cmd}")?;
    let mut line = Vec::new();
    BufReader::new(stream)
        .take(MAX_LINE)
        .read_until(b'\n', &mut line)?;
    Ok((serde_json::from_slice(&line)?, peer))
}

pub struct InstanceLock {
    _file: File,
}
impl InstanceLock {
    pub fn acquire() -> io::Result<Option<Self>> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(false)
            .truncate(false)
            .read(true)
            .write(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(runtime_dir().join("snowmei-cursor.lock"))?;
        // SAFETY: flock takes the live fd and never owns it. Release follows File's drop.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::WouldBlock {
                return Ok(None);
            }
            return Err(err);
        }
        file.set_len(0)?;
        file.seek(SeekFrom::Start(0))?;
        writeln!(file, "{}", std::process::id())?;
        Ok(Some(Self { _file: file }))
    }
}

pub struct Request {
    pub text: String,
    pub reply: mpsc::SyncSender<Value>,
}
pub struct Server {
    path: PathBuf,
    pub requests: mpsc::Receiver<Request>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Server {
    /// Start only while holding InstanceLock, so removing an old socket cannot
    /// disconnect a second live instance of Snowmei.
    pub fn bind() -> io::Result<Self> {
        let path = runtime_dir().join(SOCKET);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_socket() => fs::remove_file(&path)?,
            Ok(_) => {
                return Err(io::Error::other(format!(
                    "{} is not a socket",
                    path.display()
                )))
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        let listener = UnixListener::bind(&path)?;
        let (send, requests) = mpsc::sync_channel(8);
        let stop = Arc::new(AtomicBool::new(false));
        let mut server = Self {
            path,
            requests,
            stop,
            worker: None,
        };
        fs::set_permissions(&server.path, fs::Permissions::from_mode(0o600))?;
        listener.set_nonblocking(true)?;
        let stop = server.stop.clone();
        server.worker = Some(
            thread::Builder::new()
                .name("snowmei-control".into())
                .spawn(move || {
                    while !stop.load(Ordering::Relaxed) {
                        match listener.accept() {
                            Ok((stream, _)) => {
                                let _ = serve(stream, &send);
                            }
                            Err(err)
                                if matches!(
                                    err.kind(),
                                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                                ) =>
                            {
                                thread::park_timeout(Duration::from_millis(8))
                            }
                            Err(_) => break,
                        }
                    }
                })?,
        );
        Ok(server)
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
        let _ = fs::remove_file(&self.path);
    }
}

fn serve(mut stream: UnixStream, queue: &mpsc::SyncSender<Request>) -> io::Result<()> {
    let timeout = Some(Duration::from_millis(300));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    let mut text = String::new();
    BufReader::new(&stream)
        .take(MAX_LINE)
        .read_line(&mut text)?;
    if text.len() >= MAX_LINE as usize {
        return Err(io::Error::other("control command too long"));
    }
    let (reply, response) = mpsc::sync_channel(1);
    queue
        .try_send(Request { text, reply })
        .map_err(io::Error::other)?;
    let reply = response
        .recv_timeout(Duration::from_secs(2))
        .map_err(io::Error::other)?;
    writeln!(stream, "{reply}")
}

pub fn start(binary: &Path, args: &[OsString]) -> io::Result<(Child, PathBuf)> {
    let path = runtime_dir().join("snowmei-cursor.log");
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(&path)?;
    let mut command = Command::new(binary);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    // SAFETY: setsid is async signal safe; all Rust-side data is built before fork.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                Err(io::Error::last_os_error())
            } else {
                Ok(())
            }
        });
    }
    Ok((command.spawn()?, path))
}

pub fn stop() -> usize {
    let quitting = exchange("quit").ok().and_then(
        |(reply, peer)| {
            if reply["ok"] == true {
                peer
            } else {
                None
            }
        },
    );
    sweep_strays(quitting)
}

fn sweep_strays(quitting: Option<libc::pid_t>) -> usize {
    let uid = unsafe { libc::getuid() };
    let mut stopped = 0;
    for entry in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<libc::pid_t>().ok())
        else {
            continue;
        };
        if pid <= 1
            || quitting == Some(pid)
            || pid as u32 == std::process::id()
            || !entry.metadata().is_ok_and(|meta| meta.uid() == uid)
        {
            continue;
        }
        let dir = entry.path();
        // Open a pidfd before inspecting identity to avoid signaling a recycled PID.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
        if fd < 0 {
            continue;
        }
        use std::os::fd::FromRawFd;
        let pidfd = unsafe { std::os::fd::OwnedFd::from_raw_fd(fd as i32) };
        let Ok(executable) = fs::read_link(dir.join("exe")) else {
            continue;
        };
        let Ok(cmdline) = fs::read(dir.join("cmdline")) else {
            continue;
        };
        let mut args = cmdline
            .split(|&byte| byte == 0)
            .filter(|arg| !arg.is_empty());
        args.next();
        let name = executable
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or_default();
        let overlay = if matches!(name, "snowmei-cursor" | "snowmei-cursor (deleted)") {
            !args.any(|arg| {
                matches!(
                    arg.split(|&byte| byte == b'=').next().unwrap_or(arg),
                    b"--app" | b"--self-test" | b"--render-qa" | b"--help" | b"-h"
                )
            })
        } else if name.starts_with("python") {
            args.next().is_some_and(|arg| {
                Path::new(OsStr::from_bytes(arg)).file_name()
                    == Some(OsStr::new("snowmei_overlay.py"))
            })
        } else {
            false
        };
        if overlay
            && unsafe {
                libc::syscall(
                    libc::SYS_pidfd_send_signal,
                    pidfd.as_raw_fd(),
                    libc::SIGTERM,
                    std::ptr::null::<libc::siginfo_t>(),
                    0,
                )
            } == 0
        {
            stopped += 1;
        }
    }
    stopped
}
