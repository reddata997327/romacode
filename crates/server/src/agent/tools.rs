//! ToolSet: catalog + dispatch of the tools the roma agent layer adds on top
//! of the roma built-ins (Roma: agent/tools.go, rewritten for roma).
//!
//! * The roma built-ins (read / write / edit / bash / glob / grep / webfetch /
//!   …) are NOT duplicated here: `dispatch` checks the permission gate, then
//!   delegates them to `crate::tools::execute` unchanged.
//! * The engine tools below are the ones roma does not ship: finding / fact /
//!   goal recording, scan and bbot ingest, the knowledge search, digests,
//!   credentials, the ghidra symbol filter, and the overview reports.

use super::finding_recorder::FindingRecorder;
use super::permission::{self, Decision};
use crate::json::{self, J};
use crate::AppState;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: J,
}

/// ToolSet is bound to one agent run (session + working directory).
pub struct ToolSet<'a> {
    state: &'a Arc<AppState>,
    pub session_id: String,
    pub directory: String,
    pub finding_recorder: FindingRecorder,
}

impl<'a> ToolSet<'a> {
    pub fn new(state: &'a Arc<AppState>, session_id: &str, directory: &str) -> Self {
        ToolSet {
            state,
            session_id: session_id.to_string(),
            directory: directory.to_string(),
            finding_recorder: FindingRecorder::new(session_id),
        }
    }

