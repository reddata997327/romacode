//! artx — artifact analysis engine: file walking, capture framing, dump
//! decoding, IQ/statistics batteries and text signature batteries.
//!
//! Every category tool that audits a *provided artifact* (pcap, hci log, dump,
//! export, ledger, config) reaches its numbers through this module, so the
//! numbers are computed from bytes rather than described.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// ---------------------------------------------------------------- file walking

/// Recursively collect files under `path` (a file is returned as itself).
pub fn collect_files(path: &str, cap: usize) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let p = Path::new(path);
    if p.is_file() {
        out.push(p.to_path_buf());
        return out;
    }
    fn walk(dir: &Path, out: &mut Vec<PathBuf>, cap: usize, depth: u8) {
        if depth > 6 || out.len() >= cap {
            return;
        }
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if out.len() >= cap {
                return;
            }
            if p.is_dir() {
                walk(&p, out, cap, depth + 1);
            } else if p.is_file() {
                out.push(p);
            }
        }
    }
    walk(p, &mut out, cap, 0);
    out.sort();
    out
}

/// Which files under `path` contain at least one of `needles` (case-insensitive),
/// returning `(path, matched needle, byte offset, line snippet)` tuples.
pub fn grep_files(path: &str, needles: &[&str], max_hits: usize, cap_files: usize) -> Vec<Value> {
    let mut hits = Vec::new();
    for f in collect_files(path, cap_files) {
        let Ok(data) = fs::read(&f) else { continue };
        let text = String::from_utf8_lossy(&data).to_lowercase();
        for n in needles {
            let needle = n.to_lowercase();
            let Some(pos) = text.find(&needle) else { continue };
            let line = text[..pos].matches('\n').count() + 1;
            let start = text[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let end = text[pos..].find('\n').map(|i| pos + i).unwrap_or(text.len());
            let snippet: String = text[start..end.min(start + 200)].trim().to_string();
            hits.push(json!({
                "file": f.display().to_string(),
                "needle": n,
                "line": line,
                "offset": pos,
                "snippet": snippet,
            }));
            if hits.len() >= max_hits {
                return hits;
            }
            break;
        }
    }
    hits
}

// ---------------------------------------------------------------- binaries

/// Magic-byte fingerprint of a file head.
pub fn magic(head: &[u8]) -> &'static str {
    match head {
        h if h.starts_with(b"\x7fELF") => "elf",
        h if h.starts_with(b"MZ") => "pe",
        h if h.starts_with(b"\xd4\xc3\xb2\xa1") || h.starts_with(b"\xa1\xb2\xc3\xd4") => "pcap",
        h if h.starts_with(b"\x0a\x0d\x0d\x0a") => "pcapng",
        h if h.starts_with(b"PK\x03\x04") => "zip",
        h if h.starts_with(b"\x1f\x8b") => "gzip",
        h if h.starts_with(b"SQLite format 3") => "sqlite",
        h if h.starts_with(b"NXSB") => "apfs",
        h if h.starts_with(b"\x89PNG") => "png",
        h if h.starts_with(b"\xff\xd8\xff") => "jpeg",
        h if h.starts_with(b"%PDF") => "pdf",
        h if h.starts_with(b"\x00\x00\x00") && h.len() >= 8 && &h[4..8] == b"ftyp" => "mp4",
        h if h.starts_with(b"dex\n") => "dex",
        h if h.starts_with(b"\xcf\xfa\xed\xfe") || h.starts_with(b"\xfe\xed\xfa") => "macho",
        h if h.iter().take(4).all(|b| b.is_ascii_graphic() || *b == b' ') => "text",
        _ => "binary",
    }
}

/// Shannon entropy (bits/byte) of raw bytes.
pub fn entropy_bytes(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut counts = [0u64; 256];
    for b in data {
        counts[*b as usize] += 1;
    }
    let n = data.len() as f64;
    counts
        .iter()
        .filter(|c| **c > 0)
        .map(|c| {
            let p = *c as f64 / n;
            -p * p.log2()
        })
        .sum()
}

