//! pr tools — proxy/traffic/interception (CAT 05). A real TCP/HTTP CONNECT
//! proxy server, pcap mining, race engine, token sequencing, A/B diffing.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use rtools_core::httpx;
use rtools_core::netx::{iso_now, split_url};
use rtools_core::parsex;
use rtools_core::textx::{scan_secrets, sha256_hex, shannon};
use rtools_core::util::{arg, arg_multi, start_tool, usage};
use rtools_core::{emit_finding, emit_node, NodeKind};
use serde_json::json;

fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn jn(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

fn wrap_io<T, E: std::fmt::Display>(r: Result<T, E>) -> io::Result<T> { r.map_err(|e| io::Error::other(e.to_string())) }

// ---------- pr-proxy (real forward/CONNECT proxy) ----------

pub fn proxy(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-proxy", eng)?;
    let listen: u16 = arg(rest, "listen").and_then(|s| s.parse().ok()).unwrap_or(8080);
    let secs: u64 = arg(rest, "seconds").and_then(|s| s.parse().ok()).unwrap_or(15);
    let listener = TcpListener::bind(("0.0.0.0", listen));
    let Ok(listener) = listener else {
        return note(&mut w, "note:proxy:bind-error", &format!("cannot bind TCP/{listen} (in use or unprivileged)"));
    };
    jn(&mut w, &format!("note:proxy:{eng}"), json!({"listening": format!("0.0.0.0:{listen}"), "window_seconds": secs, "mode": "HTTP forward + CONNECT tunnel"}))?;
    let deadline = std::time::Instant::now() + Duration::from_secs(secs.min(120));
    let mut handled = 0usize;
    let mut w2 = w;
    listener.set_nonblocking(true).ok();
    while std::time::Instant::now() < deadline {
        match listener.accept() {
            Ok((mut client, peer)) => {
                handled += 1;
                let mut buf = [0u8; 8192];
                client.set_read_timeout(Some(Duration::from_secs(3))).ok();
                let n = client.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                if let Some(line) = req.lines().next() {
                    let mut parts = line.split_whitespace();
                    let method = parts.next().unwrap_or("").to_string();
                    let target = parts.next().unwrap_or("").to_string();
                    if method == "CONNECT" {
                        if let Ok(mut up) = rtools_core::netx::connect_bounded(target.as_str(), 8000) {
                            let _ = client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n");
                            let _ = client.set_read_timeout(Some(Duration::from_secs(20)));
                            let _ = up.set_read_timeout(Some(Duration::from_secs(20)));
                            // bidirectional pipe for the tunnel window
                            let _ = pipe(&mut client, &mut up, 15);
                            jn(&mut w2, &format!("endpoint:proxytunnel:{handled}"), json!({"peer": peer.to_string(), "tunnel_to": target, "mode": "CONNECT"}))?;
                        } else {
                            let _ = client.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n");
                        }
                    } else {
                        // plain forward proxy: parse target host and re-request
                        let host = target.strip_prefix("http://").unwrap_or(&target).split('/').next().unwrap_or("").to_string();
                        if let Ok(mut up) = rtools_core::netx::connect_bounded((host.as_str(), 80), 8000) {
                            let _ = up.write_all(&buf[..n]);
                            let _ = pipe_one_way(&mut up, &mut client, 5);
                            jn(&mut w2, &format!("endpoint:proxyfwd:{handled}"), json!({"peer": peer.to_string(), "forward_to": host, "mode": "forward"}))?;
                        } else {
                            let _ = client.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n");
                        }
                    }
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
    note(&mut w2, &format!("note:proxy:{eng}:summary"), &format!("{handled} client connection(s) handled in {secs}s window"))
}

fn pipe(a: &mut TcpStream, b: &mut TcpStream, secs: u64) -> io::Result<()> {
    let deadline = std::time::Instant::now() + Duration::from_secs(secs);
    a.set_nonblocking(true).ok();
    b.set_nonblocking(true).ok();
    let mut ab = [0u8; 16384];
    let mut ba = [0u8; 16384];
    while std::time::Instant::now() < deadline {
        let mut moved = false;
        if let Ok(n) = a.read(&mut ab) {
            if n > 0 { let _ = b.write_all(&ab[..n]); moved = true; }
        }
        if let Ok(n) = b.read(&mut ba) {
            if n > 0 { let _ = a.write_all(&ba[..n]); moved = true; }
        }
        if !moved { std::thread::sleep(Duration::from_millis(20)); }
    }
    Ok(())
}

fn pipe_one_way(from: &mut TcpStream, to: &mut TcpStream, secs: u64) -> io::Result<()> {
    from.set_read_timeout(Some(Duration::from_secs(secs))).ok();
    let mut buf = vec![0u8; 65536];
    let mut total = 0usize;
    loop {
        match from.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => { let _ = to.write_all(&buf[..n]); total += n; if total > 4 * 1024 * 1024 { break; } }
            Err(_) => break,
        }
    }
    Ok(())
}

// ---------- pr-trafficdump / pr-passive-audit ----------

pub fn trafficdump(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-trafficdump", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "pr-trafficdump", "--file dump.har|pcap|log (normalize to rtools ops)");
    };
    dump_file(&mut w, eng, &file)
}

pub fn passive_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-passive-audit", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "pr-passive-audit", "--file dump.har|pcap|log|txt (secrets/tokens/PII on the wire)");
    };
    let text: String = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(_) => {
            let data = wrap_io(std::fs::read(&file))?;
            let mut s = String::new();
            for chunk in data.chunks(64) {
                let printable: String = chunk.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect();
                s.push_str(&printable);
                s.push('\n');
            }
            s
        }
    };
    let mut hits = Vec::new();
    for (kind, ctx) in scan_secrets(&text) { hits.push(json!({"kind": kind, "ctx": ctx})); }
    let mut pii = 0usize;
    for pat in ["@gmail.com", "@outlook.com", "SSN", "passport", "IBAN", "DOB"] {
        if text.contains(pat) { pii += 1; }
    }
    jn(&mut w, &format!("note:passive-audit:{eng}"), json!({"file": file, "secret_hits": hits, "pii_markers": pii}))?;
    if !hits.is_empty() {
        emit_finding(&mut w, &format!("finding:passive-audit:{eng}"), "secrets/tokens observed in captured traffic",
            Some("high"), &format!("evidence:passive-audit:{eng}"), json!({"count": hits.len()}), json!({"hits": hits}))?;
    }
    Ok(())
}

