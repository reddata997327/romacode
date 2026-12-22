//! bbot ingest tool: the `ingest_bbot` wrapper (Roma: agent/bbot_ingest_tool.go).
//! The tool resolves the workspace path and delegates to `bbot_ingest`.

use super::tools::ToolSet;

/// The tool name in the engine catalog.
pub const NAME: &str = "ingest_bbot";

/// Run the tool for one workspace-relative path.
pub fn run(tools: &ToolSet, path: &str) -> Result<String, String> {
    let full = super::filetools::resolve(&tools.workspace(), path)?;
    super::bbot_ingest::ingest(&tools.session_id, &full)
}
