//! specx — the spec-driven artifact audit engine.
//!
//! Every category tool that audits a *provided artifact* (capture, dump, export,
//! config, log, hash list) or *probes a live prerequisite* (ports, local device
//! nodes) is described by a [`Spec`]: which argument carries the artifact, how to
//! parse it, and which signature checks decide a finding. The engine measures the
//! artifact itself, so numbers come from bytes and probes rather than templates:
//!
//!   * artifact given      → parse it, measure it, run the check battery, emit
//!                           findings (each with its `evidenced_by` evidence node)
//!   * target given        → resolve it and TCP-probe the spec's ports
//!   * local device paths  → probe the sysfs/devfs nodes the tool depends on
//!   * nothing usable      → a usage note naming the exact argument required
//!
//! A check key starting with `!` is a *control* check: the finding fires when the
//! needle is absent from the artifact (a missing protection), not when present.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::{json, Value};

use crate::jsonl::emit_finding;
use crate::util::{arg, arg_pos, start_tool, usage};
use crate::{artx, netx, scanx, textx};
use crate::{emit_node, NodeKind};

/// How the engine parses a provided artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parser {
    /// Raw/binary file: magic, entropy, strings, secrets, signature scan.
    Binary,
    /// Text/log/config: line census, secrets, signature scan.
    Text,
    /// JSON export: key census, secrets, signature scan.
    Json,
    /// One hash per line: `textx::hashid` per line.
    Hashes,
    /// Packet capture: pcap framing, flow tally, signature scan.
    Pcap,
    /// Directory tree: file census, secrets, signature scan.
    Dir,
}

/// One signature check over the artifact.
pub struct Check {
    /// Stable key; a leading `!` makes it a control check (fires when absent).
    pub key: &'static str,
    /// Severity of the finding emitted when the check fires.
    pub sev: &'static str,
    /// Finding title.
    pub title: &'static str,
    /// Case-insensitive needles; any one of them satisfies the check.
    pub needles: &'static [&'static str],
}

/// The full description of one tool's real work.
pub struct Spec {
    /// Tool name as registered (`wf-ble-discover`).
    pub tool: &'static str,
    /// One-line subject used in the summary note.
    pub subject: &'static str,
    /// Artifact parser.
    pub parser: Parser,
    /// Argument that carries the artifact path.
    pub artifact_arg: &'static str,
    /// Usage hint shown when nothing usable was supplied.
    pub hint: &'static str,
    /// Signature checks run against the artifact.
    pub checks: &'static [Check],
    /// TCP ports probed when a live target is supplied instead of an artifact.
    pub ports: &'static [u16],
    /// sysfs/devfs paths probed when neither artifact nor target is supplied.
    pub device: &'static [&'static str],
}

const MAX_ARTIFACT: usize = 32 * 1024 * 1024;
const MAX_HITS: usize = 20;
const MAX_SCAN_FILES: usize = 400;

/// Flags that may carry the artifact path, beside the spec's own.
const ARTIFACT_FLAGS: &[&str] = &[
    "file", "pcap", "cap", "dump", "input", "log", "config", "export", "dir", "path", "ledger",
];
/// Flags that may carry a live target.
const TARGET_FLAGS: &[&str] = &["target", "host", "url", "domain", "ip", "endpoint"];

fn pick_artifact(spec: &Spec, rest: &[String]) -> Option<String> {
    let mut flags: Vec<&str> = vec![spec.artifact_arg];
    for f in ARTIFACT_FLAGS {
        if !flags.contains(f) {
            flags.push(f);
        }
    }
    for f in flags {
        if let Some(v) = arg(rest, f) {
            if !v.is_empty() && Path::new(&v).exists() {
                return Some(v);
            }
        }
    }
    for p in arg_pos(rest) {
        if !p.is_empty() && Path::new(&p).exists() {
            return Some(p);
        }
    }
    None
}

