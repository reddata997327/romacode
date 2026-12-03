//! Rust counterpart of the TypeScript module `romacode/packages/util/src/abort.ts`.
//!
//! Original imports: none (module-local only).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case, unused_imports)]

use std::sync::{Arc, Mutex};

/// `AbortController` / `AbortSignal` stand-in. The original relies on the
/// DOM `AbortController`; this mirror models the same surface with a shared
/// flag and a stable reason object created once at module load, matching the
/// comment below.
///
/// `controller.abort()` makes a new DOMException that records the caller's
/// stack, and V8 keeps every frame's function and closure alive until
/// something reads `.stack`. Aborting from a Solid cleanup or update then
/// pins the whole batch it ran in, disposed computations and detached DOM
/// included, for as long as the signal is reachable. This reason is made
/// once, so its stack holds only this module's load.
#[derive(Debug, Clone, Default)]
pub struct AbortSignal {
    state: Arc<Mutex<SignalState>>,
}

#[derive(Debug, Default)]
struct SignalState {
    aborted: bool,
    reason: Option<String>,
}

impl AbortSignal {
    pub fn aborted(&self) -> bool {
        self.state.lock().map(|s| s.aborted).unwrap_or(false)
    }

    pub fn reason(&self) -> Option<String> {
        self.state.lock().map(|s| s.reason.clone()).unwrap_or(None)
    }
}

#[derive(Debug, Clone, Default)]
pub struct AbortController {
    signal: AbortSignal,
}

impl AbortController {
    pub fn signal(&self) -> AbortSignal {
        self.signal.clone()
    }

    /// `controller.abort(reason)` - marks the signal aborted with the shared
    /// module reason when none is supplied.
    pub fn abort(&self, reason: Option<&str>) {
        if let Ok(mut state) = self.signal.state.lock() {
            state.aborted = true;
            state.reason = Some(
                reason
                    .map(|r| r.to_string())
                    .unwrap_or_else(|| "signal is aborted without reason".to_string()),
            );
        }
    }
}

/// The shared abort reason created once at module load.
const REASON: &str = "signal is aborted without reason";

/// `abort(controller)` - abort the controller, if any, with the shared reason.
pub fn abort(controller: Option<&AbortController>) {
    if let Some(controller) = controller {
        controller.abort(Some(REASON));
    }
}
