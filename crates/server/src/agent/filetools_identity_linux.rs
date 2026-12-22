//! Platform identity, unix variant: uid/gid/mode from std's MetadataExt
//! (Roma: agent/filetools_identity_linux.go). Supported on unix targets.

use std::path::Path;

/// Supported on unix targets.
pub const FILE_IDENTITY_SUPPORTED: bool = true;

pub fn identity(path: &Path) -> super::filetools_identity::FileToolIdentity {
    match std::fs::metadata(path) {
        Ok(meta) => {
            use std::os::unix::fs::MetadataExt;
            super::filetools_identity::FileToolIdentity {
                uid: Some(meta.uid()),
                gid: Some(meta.gid()),
                mode: Some(meta.mode()),
            }
        }
        Err(_) => super::filetools_identity::FileToolIdentity {
            uid: None,
            gid: None,
            mode: None,
        },
    }
}
