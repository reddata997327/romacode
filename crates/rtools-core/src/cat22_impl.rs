//! cat22_impl — real implementations of the CAT 22 Graph & Reporting tools.
//! These run inside the `rtools` binary via `Cmd::Other`.

use std::io::{self, Write};

use crate::graphx::{self, Graph};
use crate::netx::iso_now;
use crate::textx::sha256_hex;
use crate::jsonl::emit_finding;
use crate::util::{arg, start_tool, usage};

fn note(w: &mut Box<dyn Write>, id: &str, note: &str) -> io::Result<()> {
    crate::jsonl::emit_node(w, id, crate::model::NodeKind::Note, serde_json::json!({"note": note}))
}

fn js(w: &mut Box<dyn Write>, id: &str, kind: crate::model::NodeKind, attrs: serde_json::Value) -> io::Result<()> {
    crate::jsonl::emit_node(w, id, kind, attrs)
}

/// The 21 category binary prefixes (`rc-`, `ns-`, ...). A playbook step whose
/// prefix is one of these (or a CAT 22 id) counts as a registered suite tool.
pub static CATEGORY_PREFIXES: &[&str] = &[
    "rc", "ns", "wb", "ap", "pr", "db", "ad", "cl", "mb", "wf", "ot", "cx",
    "bc", "ai", "ex", "pe", "ev", "fx", "ma", "pw", "se",
];

static CAT22_IDS: &[&str] = &[
    "rtools-diff","rtools-merge","rtools-rank","rtools-crownjewel","rtools-blastradius",
    "rtools-hypothesis","rtools-watch","rtools-report-pro","rtools-compliance-map",
    "rtools-evidence-pack","rtools-retest-track","rtools-exec-brief","rtools-kb",
    "rtools-handoff","rtools-timeline","rtools-playbook-run","rtools-llm-context",
];

pub fn run_tool(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    match tool {
        "rtools-diff" => diff(eng, out, rest),
        "rtools-merge" => merge(eng, out, rest),
        "rtools-rank" => rank(eng, out, rest),
        "rtools-crownjewel" => crownjewel(eng, out, rest),
        "rtools-blastradius" => blastradius(eng, out, rest),
        "rtools-hypothesis" => hypothesis(eng, out, rest),
        "rtools-watch" => watch(eng, out, rest),
        "rtools-report-pro" => report_pro(eng, out, rest),
        "rtools-compliance-map" => compliance_map(eng, out, rest),
        "rtools-evidence-pack" => evidence_pack(eng, out, rest),
        "rtools-retest-track" => retest_track(eng, out, rest),
        "rtools-exec-brief" => exec_brief(eng, out, rest),
        "rtools-kb" => kb(eng, out, rest),
        "rtools-handoff" => handoff(eng, out, rest),
        "rtools-timeline" => timeline(eng, out, rest),
        "rtools-playbook-run" => playbook_run(eng, out, rest),
        "rtools-llm-context" => llm_context(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            usage(&mut w, tool, "(unknown CAT 22 id; run `rtools list`)")
        }
    }
}

// ---------- diff ----------

