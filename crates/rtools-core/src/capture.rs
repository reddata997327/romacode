//! In-process JSONL capture.
//!
//! Every tool writes its ops through [`crate::util::open_out`]. When a capture
//! is installed for the current thread, `open_out(None | "-")` returns a sink
//! that appends to that thread's buffer instead of stdout, so a host process
//! (the `rtools` umbrella facade, the romacode server) can call any tool
//! in-process and read the graph ops back as a string.
//!
//! The sink is thread-local, so concurrent captures on different threads (or a
//! server worker pool) never interleave, and a tool that spawns no threads of
//! its own sees exactly its own ops.

use std::cell::RefCell;
use std::io::{self, Write};

thread_local! {
    /// The active capture buffer for this thread, `None` when not capturing.
    static BUFFER: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// True while a capture is installed on this thread.
pub fn active() -> bool {
    BUFFER.with(|b| b.borrow().is_some())
}

/// A `Write` sink that appends to the current thread's capture buffer.
///
/// Writes made after the capture ends are dropped rather than falling back to
/// stdout: a tool that keeps a writer past its call returns no ops, not stray
/// output on the host's console.
pub struct Sink;

impl Sink {
    pub fn new() -> Box<dyn Write> {
        Box::new(Sink)
    }
}

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        BUFFER.with(|b| {
            if let Some(buf_out) = b.borrow_mut().as_mut() {
                buf_out.extend_from_slice(buf);
            }
        });
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Run `f` with this thread's JSONL sink installed and return everything it
/// wrote. Nested captures are supported: the inner one captures its own ops and
/// the outer buffer is restored afterwards.
pub fn with_capture<F>(f: F) -> io::Result<String>
where
    F: FnOnce() -> io::Result<()>,
{
    let previous = BUFFER.with(|b| b.borrow_mut().replace(Vec::new()));
    let result = f();
    let captured = BUFFER.with(|b| b.borrow_mut().take()).unwrap_or_default();
    BUFFER.with(|b| *b.borrow_mut() = previous);
    result?;
    Ok(String::from_utf8_lossy(&captured).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_writes_not_stdout() {
        let ops = with_capture(|| {
            let mut w = crate::util::open_out(&None)?;
            crate::emit_meta(&mut w, "t-x", "0.1.0", "ENG-1")?;
            Ok(())
        })
        .unwrap();
        assert!(ops.contains("\"op\":\"meta\""), "captured: {ops:?}");
        assert!(ops.ends_with('\n'));
        assert!(!active(), "capture must be cleared after the call");
    }

    #[test]
    fn nested_capture_restores_outer() {
        let outer = with_capture(|| {
            let mut w = crate::util::open_out(&None)?;
            crate::emit_meta(&mut w, "outer-a", "0.1.0", "ENG-1")?;
            let inner = with_capture(|| {
                let mut iw = crate::util::open_out(&None)?;
                crate::emit_meta(&mut iw, "inner", "0.1.0", "ENG-1")?;
                Ok(())
            })?;
            assert!(inner.contains("inner"));
            crate::emit_meta(&mut w, "outer-b", "0.1.0", "ENG-1")?;
            Ok(())
        })
        .unwrap();
        assert!(outer.contains("outer-a") && outer.contains("outer-b"));
        assert!(!outer.contains("inner"));
    }
}