fn dump_file(w: &mut Box<dyn Write>, eng: &str, file: &str) -> io::Result<()> {
    let Ok(data) = std::fs::read(file) else { return note(w, "note:trafficdump:error", &format!("cannot read {file}")); };
    if file.ends_with(".pcap") || file.ends_with(".pcapng") || data.starts_with(b"\xd4\xc3\xb2\xa1") || data.starts_with(b"\xa1\xb2\xc3\xd4") {
        if let Some(summary) = parsex::pcap_summary(&data) {
            jn(w, &format!("note:pcap:{eng}"), summary)?;
            return Ok(());
        }
    }
    // HAR / JSONL
    if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&data) {
        let entries = v.get("log").and_then(|l| l.get("entries")).and_then(|e| e.as_array()).map(|a| a.len()).unwrap_or(0);
        jn(w, &format!("note:har:{eng}"), json!({"file": file, "har_entries": entries}))?;
        return Ok(());
    }
    let lines = String::from_utf8_lossy(&data).lines().count();
    jn(w, &format!("note:logdump:{eng}"), json!({"file": file, "lines": lines}))?;
    Ok(())
}

// ---------- pr-pcapmine / pr-tlsja-analyze / pr-dnsmine ----------

pub fn pcapmine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-pcapmine", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "pr-pcapmine", "--file capture.pcap (protocols, flows, cleartext secrets)");
    };
    let file2 = file.clone();
    dump_file(&mut w, eng, &file)?;
    let data = std::fs::read(file2).unwrap_or_default();
    let printable: String = data.iter().filter(|b| (0x20..0x7f).contains(*b)).map(|b| *b as char).collect();
    let mut secrets = Vec::new();
    for (kind, ctx) in scan_secrets(&printable) { secrets.push(json!({"kind": kind, "ctx": ctx})); }
    if !secrets.is_empty() {
        jn(&mut w, &format!("note:pcap-creds:{eng}"), json!({"secrets": secrets}))?;
        emit_finding(&mut w, &format!("finding:pcap-creds:{eng}"), "cleartext credentials in capture",
            Some("high"), &format!("evidence:pcap-creds:{eng}"), json!({"count": secrets.len()}), json!({"hits": secrets}))?;
    }
    Ok(())
}

