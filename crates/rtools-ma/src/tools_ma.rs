//! Generated tools for CAT ma — real implementations over the rtools-core engines.

use std::io::{self, Write};

use rtools_core::httpx;
use rtools_core::util::{arg, arg_multi, start_tool, usage};
use rtools_core::{emit_finding, emit_node, EdgeKind, NodeKind};
use serde_json::json;

fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn jn(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

fn finding(w: &mut Box<dyn Write>, id: &str, ev: &str, title: &str, sev: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_finding(w, id, title, Some(sev), ev, attrs, json!({"at": rtools_core::netx::iso_now()}))
}

pub fn behavior_report(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::BEHAVIOR_REPORT, eng, out, rest)
}

pub fn capa_class(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::CAPA_CLASS, eng, out, rest)
}

pub fn config_extract(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::CONFIG_EXTRACT, eng, out, rest)
}

pub fn decompile_view(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::DECOMPILE_VIEW, eng, out, rest)
}

pub fn deobfuscate(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::DEOBFUSCATE, eng, out, rest)
}

pub fn disasm(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::DISASM, eng, out, rest)
}

pub fn doc_exploit_run(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::DOC_EXPLOIT_RUN, eng, out, rest)
}

pub fn dotnet_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::DOTNET_ANALYZE, eng, out, rest)
}

pub fn hunt_fleet(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::HUNT_FLEET, eng, out, rest)
}

pub fn import_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::IMPORT_ANALYZE, eng, out, rest)
}

pub fn ioc_extract(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::IOC_EXTRACT, eng, out, rest)
}

pub fn js_deob(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::JS_DEOB, eng, out, rest)
}

pub fn mem_snap_diff(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::MEM_SNAP_DIFF, eng, out, rest)
}

pub fn net_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::NET_SIM, eng, out, rest)
}

pub fn persistence_observe(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::PERSISTENCE_OBSERVE, eng, out, rest)
}

pub fn sandbox(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::SANDBOX, eng, out, rest)
}

pub fn script_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::SCRIPT_ANALYZE, eng, out, rest)
}

pub fn shellcode_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::SHELLCODE_ANALYZE, eng, out, rest)
}

pub fn similarity(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::SIMILARITY, eng, out, rest)
}

pub fn syscall_trace(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::SYSCALL_TRACE, eng, out, rest)
}

pub fn triage(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::TRIAGE, eng, out, rest)
}

pub fn unpack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::UNPACK, eng, out, rest)
}

pub fn vm_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::VM_ANALYZE, eng, out, rest)
}

pub fn yara_gen(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ma-yara-gen", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ma-yara_gen-{}.txt", rtools_core::netx::unix_now());
    let content = format!("yara draft for {name}:\nrule {name}_rtools_draft {{\n  strings: $a = \"{name}\"\n  condition: $a\n}}\n(refine with real sample strings via ma-triage)\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ma-yara_gen:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn yara_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ma::YARA_SCAN, eng, out, rest)
}


fn walk_files(dir: &std::path::Path, f: &mut dyn FnMut(&std::path::Path, &[u8]), depth: u8) {
    if depth > 7 { return; }
    if let Ok(es) = std::fs::read_dir(dir) {
        for e in es.flatten().take(400) {
            let p = e.path();
            if p.is_dir() { walk_files(&p, f, depth + 1); }
            else if let Ok(data) = std::fs::read(&p) { if data.len() < 8_000_000 { f(&p, &data); } }
        }
    }
}
