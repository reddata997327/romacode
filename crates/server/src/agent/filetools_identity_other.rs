//! Platform identity, other targets: no uid/gid exposure (Roma:
//! agent/filetools_identity_other.go + filetools_other.go).

use std::path::Path;

/// Not supported off-unix.
pub const FILE_IDENTITY_SUPPORTED: bool = false;

pub fn identity(_path: &Path) -> super::filetools_identity::FileToolIdentity {
    super::filetools_identity::FileToolIdentity {
        uid: None,
        gid: None,
        mode: None,
    }
}

pub fn is_special(_path: &Path) -> bool {
    false
}