/// Printable strings of at least `min_len` in a byte buffer (capped).
pub fn strings(data: &[u8], min_len: usize, cap: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for &b in data {
        if (0x20..0x7f).contains(&b) {
            cur.push(b as char);
        } else {
            if cur.len() >= min_len {
                out.push(std::mem::take(&mut cur));
                if out.len() >= cap {
                    return out;
                }
            }
            cur.clear();
        }
    }
    if cur.len() >= min_len && out.len() < cap {
        out.push(cur);
    }
    out
}

// ---------------------------------------------------------------- pcap framing

/// One parsed frame summary from a pcap file.
#[derive(Debug, Clone)]
pub struct Frame {
    pub ts: u64,
    pub caplen: usize,
    pub linktype: u32,
    pub ethertype: Option<u16>,
    pub ip_proto: Option<u8>,
    pub src: Option<String>,
    pub dst: Option<String>,
    pub sport: Option<u16>,
    pub dport: Option<u16>,
    pub payload: Vec<u8>,
}

fn bytes_to_ip(b: &[u8]) -> String {
    match b.len() {
        4 => format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]),
        16 => {
            let mut parts = Vec::new();
            for c in b.chunks(2) {
                parts.push(format!("{:x}", u16::from_be_bytes([c[0], c[1]])));
            }
            parts.join(":")
        }
        _ => String::new(),
    }
}

/// Parse a pcap file into frames (Ethernet or raw-IP link types).
pub fn pcap_frames(data: &[u8], cap: usize) -> Option<Vec<Frame>> {
    if data.len() < 24 {
        return None;
    }
    let magic = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let le = matches!(magic, 0xa1b2c3d4 | 0xa1b23c4d);
    if !le && !matches!(magic, 0xd4c3b2a1 | 0x4d3cb2a1) {
        return None;
    }
    let rd16 = |b: &[u8]| {
        if le {
            u16::from_le_bytes([b[0], b[1]])
        } else {
            u16::from_be_bytes([b[0], b[1]])
        }
    };
    let rd32 = |b: &[u8]| {
        if le {
            u32::from_le_bytes([b[0], b[1], b[2], b[3]])
        } else {
            u32::from_be_bytes([b[0], b[1], b[2], b[3]])
        }
    };
    let linktype = rd32(&data[20..24]);
    let mut out = Vec::new();
    let mut p = 24usize;
    while p + 16 <= data.len() && out.len() < cap {
        let ts = rd32(&data[p..p + 4]) as u64;
        let caplen = rd32(&data[p + 8..p + 12]) as usize;
        p += 16;
        if caplen == 0 || caplen > data.len().saturating_sub(p) || caplen > 262_144 {
            break;
        }
        let pkt = &data[p..p + caplen];
        p += caplen;
        let mut f = Frame {
            ts,
            caplen,
            linktype,
            ethertype: None,
            ip_proto: None,
            src: None,
            dst: None,
            sport: None,
            dport: None,
            payload: Vec::new(),
        };
        // offset of the IP header depends on the link type
        let (ip_off, eth) = match linktype {
            1 => (14usize, Some(pkt)),
            101 | 12 | 14 => (0usize, None),
            113 => (16usize, None),
            _ => (14usize, Some(pkt)),
        };
        if let Some(e) = eth {
            if e.len() >= 14 {
                f.ethertype = Some(rd16(&e[12..14]));
            }
        }
        if pkt.len() > ip_off + 20 {
            let ip = &pkt[ip_off..];
            let ver = ip[0] >> 4;
            if ver == 4 {
                let ihl = (ip[0] & 0x0f) as usize * 4;
                f.ip_proto = Some(ip[9]);
                f.src = Some(bytes_to_ip(&ip[12..16]));
                f.dst = Some(bytes_to_ip(&ip[16..20]));
                let l4 = ip_off + ihl;
                if matches!(ip[9], 6 | 17) && pkt.len() >= l4 + 4 {
                    f.sport = Some(rd16(&pkt[l4..l4 + 2]));
                    f.dport = Some(rd16(&pkt[l4 + 2..l4 + 4]));
                    let hdr = if ip[9] == 6 {
                        ((pkt[l4 + 12] >> 4) as usize) * 4
                    } else {
                        8
                    };
                    if pkt.len() > l4 + hdr {
                        f.payload = pkt[l4 + hdr..].to_vec();
                    }
                }
            } else if ver == 6 && ip.len() >= 40 {
                f.ip_proto = Some(ip[6]);
                f.src = Some(bytes_to_ip(&ip[8..24]));
                f.dst = Some(bytes_to_ip(&ip[24..40]));
                let l4 = ip_off + 40;
                if matches!(ip[6], 6 | 17) && pkt.len() >= l4 + 4 {
                    f.sport = Some(rd16(&pkt[l4..l4 + 2]));
                    f.dport = Some(rd16(&pkt[l4 + 2..l4 + 4]));
                }
            }
        }
        out.push(f);
    }
    Some(out)
}