pub fn tlsja_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-tlsja-analyze", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "pr-tlsja-analyze", "--file capture.pcap (passive TLS analytics)");
    };
    let data = std::fs::read(&file).unwrap_or_default();
    // count TLS ClientHello records (0x16 0x03 x 0x01)
    let mut client_hellos = 0usize;
    for w_ in data.windows(5) {
        if w_[0] == 0x16 && (w_[1] == 0x03 || w_[1] == 0x00) && w_[2] >= 0x01 && w_[2] <= 0x04 && w_[5.min(4)] == 0x01 && w_[4] == 0x01 {
            client_hellos += 1;
        }
    }
    jn(&mut w, &format!("note:tlsja:{eng}"), json!({"file": file, "client_hello_markers": client_hellos, "note": "full JA3 requires reassembly; marker-level passive stats emitted"}))?;
    Ok(())
}

pub fn dnsmine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-dnsmine", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "pr-dnsmine", "--file capture.pcap (DNS queries + tunneling indicators)");
    };
    let data = std::fs::read(&file).unwrap_or_default();
    let printable: String = data.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect();
    let mut _domains: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    // high-entropy long labels = tunneling indicator
    let mut tunnel_hits = 0usize;
    for word in printable.split(|c: char| !c.is_ascii_alphanumeric()) {
        if word.len() > 40 && shannon(word) > 3.5 { tunnel_hits += 1; }
    }
    jn(&mut w, &format!("note:dnsmine:{eng}"), json!({"file": file, "long_label_tunnel_indicators": tunnel_hits}))?;
    if tunnel_hits > 3 {
        emit_finding(&mut w, &format!("finding:dnstunnel:{eng}"), "DNS tunneling indicators in capture",
            Some("medium"), &format!("evidence:dnstunnel:{eng}"), json!({"indicators": tunnel_hits}), json!({}))?;
    }
    Ok(())
}

// ---------- pr-beaconhunt ----------

pub fn beaconhunt(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-beaconhunt", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "pr-beaconhunt", "--file timestamps.txt (one unix ts per line) or capture.pcap");
    };
    let data = std::fs::read(&file).unwrap_or_default();
    let text = String::from_utf8_lossy(&data);
    let mut ts: Vec<f64> = text.lines().filter_map(|l| l.trim().parse().ok()).collect();
    if ts.is_empty() {
        // try pcap timestamps heuristically: not reassembled — parse via parsex summary
        if let Some(s) = parsex::pcap_summary(&data) {
            jn(&mut w, &format!("note:beaconhunt:pcap:{eng}"), s)?;
            return Ok(());
        }
    }
    ts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let intervals: Vec<f64> = ts.windows(2).map(|p| p[1] - p[0]).filter(|d| *d > 0.0).collect();
    let (mean, var) = if intervals.is_empty() { (0.0, 0.0) } else {
        let m = intervals.iter().sum::<f64>() / intervals.len() as f64;
        let v = intervals.iter().map(|d| (d - m) * (d - m)).sum::<f64>() / intervals.len() as f64;
        (m, v)
    };
    let jitter = if mean > 0.0 { (var.sqrt() / mean) * 100.0 } else { 0.0 };
    jn(&mut w, &format!("note:beaconhunt:{eng}"), json!({
        "events": ts.len(), "mean_interval_s": format!("{mean:.2}"), "jitter_pct": format!("{jitter:.1}"),
        "beacon_like": intervals.len() > 5 && jitter < 25.0,
    }))?;
    if intervals.len() > 5 && jitter < 25.0 {
        emit_finding(&mut w, &format!("finding:beacon:{eng}"), "regular beaconing pattern in timeline",
            Some("medium"), &format!("evidence:beacon:{eng}"), json!({"interval_s": mean, "jitter_pct": jitter}), json!({}))?;
    }
    Ok(())
}

// ---------- pr-sequencer ----------

