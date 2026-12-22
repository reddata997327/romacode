//! Build identity (Roma: server/buildinfo.rs).

pub static BUILD_VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();
pub static BUILD_COMMIT: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub fn set_build_info(version: &str, commit: &str) {
    let _ = BUILD_VERSION.set(version.to_string());
    let _ = BUILD_COMMIT.set(commit.to_string());
}

/// CurrentBuildInfo mirrors Go currentBuildInfo with rustc where Go reported
/// runtime.Version().
pub fn current_build_info() -> romacode_server::json::J {
    romacode_server::json::o(vec![
        (
            "version",
            romacode_server::json::s(
                BUILD_VERSION
                    .get()
                    .cloned()
                    .unwrap_or_else(|| romacode_server::VERSION.into())
                    .as_str(),
            ),
        ),
        (
            "commit",
            romacode_server::json::s(BUILD_COMMIT.get().cloned().unwrap_or_default().as_str()),
        ),
        (
            "rust_version",
            romacode_server::json::s(option_env!("RUSTC_VERSION").unwrap_or("rustc")),
        ),
    ])
}

/// GET /api/health — build identity + engine state.
pub fn health(srv: &super::Server) -> romacode_server::json::J {
    let running = srv
        .manager
        .engine
        .lock()
        .map(|e| e.is_running())
        .unwrap_or(false);
    romacode_server::json::o(vec![
        (
            "version",
            romacode_server::json::s(
                BUILD_VERSION
                    .get()
                    .cloned()
                    .unwrap_or_else(|| romacode_server::VERSION.into())
                    .as_str(),
            ),
        ),
        ("rust_version", romacode_server::json::s(option_env!("RUSTC_VERSION").unwrap_or("rustc"))),
        ("engine_running", romacode_server::json::b(running)),
        ("started_at", romacode_server::json::n(srv.manager.started)),
    ])
}