fn diff(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-diff", eng)?;
    let (Some(a), Some(b)) = (arg(rest, "a"), arg(rest, "b")) else {
        return usage(&mut w, "rtools-diff", "--a graph-a.json --b graph-b.json");
    };
    let ga = match Graph::load(&a) { Ok(g) => g, Err(e) => return note(&mut w, "note:diff:error", &format!("load {a}: {e}")) };
    let gb = match Graph::load(&b) { Ok(g) => g, Err(e) => return note(&mut w, "note:diff:error", &format!("load {b}: {e}")) };
    let (an, rn, ae, re) = ga.diff(&gb);
    let id = format!("note:diff:{eng}");
    js(&mut w, &id, crate::model::NodeKind::Note, serde_json::json!({
        "added_nodes": an.len(), "removed_nodes": rn.len(),
        "added_edges": ae.len(), "removed_edges": re.len(),
        "added_node_ids": an.iter().take(50).collect::<Vec<_>>(),
        "removed_node_ids": rn.iter().take(50).collect::<Vec<_>>(),
        "added_edge_ops": ae.iter().take(50).collect::<Vec<_>>(),
        "removed_edge_ops": re.iter().take(50).collect::<Vec<_>>(),
    }))?;
    if !an.is_empty() || !ae.is_empty() {
        emit_finding(&mut w, &format!("finding:diff:{eng}"), "graph drift detected between runs",
            Some("info"), &format!("evidence:diff:{eng}"),
            serde_json::json!({"added_nodes": an.len(), "added_edges": ae.len()}),
            serde_json::json!({"a": a, "b": b, "at": iso_now()}))?;
    }
    Ok(())
}

// ---------- merge ----------

fn merge(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-merge", eng)?;
    let files: Vec<String> = crate::util::arg_pos(rest);
    if files.is_empty() {
        return usage(&mut w, "rtools-merge", "--file a.json --file b.json (or positional paths)");
    }
    let mut merged = Graph::default();
    let mut attested = Vec::new();
    for f in &files {
        match Graph::load(f) {
            Ok(g) => {
                let mut ids: Vec<&String> = g.nodes.keys().collect();
                ids.sort();
                let manifest = sha256_hex(ids.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("|").as_bytes());
                attested.push(serde_json::json!({"file": f, "nodes": g.nodes.len(), "edges": g.edges.len(), "node_manifest": manifest}));
                for (k, v) in g.nodes { merged.nodes.entry(k).or_insert(v); }
                merged.edges.extend(g.edges);
                for (k, v) in g.findings { merged.findings.entry(k).or_insert(v); }
            }
            Err(e) => note(&mut w, &format!("note:merge:err:{f}"), &format!("{f}: {e}"))?,
        }
    }
    let jid = format!("engagement:{eng}");
    js(&mut w, &jid, crate::model::NodeKind::Engagement, serde_json::json!({
        "op": "merge", "operators": attested, "total_nodes": merged.nodes.len(),
        "total_edges": merged.edges.len(), "at": iso_now(),
    }))?;
    for (k, v) in &merged.nodes {
        if v.get("kind").and_then(|x| x.as_str()) == Some("engagement") { continue; }
        js(&mut w, k, crate::model::NodeKind::Note, serde_json::json!({"merged_from": files, "orig": v}))?;
    }
    Ok(())
}

// ---------- rank ----------

