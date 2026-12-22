//! Governed fetch: the engine's HTTP read, delegated to roma's builtin
//! `webfetch` tool (no duplicate HTTP stack) with the engine's own caps
//! (Roma: agent/webfetch.go). Only http(s) URLs; the body is returned as
//! the tool renders it.

use crate::json::{self, J};

/// Fetch one URL through roma's webfetch builtin.
pub fn fetch(state: &std::sync::Arc<crate::AppState>, session_id: &str, directory: &str, url: &str) -> Result<String, String> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("fetch: only http/https URLs".into());
    }
    let call = crate::tools::Call {
        id: crate::json::id("call"),
        name: "webfetch".to_string(),
        input: json::o(vec![
            ("url", json::s(url)),
            ("maxChars", json::n(8000.0)),
        ]),
    };
    let cx = crate::mcp::ToolCx {
        state,
        session_id,
        directory,
    };
    crate::tools::execute(&call, &cx)
}

/// FetchArgs builds the tool-call input for a fetch (used by the workers).
pub fn fetch_args(url: &str) -> J {
    json::o(vec![("url", json::s(url))])
}
