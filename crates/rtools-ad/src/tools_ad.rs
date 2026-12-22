//! Generated tools for CAT ad — real implementations over the rtools-core engines.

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

pub fn aclpath(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::ACLPATH, eng, out, rest)
}

pub fn asreproast(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::ASREPROAST, eng, out, rest)
}

pub fn atexec(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::ATEXEC, eng, out, rest)
}

pub fn azure_bridge(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-azure-ad-bridge", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ad-azure-ad-bridge", "--url https://target (ADFS/Entra bridge)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/adfs/ls", "/oauth2/authorize", "/.well-known/openid-configuration"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:ad-azure_bridge:{eng}"), &format!("evidence:ad-azure_bridge:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:ad-azure_bridge:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn bloodhound(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::BLOODHOUND, eng, out, rest)
}

pub fn ca_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-ca-audit", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "ad-ca-audit", "--target host (AD-CS endpoints)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [135, 445, 443] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:ad-ca_audit:{eng}"), &format!("evidence:ad-ca_audit:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:ad-ca_audit:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn cert_req(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::CERT_REQ, eng, out, rest)
}

pub fn computermap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-computermap", eng)?;
    let Some(domain) = arg(rest, "domain").or_else(|| arg(rest, "target")) else { return usage(&mut w, "ad-computermap", "--domain example.com (--pattern dc,srv,pc via repeated --domain calls)"); };
    let mut recs_out = Vec::new();
    for t in [rtools_core::dnsx::A] {
        for r in rtools_core::dnsx::query_any(&domain, t) {
            recs_out.push(json!({"type": r.kind(), "value": r.data, "ttl": r.ttl}));
        }
    }
    jn(&mut w, &format!("note:ad-computermap:{eng}"), json!({"domain": domain, "records": recs_out}))?;
    Ok(())
}

pub fn credhunt_local(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::CREDHUNT_LOCAL, eng, out, rest)
}

pub fn dcom_exec(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::DCOM_EXEC, eng, out, rest)
}

pub fn dcsync_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::DCSYNC_AUDIT, eng, out, rest)
}

pub fn delegation_abuse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::DELEGATION_ABUSE, eng, out, rest)
}

pub fn dllhijack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::DLLHIJACK, eng, out, rest)
}

pub fn dnsenum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-dnsenum", eng)?;
    let Some(domain) = arg(rest, "domain").or_else(|| arg(rest, "target")) else { return usage(&mut w, "ad-dnsenum", "--domain example.com (SRV: _ldap._tcp, _kerberos._tcp)"); };
    let mut recs_out = Vec::new();
    for t in [rtools_core::dnsx::SRV, rtools_core::dnsx::A, rtools_core::dnsx::TXT] {
        for r in rtools_core::dnsx::query_any(&domain, t) {
            recs_out.push(json!({"type": r.kind(), "value": r.data, "ttl": r.ttl}));
        }
    }
    jn(&mut w, &format!("note:ad-dnsenum:{eng}"), json!({"domain": domain, "records": recs_out}))?;
    Ok(())
}

pub fn esc_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::ESC_SCAN, eng, out, rest)
}

pub fn exchange_enum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-exchange-enum", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ad-exchange-enum", "--url https://target (Exchange endpoints)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/autodiscover/autodiscover.xml", "/ews/exchange.asmx", "/mapi/", "/rpc/"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:ad-exchange_enum:{eng}"), &format!("evidence:ad-exchange_enum:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:ad-exchange_enum:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn exchange_spray(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::EXCHANGE_SPRAY, eng, out, rest)
}

pub fn gpoaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::GPOAUDIT, eng, out, rest)
}

pub fn groupmine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::GROUPMINE, eng, out, rest)
}

pub fn kerb_brute(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::KERB_BRUTE, eng, out, rest)
}

pub fn kerb_policy(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::KERB_POLICY, eng, out, rest)
}

pub fn kerberoast(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::KERBEROAST, eng, out, rest)
}

pub fn kerbevent(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::KERBEVENT, eng, out, rest)
}

pub fn ldapenum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-ldapenum", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ad-ldapenum", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(389);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"\x30\x2c\x02\x01\x01\x60\x27\x02\x01\x03\x04\x00\x80\x00";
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
        attrs["marker_seen"] = json!(text.contains("acceptance"));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("LDAP reachable (bind analyzed)");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:ad-ldapenum:{eng}"), attrs)?;
    Ok(())
}

pub fn mssql_lateral(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-mssql-lateral", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "ad-mssql-lateral", "--target host (MSSQL lateral path)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [1433] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:ad-mssql_lateral:{eng}"), &format!("evidence:ad-mssql_lateral:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:ad-mssql_lateral:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn ntlmrelay_adcs(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::NTLMRELAY_ADCS, eng, out, rest)
}