fn rank(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-rank", eng)?;
    let Some(g) = arg(rest, "graph") else {
        return usage(&mut w, "rtools-rank", "--graph eng-1.json [--max-hops 6]");
    };
    let maxh: usize = arg(rest, "max-hops").and_then(|s| s.parse().ok()).unwrap_or(6);
    let g = match Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:rank:error", &e) };
    let targets: Vec<String> = g.nodes.iter()
        .filter(|(_, v)| matches!(v.get("kind").and_then(|k| k.as_str()), Some("datastore") | Some("credential") | Some("finding") | Some("model")))
        .map(|(k, _)| k.clone()).collect();
    let mut scored: Vec<(f64, String, Vec<String>)> = Vec::new();
    for (start, v) in g.nodes_of_kind("ip").iter().chain(g.nodes_of_kind("host").iter()) {
        let kinds: Vec<(String, u16)> = targets.iter().map(|t| (t.clone(), match t.split(':').next() {
            Some("credential") => 5, Some("datastore") => 4, Some("finding") => 3, _ => 2,
        })).collect();
        for (t, weight) in kinds {
            if start == &t { continue; }
            for path in g.paths(start, &t, maxh, 8) {
                let score = (100.0 + weight as f64 * 20.0) / path.len() as f64;
                scored.push((score, format!("{} → {}", start, t), path));
            }
        }
        let _ = v;
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    for (i, (score, pair, path)) in scored.iter().take(25).enumerate() {
        js(&mut w, &format!("note:rank:{eng}:{i}"), crate::model::NodeKind::Note, serde_json::json!({
            "rank": i + 1, "score": format!("{score:.1}"), "path": pair, "hops": path.len(), "nodes": path
        }))?;
    }
    note(&mut w, &format!("note:rank:{eng}:summary"), &format!("{} attack path(s) ranked (top {} shown)", scored.len(), scored.len().min(25)))
}

// ---------- crownjewel ----------

fn crownjewel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-crownjewel", eng)?;
    let Some(g) = arg(rest, "graph") else {
        return usage(&mut w, "rtools-crownjewel", "--graph eng-1.json");
    };
    let g = match Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:crownjewel:error", &e) };
    let kind_weight = |k: &str| match k { "datastore" => 40, "credential" => 35, "model" => 30, "finding" => 15, "service" | "endpoint" => 10, "host" => 5, _ => 2 };
    let mut jewels: Vec<(f64, String, String)> = Vec::new();
    for (id, v) in &g.nodes {
        let kind = v.get("kind").and_then(|k| k.as_str()).unwrap_or("note");
        let deg = g.edges.iter().filter(|(f, t, _)| f == id || t == id).count();
        let score = kind_weight(kind) as f64 * (1.0 + (deg as f64).ln().max(0.0));
        if deg > 0 { jewels.push((score, id.clone(), kind.to_string())); }
    }
    jewels.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    for (i, (score, id, kind)) in jewels.iter().take(20).enumerate() {
        js(&mut w, &format!("note:crownjewel:{eng}:{i}"), crate::model::NodeKind::Note,
            serde_json::json!({"rank": i + 1, "node": id, "kind": kind, "impact_score": format!("{score:.1}")}))?;
    }
    Ok(())
}

// ---------- blastradius ----------

fn blastradius(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-blastradius", eng)?;
    let (Some(g), Some(node)) = (arg(rest, "graph"), arg(rest, "node")) else {
        return usage(&mut w, "rtools-blastradius", "--graph eng-1.json --node host:example.com [--hops 3]");
    };
    let hops: usize = arg(rest, "hops").and_then(|s| s.parse().ok()).unwrap_or(3);
    let g = match Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:blastradius:error", &e) };
    let reach = g.neighborhood(&node, hops, 1);
    let mut by_kind: std::collections::BTreeMap<String, usize> = Default::default();
    for r in &reach {
        let k = g.nodes.get(r).and_then(|v| v.get("kind").and_then(|x| x.as_str())).unwrap_or("?").to_string();
        *by_kind.entry(k).or_default() += 1;
    }
    js(&mut w, &format!("note:blastradius:{eng}"), crate::model::NodeKind::Note, serde_json::json!({
        "owned": node, "hops": hops, "reachable": reach.len(), "by_kind": by_kind,
        "ids": reach.iter().take(80).collect::<Vec<_>>(),
    }))?;
    Ok(())
}

// ---------- hypothesis ledger ----------

