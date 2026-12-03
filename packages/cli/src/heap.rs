//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/heap.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Global } from "@romacode/util/global"
//!   import { HeapSnapshot } from "@romacode/util/heap-snapshot"
//!   import { Effect, Queue } from "effect"
//!
//! The original subscribed to `SIGUSR1` and, on each delivery, wrote a V8
//! heap snapshot into the global log directory. `std` offers no signal
//! registration and no V8 heap introspection, so this port keeps the module
//! shape and the signal-selection logic, and documents the runtime-bound
//! remainder.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Outcome of a snapshot request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotOutcome {
    /// The platform does not deliver the trigger signal (win32, like the
    /// original early return).
    UnsupportedPlatform,
    /// Signal handling is unavailable in a std-only build; the original
    /// parked a dropping queue of size 1 behind `process.on("SIGUSR1")` and
    /// wrote `HeapSnapshot.write(global.log)` for every delivery, logging
    /// errors with "failed to write heap snapshot".
    Unavailable,
}

/// The original `listen` effect (async/scoped in Effect-TS; synchronous
/// reservation check here). Returns whether the listener could be installed.
pub fn listen() -> SnapshotOutcome {
    if cfg!(windows) {
        // `process.platform === "win32"` early return.
        return SnapshotOutcome::UnsupportedPlatform;
    }
    // SIGUSR1 listeners cannot be registered through std::process; a full port
    // needs libc/signal-hook. The original behavior: dropping queue of size 1,
    // one snapshot write per delivered signal, forever, forked immediately.
    SnapshotOutcome::Unavailable
}

/// The log directory a snapshot would be written into (`global.log`).
pub fn snapshot_directory(log_dir: &str) -> String {
    log_dir.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listen_reports_platform_support() {
        let outcome = listen();
        #[cfg(windows)]
        assert_eq!(outcome, SnapshotOutcome::UnsupportedPlatform);
        #[cfg(not(windows))]
        assert_eq!(outcome, SnapshotOutcome::Unavailable);
    }
}
