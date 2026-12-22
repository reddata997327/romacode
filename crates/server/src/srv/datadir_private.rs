//! Private data directory (Roma: server/datadir_private.rs +
//! datadir_private_unix/other, merged): create the engine state directory
//! with owner-only permissions on unix.

/// The engine state dir: `<state>/engine`, created 0700 on unix.
pub fn ensure_private(dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    Ok(dir.to_path_buf())
}