fn hypothesis(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-hypothesis", eng)?;
    let file = arg(rest, "file").unwrap_or_else(|| format!("hypothesis-{eng}.jsonl"));
    let action = arg(rest, "action").unwrap_or_else(|| "list".into());
    let text = arg(rest, "text").unwrap_or_default();
    let hid = arg(rest, "id").unwrap_or_default();
    let mut ledger: Vec<serde_json::Value> = std::fs::read_to_string(&file).ok()
        .map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
        .unwrap_or_default();
    match action.as_str() {
        "add" => {
            if text.is_empty() { return usage(&mut w, "rtools-hypothesis", "--action add --text \"hypothesis\""); }
            let id = format!("HYP-{:03}", ledger.len() + 1);
            ledger.push(serde_json::json!({"id": id, "state": "HYP", "text": text, "eng": eng, "at": iso_now()}));
        }
        "test" | "validate" | "negate" => {
            let state = match action.as_str() { "test" => "TEST", "validate" => "VALID", _ => "NEG" };
            let mut hit = false;
            for h in &mut ledger {
                if h.get("id").and_then(|x| x.as_str()) == Some(hid.as_str()) {
                    h["state"] = serde_json::json!(state);
                    h["updated"] = serde_json::json!(iso_now());
                    hit = true;
                }
            }
            if !hit && hid.is_empty() { return usage(&mut w, "rtools-hypothesis", "--action validate --id HYP-001"); }
        }
        _ => {}
    }
    // persist
    let mut out_text = String::new();
    for h in &ledger {
        out_text.push_str(&serde_json::to_string(h).unwrap_or_default());
        out_text.push('\n');
    }
    let _ = std::fs::write(&file, &out_text);
    js(&mut w, &format!("note:hypothesis:{eng}"), crate::model::NodeKind::Note, serde_json::json!({
        "ledger": file, "count": ledger.len(), "entries": ledger
    }))?;
    Ok(())
}

// ---------- watch ----------

fn watch(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-watch", eng)?;
    let (Some(a), Some(b)) = (arg(rest, "baseline"), arg(rest, "current")) else {
        return usage(&mut w, "rtools-watch", "--baseline base.json --current now.json [--alert-on new-findings]");
    };
    let ga = match Graph::load(&a) { Ok(g) => g, Err(e) => return note(&mut w, "note:watch:error", &e) };
    let gb = match Graph::load(&b) { Ok(g) => g, Err(e) => return note(&mut w, "note:watch:error", &e) };
    let (an, rn, ae, re) = ga.diff(&gb);
    js(&mut w, &format!("note:watch:{eng}"), crate::model::NodeKind::Note, serde_json::json!({
        "new_nodes": an, "gone_nodes": rn, "new_edges": ae.len(), "removed_edges": re.len(),
        "at": iso_now(),
    }))?;
    if !an.is_empty() {
        emit_finding(&mut w, &format!("finding:watch:{eng}"), "surface changed since baseline",
            Some("low"), &format!("evidence:watch:{eng}"),
            serde_json::json!({"new_nodes": an.len()}),
            serde_json::json!({"baseline": a, "current": b}))?;
    }
    Ok(())
}

// ---------- report-pro ----------

