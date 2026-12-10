//! `femmesoul hook`: the Claude Code hook command.
//!
//! Claude Code runs it for every hook event with the event JSON on stdin. It forwards a
//! trimmed version to the running overlay (POST 127.0.0.1:<port>/event). If the overlay
//! isn't running and a session just started, it launches the overlay (when the
//! "launch with Claude Code" setting is on).
//!
//! It must never slow down or break Claude Code: short timeouts, no GUI initialisation,
//! every error swallowed, always exit 0.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

fn is_failure(r: &Value) -> bool {
    if r["is_error"] == true || r["success"] == false {
        return true;
    }
    ["exit_code", "exitCode", "returnCode"]
        .iter()
        .any(|k| r[k].as_i64().is_some_and(|c| c != 0))
}

pub fn run() -> ! {
    let mut raw = String::new();
    let _ = std::io::stdin().take(4 << 20).read_to_string(&mut raw);
    let p: Value = serde_json::from_str(&raw).unwrap_or(json!({}));
    let event = p["hook_event_name"].as_str().unwrap_or_default();

    let body = json!({
        "event": event,
        "tool": p["tool_name"],
        "session_id": p["session_id"],
        "notification_type": p["notification_type"],
        "failed": event == "PostToolUseFailure" || is_failure(&p["tool_response"]),
    });

    let delivered = post("/event", &body.to_string());
    if !delivered && event == "SessionStart" && crate::settings::get().launch_with_claude {
        launch_overlay();
    }
    std::process::exit(0)
}

/// Minimal HTTP POST to the overlay. Returns false if nothing is listening.
pub fn post(path: &str, body: &str) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], crate::port()));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(300)) else {
        return false;
    };
    let _ = s.set_write_timeout(Some(Duration::from_millis(300)));
    let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    if s.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut buf = [0u8; 64];
    let _ = s.read(&mut buf);
    true
}

/// Start the overlay detached from Claude Code's hook process.
fn launch_overlay() {
    let mut cmd = std::process::Command::new(crate::app_path());
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    let _ = cmd.spawn();
}
