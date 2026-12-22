//! Unix file-tool helpers (Roma: agent/filetools_unix.go): special-file
//! detection for the confined walker.

use std::path::Path;

/// Whether a path is a socket / fifo (the confined walker skips them).
pub fn is_special(path: &Path) -> bool {
    use std::os::unix::fs::FileTypeExt;
    std::fs::metadata(path)
        .map(|m| m.file_type().is_socket() || m.file_type().is_fifo())
        .unwrap_or(false)
}