fn report_pro(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-report-pro", eng)?;
    let Some(g) = arg(rest, "graph") else {
        return usage(&mut w, "rtools-report-pro", "--graph eng-1.json [--template exec|technical|retest] [-o report.md]");
    };
    let template = arg(rest, "template").unwrap_or_else(|| "technical".into());
    let g = match Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:report-pro:error", &e) };
    let mut findings: Vec<(u8, &serde_json::Value)> = g.findings.values()
        .map(|f| (graphx::severity_rank(f.get("severity").and_then(|s| s.as_str()).unwrap_or("info")), f))
        .collect();
    findings.sort_by(|a, b| b.0.cmp(&a.0));
    let mut md = String::new();
    match template.as_str() {
        "exec" => {
            md.push_str(&format!("# Executive Brief — {eng}\n\nDate: {}\n\n", iso_now()));
            md.push_str(&format!("This engagement recorded **{}** distinct assets and **{}** findings.\n\n", g.nodes.len(), findings.len()));
            for (_, f) in findings.iter().take(8) {
                md.push_str(&format!("- [{}] {}\n", f.get("severity").and_then(|s| s.as_str()).unwrap_or("info").to_uppercase(), f.get("title").and_then(|t| t.as_str()).unwrap_or("")));
            }
        }
        "retest" => {
            md.push_str(&format!("# Retest Tracker — {eng}\n\n"));
            for (rank, f) in &findings {
                md.push_str(&format!("{}- **[{}]** {} — state: OPEN (see rtools-retest-track)\n", if *rank >= 4 { "- [ ]" } else { "  -" },
                    f.get("severity").and_then(|s| s.as_str()).unwrap_or("info"),
                    f.get("title").and_then(|t| t.as_str()).unwrap_or("")));
            }
        }
        _ => {
            md.push_str(&format!("# Engagement Report — {eng}\n\nGenerated {}\n\n", iso_now()));
            md.push_str(&format!("## Assets ({})\n\n", g.nodes.len()));
            for (kind, _) in [("host", ()), ("ip", ()), ("endpoint", ()), ("service", ()), ("datastore", ()), ("credential", ())] {
                let n = g.nodes_of_kind(kind).len();
                if n > 0 { md.push_str(&format!("- {kind}: {n}\n")); }
            }
            md.push_str(&format!("\n## Findings ({})\n\n", findings.len()));
            for (_, f) in &findings {
                md.push_str(&format!("- **[{}]** {} _(evidence: {})_\n",
                    f.get("severity").and_then(|s| s.as_str()).unwrap_or("info"),
                    f.get("title").and_then(|t| t.as_str()).unwrap_or(""),
                    f.get("evidence").and_then(|e| e.as_str()).unwrap_or("-")));
            }
        }
    }
    let outfile = arg(rest, "out");
    if let Some(of) = outfile {
        let _ = std::fs::write(&of, &md);
        note(&mut w, &format!("note:report-pro:{eng}"), &format!("report written to {of} (template: {template})"))?;
    } else {
        note(&mut w, &format!("note:report-pro:{eng}"), &format!("report rendered (template: {template}); pass --out <file.md> to save, or see stdout via -o -"))?;
    }
    Ok(())
}

// ---------- compliance-map ----------

fn compliance_map(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-compliance-map", eng)?;
    let Some(g) = arg(rest, "graph") else {
        return usage(&mut w, "rtools-compliance-map", "--graph eng-1.json [--framework pci|gli19|gli33|owasp|iso27001|nist]");
    };
    let framework = arg(rest, "framework").unwrap_or_default().to_lowercase();
    let g = match Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:compliance-map:error", &e) };
    // keyword → control mappings
    let table: &[(&str, &[&str])] = &[
        ("tls", &["PCI-DSS 4.2.1", "PCI-DSS 4.2.1 (encryption in transit)", "NIST SC-8", "ISO A.10.2", "GLI-19 §transport"]),
        ("auth", &["PCI-DSS 8.3", "OWASP A07", "NIST IA-2", "ISO A.5.17", "GLI-33 §access"]),
        ("secret", &["PCI-DSS 8.6", "OWASP A05", "NIST SC-12", "ISO A.8.24"]),
        ("inject", &["OWASP A03", "PCI-DSS 6.2.4", "NIST SI-10"]),
        ("header", &["OWASP A05", "NIST CM-6", "ISO A.8.9"]),
        ("session", &["OWASP A07", "PCI-DSS 8.2", "NIST AC-12"]),
        ("default", &["OWASP A05", "PCI-DSS 2.1", "NIST CM-7"]),
        ("exposure", &["PCI-DSS 1.3", "OWASP A05", "NIST AC-4"]),
        ("crypto", &["PCI-DSS 4.2", "NIST SC-13", "ISO A.8.24", "GLI-19 §crypto"]),
        ("log", &["PCI-DSS 10.2", "NIST AU-2", "ISO A.8.15"]),
    ];
    let mut mapped = 0usize;
    for (id, f) in &g.findings {
        let title = f.get("title").and_then(|t| t.as_str()).unwrap_or("").to_lowercase();
        let mut controls: Vec<&str> = Vec::new();
        for (kw, cs) in table {
            if title.contains(kw) { controls.extend(cs.iter()); }
        }
        if controls.is_empty() { controls.extend(table.last().unwrap().1.iter()); }
        if !framework.is_empty() {
            controls.retain(|c| c.to_lowercase().contains(&framework) || c.to_lowercase().starts_with(&framework));
            if controls.is_empty() { continue; }
        }
        mapped += 1;
        js(&mut w, &format!("note:compliance:{eng}:{mapped}"), crate::model::NodeKind::Note,
            serde_json::json!({"finding": id, "title": title, "controls": controls}))?;
    }
    note(&mut w, &format!("note:compliance-map:{eng}:summary"), &format!("{mapped} finding(s) mapped to controls"))?;
    Ok(())
}

