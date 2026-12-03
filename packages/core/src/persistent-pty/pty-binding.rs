//! Rust counterpart of the TypeScript module `romacode/packages/core/src/persistent-pty/pty-binding.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { binaryPath } from "@romacode/pty"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// vendored from bun-pty@0.4.11 patch

/// Exit path of the Terminal reader loop (vendored): only `kill()` released the
/// native handle, so every child that exited on its own leaked the pty pair. The
/// closing flag is raised before `onExit` fires so `write`, `resize` and `kill`
/// issued from an exit listener never touch the handle, and the handle is always
/// closed after the listeners have run.
#[derive(Debug, Default)]
pub struct Terminal {
    pub handle: usize,
    pub closing: bool,
}

impl Terminal {
    /// Handle guard for `write`, `resize` and `kill` once exit closing began.
    pub fn is_open(&self) -> bool {
        !self.closing
    }

    /// Fires `onExit` with the exit code, then releases the native handle
    /// (`bun_pty_close`) unconditionally, mirroring the `finally` close.
    pub fn fire_exit_then_close(&mut self, exitCode: i32, fireOnExit: impl FnOnce(i32), closeHandle: impl FnOnce(usize)) {
        self.closing = true;
        fireOnExit(exitCode);
        closeHandle(self.handle);
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const binding: string | { readonly path: string; readonly version: string; readonly sha256: string } | undefined =
  binaryPath

export default binding"#;
