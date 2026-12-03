//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/clipboard.ts`.
//!
//! Clipboard service adapter: reads image/png or text/plain via the host
//! boundary, base64-encodes images, decodes pasted text, and writes with NUL
//! stripped (OpenTUI rejects NUL before any destination).
//!
// Original imports (mapped to crate modules):
//   import { createClipboard, createHostClipboard, createRendererClipboardAdapter, decodePasteBytes, type ClipboardService as CoreClipboardService, type RendererClipboardBoundary } from "@opentui/core"
//   import type { ClipboardContent, ClipboardService } from "./context/clipboard"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `ClipboardContent` from `context/clipboard`.
#[derive(Debug, Clone, PartialEq)]
pub struct ClipboardContent {
    /// Base64 for images, decoded text for text/plain.
    pub data: String,
    pub mime: String,
}

/// The core read/write boundary (`CoreClipboardService`).
pub trait CoreClipboardService {
    /// `read({ preferredTypes, selection })` - the status union is modeled as
    /// the `ReadOutcome` enum.
    fn read(&mut self, preferredTypes: &[&str]) -> ReadOutcome;
    /// `writeText(text, { destination, selection })` - per-destination status.
    fn writeText(&mut self, text: &str) -> WriteOutcome;
    fn dispose(&mut self);
}

/// Read result union: `read` carries the representation, everything else is
/// an error or skip reason.
#[derive(Debug, Clone)]
pub enum ReadOutcome {
    Read { mime: String, bytes: Vec<u8> },
    Failed(String),
    TimedOut,
    Unsupported,
    /// Read or image conversion limits exceeded (`RangeError` upstream).
    LimitExceeded,
}

/// Write result union (host + terminal destinations).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteOutcome {
    pub host: WriteStatus,
    pub terminal: WriteStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteStatus {
    Written,
    Attempted,
    Failed,
    Unsupported,
}

/// `RendererClipboardBoundary` - the terminal-side OSC52 adapter.
pub trait RendererClipboardBoundary {
    fn request_copy(&mut self, text: &str);
}

/// Host clipboard boundary (OS clipboard). The host owns the actual system
/// call; the trait keeps the adapter testable.
pub trait HostClipboard {
    fn read(&mut self) -> ReadOutcome;
    fn write(&mut self, text: &str) -> WriteStatus;
}

/// `OwnedClipboardService = Required<ClipboardService> & { dispose() }`.
pub struct OwnedClipboardService {
    pub clipboard: Box<dyn CoreClipboardService>,
}

impl OwnedClipboardService {
    /// `read()` - normalizes the representation into a `ClipboardContent`.
    pub fn read(&mut self) -> Result<Option<ClipboardContent>, String> {
        let result = self.clipboard.read(&["image/png", "text/plain"]);
        let (mime, bytes) = match result {
            ReadOutcome::Read { mime, bytes } => (mime, bytes),
            ReadOutcome::Failed(error) => return Err(error),
            ReadOutcome::TimedOut => return Err("Clipboard read timed out".into()),
            ReadOutcome::Unsupported => return Err("Clipboard read is not supported on this system".into()),
            ReadOutcome::LimitExceeded => {
                return Err("Clipboard content exceeded configured read or image conversion limits".into())
            }
        };

        if mime == "image/png" {
            return Ok(Some(ClipboardContent { data: base64_encode(&bytes), mime }));
        }
        if mime == "text/plain" {
            if bytes.is_empty() {
                return Ok(None);
            }
            return Ok(Some(ClipboardContent { data: decodePasteBytes(&bytes), mime: "text/plain".into() }));
        }
        Err(format!("Unexpected clipboard MIME type: {mime}"))
    }

    /// `write(text)` - NUL is rejected before any destination, so it is
    /// stripped first; success is a host write or a terminal attempt.
    pub fn write(&mut self, text: &str) -> Result<(), String> {
        let sanitized = text.replace('\0', "");
        let result = self.clipboard.writeText(&sanitized);
        if result.host == WriteStatus::Written || result.terminal == WriteStatus::Attempted {
            return Ok(());
        }
        Err(format!(
            "Clipboard write failed (host: {:?}, terminal: {:?})",
            result.host, result.terminal
        ))
    }

    /// `dispose()`.
    pub fn dispose(&mut self) {
        self.clipboard.dispose();
    }
}

/// `createTuiClipboard(renderer)` - wires the host clipboard and the renderer
/// adapter into the combined service.
pub fn createTuiClipboard(
    host: Box<dyn HostClipboard>,
    mut renderer: Box<dyn RendererClipboardBoundary>,
) -> OwnedClipboardService {
    OwnedClipboardService {
        clipboard: Box::new(CombinedClipboard { host, renderer }),
    }
}

/// `createClipboardAdapter(clipboard)` - wraps an existing core service.
pub fn createClipboardAdapter(clipboard: Box<dyn CoreClipboardService>) -> OwnedClipboardService {
    OwnedClipboardService { clipboard }
}

struct CombinedClipboard {
    host: Box<dyn HostClipboard>,
    renderer: Box<dyn RendererClipboardBoundary>,
}

impl CoreClipboardService for CombinedClipboard {
    fn read(&mut self, preferredTypes: &[&str]) -> ReadOutcome {
        let outcome = self.host.read();
        match outcome {
            ReadOutcome::Read { mime, bytes } if preferredTypes.contains(&mime.as_str()) => ReadOutcome::Read { mime, bytes },
            ReadOutcome::Read { .. } => ReadOutcome::Unsupported,
            other => other,
        }
    }

    fn writeText(&mut self, text: &str) -> WriteOutcome {
        let host = self.host.write(text);
        if host == WriteStatus::Written {
            return WriteOutcome { host, terminal: WriteStatus::Attempted };
        }
        self.renderer.request_copy(text);
        WriteOutcome { host, terminal: WriteStatus::Attempted }
    }

    fn dispose(&mut self) {}
}

/// `decodePasteBytes(bytes)` - UTF-8 (lossy) paste decoding; the byte
/// normalization OpenTUI applies before handing text to the composer.
pub fn decodePasteBytes(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n").replace('\r', "\n")
}

/// std-only base64 (standard alphabet, padded) for image/png payloads.
pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let packed = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(packed >> 18) as usize & 63] as char);
        out.push(TABLE[(packed >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(packed >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[packed as usize & 63] as char } else { '=' });
    }
    out
}
