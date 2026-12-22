//! Scan ingest tool: the `ingest_scan_output` wrapper
//! (Roma: agent/scan_ingest_tool.go).

use super::tools::ToolSet;

/// The tool name in the engine catalog.
pub const NAME: &str = "ingest_scan_output";

/// Run the tool for one workspace-relative path (auto-detected format).
pub fn run(tools: &ToolSet, path: &str, kind: &str) -> Result<String, String> {
    let full = super::filetools::resolve(&tools.workspace(), path)?;
    super::scan_ingest::ingest(&tools.session_id, &full, kind)
}
