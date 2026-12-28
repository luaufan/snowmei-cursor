#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    use snowmei_app::control;
    use snowmei_core::rig::Clip;
    use std::{ffi::OsString, io::ErrorKind, process::ExitCode};

    fn show(result: std::io::Result<serde_json::Value>) -> ExitCode {
        match result {
            Ok(reply) => {
                println!("{reply}");
                if reply["ok"] == true {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
                println!("Snowmei overlay stopped");
                ExitCode::from(2)
            }
            Err(e) => {
                eprintln!("Control socket: {e}");
                ExitCode::FAILURE
            }
        }
    }
    fn launch(args: &[OsString]) -> ExitCode {
        let result = std::env::current_exe()
            .and_then(|exe| control::start(&exe.with_file_name("snowmei-cursor"), args));
        match result {
            Ok((child, log)) => {
                println!(
                    "{}",
                    serde_json::json!({"ok": true, "pid": child.id(), "log": log})
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("Could not start Snowmei: {e}");
                ExitCode::FAILURE
            }
        }
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let cmd = args.first().and_then(|a| a.to_str()).unwrap_or("status");
    match cmd {
        "status" | "reload" | "pause" | "resume" => show(control::request(cmd)),
        "toggle" => match control::request("toggle") {
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
                launch(&args[1..])
            }
            result => show(result),
        },
        "start" => match control::request("status") {
            Ok(status) => {
                println!("Snowmei overlay already running");
                show(Ok(status))
            }
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
                launch(&args[1..])
            }
            Err(e) => show(Err(e)),
        },
        "app" => {
            let sibling = std::env::current_exe()
                .ok()
                .map(|exe| exe.with_file_name("snowmei-settings"))
                .filter(|path| path.is_file());
            match sibling {
                Some(path) => match control::start(&path, &[]) {
                    Ok((child, log)) => {
                        println!(
                            "{}",
                            serde_json::json!({"ok": true, "pid": child.id(), "log": log})
                        );
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("Could not start Snowmei settings: {e}");
                        ExitCode::FAILURE
                    }
                },
                None => launch(&[OsString::from("--app")]),
            }
        }
        "stop" => {
            control::stop();
            println!("Stopped Snowmei overlay");
            ExitCode::SUCCESS
        }
        "trigger" => match args.get(1).and_then(|a| a.to_str()).and_then(Clip::from_id) {
            Some(clip) => show(control::request(&format!("trigger {}", clip.id()))),
            None => {
                eprintln!("Usage: snowmei-cursor-ctl trigger <clip>");
                ExitCode::FAILURE
            }
        },
        _ => {
            println!("Usage: snowmei-cursor-ctl [start|stop|toggle|status|reload|pause|resume|app|trigger <clip>]");
            if matches!(cmd, "--help" | "-h") {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("snowmei-cursor-ctl requires Linux");
}
