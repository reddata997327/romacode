//! FileToolIdentity: the identity line a confined file tool stamps on a
//! read (`path uid:gid mode`), assembled by the platform module
//! (Roma: agent/filetools_identity.go + filetools_identity_linux/other).

use std::path::Path;

pub struct FileToolIdentity {
    pub uid: Option<u32>,
    pub gid: Option<u32>,
    pub mode: Option<u32>,
}

impl FileToolIdentity {
    /// Identity of one path; `None` fields on platforms without the info.
    #[cfg(unix)]
    pub fn of(path: &Path) -> FileToolIdentity {
        super::filetools_identity_linux::identity(path)
    }

    #[cfg(not(unix))]
    pub fn of(path: &Path) -> FileToolIdentity {
        super::filetools_identity_other::identity(path)
    }

    /// The identity line for a tool result.
    pub fn line(&self, path: &Path) -> String {
        match (self.uid, self.gid, self.mode) {
            (Some(u), Some(g), Some(m)) => format!(
                "{} uid:{u} gid:{g} mode {:o}",
                path.display(),
                m & 0o777
            ),
            _ => format!("{} (identity unavailable)", path.display()),
        }
    }
}
