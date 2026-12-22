//! rtools umbrella facade.
//!
//! One in-process entry point for the whole suite: every category crate
//! (`rtools-<cat>`) plus the core graph/ingest engine. A host process (the
//! romacode server, a CLI, a test) can resolve a tool id, list the roster, run
//! a tool and read its JSONL ops back as a string — no subprocess, no temp
//! files.
//!
//! ```no_run
//! let ops = rtools::run_capture(
//!     "rc-dnsresolve",
//!     "ENG-1",
//!     &["--target".to_string(), "example.com".to_string()],
//! )
//! .unwrap();
//! ```
//!
//! Capture works through [`rtools_core::capture::with_capture`]: the tool's
//! `open_out(None | "-")` returns a thread-local sink, so the ops land in the
//! returned string instead of the host's stdout. A tool handed an explicit
//! `-o path` still writes that file.

#![allow(dead_code, unused_imports, unused_variables)]

pub use rtools_core;

/// One category: id, roster, and the `run` that dispatches its tool ids.
pub struct Category {
    /// Category short name (also its binary name): `rc`, `ns`, `wb`, …
    pub id: &'static str,
    /// Human-readable category title.
    pub title: &'static str,
    /// `(tool id, purpose, classic equivalent)` roster rows.
    pub tools: &'static [(&'static str, &'static str, &'static str)],
    /// Run one tool id of this category.
    pub run: fn(&str, &str, &Option<String>, &[String]) -> std::io::Result<()>,
}

/// All 21 category crates, in CAT 01..CAT 21 order.
pub static CATEGORIES: &[Category] = &[
    Category { id: "rc", title: "Recon & OSINT", tools: rtools_rc::TOOLS, run: rtools_rc::run },
    Category { id: "ns", title: "Network Scanning & Service Discovery", tools: rtools_ns::TOOLS, run: rtools_ns::run },
    Category { id: "wb", title: "Web Application Testing", tools: rtools_wb::TOOLS, run: rtools_wb::run },
    Category { id: "ap", title: "API & Protocol Security", tools: rtools_ap::TOOLS, run: rtools_ap::run },
    Category { id: "pr", title: "Proxy, Traffic & Interception", tools: rtools_pr::TOOLS, run: rtools_pr::run },
    Category { id: "db", title: "Database & Data Store Security", tools: rtools_db::TOOLS, run: rtools_db::run },
    Category { id: "ad", title: "Active Directory & Windows", tools: rtools_ad::TOOLS, run: rtools_ad::run },
    Category { id: "cl", title: "Cloud, Containers & CI/CD", tools: rtools_cl::TOOLS, run: rtools_cl::run },
    Category { id: "mb", title: "Mobile & Desktop", tools: rtools_mb::TOOLS, run: rtools_mb::run },
    Category { id: "wf", title: "Wireless & RF", tools: rtools_wf::TOOLS, run: rtools_wf::run },
    Category { id: "ot", title: "IoT, OT & ICS", tools: rtools_ot::TOOLS, run: rtools_ot::run },
    Category { id: "cx", title: "Casino, Gaming & Gambling", tools: rtools_cx::TOOLS, run: rtools_cx::run },
    Category { id: "bc", title: "Crypto, Blockchain & Web3", tools: rtools_bc::TOOLS, run: rtools_bc::run },
    Category { id: "ai", title: "AI, LLM & Agentic Systems", tools: rtools_ai::TOOLS, run: rtools_ai::run },
    Category { id: "ex", title: "Exploitation & Fuzzing", tools: rtools_ex::TOOLS, run: rtools_ex::run },
    Category { id: "pe", title: "Post-Exploitation & C2", tools: rtools_pe::TOOLS, run: rtools_pe::run },
    Category { id: "ev", title: "Evasion, OPSEC & Detection Validation", tools: rtools_ev::TOOLS, run: rtools_ev::run },
    Category { id: "fx", title: "Forensics & Incident Response", tools: rtools_fx::TOOLS, run: rtools_fx::run },
    Category { id: "ma", title: "Malware Analysis", tools: rtools_ma::TOOLS, run: rtools_ma::run },
    Category { id: "pw", title: "Passwords & Cracking", tools: rtools_pw::TOOLS, run: rtools_pw::run },
    Category { id: "se", title: "Social Engineering & Physical", tools: rtools_se::TOOLS, run: rtools_se::run },
];

