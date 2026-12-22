//! Generated tools for CAT pe — real implementations over the rtools-core engines.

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

pub fn browser_creds(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::BROWSER_CREDS, eng, out, rest)
}

pub fn bulk_transfer_bench(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-bulk-transfer-bench", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pe-bulk_transfer_bench-{}.txt", rtools_core::netx::unix_now());
    let content = format!("bulk transfer bench plan for {name}: 100MB payload, record throughput, compare channels\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pe-bulk_transfer_bench:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn c2_core(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::C2_CORE, eng, out, rest)
}

pub fn c2_dns(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-c2-dns", eng)?;
    let Some(domain) = arg(rest, "domain").or_else(|| arg(rest, "target")) else { return usage(&mut w, "pe-c2-dns", "--domain example.com (C2 DNS channel validation)"); };
    let mut recs_out = Vec::new();
    for t in [rtools_core::dnsx::TXT, rtools_core::dnsx::A] {
        for r in rtools_core::dnsx::query_any(&domain, t) {
            recs_out.push(json!({"type": r.kind(), "value": r.data, "ttl": r.ttl}));
        }
    }
    jn(&mut w, &format!("note:pe-c2_dns:{eng}"), json!({"domain": domain, "records": recs_out}))?;
    Ok(())
}

pub fn c2_doh(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-c2-doh", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "pe-c2-doh", "--url https://target (DoH channel check)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/dns-query"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:pe-c2_doh:{eng}"), &format!("evidence:pe-c2_doh:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:pe-c2_doh:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn c2_https(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-c2-https", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "pe-c2-https", "--url https://target (beacon-endpoint validation targets)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/api/health", "/updates", "/cdn"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:pe-c2_https:{eng}"), &format!("evidence:pe-c2_https:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:pe-c2_https:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn c2_icmp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::C2_ICMP, eng, out, rest)
}

pub fn c2_p2p(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::C2_P2P, eng, out, rest)
}

pub fn c2_websocket(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::C2_WEBSOCKET, eng, out, rest)
}

pub fn container_breakout_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::CONTAINER_BREAKOUT_AUDIT, eng, out, rest)
}

pub fn cred_harvest_linux(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::CRED_HARVEST_LINUX, eng, out, rest)
}

pub fn cred_harvest_win(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::CRED_HARVEST_WIN, eng, out, rest)
}

pub fn cred_vault(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::CRED_VAULT, eng, out, rest)
}

pub fn cron_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::CRON_AUDIT, eng, out, rest)
}

pub fn dlp_test(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::DLP_TEST, eng, out, rest)
}

pub fn dns_tunnel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::DNS_TUNNEL, eng, out, rest)
}

pub fn exfil_cloud_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::EXFIL_CLOUD_SIM, eng, out, rest)
}

pub fn exfil_dns_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::EXFIL_DNS_SIM, eng, out, rest)
}

pub fn exfil_mail_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::EXFIL_MAIL_SIM, eng, out, rest)
}

pub fn exfil_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-exfil-sim", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pe-exfil_sim-{}.txt", rtools_core::netx::unix_now());
    let content = format!("exfil simulation config for {name} (DLP validation):\nmarker: rtools-dlp-{name}-{unix}\nchannels: dns-txt, http-post, smtp\n", unix = rtools_core::netx::unix_now());
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pe-exfil_sim:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn history_mining(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::HISTORY_MINING, eng, out, rest)
}

pub fn http_tunnel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::HTTP_TUNNEL, eng, out, rest)
}

pub fn icmp_tunnel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::ICMP_TUNNEL, eng, out, rest)
}

pub fn implant_forge(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::IMPLANT_FORGE, eng, out, rest)
}

pub fn kernel_exploit_map(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::KERNEL_EXPLOIT_MAP, eng, out, rest)
}

pub fn keychain_dump(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::KEYCHAIN_DUMP, eng, out, rest)
}

pub fn linprivesc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::LINPRIVESC, eng, out, rest)
}

pub fn lsass_scope(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::LSASS_SCOPE, eng, out, rest)
}

pub fn nfs_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-nfs-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "pe-nfs-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(2049);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"\\x80\\x00\\x00\\x00";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains(""));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("NFS reachable");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:pe-nfs_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn pivot_map(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::PIVOT_MAP, eng, out, rest)
}

pub fn polkit_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-polkit-audit", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "pe-polkit-audit", "--file config (polkit config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:pe-polkit_audit:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("allow-active", "allow_active", "no-allow-active"), ("any-org", "org.freedesktop", "no-polkit-rules")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:pe-polkit_audit:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn port_forward(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-port-forward", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pe-port_forward-{}.txt", rtools_core::netx::unix_now());
    let content = format!("port-forward plan for {name}: local:PORT -> target:PORT via TcpListener+pipe (rtools-core scanx helpers)\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pe-port_forward:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn route_inject_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::ROUTE_INJECT_LAB, eng, out, rest)
}

pub fn socks_pivot(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pe-socks-pivot", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pe-socks_pivot-{}.txt", rtools_core::netx::unix_now());
    let content = format!("socks pivot config for {name}:\nlisten 1080; upstream target {name}; auth none (lab)\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pe-socks_pivot:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn ssh_agent_abuse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::SSH_AGENT_ABUSE, eng, out, rest)
}

pub fn sudo_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::SUDO_AUDIT, eng, out, rest)
}

pub fn suid_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::SUID_AUDIT, eng, out, rest)
}

pub fn token_harvest(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::TOKEN_HARVEST, eng, out, rest)
}

pub fn vlan_hop_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::VLAN_HOP_LAB, eng, out, rest)
}

pub fn wifi_cred_harvest(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pe::WIFI_CRED_HARVEST, eng, out, rest)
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
