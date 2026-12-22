//! Shared utilities for category tools: output opening, arg parsing and the
//! standard tool prologue (`start_tool` / `usage`).

use std::fs::File;
use std::io::{self, Write};

use crate::jsonl::{emit_meta, emit_node};
use crate::model::NodeKind;
use serde_json::json;

pub const SUITE_VERSION: &str = "0.1.0";

/// Open a JSONL sink: a file path, `-` for stdout (default), or stdout when unset.
///
/// While [`crate::capture::with_capture`] is active on this thread, `None` and
/// `-` return the capture sink instead of stdout, so a host process calling a
/// tool in-process reads the ops back as a string. An explicit file path is
/// still honoured.
pub fn open_out(out: &Option<String>) -> io::Result<Box<dyn Write>> {
    match out {
        Some(p) if p != "-" => Ok(Box::new(File::create(p)?)),
        _ if crate::capture::active() => Ok(crate::capture::Sink::new()),
        _ => Ok(Box::new(io::stdout())),
    }
}

/// Get `--name value` (or `--name=value`) from a trailing-arg list.
pub fn arg(rest: &[String], name: &str) -> Option<String> {
    let flag = format!("--{name}");
    let mut iter = rest.iter();
    while let Some(a) = iter.next() {
        if a == &flag {
            return iter.next().cloned();
        }
        if let Some(v) = a.strip_prefix(&format!("{flag}=")) {
            return Some(v.to_string());
        }
    }
    None
}

/// Collect all `--name value` occurrences.
pub fn arg_multi(rest: &[String], name: &str) -> Vec<String> {
    let flag = format!("--{name}");
    let mut out = Vec::new();
    let mut iter = rest.iter();
    while let Some(a) = iter.next() {
        if a == &flag {
            if let Some(v) = iter.next() {
                out.push(v.clone());
            }
        } else if let Some(v) = a.strip_prefix(&format!("{flag}=")) {
            out.push(v.to_string());
        }
    }
    out
}

/// Positional args (those not starting with `--`).
pub fn arg_pos(rest: &[String]) -> Vec<String> {
    rest.iter().filter(|a| !a.starts_with("--")).cloned().collect()
}

/// Emit a note node into an open writer.
pub fn emit_note<W: std::io::Write>(w: &mut W, id: &str, note: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": note }))
}

/// Standard tool prologue: open the JSONL sink and emit the meta op.
pub fn start_tool(out: &Option<String>, tool: &str, eng: &str) -> io::Result<Box<dyn Write>> {
    let mut w = open_out(out)?;
    emit_meta(&mut w, tool, SUITE_VERSION, eng)?;
    Ok(w)
}

/// Emit a usage/help note (a valid graph op) when a tool is called without the
/// arguments it needs — tools degrade gracefully instead of crashing.
pub fn usage<W: std::io::Write>(w: &mut W, tool: &str, hint: &str) -> io::Result<()> {
    emit_note(w, &format!("note:{tool}:usage"), &format!("usage: {tool} {hint}"))
}

/// Run one or more tool functions as ONE composite tool.
///
/// The fragment contract's first-op rule says a stream opens with its own
/// `meta`. Composite tools (batteries like `wb-scan`, or a tool that reuses
/// another's probe, like `db-mysqlwire` over `db-mysqlaudit`) used to call the
/// inner tool directly, which leaked the inner tool's `meta` into the stream —
/// and, in `-o file` mode, re-created the output file and lost the first
/// fragment. This helper captures each inner fragment in-process, emits the
/// composite tool's own `meta` first, replays the inner ops without their
/// `meta` lines, and finally runs `tail` for the composite's own summary ops —
/// all through one single output sink.
/// One inner tool function of a composite run (see [`run_composite`]).
pub type InnerTool = fn(&str, &Option<String>, &[String]) -> io::Result<()>;

/// The composite's own tail ops, emitted after the replayed inner fragments.
pub type CompositeTail<'a> = &'a mut (dyn FnMut(&mut Box<dyn Write>) -> io::Result<()> + 'a);

pub fn run_composite<F>(
    tool: &str,
    eng: &str,
    out: &Option<String>,
    rest: &[String],
    inners: &[InnerTool],
    tail: F,
) -> io::Result<()>
where
    F: FnOnce(&mut Box<dyn Write>) -> io::Result<()>,
{
    let mut replay = String::new();
    for inner in inners {
        let frag = crate::capture::with_capture(|| inner(eng, &None, rest))?;
        replay.push_str(&frag);
    }
    let mut w = start_tool(out, tool, eng)?;
    for line in replay.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        if v.get("op").and_then(|o| o.as_str()) == Some("meta") {
            continue; // the composite's own meta is the stream's only meta
        }
        w.write_all(line.as_bytes())?;
        w.write_all(b"\n")?;
    }
    tail(&mut w)
}
