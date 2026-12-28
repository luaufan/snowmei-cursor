//! Command-line, rendering, and control-socket services shared by the binaries.
#![cfg(target_os = "linux")]
pub mod control;
pub mod ffi;
pub mod gl;
pub mod playback;

use std::path::PathBuf;

pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("/run/user/{}", unsafe { libc::getuid() })))
}
