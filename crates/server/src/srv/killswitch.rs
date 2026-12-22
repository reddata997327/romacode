//! Killswitch (Roma: server/killswitch.rs + killswitch_unix variants,
//! merged): the engine loop checks this flag every tick and stops the whole
//! scheduler when it flips. File-based so an operator can trip it from
//! outside the process.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

static TRIPPED: AtomicBool = AtomicBool::new(false);

/// The switch file path (ROMA_ENGINE_KILLSWITCH, default <tmp>/roma-engine-kill).
pub fn switch_file() -> PathBuf {
    std::env::var("ROMA_ENGINE_KILLSWITCH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir().join("roma-engine-kill"))
}

/// Tripped: the in-process flag, or the switch file exists.
pub fn tripped() -> bool {
    if TRIPPED.load(Ordering::SeqCst) {
        return true;
    }
    switch_file().exists()
}

pub fn trip() {
    TRIPPED.store(true, Ordering::SeqCst);
}

pub fn reset() {
    TRIPPED.store(false, Ordering::SeqCst);
    let _ = std::fs::remove_file(switch_file());
}
