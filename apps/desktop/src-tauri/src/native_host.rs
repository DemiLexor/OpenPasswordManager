//! Native Messaging host mode: `OpenPassword.exe chrome-extension://<id>/` (started by
//! the browser, no window). It only relays frames between the extension (stdin/stdout,
//! 32-bit length-prefixed JSON) and the running app (127.0.0.1 + token from the endpoint
//! file). The messages themselves are end-to-end encrypted between the extension and the
//! app, so this relay never sees credentials in clear.

use std::io::Write;
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

use crate::browser::{ENDPOINT_FILE, EXTENSION_IDS, Endpoint, read_frame, write_frame};

/// Must match `identifier` in tauri.conf.json (the app's data folder). A QA build that
/// overrides the identifier sets `OP_APP_IDENTIFIER` at compile time to match.
const IDENTIFIER: &str = match option_env!("OP_APP_IDENTIFIER") {
    Some(id) => id,
    None => "com.cloudbird.openpassword",
};

/// True when the process was started by a browser for Native Messaging.
pub fn is_host_invocation() -> bool {
    std::env::args().nth(1).is_some_and(|a| a.starts_with("chrome-extension://"))
}

fn data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join(IDENTIFIER))
}

fn connect() -> Option<TcpStream> {
    let ep: Endpoint = serde_json::from_slice(&std::fs::read(data_dir()?.join(ENDPOINT_FILE)).ok()?).ok()?;
    let mut s = TcpStream::connect_timeout(&(std::net::Ipv4Addr::LOCALHOST, ep.port).into(), Duration::from_secs(2)).ok()?;
    s.set_nodelay(true).ok()?;
    write_frame(&mut s, json!({ "token": ep.token }).to_string().as_bytes()).ok()?;
    Some(s)
}

fn launch_app() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
}

pub fn run() {
    // Only our extension may use the host (Chrome enforces it too, via allowed_origins).
    let origin = std::env::args().nth(1).unwrap_or_default();
    if !EXTENSION_IDS.iter().any(|id| origin == format!("chrome-extension://{id}/")) {
        return;
    }
    let stdout = Arc::new(Mutex::new(std::io::stdout()));
    let reply = |v: Value| {
        let _ = write_frame(&mut *stdout.lock().unwrap(), v.to_string().as_bytes());
    };
    let mut stdin = std::io::stdin().lock();
    let mut app: Option<(TcpStream, Arc<AtomicBool>)> = None;
    while let Ok(frame) = read_frame(&mut stdin) {
        let kind = serde_json::from_slice::<Value>(&frame).ok().and_then(|v| v.get("type").and_then(Value::as_str).map(str::to_string)).unwrap_or_default();
        if app.as_ref().is_some_and(|(_, alive)| !alive.load(Ordering::SeqCst)) {
            app = None;
        }
        if app.is_none()
            && let Some(conn) = connect()
        {
            let alive = Arc::new(AtomicBool::new(true));
            let (mut rd, out, flag) = (conn.try_clone().expect("socket clone"), stdout.clone(), alive.clone());
            std::thread::spawn(move || {
                while let Ok(f) = read_frame(&mut rd) {
                    if write_frame(&mut *out.lock().unwrap(), &f).is_err() {
                        break;
                    }
                }
                flag.store(false, Ordering::SeqCst);
                let _ = write_frame(&mut *out.lock().unwrap(), json!({ "type": "disconnected" }).to_string().as_bytes());
            });
            app = Some((conn, alive));
        }
        match &mut app {
            Some((conn, alive)) => {
                if write_frame(conn, &frame).is_err() {
                    alive.store(false, Ordering::SeqCst);
                    reply(json!({ "type": "error", "code": "not_running" }));
                }
            }
            None if kind == "launch" => {
                launch_app();
                reply(json!({ "type": "launched" }));
            }
            None if kind == "hello" => reply(json!({ "type": "hello", "app": "OpenPassword", "state": "not_running" })),
            None => reply(json!({ "type": "error", "code": "not_running" })),
        }
    }
    let _ = std::io::stdout().flush();
}