/// Count how many frames carry a payload starting with the given prefix.
pub fn count_prefixed(frames: &[Frame], prefix: &[u8]) -> usize {
    frames.iter().filter(|f| f.payload.starts_with(prefix)).count()
}

/// Protocol tallies (tcp/udp/other, top port pairs) over parsed frames.
pub fn frame_tally(frames: &[Frame]) -> Value {
    let mut tcp = 0u64;
    let mut udp = 0u64;
    let mut other = 0u64;
    let mut flows = std::collections::BTreeMap::new();
    for f in frames {
        match f.ip_proto {
            Some(6) => tcp += 1,
            Some(17) => udp += 1,
            _ => other += 1,
        }
        if let (Some(s), Some(d)) = (f.sport, f.dport) {
            *flows.entry(format!("{s}->{d}")).or_insert(0u64) += 1;
        }
    }
    let mut top: Vec<(String, u64)> = flows.into_iter().collect();
    top.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    json!({
        "frames": frames.len(),
        "tcp": tcp,
        "udp": udp,
        "other": other,
        "top_flows": top.into_iter().take(20).map(|(k, v)| json!({"flow": k, "frames": v})).collect::<Vec<_>>(),
    })
}

/// Bytes of all payloads on `port` (udp or tcp) — helper for protocol carving.
pub fn payloads_on_port(frames: &[Frame], port: u16, max: usize) -> Vec<Vec<u8>> {
    frames
        .iter()
        .filter(|f| f.sport == Some(port) || f.dport == Some(port))
        .filter(|f| !f.payload.is_empty())
        .take(max)
        .map(|f| f.payload.clone())
        .collect()
}

// ---------------------------------------------------------------- IQ / signal

/// RMS, peak, DC offset and crest factor of a signed 8-bit IQ capture.
pub fn iq_stats_bytes(data: &[u8]) -> Value {
    if data.is_empty() {
        return json!({"bytes": 0});
    }
    let mut sum_sq = 0f64;
    let mut peak = 0i32;
    let mut dc = 0f64;
    let mut n = 0f64;
    for &b in data {
        let s = (b as i32) - 128;
        sum_sq += (s * s) as f64;
        peak = peak.max(s.abs());
        dc += s as f64;
        n += 1.0;
    }
    let rms = (sum_sq / n).sqrt();
    json!({
        "samples": data.len(),
        "rms": (rms * 100.0).round() / 100.0,
        "peak": peak,
        "dc_offset": (dc / n * 100.0).round() / 100.0,
        "crest_factor": if rms > 0.0 { ((peak as f64) / rms * 100.0).round() / 100.0 } else { 0.0 },
        "entropy": (entropy_bytes(data) * 1000.0).round() / 1000.0,
    })
}