pub fn oab_harvest(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-oab-harvest", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ad-oab-harvest", "--url https://target (offline address book)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/OAB/", "/EWS/OAB.xml"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:ad-oab_harvest:{eng}"), &format!("evidence:ad-oab_harvest:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:ad-oab_harvest:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn passthehash(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::PASSTHEHASH, eng, out, rest)
}

pub fn patchgap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::PATCHGAP, eng, out, rest)
}

pub fn pkinit_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::PKINIT_AUDIT, eng, out, rest)
}

pub fn preauth_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::PREAUTH_SCAN, eng, out, rest)
}

pub fn rdp_check(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-rdp-check", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "ad-rdp-check", "--target host (RDP surface)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [3389] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:ad-rdp_check:{eng}"), &format!("evidence:ad-rdp_check:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:ad-rdp_check:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn registry_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::REGISTRY_AUDIT, eng, out, rest)
}

pub fn sccm_abuse_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::SCCM_ABUSE_LAB, eng, out, rest)
}

pub fn sccm_enum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-sccm-enum", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ad-sccm-enum", "--url https://target (SCCM mgmt point)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/sms_mp/.sms_aut?mplist", "/CCM_ServerAgent"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:ad-sccm_enum:{eng}"), &format!("evidence:ad-sccm_enum:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:ad-sccm_enum:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn sharecrawl(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-sharecrawl", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "ad-sharecrawl", "--target host (share crawl plan — needs SMB session)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [445] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:ad-sharecrawl:{eng}"), &format!("evidence:ad-sharecrawl:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:ad-sharecrawl:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn smbenum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-smbenum", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "ad-smbenum", "--target host (SMB reachability)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [445, 139] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:ad-smbenum:{eng}"), &format!("evidence:ad-smbenum:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:ad-smbenum:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn smbexec_class(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-smbexec-class", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "ad-smbexec-class", "--target host (service-control surface plan)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [445] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:ad-smbexec_class:{eng}"), &format!("evidence:ad-smbexec_class:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:ad-smbexec_class:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn smbrelay_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::SMBRELAY_AUDIT, eng, out, rest)
}

pub fn spnmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-spnmap", eng)?;
    let Some(domain) = arg(rest, "domain").or_else(|| arg(rest, "target")) else { return usage(&mut w, "ad-spnmap", "--domain example.com (SPN-class SRV: _gc._tcp, _kpasswd._tcp)"); };
    let mut recs_out = Vec::new();
    for t in [rtools_core::dnsx::SRV, rtools_core::dnsx::A] {
        for r in rtools_core::dnsx::query_any(&domain, t) {
            recs_out.push(json!({"type": r.kind(), "value": r.data, "ttl": r.ttl}));
        }
    }
    jn(&mut w, &format!("note:ad-spnmap:{eng}"), json!({"domain": domain, "records": recs_out}))?;
    Ok(())
}

pub fn svc_abuse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::SVC_ABUSE, eng, out, rest)
}

pub fn tgt_forge_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::TGT_FORGE_AUDIT, eng, out, rest)
}

pub fn ticketmgr(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::TICKETMGR, eng, out, rest)
}

pub fn token_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::TOKEN_AUDIT, eng, out, rest)
}

pub fn trustmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-trustmap", eng)?;
    let Some(domain) = arg(rest, "domain").or_else(|| arg(rest, "target")) else { return usage(&mut w, "ad-trustmap", "--domain example.com (trusted-domain SRV hints)"); };
    let mut recs_out = Vec::new();
    for t in [rtools_core::dnsx::SRV, rtools_core::dnsx::TXT] {
        for r in rtools_core::dnsx::query_any(&domain, t) {
            recs_out.push(json!({"type": r.kind(), "value": r.data, "ttl": r.ttl}));
        }
    }
    jn(&mut w, &format!("note:ad-trustmap:{eng}"), json!({"domain": domain, "records": recs_out}))?;
    Ok(())
}

pub fn uac_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-uac-audit", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "ad-uac-audit", "--file config (registry hive export)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:ad-uac_audit:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("uac-enable", "EnableLUA=0x1", "EnableLUA=0x0"), ("consent-prompt", "ConsentPromptBehaviorAdmin=0x2", "ConsentPromptBehaviorAdmin=0x0")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:ad-uac_audit:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn userenum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::USERENUM, eng, out, rest)
}

pub fn winprivesc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::WINPRIVESC, eng, out, rest)
}

pub fn winrm_exec(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ad-winrm-exec", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "ad-winrm-exec", "--target host (WinRM listeners)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [5985, 5986] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:ad-winrm_exec:{eng}"), &format!("evidence:ad-winrm_exec:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:ad-winrm_exec:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn wmi_persist_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ad::WMI_PERSIST_AUDIT, eng, out, rest)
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
