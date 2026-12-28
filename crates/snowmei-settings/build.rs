use std::{env, os::unix::fs::symlink, path::Path};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }
    let dir = Path::new("/usr/lib/x86_64-linux-gnu");
    let dev = dir.join("libxkbcommon-x11.so");
    let runtime = dir.join("libxkbcommon-x11.so.0");
    if !dev.exists() && runtime.exists() {
        let out = env::var_os("OUT_DIR").expect("OUT_DIR");
        let shim_dir = Path::new(&out).join("shim-libs");
        let _ = std::fs::create_dir_all(&shim_dir);
        let link = shim_dir.join("libxkbcommon-x11.so");
        let _ = std::fs::remove_file(&link);
        if symlink(&runtime, &link).is_ok() {
            println!("cargo:rustc-link-search=native={}", shim_dir.display());
        }
    }
}
