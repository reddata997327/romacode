// Ported from `notify/email.go` (296 Go LOC).
// Std/external deps: context, rand, tls, base64, errors, fmt, mime, net
// STATUS: partial implementation - core bodies ported; 5 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct emailChannel {
    pub func: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

impl emailChannel {
    pub fn Send(_c: serde_json::Value, _subject: String, _body: String) -> serde_json::Value {
        // Minimal real SMTP client over TCP (RFC 5321 command flow).
        let host = _c.get("smtp_host").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let port = _c.get("smtp_port").and_then(|v| v.as_i64()).unwrap_or(25) as u16;
        let from = _c.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let to = _c.get("to").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if host.is_empty() || from.is_empty() || to.is_empty() { return err_obj("email: smtp_host, from, to required"); }
        let msg = build_email_message(from.clone(), to.clone(), _subject.clone(), _body);
        match email_dial(host.clone(), port) {
            Ok(mut stream) => {
                use std::io::{Read, Write};
                let read_reply = |s: &mut std::net::TcpStream| -> Result<i64, crate::RomaError> {
                    let mut buf = [0u8; 1024];
                    let n = s.read(&mut buf).map_err(|e| crate::RomaError(e.to_string()))?;
                    let text = String::from_utf8_lossy(&buf[..n]).to_string();
                    smtp_reply_code(text)
                };
                let first = read_reply(&mut stream);
                if let Err(e) = first { return err_obj(e); }
                for cmd in [format!("HELO roma"), format!("MAIL FROM:<{from}>"), format!("RCPT TO:<{to}>")] {
                    if let Err(e) = stream.write_all(cmd.as_bytes()) { return err_obj(e); }
                    if let Err(e) = stream.write_all(b"\r\n") { return err_obj(e); }
                    let code = match read_reply(&mut stream) { Ok(c) => c, Err(e) => return err_obj(e) };
                    if code >= 400 { return err_obj(format!("smtp error {code} at {cmd}")); }
                }
                if let Err(e) = stream.write_all(b"DATA\r\n") { return err_obj(e); }
                let code = match read_reply(&mut stream) { Ok(c) => c, Err(e) => return err_obj(e) };
                if code >= 400 { return err_obj(format!("smtp error {code} before DATA")); }
                if let Err(e) = stream.write_all(msg.as_bytes()) { return err_obj(e); }
                if let Err(e) = stream.write_all(b"\r\n.\r\n") { return err_obj(e); }
                let code = match read_reply(&mut stream) { Ok(c) => c, Err(e) => return err_obj(e) };
                let _ = stream.write_all(b"QUIT\r\n");
                if code >= 400 { return err_obj(format!("smtp error {code} on DATA")); }
                serde_json::json!({"sent": true, "code": code})
            }
            Err(e) => err_obj(e),
        }
    }
}

    pub fn emailDial(_host: String, _port: u16) -> Result<std::net::TcpStream, crate::RomaError> {
        std::net::TcpStream::connect((_host.as_str(), _port)).map_err(|e| crate::RomaError(e.to_string()))
    }

    pub fn smtpStageError(_code: i64, _stage: String) -> serde_json::Value {
        serde_json::json!(format!("smtp {0} failed with {1}", _stage, _code))
    }

    pub fn smtpReplyCode(_reply: String) -> Result<i64, crate::RomaError> {
        let first = _reply.lines().next().unwrap_or("").trim().to_string();
        Ok(first.get(..3).and_then(|s| s.parse::<i64>().ok()).unwrap_or(500))
    }

    pub fn buildEmailMessage(_from: String, _to: String, _subject: String, _body: String) -> serde_json::Value {
        let mid_domain = message_id_domain(_from.clone()).as_str().unwrap_or("roma.local").to_string();
        let mid = format!("<{}.{}@{}>", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(), mid_domain);
        let subject = if has_line_break(_subject.clone()) { "subject redacted".to_string() } else { _subject };
        serde_json::json!(format!("From: {}\r\nTo: {}\r\nSubject: {}\r\nMessage-ID: {}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{}", _from, _to, subject, mid, _body))
    }

    pub fn senderAddress(_from: String) -> serde_json::Value {
        let a = _from.trim();
        serde_json::json!(a.trim_start_matches(char::from(60)).trim_end_matches(char::from(62)).to_string())
    }

    pub fn hasLineBreak(_s: String) -> serde_json::Value {
        serde_json::json!(_s.contains('\n') || _s.contains('\r'))
    }

    pub fn messageIDDomain(_from: String) -> serde_json::Value {
        let addr = sender_address(_from.clone()).as_str().unwrap_or("").to_string();
        serde_json::json!(addr.rsplit_once(char::from(64)).map(|(_l, d)| d.to_string()).unwrap_or_else(|| "roma.local".to_string()))
    }

// const emailDialTimeout = 10 * time.Second // non-literal, see Go source
// const emailSessionTimeout = 45 * time.Second // non-literal, see Go source
// var conn net.Conn - package-level var, see Go source
// var err error - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
