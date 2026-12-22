//! Platform tools (Roma: server/platform_tools.rs): the tool names the
//! platform itself provides to every run (the roma built-ins), listed for
//! the engine's capability document.
//!
//! The list is derived from the one tool catalog (`crate::tools::TOOL_NAMES`)
//! so the names cannot drift out of sync — the `mcp_*` and `memory_*`
//! management tools are platform plumbing, not run tools, and are excluded.
//! (The hardcoded copy that used to sit here is removed with the merge.)

pub fn doc() -> romacode_server::json::J {
    let platform_tools: Vec<romacode_server::json::J> = crate::tools::TOOL_NAMES
        .iter()
        .filter(|t| !t.starts_with("mcp_") && !t.starts_with("memory_"))
        .map(|t| romacode_server::json::s(t))
        .collect();
    romacode_server::json::o(vec![
        ("platform_tools", romacode_server::json::J::Arr(platform_tools)),
        ("engine_tools", romacode_server::json::n(romacode_server::agent::tools::ToolSet::catalog().len() as f64)),
    ])
}
