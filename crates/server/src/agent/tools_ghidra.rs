//! Ghidra symbol filter: reads an exported symbol listing from the workspace
//! (one `name addr size` line per symbol, or CSV) and returns the lines that
//! match the filter substring (Roma: agent/tools_ghidra.go,
//! ghidraMaxFilterBytes = 256).

use super::filetools;
use super::runinfo::trunc;

pub const GHIDRA_MAX_FILTER_BYTES: usize = 256;

/// Symbols filters one listing file; the filter is capped and the output is
/// capped at 200 lines.
pub fn symbols(path: &std::path::Path, filter: &str) -> Result<String, String> {
    let text = filetools::read(path)?;
    let filter: String = filter.chars().take(GHIDRA_MAX_FILTER_BYTES).collect();
    let mut hits = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if hits.len() >= 200 {
            break;
        }
        if filter.is_empty() || line.contains(&filter) {
            hits.push(format!("{}: {}", i + 1, trunc(line, 160)));
        }
    }
    if hits.is_empty() {
        Ok(format!("no symbols match {:?}", filter))
    } else {
        Ok(format!(
            "{} symbol(s) matching {:?}:\n{}",
            hits.len(),
            filter,
            hits.join("\n")
        ))
    }
}
