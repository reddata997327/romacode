//! Rust counterpart of the TypeScript module `romacode/packages/server/src/server-info.rs`.
//! `ServerInfo` shape + `connectionURLs` computation.

#![allow(dead_code)]

use crate::json::{self, J};

/// `ServerInfo` protocol shape:
/// `{version, pid>=0, hostname?, urls[], paths:{tmp}, capabilities?{persistentPty?}}`.
pub fn info(version: &str, urls: &[String]) -> J {
    let urls_v: Vec<J> = urls.iter().map(|u| json::s(u)).collect();
    json::o(vec![
        ("version", json::s(version)),
        ("pid", json::n(std::process::id() as f64)),
        ("hostname", json::s(&hostname())),
        ("urls", json::a(urls_v)),
        ("paths", json::o(vec![("tmp", json::s(&tmp_dir()))])),
        // capabilities optional at every level so old clients decode;
        // the persistent PTY daemon is implemented behind /api/pty (the
        // capability is true when the kernel allocates ptys on this host)
        (
            "capabilities",
            json::o(vec![(
                "persistentPty",
                json::b(std::path::Path::new("/dev/ptmx").exists()),
            )]),
        ),
    ])
}

fn hostname() -> String {
    if let Ok(h) = std::env::var("ROMACODE_HOSTNAME") {
        return h;
    }
    // /proc/sys/kernel/hostname on Linux; fall back to HOSTNAME env.
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .unwrap_or_else(|| "localhost".to_string())
}

pub fn tmp_dir() -> String {
    std::env::var("TMPDIR")
        .or_else(|_| std::env::var("TMP"))
        .unwrap_or_else(|_| "/tmp".to_string())
}

/// `connectionURLs(value, requestedHostname)`: bind-hostname `0.0.0.0` ->
/// IPv4 family, `::`/`[::]` -> IPv6; other hostnames -> `[value]` only.
/// Otherwise loopback URL + every non-internal NIC address of that family,
/// deduped, trailing `/` stripped.
pub fn connection_urls(bind: &str, port: u16) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |u: String| {
        let u = u.trim_end_matches('/').to_string();
        if !out.contains(&u) {
            out.push(u);
        }
    };
    match bind {
        "0.0.0.0" => {
            push(format!("http://127.0.0.1:{}", port));
            for ip in nic_addrs(false) {
                push(format!("http://{}:{}", ip, port));
            }
        }
        "::" | "[::]" => {
            push(format!("http://[::1]:{}", port));
            for ip in nic_addrs(true) {
                push(format!("http://[{}]:{}", ip, port));
            }
        }
        _ => push(format!("http://{}:{}", bind, port)),
    }
    out
}

/// Enumerate non-internal NIC addresses from /proc/net/fib_trie (Linux).
fn nic_addrs(v6: bool) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(txt) = std::fs::read_to_string("/proc/net/fib_trie") {
        for line in txt.lines() {
            let t = line.trim();
            if !t.starts_with("|--") {
                continue;
            }
            let addr = t.trim_start_matches("|--").trim();
            let is_v4 = addr.contains('.');
            if is_v4 == !v6 {
                // skip internal/loopback/directed-broadcast entries
                if addr.starts_with("127.") || addr.ends_with(".255") || addr.starts_with("0.") {
                    continue;
                }
                if addr.parse::<std::net::Ipv4Addr>().is_ok()
                    || addr.parse::<std::net::Ipv6Addr>().is_ok()
                {
                    out.push(addr.to_string());
                }
            }
        }
    }
    out.truncate(8);
    out
}
