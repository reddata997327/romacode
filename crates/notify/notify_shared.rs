// Rust-only structural module (see AUDIT-RUST-PORT.md).
// STATUS: real implementation.
//! Shared pure helpers for the notify channel implementations. The ported
//! files keep their Go-style methods; these are the module-level primitives
//! they share.

pub fn err_obj(msg: impl std::fmt::Display) -> serde_json::Value {
    serde_json::json!({ "error": msg.to_string() })
}

pub fn ok_obj() -> serde_json::Value {
    serde_json::json!({ "ok": true })
}

pub fn jstr(v: &serde_json::Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or_default().to_string()
}

pub fn ji64(v: &serde_json::Value, key: &str) -> i64 {
    v.get(key).and_then(|x| x.as_i64()).unwrap_or(0)
}

pub fn jarr(v: &serde_json::Value, key: &str) -> Vec<serde_json::Value> {
    v.get(key).and_then(|x| x.as_array()).cloned().unwrap_or_default()
}

pub fn fnv64_hex(data: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    format!("{h:016x}")
}

pub fn severity_rank(sev: String) -> serde_json::Value {
    let r = match sev.to_lowercase().as_str() {
        "info" => 10, "low" => 20, "medium" => 40, "high" => 60, "critical" => 80, _ => 0,
    };
    serde_json::json!(r)
}

pub fn markdown_title(t: String, _c: String) -> String {
    format!("**{t}**")
}

pub fn markdown_escape(s: String) -> String {
    s.replace('*', "\\*").replace('_', "\\_").replace('[', "\\[").replace('`', "\\`")
}

pub fn telegram_escape(s: String) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn telegram_endpoint(token: String, method: String) -> serde_json::Value {
    serde_json::json!(format!("https://api.telegram.org/bot{}/{}", token, method))
}

pub fn slack_escape(s: String) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn html_severity_color(sev: String) -> serde_json::Value {
    let c = match sev.to_lowercase().as_str() {
        "critical" => "#d0342c", "high" => "#e07b00", "medium" => "#c9a300",
        "low" => "#3b82f6", _ => "#6b7280",
    };
    serde_json::json!(c)
}

pub fn html_escape(s: String) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn validate_http_url(url: String) -> serde_json::Value {
    serde_json::json!(url.starts_with("http://") || url.starts_with("https://"))
}

pub fn has_line_break(s: String) -> bool {
    s.contains('\n') || s.contains('\r')
}

pub fn sender_address(from: String) -> serde_json::Value {
    let a = from.trim();
    serde_json::json!(a.trim_start_matches(char::from(60)).trim_end_matches(char::from(62)).to_string())
}

pub fn message_id_domain(from: String) -> serde_json::Value {
    let addr = sender_address(from).as_str().unwrap_or("").to_string();
    serde_json::json!(addr.rsplit_once(char::from(64)).map(|(_l, d)| d.to_string()).unwrap_or_else(|| "roma.local".to_string()))
}

pub fn smtp_reply_code(reply: String) -> Result<i64, crate::RomaError> {
    let first = reply.lines().next().unwrap_or("").trim().to_string();
    Ok(first.get(..3).and_then(|s| s.parse::<i64>().ok()).unwrap_or(500))
}

pub fn email_dial(host: String, port: u16) -> Result<std::net::TcpStream, crate::RomaError> {
    std::net::TcpStream::connect((host.as_str(), port)).map_err(|e| crate::RomaError(e.to_string()))
}

pub fn build_email_message(from: String, to: String, subject: String, body: String) -> String {
    let mid_domain = message_id_domain(from.clone()).as_str().unwrap_or("roma.local").to_string();
    let mid = format!("<{}.{}@{}>", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(), mid_domain);
    let subject = if has_line_break(subject.clone()) { "subject redacted".to_string() } else { subject };
    format!("From: {}\r\nTo: {}\r\nSubject: {}\r\nMessage-ID: {}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{}",
        from, to, subject, mid, body)
}
