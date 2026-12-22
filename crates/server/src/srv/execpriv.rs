//! Privileged execution bridge (Roma: server/execpriv.rs + execpriv_unix/
//! linux/other, merged): whether a bounded run may elevate. The roma runner
//! never elevates — the answer is a constant, reported for compatibility.

pub const ELEVATION_ALLOWED: bool = false;

pub fn check(_command: &str) -> super::Result<()> {
    if ELEVATION_ALLOWED {
        Ok(())
    } else {
        Err(super::RomaError("elevation is not part of the roma runner".into()))
    }
}