/// CAT 22 — the graph/reporting tools served by the `rtools` core binary.
pub static CORE_TOOLS: &[(&str, &str, &str)] = rtools_core::cat22_roster::TOOLS;

/// The category that owns a tool id. `rtools-*` ids belong to the core (CAT 22);
/// everything else takes the prefix before the first `-`.
pub fn category_of(tool: &str) -> Option<&'static Category> {
    if tool.starts_with("rtools-") {
        return None; // core CAT 22 tools, run through `run_core`
    }
    let prefix = tool.split('-').next().unwrap_or("");
    CATEGORIES.iter().find(|c| c.id == prefix)
}

/// Every tool id in the suite (21 categories + CAT 22 core), deduped.
pub fn all_tool_ids() -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = Vec::new();
    for c in CATEGORIES {
        for (id, _, _) in c.tools {
            ids.push(id);
        }
    }
    for (id, _, _) in CORE_TOOLS {
        ids.push(id);
    }
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Is this a known tool id?
pub fn is_tool(tool: &str) -> bool {
    all_tool_ids().contains(&tool)
}

/// Run a tool, writing its JSONL ops to `out` (`None`/`-` = the host's stdout).
pub fn run_tool(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    if tool.starts_with("rtools-") {
        return rtools_core::cat22_impl::run_tool(tool, eng, out, rest);
    }
    match category_of(tool) {
        Some(cat) => (cat.run)(tool, eng, out, rest),
        None => {
            let mut w = rtools_core::open_out(out)?;
            rtools_core::usage(
                &mut w,
                tool,
                &format!("(unknown tool id; prefixes: {})", category_prefixes()),
            )
        }
    }
}

/// Comma-joined category prefixes, for usage notes.
pub fn category_prefixes() -> String {
    CATEGORIES.iter().map(|c| c.id).collect::<Vec<_>>().join(", ")
}

/// Run a tool and return its JSONL ops as a string, without touching stdout.
pub fn run_capture(tool: &str, eng: &str, rest: &[String]) -> std::io::Result<String> {
    rtools_core::capture::with_capture(|| run_tool(tool, eng, &None, rest))
}

/// Merge JSONL fragment text into one engagement graph document (pretty JSON),
/// exactly as `rtools ingest` does. Enforces the evidence law: a finding that
/// references a missing evidence node is recorded in the graph's `warnings`
/// instead of being merged silently.
pub fn ingest(fragments: &str) -> Result<String, rtools_core::IngestError> {
    let mut graph = rtools_core::Graph::new();
    graph.ingest_reader(&mut fragments.as_bytes())?;
    graph.to_json().map_err(rtools_core::IngestError::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_covers_21_categories() {
        assert_eq!(CATEGORIES.len(), 21);
        let ids = all_tool_ids();
        assert!(ids.len() > 700, "expected the full roster, got {}", ids.len());
        assert!(ids.contains(&"rc-dnsresolve"));
        assert!(ids.contains(&"rtools-report-pro"));
    }

    #[test]
    fn capture_runs_a_tool_in_process() {
        let ops = run_capture(
            "pr-logparse",
            "ENG-1",
            &["--file".to_string(), "/nonexistent-rtools-probe.log".to_string()],
        )
        .unwrap();
        assert!(ops.contains("\"op\":\"meta\""), "ops: {ops:?}");
        assert!(ops.contains("pr-logparse"), "ops: {ops:?}");
        for line in ops.lines() {
            let v: serde_json::Value = serde_json::from_str(line).expect("each line is a JSON op");
            assert!(v.get("op").is_some());
        }
    }

    #[test]
    fn unknown_tool_yields_usage_note() {
        let ops = run_capture("zz-nope", "ENG-1", &[]).unwrap();
        assert!(ops.contains("unknown tool id"), "ops: {ops:?}");
    }
}
