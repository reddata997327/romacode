//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/prompt/content.ts`.
//!
//! Composer content helpers: cell-range deletion against the editor buffer
//! and trailing-newline normalization of pasted content.
//!
// Original imports (mapped to crate modules):
//   import type { TextareaRenderable } from "@romatui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// The editor buffer boundary (`input.editBuffer`): row/col positions and
/// ranged deletion.
pub trait EditBufferLike {
    /// `offsetToPosition(offset)` - the row/col of a cell offset, `None` when
    /// out of range.
    fn offsetToPosition(&self, offset: usize) -> Option<(usize, usize)>;
    /// `deleteRange(fromRow, fromCol, toRow, toCol)`.
    fn deleteRange(&mut self, fromRow: usize, fromCol: usize, toRow: usize, toCol: usize);
}

/// `deleteCells(input, start, end)` - deletes the document cells
/// `[start, end)` and leaves the cursor at start. No-op when either offset
/// fails to resolve.
pub fn deleteCells(input: &mut dyn EditBufferLike, start: usize, end: usize) {
    let from = input.offsetToPosition(start);
    let to = input.offsetToPosition(end);
    if let (Some((fromRow, fromCol)), Some((toRow, toCol))) = (from, to) {
        input.deleteRange(fromRow, fromCol, toRow, toCol);
    }
}

/// `normalizePromptContent(content)` - strips a single trailing newline (CRLF
/// or LF) but only when the remaining body carries no other line breaks, so
/// multi-line pastes keep their exact content.
pub fn normalizePromptContent(content: &str) -> String {
    if let Some(body) = content.strip_suffix("\r\n") {
        if !body.contains('\n') && !body.contains('\r') {
            return body.to_string();
        }
        return content.to_string();
    }

    if let Some(body) = content.strip_suffix('\n') {
        if !body.contains('\n') && !body.contains('\r') {
            return body.to_string();
        }
        return content.to_string();
    }

    content.to_string()
}