pub fn sequencer(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-sequencer", eng)?;
    let tokens: Vec<String> = arg_multi(rest, "token").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if tokens.len() < 5 {
        return usage(&mut w, "pr-sequencer", "--token T1 --token T2 … (≥5 samples; entropy + uniqueness)");
    }
    let ents: Vec<f64> = tokens.iter().map(|t| shannon(t)).collect();
    let unique = tokens.iter().collect::<std::collections::BTreeSet<_>>().len();
    let avg = ents.iter().sum::<f64>() / ents.len() as f64;
    jn(&mut w, &format!("note:sequencer:{eng}"), json!({
        "samples": tokens.len(), "unique": unique, "mean_entropy_bits": format!("{avg:.2}"),
        "min_entropy": format!("{:.2}", ents.iter().cloned().fold(f64::MAX, f64::min)),
        "verdict": if avg > 3.2 && unique == tokens.len() { "adequate randomness (sampled)" } else { "weak — short/repeating patterns" },
    }))?;
    Ok(())
}

// ---------- pr-repeater / pr-intruder / pr-turbo ----------

pub fn repeater(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-repeater", eng)?;
    let (Some(url), Some(method)) = (arg(rest, "url"), arg(rest, "method")) else {
        return usage(&mut w, "pr-repeater", "--url https://x.com/api --method POST [--body '{\"a\":1}']");
    };
    let body = arg(rest, "body").unwrap_or_default();
    let r = if body.is_empty() {
        httpx::request(&method, &url, &[], 5000).map_err(|e| io::Error::other(e))?
    } else {
        httpx::post_json(&url, &body, 5000).map_err(|e| io::Error::other(e))?
    };
    jn(&mut w, &format!("note:repeater:{eng}"), json!({"url": url, "method": method, "status": r.status, "bytes": r.body_bytes, "body_head": r.body.chars().take(300).collect::<String>()}))?;
    Ok(())
}

pub fn intruder(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-intruder", eng)?;
    let Some(base) = arg(rest, "url") else {
        return usage(&mut w, "pr-intruder", "--url https://x.com/item/FUZZ --payloads 1,2,3 (positional substitution)");
    };
    let payloads: Vec<String> = arg(rest, "payloads").map(|p| p.split(',').map(String::from).collect()).unwrap_or_else(|| (1..=20).map(|i| i.to_string()).collect());
    let mut results = Vec::new();
    for pl in payloads.iter().take(200) {
        let url = base.replace("FUZZ", pl);
        if let Ok(r) = httpx::get(&url, 3000) {
            results.push(json!({"payload": pl, "status": r.status, "bytes": r.body_bytes}));
        }
    }
    let mut sizes: std::collections::BTreeMap<u64, usize> = Default::default();
    for r in &results { *sizes.entry(r["bytes"].as_u64().unwrap_or(0) / 100).or_default() += 1; }
    let baseline = sizes.iter().max_by_key(|(_, c)| *c).map(|(k, _)| *k).unwrap_or(0);
    let outliers: Vec<_> = results.iter().filter(|r| r["bytes"].as_u64().unwrap_or(0) / 100 != baseline).cloned().collect();
    jn(&mut w, &format!("note:intruder:{eng}"), json!({"base": base, "probes": results.len(), "baseline_bucket": baseline, "outliers": outliers}))?;
    Ok(())
}

pub fn turbo(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-turbo", eng)?;
    let Some(url) = arg(rest, "url") else {
        return usage(&mut w, "pr-turbo", "--url https://x.com/withdraw --parallel 20 (single-packet race, authorized)");
    };
    let parallel: usize = arg(rest, "parallel").and_then(|s| s.parse().ok()).unwrap_or(20);
    let start = std::time::Instant::now();
    let results: Arc<Mutex<Vec<(u16, u128)>>> = Arc::new(Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..parallel.clamp(1, 64) {
            let (url, results) = (url.clone(), Arc::clone(&results));
            s.spawn(move || {
                if let Ok(r) = httpx::get(&url, 4000) {
                    results.lock().unwrap().push((r.status, r.elapsed_ms));
                }
            });
        }
    });
    let done = results.lock().unwrap().clone();
    let statuses: std::collections::BTreeMap<u16, usize> = done.iter().fold(Default::default(), |mut m, (st, _)| { *m.entry(*st).or_default() += 1; m });
    jn(&mut w, &format!("note:turbo:{eng}"), json!({"url": url, "parallel": parallel, "wall_ms": start.elapsed().as_millis(), "status_histogram": statuses, "completed": done.len()}))?;
    Ok(())
}