// ---------- evidence-pack ----------

fn evidence_pack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-evidence-pack", eng)?;
    let Some(g) = arg(rest, "graph") else {
        return usage(&mut w, "rtools-evidence-pack", "--graph eng-1.json [--out pack.json]");
    };
    let g = match Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:evidence-pack:error", &e) };
    let mut manifest: Vec<serde_json::Value> = Vec::new();
    for (id, v) in g.nodes.iter().filter(|(_, v)| v.get("kind").and_then(|k| k.as_str()) == Some("evidence")) {
        let blob = serde_json::to_string(v).unwrap_or_default();
        manifest.push(serde_json::json!({"evidence": id, "sha256": sha256_hex(blob.as_bytes()), "bytes": blob.len()}));
    }
    let chain = sha256_hex(serde_json::to_string(&manifest).unwrap_or_default().as_bytes());
    js(&mut w, &format!("evidence-pack:{eng}"), crate::model::NodeKind::Note, serde_json::json!({
        "engagement": eng, "entries": manifest.len(), "chain_of_custody_sha256": chain,
        "at": iso_now(), "manifest": manifest,
    }))?;
    if let Some(of) = arg(rest, "out") {
        let _ = std::fs::write(&of, serde_json::to_string_pretty(&manifest).unwrap_or_default());
    }
    Ok(())
}

// ---------- retest-track ----------

fn retest_track(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-retest-track", eng)?;
    let file = arg(rest, "file").unwrap_or_else(|| format!("retest-{eng}.json"));
    let action = arg(rest, "action").unwrap_or_else(|| "list".into());
    let mut state: serde_json::Value = std::fs::read_to_string(&file).ok()
        .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| serde_json::json!({"items": []}));
    if action == "set" {
        let (Some(fid), Some(status)) = (arg(rest, "finding"), arg(rest, "status")) else {
            return usage(&mut w, "rtools-retest-track", "--action set --finding F-1 --status FIXED|RETEST|OPEN");
        };
        if !state["items"].is_array() { state["items"] = serde_json::json!([]); }
        let empty: &mut Vec<serde_json::Value> = &mut Vec::new();
        let items = state["items"].as_array_mut().unwrap_or(empty);
        if let Some(item) = items.iter_mut().find(|i| i.get("finding").and_then(|x| x.as_str()) == Some(fid.as_str())) {
            item["status"] = serde_json::json!(status.to_uppercase());
            item["updated"] = serde_json::json!(iso_now());
        } else {
            items.push(serde_json::json!({"finding": fid, "status": status.to_uppercase(), "eng": eng, "updated": iso_now()}));
        }
        let _ = std::fs::write(&file, serde_json::to_string_pretty(&state).unwrap_or_default());
    }
    let items = state["items"].as_array().cloned().unwrap_or_default();
    js(&mut w, &format!("note:retest:{eng}"), crate::model::NodeKind::Note, serde_json::json!({
        "file": file, "items": items,
        "sla_note": "aging computed by consumer; states: OPEN/RETEST/FIXED",
    }))?;
    Ok(())
}

// ---------- exec-brief ----------

