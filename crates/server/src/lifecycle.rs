//! The `serve --service` lifecycle the client relies on (`crates/local/src/registration.rs`, `contender.rs`):
//! claim the channel's registration file atomically (mode 0600), exit 0 when another contender already owns it, and
//! remove the file again on SIGTERM/SIGINT so a stopped service leaves nothing stale to probe.

#![allow(dead_code)]

use crate::json;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The channel's default service port, shared by `latest`, `dev`, `beta` and `next`.
pub const SERVICE_PORT: u16 = 0xC0DE;

pub fn channel() -> String {
    std::env::var("ROMACODE_CHANNEL")
        .ok()
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "latest".to_string())
}

pub fn shared(channel: &str) -> bool {
    matches!(channel, "latest" | "dev" | "beta" | "next")
}

/// `service.json` for the shared channels, else `service-<channel>.json` (`channel::filename` in romacode-local).
pub fn registration_filename(channel: &str) -> String {
    if shared(channel) {
        return "service.json".to_string();
    }
    let safe: String = channel
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c.to_string()
            } else {
                "-".repeat(c.len_utf16())
            }
        })
        .collect();
    format!("service-{safe}.json")
}

/// `<XDG_STATE_HOME or ~/.local/state>/romacode`.
pub fn state_dir() -> PathBuf {
    let set = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let root = set("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| {
        let home = set("HOME")
            .or_else(|| set("USERPROFILE"))
            .unwrap_or_else(|| ".".to_string());
        PathBuf::from(home).join(".local").join("state")
    });
    root.join("romacode")
}

#[derive(Debug, PartialEq)]
pub enum Claim {
    Won,
    /// A live process (its pid) already owns the registration.
    Lost(u32),
}

/// Writes `text` to `file` (mode 0600) unless a live process owns it. The file of a dead process, or one that does not
/// parse, is replaced.
pub fn claim(file: &Path, text: &str, me: u32) -> std::io::Result<Claim> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    for _ in 0..5 {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        match options.open(file) {
            Ok(mut f) => {
                f.write_all(text.as_bytes())?;
                return Ok(Claim::Won);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let owner = std::fs::read_to_string(file)
                    .ok()
                    .and_then(|t| registered_pid(&t));
                match owner {
                    Some(pid) if pid != me && alive(pid) => return Ok(Claim::Lost(pid)),
                    _ => {
                        let _ = std::fs::remove_file(file);
                    }
                }
            }
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "the registration kept being recreated",
    ))
}

pub fn registered_pid(text: &str) -> Option<u32> {
    let pid = json::parse(text).ok()?.get("pid")?.as_f64()?;
    (pid.fract() == 0.0 && pid > 0.0 && pid <= u32::MAX as f64).then_some(pid as u32)
}

#[cfg(target_os = "linux")]
fn alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(all(unix, not(target_os = "linux")))]
fn alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn alive(_pid: u32) -> bool {
    // no cheap std check: count the owner as alive and let the client's stop/replace logic decide
    true
}

static SHUTDOWN: AtomicBool = AtomicBool::new(false);

/// True once SIGTERM/SIGINT arrived: waits and retry ladders (provider backoff, catalog refresh) give up at once.
pub fn stopping() -> bool {
    SHUTDOWN.load(Ordering::SeqCst)
}

/// On SIGTERM/SIGINT: remove our registration (only while it is still ours) and exit 0.
pub fn install_shutdown(file: PathBuf, state: Arc<crate::AppState>) {
    #[cfg(unix)]
    {
        extern "C" {
            fn signal(signum: i32, handler: usize) -> usize;
        }
        extern "C" fn on_signal(_: i32) {
            // only an atomic store: async-signal-safe
            SHUTDOWN.store(true, Ordering::SeqCst);
        }
        #[allow(unsafe_code)]
        // SAFETY: `signal(2)` is handed a valid `extern "C" fn(i32)`, and the handler only stores to an atomic.
        unsafe {
            signal(2, on_signal as extern "C" fn(i32) as usize); // SIGINT
            signal(15, on_signal as extern "C" fn(i32) as usize); // SIGTERM
        }
    }
    std::thread::spawn(move || {
        while !SHUTDOWN.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
        }
        state.status.begin_stopping();
        let ours = std::fs::read_to_string(&file)
            .ok()
            .and_then(|t| registered_pid(&t))
            == Some(std::process::id());
        if ours {
            let _ = std::fs::remove_file(&file);
        }
        std::process::exit(0);
    });
}