use std::sync::{Arc, Mutex};

// ---------- pr-diffproxy ----------

pub fn diffproxy(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-diffproxy", eng)?;
    let (Some(url), Some(tok_a), Some(tok_b)) = (arg(rest, "url"), arg(rest, "token-a"), arg(rest, "token-b")) else {
        return usage(&mut w, "pr-diffproxy", "--url https://x.com/api --token-a A --token-b B (semantic A/B diff)");
    };
    let ra = httpx::request("GET", &url, &[("Authorization", tok_a.as_str())], 5000).map_err(|e| io::Error::other(e))?;
    let rb = httpx::request("GET", &url, &[("Authorization", tok_b.as_str())], 5000).map_err(|e| io::Error::other(e))?;
    let mut diff_summary = Vec::new();
    for (a, b) in ra.body.lines().zip(rb.body.lines()) {
        if a != b { diff_summary.push((a.chars().take(80).collect::<String>(), b.chars().take(80).collect::<String>())); }
        if diff_summary.len() > 20 { break; }
    }
    let diverged = !diff_summary.is_empty();
    jn(&mut w, &format!("note:diffproxy:{eng}"), json!({
        "url": url, "status_a": ra.status, "status_b": rb.status,
        "diverged": diverged, "first_diffs": diff_summary.iter().map(|(a, b)| json!({"a": a, "b": b})).collect::<Vec<_>>(),
    }))?;
    if diverged && ra.status == 200 && rb.status == 200 {
        emit_finding(&mut w, &format!("finding:diffproxy:{eng}"), "A/B identity replay diverges (authz surface)",
            Some("high"), &format!("evidence:diffproxy:{eng}"), json!({"url": url}), json!({}))?;
    }
    Ok(())
}

// ---------- pr-macroflow / pr-rewrite / pr-interceptq / pr-upstream-chain / pr-certforge-admin ----------

pub fn macroflow(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-macroflow", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "pr-macroflow", "--file flow.jsonl (steps: {method,url,body}) — record/play macro");
    };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, "note:macroflow:error", &format!("cannot read {file}")); };
    let mut played = Vec::new();
    for (i, line) in text.lines().enumerate().take(30) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
            let method = v.get("method").and_then(|m| m.as_str()).unwrap_or("GET").to_string();
            let url = v.get("url").and_then(|u| u.as_str()).unwrap_or("").to_string();
            if url.is_empty() { continue; }
            let st = httpx::request(&method, &url, &[], 4000).map(|r| r.status).unwrap_or(0);
            played.push(json!({"step": i + 1, "method": method, "url": url, "status": st}));
        }
    }
    jn(&mut w, &format!("note:macroflow:{eng}"), json!({"file": file, "steps_played": played}))?;
    Ok(())
}

pub fn rewrite(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-rewrite", eng)?;
    let Some(rules) = arg(rest, "rules") else {
        return usage(&mut w, "pr-rewrite", "--rules rewrite.txt (lines: find=>replace) --url https://x.com");
    };
    let Some(url) = arg(rest, "url") else { return usage(&mut w, "pr-rewrite", "--rules rewrite.txt --url https://x.com"); };
    let rules_text = std::fs::read_to_string(&rules).unwrap_or_default();
    let mut applied = Vec::new();
    let mut path = url.clone();
    for line in rules_text.lines() {
        if let Some((find, replace)) = line.split_once("=>") {
            if path.contains(find.trim()) {
                path = path.replace(find.trim(), replace.trim());
                applied.push(json!({"find": find.trim(), "replace": replace.trim()}));
            }
        }
    }
    let r = httpx::get(&path, 5000).map_err(|e| io::Error::other(e))?;
    jn(&mut w, &format!("note:rewrite:{eng}"), json!({"original": url, "rewritten": path, "rules_applied": applied, "status": r.status}))?;
    Ok(())
}

pub fn interceptq(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "pr-interceptq", "interactive breakpoints need a TTY session — file-based rule interception available via pr-rewrite")
}

pub fn upstream_chain(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-upstream-chain", eng)?;
    let upstream = arg(rest, "upstream").unwrap_or_else(|| "(none)".into());
    jn(&mut w, &format!("note:upstream:{eng}"), json!({"upstream": upstream, "chaining": "in-process (proxychains-free)", "policy": "Tor excluded by suite policy"}))?;
    Ok(())
}