fn pick_target(spec: &Spec, rest: &[String]) -> Option<String> {
    let mut flags: Vec<&str> = Vec::new();
    for f in TARGET_FLAGS {
        flags.push(f);
    }
    for f in flags {
        if let Some(v) = arg(rest, f) {
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    // a bare positional hostname that is not a path
    for p in arg_pos(rest) {
        if !p.is_empty() && !Path::new(&p).exists() {
            return Some(p);
        }
    }
    let _ = spec;
    None
}

// ---------------------------------------------------------------- artifact parse

/// Read the artifact as bytes plus a lossy text view.
fn load(path: &str) -> (Vec<u8>, String) {
    if Path::new(path).is_dir() {
        let mut text = String::new();
        for f in artx::collect_files(path, MAX_SCAN_FILES) {
            let Ok(data) = fs::read(&f) else { continue };
            text.push_str(&format!("== {} ==\n", f.display()));
            text.push_str(&String::from_utf8_lossy(&data));
            text.push('\n');
            if text.len() > MAX_ARTIFACT {
                break;
            }
        }
        let bytes = text.as_bytes().to_vec();
        return (bytes, text);
    }
    let mut data = fs::read(path).unwrap_or_default();
    if data.len() > MAX_ARTIFACT {
        data.truncate(MAX_ARTIFACT);
    }
    let text = String::from_utf8_lossy(&data).into_owned();
    (data, text)
}

fn hex_head(data: &[u8], n: usize) -> String {
    data.iter()
        .take(n)
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join("")
}

/// Count occurrences of a raw byte pattern in a buffer (non-overlapping).
pub fn count_bytes(data: &[u8], pat: &[u8]) -> usize {
    if pat.is_empty() || data.len() < pat.len() {
        return 0;
    }
    let mut n = 0usize;
    let mut i = 0usize;
    while i + pat.len() <= data.len() {
        if &data[i..i + pat.len()] == pat {
            n += 1;
            i += pat.len();
        } else {
            i += 1;
        }
    }
    n
}

/// A needle is either a text needle (case-insensitive) or, when it starts with
/// `0x`, a raw byte pattern given in hex — so binary captures can be checked
/// with real protocol signatures instead of ASCII only.
fn needle_hits(needle: &str, data: &[u8], lower: &str) -> usize {
    if let Some(hex) = needle.strip_prefix("0x") {
        match crate::textx::hex_decode(hex) {
            Some(pat) => count_bytes(data, &pat),
            None => 0,
        }
    } else {
        lower.matches(&needle.to_lowercase()).count()
    }
}

/// Run the checks over the artifact: returns one entry per check with the
/// matched needles and whether the check fired.
pub fn run_checks(spec: &Spec, data: &[u8], lower: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for c in spec.checks {
        let control = c.key.starts_with('!');
        let key = c.key.trim_start_matches('!');
        let hits: Vec<String> = c
            .needles
            .iter()
            .filter(|n| needle_hits(n, data, lower) > 0)
            .map(|n| n.to_string())
            .collect();
        let fired = if control { hits.is_empty() } else { !hits.is_empty() };
        let occurrences: usize = c.needles.iter().map(|n| needle_hits(n, data, lower)).sum();
        out.push(json!({
            "key": key,
            "severity": c.sev,
            "title": c.title,
            "control": control,
            "matched": hits,
            "occurrences": occurrences,
            "fired": fired,
        }));
    }
    out
}

/// Per-parser artifact measurements.
fn measure(parser: Parser, path: &str, data: &[u8], text: &str) -> Value {
    match parser {
        Parser::Binary => json!({
            "magic": artx::magic(data),
            "bytes": data.len(),
            "entropy": (artx::entropy_bytes(data) * 1000.0).round() / 1000.0,
            "head_hex": hex_head(data, 16),
            "strings": artx::strings(data, 6, 12),
        }),
        Parser::Text => json!({
            "bytes": data.len(),
            "lines": text.lines().count(),
            "entropy": (artx::entropy_bytes(data) * 1000.0).round() / 1000.0,
            "blank_lines": text.lines().filter(|l| l.trim().is_empty()).count(),
        }),
        Parser::Json => match artx::read_json(path) {
            Ok(v) => {
                let mut keys: Vec<(String, usize)> = Vec::new();
                collect_keys(&v, &mut keys, 0);
                keys.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                json!({
                    "valid_json": true,
                    "bytes": data.len(),
                    "top_keys": keys.iter().take(20).map(|(k, n)| json!({"key": k, "count": n})).collect::<Vec<_>>(),
                })
            }
            Err(e) => json!({"valid_json": false, "error": e, "bytes": data.len()}),
        },
        Parser::Hashes => {
            let mut kinds: Vec<(String, usize)> = Vec::new();
            let mut total = 0usize;
            for line in text.lines() {
                let h = line.trim();
                if h.is_empty() || h.starts_with('#') {
                    continue;
                }
                total += 1;
                for k in textx::hashid(h) {
                    match kinds.iter_mut().find(|(n, _)| *n == k) {
                        Some((_, c)) => *c += 1,
                        None => kinds.push((k, 1)),
                    }
                }
            }
            kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            json!({
                "hashes": total,
                "kinds": kinds.iter().take(20).map(|(k, n)| json!({"kind": k, "count": n})).collect::<Vec<_>>(),
            })
        }
        Parser::Pcap => match artx::pcap_frames(data, 20000) {
            Some(frames) => {
                let mut v = artx::frame_tally(&frames);
                if let Some(m) = v.as_object_mut() {
                    m.insert("parsed".into(), json!(true));
                    m.insert(
                        "cleartext_payloads".into(),
                        json!(frames.iter().filter(|f| !f.payload.is_empty()).count()),
                    );
                }
                v
            }
            None => json!({
                "parsed": false,
                "magic": artx::magic(data),
                "bytes": data.len(),
                "note": "not a pcap container — falling back to text signature scan",
            }),
        },
        Parser::Dir => {
            let files = artx::collect_files(path, MAX_SCAN_FILES);
            let mut ext: Vec<(String, usize)> = Vec::new();
            for f in &files {
                let e = f
                    .extension()
                    .map(|x| x.to_string_lossy().to_lowercase())
                    .unwrap_or_else(|| "(none)".into());
                match ext.iter_mut().find(|(n, _)| *n == e) {
                    Some((_, c)) => *c += 1,
                    None => ext.push((e, 1)),
                }
            }
            ext.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            json!({
                "files": files.len(),
                "by_ext": ext.iter().take(12).map(|(k, n)| json!({"ext": k, "count": n})).collect::<Vec<_>>(),
            })
        }
    }
}

fn collect_keys(v: &Value, out: &mut Vec<(String, usize)>, depth: u8) {
    if depth > 6 {
        return;
    }
    match v {
        Value::Object(m) => {
            for (k, val) in m {
                match out.iter_mut().find(|(n, _)| n == k) {
                    Some((_, c)) => *c += 1,
                    None => out.push((k.clone(), 1)),
                }
                collect_keys(val, out, depth + 1);
            }
        }
        Value::Array(a) => {
            for val in a.iter().take(200) {
                collect_keys(val, out, depth + 1);
            }
        }
        _ => {}
    }
}


/// Whether the artifact actually parsed into its declared format. Negative/control checks are
/// meaningless when a pcap or JSON parser never decoded the file.
fn artifact_usable(parser: Parser, metrics: &Value) -> bool {
    match parser {
        Parser::Pcap => metrics.get("parsed").and_then(Value::as_bool).unwrap_or(false),
        Parser::Json => metrics.get("valid_json").and_then(Value::as_bool).unwrap_or(false),
        Parser::Hashes => metrics.get("hashes").and_then(Value::as_u64).unwrap_or(0) > 0,
        Parser::Dir => metrics.get("files").and_then(Value::as_u64).unwrap_or(0) > 0,
        Parser::Binary | Parser::Text => true,
    }
}

/// Bounded proof snippets for a fired check: needle, byte offset, and local context from the artifact.
fn check_samples(c: &Check, data: &[u8], lower: &str) -> Vec<Value> {
    c.needles
        .iter()
        .filter_map(|needle| {
            let offset = if let Some(hex) = needle.strip_prefix("0x") {
                let pat = crate::textx::hex_decode(hex)?;
                if pat.is_empty() { return None; }
                data.windows(pat.len()).position(|w| w == pat.as_slice())?
            } else {
                lower.find(&needle.to_lowercase())?
            };
            let start = offset.saturating_sub(16);
            let end = (offset + needle.len().min(32) + 24).min(data.len());
            let excerpt: String = String::from_utf8_lossy(&data[start..end]).chars().take(120).collect();
            Some(json!({"needle": needle, "offset": offset, "excerpt": excerpt}))
        })
        .take(5)
        .collect()
}

// ---------------------------------------------------------------- run

/// Execute a spec: the single entry point every category tool calls.
pub fn run(spec: &Spec, eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, spec.tool, eng)?;
    let tag = spec.tool.replace('-', "_");

    // 1. artifact auditing — the primary path
    if let Some(path) = pick_artifact(spec, rest) {
        let (data, text) = load(&path);
        let lower = text.to_lowercase();
        let metrics = measure(spec.parser, &path, &data, &text);
        let artifact_usable = artifact_usable(spec.parser, &metrics);
        let checks = if artifact_usable {
            run_checks(spec, &data, &lower)
        } else {
            Vec::new()
        };
        let fired = checks.iter().filter(|c| c["fired"].as_bool().unwrap_or(false)).count();

        emit_node(
            &mut w,
            &format!("note:{tag}:{eng}"),
            NodeKind::Note,
            json!({
                "tool": spec.tool,
                "subject": spec.subject,
                "artifact": path,
                "parser": format!("{:?}", spec.parser).to_lowercase(),
                "metrics": metrics,
                "checks": checks,
                "checks_fired": fired,
                "artifact_usable": artifact_usable,
                "at": netx::iso_now(),
            }),
        )?;

        // Do not score secrets or domain checks on an artifact whose declared container failed to parse.
        if !artifact_usable {
            return Ok(());
        }

        // secrets present in the artifact are always a finding
        let secrets = textx::scan_secrets(&text);
        if !secrets.is_empty() {
            emit_finding(
                &mut w,
                &format!("finding:{tag}:secrets:{eng}"),
                &format!("{}: secret-shaped data in artifact", spec.tool),
                Some("high"),
                &format!("evidence:{tag}:secrets:{eng}"),
                json!({
                    "tool": spec.tool,
                    "artifact": path,
                    "kinds": secrets.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(),
                    "count": secrets.len(),
                }),
                json!({
                    "samples": secrets.iter().take(MAX_HITS).map(|(k, c)| json!({"kind": k, "ctx": c})).collect::<Vec<_>>(),
                    "at": netx::iso_now(),
                }),
            )?;
        }

        // one finding per fired check, each with its evidence node
        for c in spec.checks.iter() {
            let control = c.key.starts_with('!');
            let key = c.key.trim_start_matches('!');
            let hits: Vec<String> = c
                .needles
                .iter()
                .filter(|n| needle_hits(n, &data, &lower) > 0)
                .map(|n| n.to_string())
                .collect();
            let fired = if control { hits.is_empty() } else { !hits.is_empty() };
            if !fired {
                continue;
            }
            emit_finding(
                &mut w,
                &format!("finding:{tag}:{key}:{eng}"),
                c.title,
                Some(c.sev),
                &format!("evidence:{tag}:{key}:{eng}"),
                json!({
                    "tool": spec.tool,
                    "artifact": path,
                    "check": key,
                    "control": control,
                    "matched": hits,
                }),
                json!({
                    "artifact": path,
                    "bytes": data.len(),
                    "entropy": (artx::entropy_bytes(&data) * 1000.0).round() / 1000.0,
                    "magic": artx::magic(&data),
                    "samples": check_samples(c, &data, &lower),
                    "metrics": metrics.clone(),
                    "at": netx::iso_now(),
                }),
            )?;
        }
        return Ok(());
    }

    // 2. live prerequisite — TCP probe the ports the tool depends on
    if let Some(target) = pick_target(spec, rest) {
        let host = netx::split_url(&target).1;
        let ips = scanx::expand_target(&host, 4);
        let ports: Vec<u16> = if spec.ports.is_empty() {
            vec![80, 443]
        } else {
            spec.ports.to_vec()
        };
        let results = scanx::connect_scan(&ips, &ports, 8, 900);
        let open: Vec<Value> = results
            .iter()
            .filter(|r| r.open)
            .map(|r| json!({"ip": r.ip.to_string(), "port": r.port, "service": scanx::port_service(r.port)}))
            .collect();
        emit_node(
            &mut w,
            &format!("note:{tag}:{eng}"),
            NodeKind::Note,
            json!({
                "tool": spec.tool,
                "subject": spec.subject,
                "target": target,
                "resolved": ips.iter().map(|i| i.to_string()).collect::<Vec<_>>(),
                "probed_ports": ports,
                "open": open,
                "at": netx::iso_now(),
            }),
        )?;
        // Open prerequisite ports are topology facts (recorded in the note's `open` list), not vulnerabilities.
        return Ok(());
    }

    // 3. local device nodes the tool depends on
    if !spec.device.is_empty() {
        let present: Vec<String> = spec
            .device
            .iter()
            .filter(|p| Path::new(p).exists())
            .map(|p| p.to_string())
            .collect();
        let mut detail = Vec::new();
        for d in &present {
            if let Ok(md) = fs::metadata(d) {
                detail.push(json!({"node": d, "bytes": md.len(), "is_dir": md.is_dir()}));
            }
        }
        emit_node(
            &mut w,
            &format!("note:{tag}:{eng}"),
            NodeKind::Note,
            json!({
                "tool": spec.tool,
                "subject": spec.subject,
                "device_nodes_expected": spec.device,
                "device_nodes_present": present,
                "detail": detail,
                "ready": !present.is_empty(),
                "at": netx::iso_now(),
            }),
        )?;
        if present.is_empty() {
            return usage(&mut w, spec.tool, spec.hint);
        }
        return Ok(());
    }

    // 4. nothing usable — say exactly what is needed
    usage(&mut w, spec.tool, spec.hint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_check_fires_when_needle_absent() {
        let spec = Spec {
            tool: "t-x",
            subject: "test",
            parser: Parser::Text,
            artifact_arg: "file",
            hint: "--file <path>",
            checks: &[
                Check { key: "leak", sev: "high", title: "leak", needles: &["secret"] },
                Check { key: "!tls", sev: "medium", title: "no tls", needles: &["tls"] },
            ],
            ports: &[],
            device: &[],
        };
        let res = run_checks(&spec, b"nothing here", "nothing here");
        assert_eq!(res[0]["fired"], json!(false));
        assert_eq!(res[1]["fired"], json!(true));
    }

    #[test]
    fn json_measures_keys() {
        let v: Value = serde_json::from_str(r#"{"a":1,"b":{"a":2}}"#).unwrap();
        let mut keys = Vec::new();
        collect_keys(&v, &mut keys, 0);
        assert_eq!(keys.iter().find(|(k, _)| k == "a").unwrap().1, 2);
    }

    #[test]
    fn measure_text_counts_lines() {
        let m = measure(Parser::Text, "x", b"a\n\nb\n", "a\n\nb\n");
        assert_eq!(m["lines"], json!(3));
        assert_eq!(m["blank_lines"], json!(1));
    }

    #[test]
    fn non_pcap_does_not_emit_format_findings() {
        let dir = std::env::temp_dir().join(format!("specx-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let input = dir.join(format!("plain-{stamp}.txt"));
        let output = dir.join(format!("ops-{stamp}.jsonl"));
        fs::write(&input, "session token authorization user_id").unwrap();
        let spec = Spec {
            tool: "wf-test-pcap",
            subject: "test",
            parser: Parser::Pcap,
            artifact_arg: "file",
            hint: "--file <path>",
            checks: &[
                Check { key: "authz-gap", sev: "high", title: "wager check", needles: &["token"] },
                Check { key: "!eapol", sev: "medium", title: "no eapol", needles: &["eapol"] },
            ],
            ports: &[],
            device: &[],
        };
        run(&spec, "ENG-T", &Some(output.display().to_string()), &["--file".into(), input.display().to_string()]).unwrap();
        let text = fs::read_to_string(&output).unwrap();
        assert!(!text.lines().any(|l| l.contains("\"op\":\"finding\"")), "unexpected finding: {text}");
        assert!(text.contains("\"artifact_usable\":false"), "note: {text}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_prerequisite_port_emits_no_vulnerability_finding() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let dir = std::env::temp_dir().join(format!("specx-port-{}-{}", std::process::id(), port));
        let _ = fs::create_dir_all(&dir);
        let output = dir.join("ops.jsonl");
        let spec = Spec {
            tool: "t-prereq",
            subject: "test",
            parser: Parser::Text,
            artifact_arg: "file",
            hint: "--file <path>",
            checks: &[],
            ports: Box::leak(Box::new([port])),
            device: &[],
        };
        run(&spec, "ENG-T", &Some(output.display().to_string()), &["--target".into(), "127.0.0.1".into()]).unwrap();
        let text = fs::read_to_string(&output).unwrap();
        assert!(!text.lines().any(|l| l.contains("\"op\":\"finding\"")), "unexpected finding: {text}");
        assert!(text.contains(&format!("\"port\":{port}")), "expected open port in note: {text}");
        drop(listener);
        let _ = fs::remove_dir_all(&dir);
    }

}