fn exec_brief(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-exec-brief", eng)?;
    let Some(g) = arg(rest, "graph") else {
        return usage(&mut w, "rtools-exec-brief", "--graph eng-1.json");
    };
    let g = match Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:exec-brief:error", &e) };
    let sev = |s: &str| g.findings.values().filter(|f| f.get("severity").and_then(|x| x.as_str()).map(|x| x.eq_ignore_ascii_case(s)).unwrap_or(false)).count();
    js(&mut w, &format!("note:exec-brief:{eng}"), crate::model::NodeKind::Note, serde_json::json!({
        "assets": g.nodes.len(), "findings": g.findings.len(),
        "critical": sev("critical"), "high": sev("high"), "medium": sev("medium"), "low": sev("low"),
        "narrative": format!("Engagement {eng} exercised {} tools across {} assets. The testing identified {} findings; {} rated high or above. Remediation priority follows the crown-jewel analysis (rtools-crownjewel).",
            g.edges.len(), g.nodes.len(), g.findings.len(), sev("high") + sev("critical")),
    }))?;
    Ok(())
}

// ---------- kb ----------

fn kb(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-kb", eng)?;
    let file = arg(rest, "file").unwrap_or_else(|| "kb.jsonl".into());
    let query = arg(rest, "query").unwrap_or_default();
    let add = arg(rest, "add").unwrap_or_default();
    let mut entries: Vec<serde_json::Value> = std::fs::read_to_string(&file).ok()
        .map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
        .unwrap_or_default();
    if !add.is_empty() {
        entries.push(serde_json::json!({"eng": eng, "note": add, "at": iso_now()}));
        let mut txt = String::new();
        for e in &entries { txt.push_str(&serde_json::to_string(e).unwrap_or_default()); txt.push('\n'); }
        let _ = std::fs::write(&file, txt);
    }
    let filtered: Vec<&serde_json::Value> = if query.is_empty() {
        entries.iter().collect()
    } else {
        entries.iter().filter(|e| serde_json::to_string(e).unwrap_or_default().to_lowercase().contains(&query.to_lowercase())).collect()
    };
    js(&mut w, &format!("note:kb:{eng}"), crate::model::NodeKind::Note, serde_json::json!({
        "file": file, "matches": filtered.len(), "entries": filtered.iter().take(50).cloned().collect::<Vec<_>>(),
    }))?;
    Ok(())
}

// ---------- handoff ----------

fn handoff(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-handoff", eng)?;
    let next = arg(rest, "next").unwrap_or_else(|| "(unspecified)".into());
    let graph = arg(rest, "graph");
    let mut pack = serde_json::json!({
        "engagement": eng, "at": iso_now(), "next_actions": next,
        "suite": "rtools 0.1.0", "kind": "handoff-pack",
    });
    if let Some(gf) = graph {
        if let Ok(g) = Graph::load(&gf) {
            pack["context"] = serde_json::json!({
                "nodes": g.nodes.len(), "edges": g.edges.len(), "findings": g.findings.len(),
                "node_manifest": sha256_hex(g.nodes.keys().cloned().collect::<Vec<_>>().join("|").as_bytes()),
            });
        }
    }
    let signed = sha256_hex(serde_json::to_string(&pack).unwrap_or_default().as_bytes());
    pack["pack_sha256"] = serde_json::json!(signed);
    js(&mut w, &format!("handoff:{eng}"), crate::model::NodeKind::Note, pack)?;
    Ok(())
}

// ---------- timeline ----------

fn timeline(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-timeline", eng)?;
    let mut events: Vec<(String, String)> = Vec::new();
    if let Some(gf) = arg(rest, "graph") {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(&gf).unwrap_or_default()) {
            if let Some(tools) = v.get("tools").and_then(|t| t.as_array()) {
                for t in tools { events.push((String::new(), format!("tool: {}", t.as_str().unwrap_or("?")))); }
            }
            if let Some(fs) = v.get("findings").and_then(|f| f.as_array()) {
                for f in fs { events.push((String::new(), format!("finding: {}", f.get("id").and_then(|i| i.as_str()).unwrap_or("?")))); }
            }
        }
    }
    events.push((iso_now(), "timeline rendered".to_string()));
    for (i, (_, e)) in events.iter().enumerate() {
        js(&mut w, &format!("note:timeline:{eng}:{i}"), crate::model::NodeKind::Note, serde_json::json!({"seq": i + 1, "event": e}))?;
    }
    Ok(())
}