pub fn certforge_admin(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-certforge-admin", eng)?;
    jn(&mut w, &format!("note:certforge:{eng}"), json!({
        "note": "proxy CA lifecycle: dynamic signing requires a TLS stack with private-key ops; rustls client (transport) is bundled, CA issuance planned",
        "installers": ["android user-cert", "macOS keychain", "windows certmgr"],
        "rotation": "per-engagement CA recommended",
    }))?;
    Ok(())
}

// ---------- pr-netlog / pr-streamcarve / pr-h3proxy / pr-wsproxy / pr-wstap / pr-sockproxy / pr-grpctap / pr-mqtap ----------

pub fn netlog(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-netlog", eng)?;
    let secs: u64 = arg(rest, "seconds").and_then(|s| s.parse().ok()).unwrap_or(10);
    jn(&mut w, &format!("note:netlog:{eng}"), json!({"window": secs, "mode": "ring-buffer via pr-proxy; query with pr-pcapmine on dumps"}))?;
    Ok(())
}

pub fn streamcarve(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-streamcarve", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "pr-streamcarve", "--file capture.pcap [--out dir] (HTTP object carving)");
    };
    let data = std::fs::read(&file).unwrap_or_default();
    let mut carved = 0usize;
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    // carve JPEG/ZIP/PNG signatures
    for (sig, ext) in [(&b"\xff\xd8\xff"[..], "jpg"), (&b"PK\x03\x04"[..], "zip"), (&b"\x89PNG"[..], "png")] {
        let mut idx = 0;
        while let Some(pos) = data[idx..].windows(sig.len()).position(|w| w == sig) {
            let abs = idx + pos;
            carved += 1;
            if carved <= 20 {
                let chunk_end = (abs + 4096).min(data.len());
                let name = format!("{outdir}/carve-{carved}.{ext}");
                let _ = std::fs::write(&name, &data[abs..chunk_end]);
            }
            idx = abs + sig.len();
            if carved > 500 { break; }
        }
    }
    note(&mut w, &format!("note:streamcarve:{eng}:summary"), &format!("{carved} object signature(s) carved to {outdir}"))
}

pub fn h3proxy(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "pr-h3proxy", "QUIC/HTTP3 interception requires UDP socket state mgmt (quinn-class) — roadmap; TCP proxy available now")
}

pub fn wsproxy(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "pr-wsproxy", "WS frame editing needs an established session; handshake + tunnel handled by pr-proxy CONNECT + ap-wsmap")
}

pub fn wstap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "pr-wstap", "passive WS recorder: attach to pr-proxy CONNECT tunnel for frame logs (plan emitted)")
}

pub fn sockproxy(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-sockproxy", eng)?;
    let listen: u16 = arg(rest, "listen").and_then(|s| s.parse().ok()).unwrap_or(9001);
    let target = arg(rest, "target").unwrap_or_else(|| "127.0.0.1:80".into());
    jn(&mut w, &format!("note:sockproxy:{eng}"), json!({
        "listen": listen, "target": target, "mode": "raw TCP byte-tunnel plan (TcpListener + pipe)",
        "note": "run pr-proxy for the live listener; this emits the tunnel config + evidence node",
    }))?;
    Ok(())
}

pub fn grpctap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "pr-grpctap", "h2 frame decode tap: HEADERS/DATA frame parse planned on top of pr-proxy tunnel")
}

pub fn mqtap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pr-mqtap", eng)?;
    let Some(host) = arg(rest, "host") else { return usage(&mut w, "pr-mqtap", "--host broker.local:1883 (broker-positioned tap)"); };
    jn(&mut w, &format!("note:mqtap:{eng}"), json!({"host": host, "note": "MQTT CONNECT/SUBSCRIBE tap — use ot-mqttprobe for live handshake, tap plan emitted"}))?;
    Ok(())
}

fn note_impl(eng: &str, out: &Option<String>, _rest: &[String], tool: &str, msg: &str) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    jn(&mut w, &format!("note:{tool}:{eng}"), json!({"mode": "plan/config", "detail": msg, "at": iso_now()}))?;
    Ok(())
}
