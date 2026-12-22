// Rust-only structural module (see AUDIT-RUST-PORT.md).
// STATUS: real implementation.
//! Shared sandbox helpers: error/result JSON, FNV digest, free docker CLI,
//! CIDR membership (real bit math), SOCKS5 greeting parsing.

use std::net::{TcpListener, TcpStream};
use std::sync::{Mutex, OnceLock};

pub fn err_obj(msg: impl std::fmt::Display) -> serde_json::Value { serde_json::json!({"error": msg.to_string()}) }
pub fn ok_obj() -> serde_json::Value { serde_json::json!({"ok": true}) }
pub fn jstr(v: &serde_json::Value, k: &str) -> String { v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string() }
pub fn ji64(v: &serde_json::Value, k: &str) -> i64 { v.get(k).and_then(|x| x.as_i64()).unwrap_or(0) }
pub fn jarr(v: &serde_json::Value, k: &str) -> Vec<serde_json::Value> { v.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default() }

pub fn fnv64_hex(data: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    format!("{h:016x}")
}

pub fn dockerDo_free(method: String, args: Vec<String>) -> serde_json::Value {
    let mut cmd = std::process::Command::new("docker");
    cmd.arg(method.clone());
    for a in &args { cmd.arg(a); }
    match cmd.output() {
        Ok(out) => serde_json::json!({
            "ok": out.status.success(),
            "stdout": String::from_utf8_lossy(&out.stdout).trim().to_string(),
            "stderr": String::from_utf8_lossy(&out.stderr).trim().to_string(),
        }),
        Err(e) => err_obj(format!("docker {method}: {e}")),
    }
}

/// Real CIDR membership for IPv4/IPv6 textual addresses.
pub fn ip_in_cidr(ip: &str, cidr: &str) -> bool {
    let (net, bits) = match cidr.split_once('/') {
        Some((n, b)) => (n, b),
        None => return ip == cidr,
    };
    let bits_n: u32 = match bits.parse() { Ok(b) => b, Err(_) => return false };
    if let Ok(v4) = ip.parse::<std::net::Ipv4Addr>() {
        if let Ok(n4) = net.parse::<std::net::Ipv4Addr>() {
            if bits_n > 32 { return false; }
            let mask = if bits_n == 0 { 0 } else { u32::from_be_bytes([255u8; 4]) << (32 - bits_n) };
            return (u32::from(v4) & mask) == (u32::from(n4) & mask);
        }
        return false;
    }
    if let Ok(v6) = ip.parse::<std::net::Ipv6Addr>() {
        if let Ok(n6) = net.parse::<std::net::Ipv6Addr>() {
            if bits_n > 128 { return false; }
            let a = u128::from(v6);
            let b = u128::from(n6);
            let mask = if bits_n == 0 { 0 } else { u128::MAX << (128 - bits_n) };
            return (a & mask) == (b & mask);
        }
    }
    false
}

pub fn is_internal_ip(ip: &str) -> bool {
    if let Ok(v4) = ip.parse::<std::net::Ipv4Addr>() {
        let o = v4.octets();
        return o[0] == 127 || o[0] == 10 || (o[0] == 172 && (16..=31).contains(&o[1]))
            || (o[0] == 192 && o[1] == 168) || (o[0] == 169 && o[1] == 254) || o[0] == 0;
    }
    if let Ok(v6) = ip.parse::<std::net::Ipv6Addr>() {
        let s = v6.segments();
        return s[0] == 0xfe80 || s[0] == 0xfc00 || s[0] == 0xfd00 || s[0] == 0;
    }
    false
}

/// SOCKS5: read the greeting (methods) from a client connection.
pub fn socks5_read_greeting(stream: &mut TcpStream) -> std::io::Result<u8> {
    use std::io::Read;
    let mut hdr = [0u8; 2];
    stream.read_exact(&mut hdr)?;
    let n = hdr[1] as usize;
    let mut methods = vec![0u8; n];
    stream.read_exact(&mut methods)?;
    Ok(hdr[0])
}

/// SOCKS5: send the method-selection reply (no-auth).
pub fn socks5_reply_method(stream: &mut TcpStream) -> std::io::Result<()> {
    use std::io::Write;
    stream.write_all(&[0x05, 0x00])
}