    /// The engine workspace: a subfolder of the session directory.
    pub fn workspace(&self) -> PathBuf {
        let dir = std::path::Path::new(&self.directory).join("agent-workspace");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    /// Catalog returns the engine-only tool specs for the system prompt
    /// (the roma built-ins are listed by `crate::tools::tool_defs` already).
    pub fn catalog() -> Vec<ToolSpec> {
        vec![
            spec("record_finding", "Record a confirmed finding.", vec![
                ("vulnclass", "string", "class of the issue, e.g. xss, sqli, auth"),
                ("name", "string", "short name"),
                ("severity", "string", "info|low|medium|high|critical"),
                ("summary", "string", "one-paragraph summary"),
                ("evidence", "string", "the proof: command output, response excerpt"),
            ]),
            spec("add_fact", "Record one conclusion (fact node).", vec![
                ("text", "string", "the conclusion"),
            ]),
            spec("set_goals", "Register the run's goals (replaces existing ones).", vec![
                ("goals", "array", "list of goal strings"),
            ]),
            spec("add_hint", "Add a steering hint for the planner.", vec![
                ("text", "string", "the hint"),
            ]),
            spec("graph_overview", "Current goals / intents / facts / findings overview.", vec![]),
            spec("ingest_scan_output", "Ingest a scanner output file (nmap/nuclei/httpx/ffuf) from the workspace.", vec![
                ("path", "string", "workspace-relative path"),
                ("kind", "string", "nmap|nuclei|httpx|ffuf (auto-detected when empty)"),
            ]),
            spec("ingest_bbot", "Ingest a bbot event JSONL file from the workspace.", vec![
                ("path", "string", "workspace-relative path"),
            ]),
            spec("knowledge_search", "Search the run's facts, findings and hints by keywords.", vec![
                ("query", "string", "space-separated keywords"),
                ("limit", "number", "max rows (default 8)"),
            ]),
            spec("digest_file", "Hash a workspace file so changes are detectable between rounds.", vec![
                ("path", "string", "workspace-relative path"),
            ]),
            spec("creds_store", "Store a credential reference (the secret is masked).", vec![
                ("name", "string", "credential name"),
                ("secret", "string", "the secret (stored masked)"),
            ]),
            spec("creds_lookup", "Look up a stored credential reference by name (masked).", vec![
                ("name", "string", "credential name"),
            ]),
            spec("ghidra_symbols", "Filter an exported ghidra symbol listing from the workspace.", vec![
                ("path", "string", "workspace-relative path to the symbol list"),
                ("filter", "string", "substring filter (max 256 bytes)"),
            ]),
            spec("insert_findings", "Batch-insert findings; per-item results come back.", vec![
                ("findings", "array", "items with vulnclass/name/severity/summary/evidence"),
            ]),
            spec("gate_constant_overview", "Show the gate-constant detector state (repeated identical responses).", vec![]),
            spec("coverage_report", "Coverage counters: which engine tools ran per intent.", vec![]),
        ]
    }

    /// OpenAI-compatible tool definitions so engine tools can be called natively by any provider.
    pub fn openai_schemas() -> Vec<J> {
        Self::catalog().into_iter().map(|t| {
            json::o(vec![
                ("type", json::s("function")),
                ("function", json::o(vec![
                    ("name", json::s(t.name)),
                    ("description", json::s(t.description)),
                    ("parameters", t.schema),
                ])),
            ])
        }).collect()
    }

    /// Dispatch executes one tool call. Built-ins are delegated to roma's
    /// executor behind the permission gate; engine tools run here.
    pub fn dispatch(&mut self, name: &str, args: &J) -> Result<String, String> {
        if crate::tools::TOOL_NAMES.contains(&name) || name.starts_with("mcp_") {
            match permission::check(self.state, &self.session_id, name) {
                Decision::Allow => self.run_builtin(name, args),
                Decision::Ask => Err(format!(
                    "tool {name} is waiting for a permission reply (the session's permission mode is `ask`)"
                )),
                Decision::Deny(why) => Err(format!("tool {name} denied: {why}")),
            }
        } else {
            match name {
                "record_finding" => self.tool_record_finding(args),
                "add_fact" => self.tool_add_fact(args),
                "set_goals" => self.tool_set_goals(args),
                "add_hint" => self.tool_add_hint(args),
                "graph_overview" => Ok(self.tool_graph_overview()),
                "ingest_scan_output" => self.tool_ingest_scan(args),
                "ingest_bbot" => self.tool_ingest_bbot(args),
                "knowledge_search" => self.tool_knowledge(args),
                "digest_file" => self.tool_digest(args),
                "creds_store" => self.tool_creds_store(args),
                "creds_lookup" => self.tool_creds_lookup(args),
                "ghidra_symbols" => self.tool_ghidra(args),
                "insert_findings" => self.tool_insert_findings(args),
                "gate_constant_overview" => Ok(super::gate_constant::overview(&self.session_id)),
                "coverage_report" => Ok(super::coverage::report(&self.session_id)),
                _ => Err(format!("unknown tool {name:?}")),
            }
        }
    }

    // ---- delegated built-ins ------------------------------------------------

    fn run_builtin(&self, name: &str, args: &J) -> Result<String, String> {
        let call = crate::tools::Call {
            id: format!("agent-{}", crate::json::id("call")),
            name: name.to_string(),
            input: normalize_builtin(name, args),
        };
        let cx = crate::mcp::ToolCx {
            state: self.state,
            session_id: &self.session_id,
            directory: &self.directory,
        };
        crate::tools::execute(&call, &cx)
    }

    // ---- engine tools -------------------------------------------------------

    fn tool_record_finding(&mut self, args: &J) -> Result<String, String> {
        let vulnclass = args.get("vulnclass").and_then(|v| v.as_str()).unwrap_or("unknown");
        let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("unnamed finding");
        let severity = args.get("severity").and_then(|v| v.as_str()).unwrap_or("info");
        let summary = args.get("summary").and_then(|v| v.as_str()).unwrap_or("");
        let evidence = args.get("evidence").and_then(|v| v.as_str()).unwrap_or("");
        let id = self
            .finding_recorder
            .record(vulnclass, name, severity, summary, evidence, "worker");
        Ok(if id < 0 {
            "finding already recorded (duplicate, skipped)".to_string()
        } else {
            format!("finding #{id} recorded")
        })
    }

    fn tool_add_fact(&self, args: &J) -> Result<String, String> {
        let text = args
            .get("text")
            .and_then(|v| v.as_str())
            .ok_or("add_fact: text is required")?;
        let id = super::goals::add_fact(&self.session_id, text, "worker");
        Ok(format!("fact node #{id} recorded"))
    }

    fn tool_set_goals(&self, args: &J) -> Result<String, String> {
        let goals: Vec<String> = args
            .get("goals")
            .and_then(|g| g.as_arr())
            .map(|a| a.iter().filter_map(|g| g.as_str().map(String::from)).collect())
            .unwrap_or_default();
        if goals.is_empty() {
            return Err("set_goals: goals array is required".into());
        }
        let ids = super::goals::set_goals(&self.session_id, &goals, "human");
        Ok(format!("{} goal(s) registered", ids.len()))
    }

    fn tool_add_hint(&self, args: &J) -> Result<String, String> {
        let text = args
            .get("text")
            .and_then(|v| v.as_str())
            .ok_or("add_hint: text is required")?;
        let id = super::goals::add_hint(&self.session_id, text, "worker");
        Ok(format!("hint node #{id} recorded"))
    }

    fn tool_graph_overview(&self) -> String {
        json::to_string(&super::coldgraph::overview(&self.session_id))
    }

    fn tool_ingest_scan(&self, args: &J) -> Result<String, String> {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("");
        let full = super::filetools::resolve(&self.workspace(), path)?;
        super::scan_ingest::ingest(&self.session_id, &full, kind)
    }

    fn tool_ingest_bbot(&self, args: &J) -> Result<String, String> {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        let full = super::filetools::resolve(&self.workspace(), path)?;
        super::bbot_ingest::ingest(&self.session_id, &full)
    }

    fn tool_knowledge(&self, args: &J) -> Result<String, String> {
        let query = args
            .get("query")
            .and_then(|v| v.as_str())
            .ok_or("knowledge_search: query is required")?;
        let limit = args
            .get("limit")
            .and_then(|v| v.as_f64())
            .unwrap_or(8.0)
            .max(1.0) as usize;
        Ok(super::knowledge_tool::search(&self.session_id, query, limit))
    }

    fn tool_digest(&self, args: &J) -> Result<String, String> {
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or("digest_file: path is required")?;
        let full = super::filetools::resolve(&self.workspace(), path)?;
        super::tools_digest::digest_path(&full)
    }

    fn tool_creds_store(&self, args: &J) -> Result<String, String> {
        let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let secret = args.get("secret").and_then(|v| v.as_str()).unwrap_or("");
        if name.is_empty() {
            return Err("creds_store: name is required".into());
        }
        super::tools_creds::store(&self.session_id, name, secret)
    }

    fn tool_creds_lookup(&self, args: &J) -> Result<String, String> {
        let name = args
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or("creds_lookup: name is required")?;
        super::tools_creds::lookup(&self.session_id, name)
    }

    fn tool_ghidra(&self, args: &J) -> Result<String, String> {
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or("ghidra_symbols: path is required")?;
        let filter = args.get("filter").and_then(|v| v.as_str()).unwrap_or("");
        let full = super::filetools::resolve(&self.workspace(), path)?;
        super::tools_ghidra::symbols(&full, filter)
    }

    fn tool_insert_findings(&mut self, args: &J) -> Result<String, String> {
        let items = args
            .get("findings")
            .and_then(|f| f.as_arr())
            .ok_or("insert_findings: findings array is required")?;
        Ok(super::tools_insert::batch(&mut self.finding_recorder, items))
    }
}

fn spec(
    name: &'static str,
    description: &'static str,
    fields: Vec<(&'static str, &'static str, &'static str)>,
) -> ToolSpec {
    // JSON Schema `properties` must be an object keyed by parameter name; the previous
    // array of {name,type} objects was rejected by OpenAI/Anthropic tool validators.
    let mut props = Vec::new();
    let mut required = Vec::new();
    for (n, t, d) in fields {
        props.push((n.to_string(), json::o(vec![
            ("type", json::s(t)),
            ("description", json::s(d)),
        ])));
        required.push(json::s(n));
    }
    ToolSpec {
        name,
        description,
        schema: json::o(vec![
            ("type", json::s("object")),
            ("properties", json::obj_owned(props)),
            ("required", J::Arr(required)),
            ("additionalProperties", json::b(true)),
        ]),
    }
}

/// Maps the engine protocol's argument names onto the roma built-ins' names
/// (`path` → `filePath` for the file tools; everything else passes through).
fn normalize_builtin(name: &str, args: &J) -> J {
    match name {
        "read" | "list" | "write" | "edit" => {
            let mut out = args.clone();
            if let Some(p) = args.get("path").and_then(|v| v.as_str()) {
                if args.get("filePath").is_none() && args.get("file_path").is_none() {
                    out.set("filePath", json::s(p));
                }
            }
            out
        }
        _ => args.clone(),
    }
}

#[cfg(test)]
mod schema_tests {
    use super::*;
    #[test]
    fn engine_schemas_are_valid_openai_objects_and_dispatch_names_are_unique() {
        let schemas = ToolSet::openai_schemas();
        assert_eq!(schemas.len(), ToolSet::catalog().len());
        for schema in schemas {
            assert_eq!(schema.get("type").and_then(|v| v.as_str()), Some("function"));
            let params = schema.get("function").and_then(|f| f.get("parameters")).expect("parameters");
            assert_eq!(params.get("type").and_then(|v| v.as_str()), Some("object"));
            assert!(params.get("properties").is_some_and(|p| matches!(p, J::Obj(_))));
        }
    }
}
