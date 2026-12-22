//! Scan ingest: parse scanner output files (nmap / nuclei / httpx / ffuf,
//! JSON or JSONL best-effort) into notable facts for the run
//! (Roma: agent/scan_ingest.go; caps scanNotableMax = 20, scanMaxItems = 50000).

use super::filetools;
use super::runinfo::trunc;
use crate::json::{self, J};

pub const SCAN_NOTABLE_MAX: usize = 20;
pub const SCAN_MAX_ITEMS: usize = 50_000;

/// Ingest one scan output file: detect the format, pull the notable rows,
/// record them as facts, return the summary text for the tool result.
pub fn ingest(session: &str, path: &std::path::Path, kind: &str) -> Result<String, String> {
    let text = filetools::read(path)?;
    let kind = if kind.is_empty() {
        detect(path, &text)
    } else {
        kind.to_string()
    };
    let notable = match kind.as_str() {
        "nuclei" => from_nuclei(&text),
        "httpx" => from_httpx(&text),
        "nmap" => from_nmap(&text),
        "ffuf" => from_ffuf(&text),
        _ => vec![format!("unknown scan format for {}", path.display())],
    };
    let mut lines = Vec::new();
    for (i, row) in notable.iter().take(SCAN_NOTABLE_MAX).enumerate() {
        let id = super::goals::add_fact(session, &trunc(row, 500), &format!("scan:{kind}"));
        lines.push(format!("[{i}] fact #{id}: {row}"));
    }
    let skipped = notable.len().saturating_sub(SCAN_NOTABLE_MAX);
    if skipped > 0 {
        lines.push(format!("(+{skipped} more capped at {SCAN_NOTABLE_MAX})"));
    }
    Ok(if lines.is_empty() {
        format!("ingested {} ({kind}): nothing notable", path.display())
    } else {
        format!("ingested {} ({kind}):\n{}", path.display(), lines.join("\n"))
    })
}

/// Best-effort format detection from the file name and first bytes.
fn detect(path: &std::path::Path, text: &str) -> String {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if name.contains("nuclei") {
        "nuclei".into()
    } else if name.contains("httpx") {
        "httpx".into()
    } else if name.contains("nmap") {
        "nmap".into()
    } else if name.contains("ffuf") {
        "ffuf".into()
    } else if text.trim_start().starts_with('[') || text.trim_start().starts_with('{') {
        "nuclei".into()
    } else {
        "unknown".into()
    }
}

fn each_line_json(text: &str) -> Vec<J> {
    text.lines()
        .take(SCAN_MAX_ITEMS)
        .filter_map(|l| json::parse(l.trim()).ok())
        .collect()
}

fn from_nuclei(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    // nuclei JSONL rows carry templateID / info.severity / matched-at
    for row in each_line_json(text) {
        let template = row.get("templateID").and_then(|v| v.as_str()).unwrap_or("");
        let matched = row.get("matched-at").and_then(|v| v.as_str()).unwrap_or("");
        let severity = row
            .get("info")
            .and_then(|i| i.get("severity"))
            .and_then(|v| v.as_str())
            .unwrap_or("info");
        if template.is_empty() && matched.is_empty() {
            continue;
        }
        out.push(format!("[{severity}] {template} matched {matched}"));
    }
    if out.is_empty() {
        // plain nuclei text output: `severity id url`
        for line in text.lines().take(SCAN_MAX_ITEMS) {
            if line.trim().is_empty() {
                continue;
            }
            out.push(trunc(line, 200));
        }
    }
    out
}

fn from_httpx(text: &str) -> Vec<String> {
    each_line_json(text)
        .iter()
        .map(|row| {
            let url = row.get("url").and_then(|v| v.as_str()).unwrap_or("");
            let status = row.get("status_code").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let title = row.get("title").and_then(|v| v.as_str()).unwrap_or("");
            format!("httpx {status} {url} {title}")
        })
        .collect()
}

fn from_nmap(text: &str) -> Vec<String> {
    // the plain grepable output: `host: ports/open/tcp//svc//desc/`
    let mut out = Vec::new();
    for line in text.lines().take(SCAN_MAX_ITEMS) {
        if line.starts_with("Host:") {
            out.push(trunc(line.trim(), 240));
        }
    }
    if out.is_empty() {
        // nmap XML: one line per port record
        for line in text.lines().take(SCAN_MAX_ITEMS) {
            if line.contains("<port ") && line.contains("state=") {
                out.push(trunc(line.trim(), 240));
            }
        }
    }
    out
}

fn from_ffuf(text: &str) -> Vec<String> {
    let parsed = json::parse(text.trim()).ok();
    let mut out = Vec::new();
    if let Some(results) = parsed
        .as_ref()
        .and_then(|p| p.get("results"))
        .and_then(|r| r.as_arr())
    {
        for row in results.iter().take(SCAN_MAX_ITEMS) {
            let url = row.get("url").and_then(|v| v.as_str()).unwrap_or("");
            let status = row.get("status").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let length = row.get("length").and_then(|v| v.as_f64()).unwrap_or(0.0);
            out.push(format!("ffuf {status} {url} ({length} bytes)"));
        }
    }
    out
}