/// Interval statistics (beacon cadence, timing jitter) from a timestamp series.
pub fn interval_stats(ts: &[u64]) -> Value {
    if ts.len() < 2 {
        return json!({"samples": ts.len(), "note": "need >= 2 timestamps"});
    }
    let mut sorted: Vec<u64> = ts.to_vec();
    sorted.sort_unstable();
    let deltas: Vec<f64> = sorted
        .windows(2)
        .map(|w| (w[1] - w[0]) as f64)
        .filter(|d| *d > 0.0)
        .collect();
    if deltas.is_empty() {
        return json!({"samples": ts.len(), "note": "all timestamps identical"});
    }
    let mean = deltas.iter().sum::<f64>() / deltas.len() as f64;
    let var = deltas.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / deltas.len() as f64;
    let sd = var.sqrt();
    let mut distinct: Vec<f64> = deltas.clone();
    distinct.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    distinct.dedup();
    json!({
        "samples": ts.len(),
        "intervals": deltas.len(),
        "min": distinct.first().copied().unwrap_or(0.0),
        "max": distinct.last().copied().unwrap_or(0.0),
        "mean": (mean * 100.0).round() / 100.0,
        "stdev": (sd * 100.0).round() / 100.0,
        "distinct": distinct.len(),
        "jitter_pct": if mean > 0.0 { ((sd / mean) * 10000.0).round() / 100.0 } else { 0.0 },
        "regular": mean > 0.0 && sd / mean < 0.15,
    })
}

// ---------------------------------------------------------------- config checks

/// Evaluate a list of `(key, good_markers, bad_markers)` rules against text.
pub fn eval_rules(text: &str, rules: &[(&str, &[&str], &[&str])]) -> Value {
    let lower = text.to_lowercase();
    let mut out = serde_json::Map::new();
    for (key, bad, good) in rules {
        let bad_hit: Vec<String> = bad
            .iter()
            .filter(|m| lower.contains(&m.to_lowercase()))
            .map(|m| m.to_string())
            .collect();
        let good_hit: Vec<String> = good
            .iter()
            .filter(|m| lower.contains(&m.to_lowercase()))
            .map(|m| m.to_string())
            .collect();
        let state = if !bad_hit.is_empty() {
            "BAD"
        } else if !good_hit.is_empty() {
            "good"
        } else {
            "absent"
        };
        out.insert(
            key.to_string(),
            json!({"state": state, "bad_hits": bad_hit, "good_hits": good_hit}),
        );
    }
    Value::Object(out)
}

/// Count how many rule keys came back "BAD" in an `eval_rules` result.
pub fn bad_rule_count(rules: &Value) -> usize {
    rules
        .as_object()
        .map(|m| {
            m.values()
                .filter(|v| v.get("state").and_then(|s| s.as_str()) == Some("BAD"))
                .count()
        })
        .unwrap_or(0)
}

/// Read a JSON file, returning a typed error string for the note path.
pub fn read_json(path: &str) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("invalid JSON in {path}: {e}"))
}

/// Walk a JSON value depth-first, collecting values at any key matching `key`.
pub fn json_find_key<'a>(v: &'a Value, key: &str, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(m) => {
            for (k, val) in m {
                if k.eq_ignore_ascii_case(key) {
                    out.push(val);
                }
                json_find_key(val, key, out);
            }
        }
        Value::Array(a) => {
            for val in a {
                json_find_key(val, key, out);
            }
        }
        _ => {}
    }
}

/// Collect every string value at any key matching `key` (flattened arrays).
pub fn json_strings_for_key(v: &Value, key: &str) -> Vec<String> {
    let mut found = Vec::new();
    json_find_key(v, key, &mut found);
    let mut out = Vec::new();
    for f in found {
        match f {
            Value::String(s) => out.push(s.clone()),
            Value::Array(a) => {
                for x in a {
                    if let Value::String(s) = x {
                        out.push(s.clone());
                    }
                }
            }
            _ => {}
        }
    }
    out
}

// ---------------------------------------------------------------- misc

/// True if any path under `path` (or the file itself) exists.
pub fn artifact_present(p: &str) -> bool {
    !p.is_empty() && Path::new(p).exists()
}

/// Small de-duplicating counter used by capture census tools.
pub fn census<I: IntoIterator<Item = String>>(items: I) -> Vec<(String, usize)> {
    let mut map: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for i in items {
        *map.entry(i).or_insert(0) += 1;
    }
    let mut v: Vec<(String, usize)> = map.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}