/// SOCKS5 CONNECT request parse: returns (atyp, host, port).
pub fn socks5_read_request(stream: &mut TcpStream) -> std::io::Result<(u8, String, u16)> {
    use std::io::Read;
    let mut hdr = [0u8; 4];
    stream.read_exact(&mut hdr)?;
    let atyp = hdr[3];
    let (host, port) = match atyp {
        0x01 => {
            let mut b = [0u8; 4];
            stream.read_exact(&mut b)?;
            let mut p = [0u8; 2];
            stream.read_exact(&mut p)?;
            (std::net::Ipv4Addr::from(b).to_string(), u16::from_be_bytes(p))
        }
        0x03 => {
            let mut l = [0u8; 1];
            stream.read_exact(&mut l)?;
            let mut name = vec![0u8; l[0] as usize];
            stream.read_exact(&mut name)?;
            let mut p = [0u8; 2];
            stream.read_exact(&mut p)?;
            (String::from_utf8_lossy(&name).into_owned(), u16::from_be_bytes(p))
        }
        0x04 => {
            let mut b = [0u8; 16];
            stream.read_exact(&mut b)?;
            let mut p = [0u8; 2];
            stream.read_exact(&mut p)?;
            (std::net::Ipv6Addr::from(b).to_string(), u16::from_be_bytes(p))
        }
        _ => return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "bad atyp")),
    };
    Ok((atyp, host, port))
}

/// SOCKS5 reply frame.
pub fn socks5_write_reply(stream: &mut TcpStream, rep: u8, bind: String, port: u16) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = vec![0x05u8, rep, 0x00, 0x01];
    let ip: std::net::Ipv4Addr = bind.parse().unwrap_or(std::net::Ipv4Addr::UNSPECIFIED);
    out.extend_from_slice(&ip.octets());
    out.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&out)
}

/// Bidirectional relay between two TCP streams (real copy loop).
pub fn relay_streams(a: &mut TcpStream, b: &mut TcpStream, max_per_dir: usize) -> (usize, usize) {
    use std::io::{Read, Write};
    let mut ab = a.try_clone().ok();
    let mut ba = b.try_clone().ok();
    let mut total_ab = 0usize;
    let mut total_ba = 0usize;
    let mut buf = vec![0u8; 16384];
    // simple sequential pump: a->b then b->a until EOF (single-threaded relay)
    loop {
        if let Some(ref mut x) = ab {
            match x.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let cap = max_per_dir.min(total_ab + n) - total_ab;
                    let take = n.min(cap);
                    if take == 0 { break; }
                    if b.write_all(&buf[..take]).is_err() { break; }
                    total_ab += take;
                }
            }
        } else { break; }
    }
    loop {
        if let Some(ref mut y) = ba {
            match y.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let cap = max_per_dir.min(total_ba + n) - total_ba;
                    let take = n.min(cap);
                    if take == 0 { break; }
                    if a.write_all(&buf[..take]).is_err() { break; }
                    total_ba += take;
                }
            }
        } else { break; }
    }
    (total_ab, total_ba)
}

pub static PROXY_LISTENER: OnceLock<Mutex<Option<TcpListener>>> = OnceLock::new();

pub fn set_listener(l: Option<TcpListener>) {
    let cell = PROXY_LISTENER.get_or_init(|| Mutex::new(None));
    *cell.lock().unwrap_or_else(|p| p.into_inner()) = l;
}

pub mod noop_kube {
    pub fn create(_ctx: &crate::Ctx, kind: String, obj: serde_json::Value) -> serde_json::Value {
        crate::mcp_shared::err_obj(format!("kube unavailable in mcphttp ({kind})"))
    }
    pub fn getPod(_ctx: &crate::Ctx, _name: String) -> serde_json::Value {
        crate::mcp_shared::err_obj("kube unavailable in mcphttp")
    }
    pub fn deleteObj(_ctx: &crate::Ctx, _kind: String, _name: String, _err: serde_json::Value) -> serde_json::Value {
        crate::mcp_shared::err_obj("kube unavailable in mcphttp")
    }
    pub fn podExec(_ctx: &crate::Ctx, _pod: String, _argv: Vec<String>, _env: Vec<String>) -> serde_json::Value {
        crate::mcp_shared::err_obj("kube unavailable in mcphttp")
    }
}

pub fn serverURL() -> String {
    std::env::var("ROMA_MCP_URL").unwrap_or_default()
}