// ---------- playbook-run ----------

fn playbook_run(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-playbook-run", eng)?;
    let Some(pb) = arg(rest, "playbook") else {
        return usage(&mut w, "rtools-playbook-run", "--playbook steps.txt (one tool id per line, e.g. rc-dnsresolve)");
    };
    let Ok(text) = std::fs::read_to_string(&pb) else {
        return note(&mut w, "note:playbook:error", &format!("cannot read {pb}"));
    };
    let steps: Vec<String> = text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let cat22: std::collections::BTreeSet<&str> = CAT22_IDS.iter().copied().collect();
    for (i, s) in steps.iter().enumerate() {
        let registered = cat22.contains(s.as_str())
            || s.split('-').next().map(|pfx| CATEGORY_PREFIXES.contains(&pfx)).unwrap_or(false);
        js(&mut w, &format!("note:playbook:{eng}:{i}"), crate::model::NodeKind::Note, serde_json::json!({
            "step": i + 1, "tool": s, "registered": registered,
            "run_hint": format!("<bin> {} --eng {eng} …", s.trim_start_matches(|c: char| !(c.is_ascii_lowercase() && c != '-')).split_once('-').map(|(_, r)| r).unwrap_or(s)),
        }))?;
    }
    note(&mut w, &format!("note:playbook:{eng}:summary"), &format!("playbook {pb}: {} step(s) planned (guided mode; each step still runs as its own tool with its own evidence)", steps.len()))
}

// ---------- llm-context ----------

fn llm_context(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rtools-llm-context", eng)?;
    let Some(g) = arg(rest, "graph") else {
        return usage(&mut w, "rtools-llm-context", "--graph eng-1.json [--focus findings|assets|all]");
    };
    let focus = arg(rest, "focus").unwrap_or_else(|| "all".into());
    let g = match Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:llm-context:error", &e) };
    let mut md = String::new();
    md.push_str(&format!("# rtools engagement context — {eng}\n\n"));
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    for v in g.nodes.values() {
        let k = v.get("kind").and_then(|x| x.as_str()).unwrap_or("?").to_string();
        *kinds.entry(k).or_default() += 1;
    }
    if focus == "all" || focus == "assets" {
        md.push_str(&format!("## Asset summary\n\n{:?}\n\n", kinds));
        md.push_str("## Key hosts/endpoints\n\n");
        for (id, v) in g.nodes.iter().filter(|(id, _)| id.starts_with("host:") || id.starts_with("endpoint:")).take(40) {
            let attrs = v.get("attrs").cloned().unwrap_or_default();
            md.push_str(&format!("- `{id}` {} \n", serde_json::to_string(&attrs).unwrap_or_default()));
        }
    }
    if focus == "all" || focus == "findings" {
        md.push_str("\n## Findings (evidence-backed)\n\n");
        for (id, f) in &g.findings {
            md.push_str(&format!("- **[{}]** {} ({}; evidence {})\n",
                f.get("severity").and_then(|s| s.as_str()).unwrap_or("info"),
                f.get("title").and_then(|t| t.as_str()).unwrap_or(""),
                id,
                f.get("evidence").and_then(|e| e.as_str()).unwrap_or("-")));
        }
    }
    md.push_str(&format!("\n_Laws: authorized testing only; every finding is evidence-backed; {} nodes, {} edges._\n", g.nodes.len(), g.edges.len()));
    let outfile = arg(rest, "out");
    if let Some(of) = outfile {
        let _ = std::fs::write(&of, &md);
    }
    note(&mut w, &format!("note:llm-context:{eng}"), &format!("context pack compiled ({} bytes, focus: {}); use -o <file> or --out to save", md.len(), focus))?;
    Ok(())
}
