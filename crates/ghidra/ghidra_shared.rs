// Rust-only structural module (see AUDIT-RUST-PORT.md).
// STATUS: real implementation.
//! Ghidra bridge HTTP helpers (reqwest blocking).
pub fn err_obj(msg: impl std::fmt::Display) -> serde_json::Value { serde_json::json!({"error": msg.to_string()}) }
pub fn ok_obj() -> serde_json::Value { serde_json::json!({"ok": true}) }
pub fn jstr(v: &serde_json::Value, k: &str) -> String { v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string() }
pub fn ji64(v: &serde_json::Value, k: &str) -> i64 { v.get(k).and_then(|x| x.as_i64()).unwrap_or(0) }
pub fn jarr(v: &serde_json::Value, k: &str) -> Vec<serde_json::Value> { v.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default() }

pub fn url_encode(s: String) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn ghidra_get(url: String) -> serde_json::Value {
    let url = if url.starts_with("http") { url } else { format!("http://127.0.0.1:8191{}", url) };
    match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
    {
        Ok(c) => match c.get(url).send() {
            Ok(r) => {
                let status = r.status().as_u16() as i64;
                match r.json::<serde_json::Value>() {
                    Ok(mut v) => { v.as_object_mut().map(|o| o.insert("status".into(), serde_json::json!(status))); v }
                    Err(_) => serde_json::json!({"status": status}),
                }
            }
            Err(e) => err_obj(format!("ghidra bridge: {e}")),
        },
        Err(e) => err_obj(format!("ghidra client: {e}")),
    }
}

pub fn ghidra_post(url: String, body: serde_json::Value) -> serde_json::Value {
    let url = if url.starts_with("http") { url } else { format!("http://127.0.0.1:8191{}", url) };
    match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
    {
        Ok(c) => match c.post(url).json(&body).send() {
            Ok(r) => {
                let status = r.status().as_u16() as i64;
                match r.json::<serde_json::Value>() {
                    Ok(mut v) => { v.as_object_mut().map(|o| o.insert("status".into(), serde_json::json!(status))); v }
                    Err(_) => serde_json::json!({"status": status}),
                }
            }
            Err(e) => err_obj(format!("ghidra bridge: {e}")),
        },
        Err(e) => err_obj(format!("ghidra client: {e}")),
    }
}
