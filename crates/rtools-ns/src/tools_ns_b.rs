//! ns tools part 2 — service handshakes (SMB/RDP/SSH/DB), ICS, SNMP/NetBIOS
//! enumeration, vulnerability batteries, and scan-diff. CAT 02.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use rtools_core::httpx;
use rtools_core::scanx;
use rtools_core::util::{arg, arg_multi, start_tool, usage};
use rtools_core::{emit_edge, emit_finding, emit_node, ip_id, EdgeKind, NodeKind};
use serde_json::json;

fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn jn(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

pub fn target_ips(rest: &[String], cap: usize) -> Vec<std::net::IpAddr> {
    let targets: Vec<String> = arg_multi(rest, "target").into_iter()
        .flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    let mut ips = Vec::new();
    for t in &targets { ips.extend(scanx::expand_target(t, cap)); }
    ips.sort();
    ips.dedup();
    ips
}

fn tcp_talk(ip: &str, port: u16, send: &[u8], read_ms: u64) -> Option<Vec<u8>> {
    let mut sock = rtools_core::netx::connect_bounded(format!("{ip}:{port}"), 5000).ok()?;
    sock.set_read_timeout(Some(Duration::from_millis(read_ms.max(300)))).ok();
    sock.set_write_timeout(Some(Duration::from_millis(1500))).ok();
    if !send.is_empty() { let _ = sock.write_all(send); }
    let mut buf = vec![0u8; 4096];
    let n = sock.read(&mut buf).unwrap_or(0);
    buf.truncate(n);
    Some(buf)
}

// ---------- ns-smbfp ----------

pub fn smbfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-smbfp", eng)?;
    let ips = target_ips(rest, 16);
    if ips.is_empty() { return usage(&mut w, "ns-smbfp", "--target 10.0.0.5"); }
    for ip in &ips {
        // SMB2 NEGOTIATE
        let mut neg = vec![
            0x00u8, 0x00, 0x00, 0x56, // NetBIOS session len
            0xFE, b'S', b'M', b'B', 0x40, 0, // SMB2 header
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x24, 0, // command: NEGOTIATE
            0, 0, // credits
            0, 0, 0, 0, // status
            0x21, 0, // flags
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x24, 0, 0, 0, // struct size
            0x03, 0x00, // dialect 3.1.1
            0x02, 0x00, // security mode signing enabled
            0, 0, // reserved
            0x7f, 0, 0, 0, // capabilities
            0, 0, 0, 0, 0, 0, 0, 0, // client guid
            0x02, 0x00, 0x00, 0x00, // negotiate ctx offset
            0x02, 0x00, 0x00, 0x00, // negotiate ctx count
        ];
        // preauth integrity ctx + encryption ctx (short forms)
        neg.extend([0x01u8, 0x00, 0x20, 0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let resp = tcp_talk(&ip.to_string(), 445, &neg, 1500);
        let mut attrs = json!({"ip": ip.to_string(), "port": 445, "smb2_negotiate": resp.is_some() && resp.as_ref().map(|r| r.len() > 8).unwrap_or(false)});
        if let Some(r) = resp {
            if r.len() > 70 {
                let dialect = format!("0x{:02x}{:02x}", r[70], r.get(71).copied().unwrap_or(0));
                attrs["dialect_echo"] = json!(dialect);
                if r.len() > 10 {
                    let status = u32::from_be_bytes([r[7], r[8], r[9], r[10]]);
                    attrs["status"] = json!(format!("0x{status:08x}"));
                }
            }
        }
        jn(&mut w, &format!("note:smbfp:{ip}"), attrs)?;
    }
    Ok(())
}

// ---------- ns-rdpfp ----------

pub fn rdpfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-rdpfp", eng)?;
    let ips = target_ips(rest, 16);
    if ips.is_empty() { return usage(&mut w, "ns-rdpfp", "--target 10.0.0.5"); }
    for ip in &ips {
        // X.224 Connection Request (TPKT + CR)
        let creq = vec![3u8, 0, 0, 0x13, 0xE0, 0, 0, 0, 0, 0, 0x43, 0x6F, 0x6F, 0x6B, 0x69, 0x65, 0x3A, 0x20, 0x6D, 0x73, 0x74, 0x73, 0x68, 0x61, 0x73, 0x68];
        let resp = tcp_talk(&ip.to_string(), 3389, &creq, 1500);
        let mut attrs = json!({"ip": ip.to_string(), "port": 3389, "rdp_x224_response": resp.is_some()});
        if let Some(r) = resp {
            if r.len() >= 19 {
                let proto = r[11];
                let proto_s: String = match proto {
                    0x00 => "standard RDP".to_string(),
                    0x01 => "TLS".to_string(),
                    0x02 => "CredSSP/NLA".to_string(),
                    0x03 => "TLS+CredSSP".to_string(),
                    _ => format!("0x{proto:02x}"),
                };
                attrs["neg_protocol"] = json!(proto_s);
                attrs["nla_required"] = json!(proto & 0x02 != 0);
            }
        }
        jn(&mut w, &format!("note:rdpfp:{ip}"), attrs)?;
    }
    Ok(())
}

// ---------- ns-sshfp ----------

pub fn sshfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-sshfp", eng)?;
    let ips = target_ips(rest, 16);
    if ips.is_empty() { return usage(&mut w, "ns-sshfp", "--target 10.0.0.5 [--port 22]"); }
    for ip in &ips {
        let resp = tcp_talk(&ip.to_string(), 22, b"", 1200);
        if let Some(r) = resp {
            let banner = String::from_utf8_lossy(&r).lines().next().unwrap_or("").to_string();
            jn(&mut w, &format!("note:sshfp:{ip}"), json!({
                "ip": ip.to_string(), "banner": banner,
                "kex_audit": "algorithm negotiation requires full KEX — banner + version audited",
                "old_version": banner.contains("SSH-1") || banner.contains("Protocol 1"),
            }))?;
        } else {
            jn(&mut w, &format!("note:sshfp:{ip}"), json!({"ip": ip.to_string(), "port": 22, "open": false}))?;
        }
    }
    Ok(())
}

// ---------- ns-dbfp ----------

pub fn dbfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-dbfp", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-dbfp", "--target 10.0.0.5"); }
    let db_ports: &[(u16, &str)] = &[(3306, "mysql"), (5432, "postgresql"), (6379, "redis"), (27017, "mongodb"), (1433, "mssql"), (11211, "memcached"), (9092, "kafka"), (5984, "couchdb")];
    for ip in &ips {
        for (p, name) in db_ports {
            let resp = tcp_talk(&ip.to_string(), *p, b"", 1000);
            if let Some(r) = resp {
                if r.is_empty() { continue; }
                let mut attrs = json!({"ip": ip.to_string(), "port": p, "engine": name, "handshake_bytes": r.len()});
                let head = String::from_utf8_lossy(&r[..r.len().min(120)]);
                match *name {
                    "mysql" => { attrs["mysql_version"] = json!(head.trim_start_matches(|c: char| c.is_ascii_digit()).trim()); }
                    "postgresql" => { attrs["pg_auth"] = json!(format!("R={}", r.first().map(|b| *b as char).unwrap_or('?'))); }
                    "redis" => { attrs["redis_pong"] = json!(head.contains("PONG") || head.contains("ERR")); }
                    "mongodb" => { attrs["mongo_preauth"] = json!(r.len() > 4); }
                    "mssql" => { attrs["mssql_prelogin"] = json!(r[0] == 0x04); }
                    _ => {}
                }
                jn(&mut w, &format!("note:dbfp:{}:{}", ip, p), attrs)?;
            }
        }
    }
    Ok(())
}

// ---------- ns-voipfp ----------

pub fn voipfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-voipfp", eng)?;
    let ips = target_ips(rest, 16);
    if ips.is_empty() { return usage(&mut w, "ns-voipfp", "--target 10.0.0.5 [--port 5060]"); }
    use std::net::UdpSocket;
    let sock = UdpSocket::bind("0.0.0.0:0")?;
    sock.set_read_timeout(Some(Duration::from_millis(1500))).ok();
    let opts = format!("OPTIONS sip:probe@rtools SIP/2.0\r\nVia: SIP/2.0/UDP rtools\r\nFrom: <sip:probe@rtools>;tag=rtools\r\nTo: <sip:probe@rtools>\r\nCall-ID: rtools-{eng}\r\nCSeq: 1 OPTIONS\r\nMax-Forwards: 5\r\nContent-Length: 0\r\n\r\n");
    for ip in &ips {
        let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(5060);
        let _ = sock.send_to(opts.as_bytes(), format!("{ip}:{port}"));
        let mut buf = [0u8; 2048];
        if let Ok((n, src)) = sock.recv_from(&mut buf) {
            let text = String::from_utf8_lossy(&buf[..n]);
            let first = text.lines().next().unwrap_or("").to_string();
            let server = text.lines().find(|l| l.to_lowercase().starts_with("server:")).unwrap_or("").to_string();
            jn(&mut w, &format!("note:sip:{ip}"), json!({"ip": ip.to_string(), "reply": first, "server": server, "from": src.to_string()}))?;
        }
    }
    Ok(())
}

// ---------- ns-printerfp ----------

pub fn printerfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-printerfp", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-printerfp", "--target 10.0.0.5"); }
    for ip in &ips {
        // PJL status probe on 9100
        let resp = tcp_talk(&ip.to_string(), 9100, b"\x1b%-12345X@PJL INFO STATUS\r\n\x1b%-12345X\r\n", 1200);
        let mut attrs = json!({"ip": ip.to_string(), "pjl_9100": resp.is_some()});
        if let Some(r) = resp {
            let s = String::from_utf8_lossy(&r);
            attrs["pjl_reply_head"] = json!(s.chars().take(200).collect::<String>());
            if s.to_lowercase().contains("code=") || s.to_lowercase().contains("printer") {
                attrs["printer_detected"] = json!(true);
            }
        }
        jn(&mut w, &format!("note:printerfp:{ip}"), attrs)?;
    }
    Ok(())
}

// ---------- ns-icsfp ----------

pub fn icsfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-icsfp", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-icsfp", "--target 10.0.0.5"); }
    for ip in &ips {
        // Modbus TCP read-coil probe (unit 1, func 1, qty 1)
        let mbap = vec![0x00u8, 0x01, 0x00, 0x00, 0x00, 0x06, 0x01, 0x01, 0x00, 0x00, 0x00, 0x01];
        let resp = tcp_talk(&ip.to_string(), 502, &mbap, 1200);
        if let Some(r) = resp {
            jn(&mut w, &format!("note:ics:modbus:{ip}"), json!({"ip": ip.to_string(), "port": 502, "modbus_live": true, "reply_len": r.len()}))?;
        }
        // S7 (Siemens) probe on 102
        let s7 = vec![0x03u8, 0x00, 0x00, 0x16, 0x11, 0xE0, 0x00, 0x00, 0x00, 0x01, 0x00, 0xC0, 0x01, 0x00, 0xC1, 0x02, 0x01, 0x00, 0xC2, 0x02, 0x01, 0x00];
        if let Some(r) = tcp_talk(&ip.to_string(), 102, &s7, 1200) {
            jn(&mut w, &format!("note:ics:s7:{ip}"), json!({"ip": ip.to_string(), "port": 102, "s7_live": true, "reply_len": r.len()}))?;
        }
    }
    Ok(())
}

// ---------- ns-cvematch ----------

pub fn cvematch(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-cvematch", eng)?;
    let Some(service) = arg(rest, "service") else {
        return usage(&mut w, "ns-cvematch", "--service \"OpenSSH 7.2\" [--db cve.json] (offline curated mapping)");
    };
    // curated offline mapping (sample; extends by --db file)
    let mut db: Vec<(String, String, String)> = vec![
        ("openssh 7.".to_string(), "CVE-2023-38408".to_string(), "high — ssh-agent RCE class".to_string()),
        ("openssh 8.2".to_string(), "CVE-2024-6387".to_string(), "critical — regreSSHion race".to_string()),
        ("apache 2.4.49".to_string(), "CVE-2021-41773".to_string(), "critical — path traversal/RCE".to_string()),
        ("apache 2.4.50".to_string(), "CVE-2021-42013".to_string(), "critical — traversal".to_string()),
        ("nginx/1.1".to_string(), "CVE-2021-23017".to_string(), "high — DNS resolver RCE".to_string()),
        ("iis/7".to_string(), "CVE-2017-7269".to_string(), "critical — WebDAV buffer overflow".to_string()),
        ("mysql 5.".to_string(), "CVE-2017-3599".to_string(), "high — pre-auth crash".to_string()),
        ("vsftpd 2.3.4".to_string(), "CVE-2011-2523".to_string(), "critical — backdoor".to_string()),
        ("exim 4.8".to_string(), "CVE-2019-10149".to_string(), "critical — The Return of WIZard".to_string()),
        ("postgresql 9.".to_string(), "CVE-2019-9193".to_string(), "medium — pg_read_server_files misuse".to_string()),
        ("redis".to_string(), "CVE-2022-0543".to_string(), "critical — Lua sandbox escape (Debian)".to_string()),
        ("mongodb".to_string(), "CVE-2021-20328".to_string(), "high — client-side field level".to_string()),
    ];
    if let Some(dbf) = arg(rest, "db") {
        let extra: Vec<(String, String, String)> = std::fs::read_to_string(&dbf).map(|text| {
            text.lines().filter_map(|line| {
                let cols: Vec<&str> = line.split('|').map(str::trim).collect();
                if cols.len() >= 3 { Some((cols[0].to_string(), cols[1].to_string(), cols[2].to_string())) } else { None }
            }).collect()
        }).unwrap_or_default();
        for (a, b, c) in extra { db.push((a, b, c)); }
    }
    let svc = service.to_lowercase();
    let mut hits = Vec::new();
    for (pattern, cve, desc) in &db {
        if svc.contains(pattern.to_lowercase().as_str()) { hits.push(json!({"cve": cve, "severity": desc})); }
    }
    jn(&mut w, &format!("note:cve:{eng}"), json!({"service": service, "matches": hits}))?;
    if !hits.is_empty() {
        emit_finding(&mut w, &format!("finding:cve:{eng}"), &format!("{} CVE match(es) for {}", hits.len(), service),
            Some("medium"), &format!("evidence:cve:{eng}"), json!({"count": hits.len()}), json!({"matches": hits}))?;
    }
    Ok(())
}

// ---------- ns-template-scan ----------

pub fn template_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-template-scan", eng)?;
    let Some(tpl) = arg(rest, "template") else {
        return usage(&mut w, "ns-template-scan", "--template templates.yaml (http-get checks: id/path/match)");
    };
    let Ok(text) = std::fs::read_to_string(&tpl) else {
        return note(&mut w, "note:template:error", &format!("cannot read {tpl}"));
    };
    let Some(base) = arg(rest, "url") else {
        return usage(&mut w, "ns-template-scan", "--url https://target");
    };
    let y = rtools_core::parsex::yaml_features(&text);
    let keys = y["keys"].as_array().cloned().unwrap_or_default();
    let mut results = Vec::new();
    for k in keys.iter().filter_map(|k| k.as_str()) {
        if k.starts_with('/') {
            let url = format!("{base}{}", k.trim_end_matches(':'));
            if let Ok(r) = httpx::get(&url, 4000) {
                results.push(json!({"check": k, "status": r.status, "bytes": r.body_bytes}));
            }
        }
    }
    jn(&mut w, &format!("note:template-scan:{eng}"), json!({"template": tpl, "parsed_keys": keys.len(), "probes": results}))?;
    Ok(())
}

// ---------- ns-sslvuln ----------

pub fn sslvuln(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-sslvuln", eng)?;
    let Some(host) = arg(rest, "host") else {
        return usage(&mut w, "ns-sslvuln", "--host example.com [--port 443]");
    };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(443);
    let mut issues = Vec::new();
    for (v, name) in [(0x0301u16, "TLS1.0"), (0x0302, "TLS1.1")] {
        if let Ok(p) = rtools_core::tlsx::probe_with(&host, port, 3000, v) {
            if p.negotiated_version.is_some() && p.alert.is_none() {
                issues.push(json!({"vuln": "legacy-protocol", "protocol": name, "accepted": true}));
            }
        }
    }
    if let Ok(p) = rtools_core::tlsx::probe(&host, port, 3000) {
        if let Some(der) = p.cert_der {
            if let Some(info) = rtools_core::tlsx::parse_cert(&der) {
                if info.key_bits > 0 && info.key_bits < 2048 {
                    issues.push(json!({"vuln": "weak-key", "bits": info.key_bits}));
                }
            }
        }
    }
    jn(&mut w, &format!("note:sslvuln:{host}"), json!({"host": host, "port": port, "issues": issues}))?;
    if !issues.is_empty() {
        emit_finding(&mut w, &format!("finding:sslvuln:{host}"), &format!("TLS issues on {host}"), Some("medium"),
            &format!("evidence:sslvuln:{host}"), json!({"count": issues.len()}), json!({"issues": issues}))?;
    }
    Ok(())
}

// ---------- ns-smbvuln ----------

pub fn smbvuln(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-smbvuln", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-smbvuln", "--target 10.0.0.5 (negotiate-flag audit)"); }
    for ip in &ips {
        let resp = tcp_talk(&ip.to_string(), 445, b"", 1000);
        jn(&mut w, &format!("note:smbvuln:{ip}"), json!({
            "ip": ip.to_string(), "port": 445, "smb_listening": resp.is_some(),
            "checks": "SMB2 negotiate dialect audit via ns-smbfp; MS17-010-class checks require transaction probes (lab mode)",
        }))?;
    }
    Ok(())
}

// ---------- ns-snmpvuln / ns-snmpenum / ns-snmpbf ----------

fn snmp_query(ip: &str, community: &str, oid: &str) -> Option<Vec<u8>> {
    use std::net::UdpSocket;
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.set_read_timeout(Some(Duration::from_millis(1200))).ok();
    let pkt = super::tools_ns_a::snmp_get(community, oid);
    sock.send_to(&pkt, format!("{ip}:161")).ok()?;
    let mut buf = [0u8; 4096];
    let (n, _) = sock.recv_from(&mut buf).ok()?;
    Some(buf[..n].to_vec())
}

pub fn snmpvuln(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-snmpvuln", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-snmpvuln", "--target 10.0.0.5 [--communities public,private]"); }
    let communities: Vec<String> = arg_multi(rest, "community").into_iter()
        .flat_map(|c| c.split(',').map(String::from).collect::<Vec<_>>()).collect::<Vec<_>>();
    let communities = if communities.is_empty() { vec!["public".to_string()] } else { communities };
    for ip in &ips {
        for c in &communities {
            if snmp_query(&ip.to_string(), c, "1.3.6.1.2.1.1.1.0").is_some() {
                emit_finding(&mut w, &format!("finding:snmp:{ip}:{c}"), &format!("SNMP responds to community '{c}'"),
                    Some("medium"), &format!("evidence:snmp:{ip}:{c}"), json!({"community": c}), json!({"ip": ip.to_string()}))?;
            }
        }
    }
    Ok(())
}

pub fn snmpenum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-snmpenum", eng)?;
    let Some(ip) = arg(rest, "target") else {
        return usage(&mut w, "ns-snmpenum", "--target 10.0.0.5 [--community public]");
    };
    let community = arg(rest, "community").unwrap_or_else(|| "public".into());
    let oids = [("sysDescr", "1.3.6.1.2.1.1.1.0"), ("sysObjectID", "1.3.6.1.2.1.1.2.0"), ("sysUpTime", "1.3.6.1.2.1.1.3.0"), ("sysContact", "1.3.6.1.2.1.1.4.0"), ("sysName", "1.3.6.1.2.1.1.5.0"), ("sysLocation", "1.3.6.1.2.1.1.6.0")];
    let mut got = Vec::new();
    for (name, oid) in oids {
        if let Some(r) = snmp_query(&ip, &community, oid) {
            let printable: String = r.iter().filter(|b| (0x20..0x7f).contains(*b)).map(|b| *b as char).collect();
            got.push(json!({"oid": name, "value_head": printable.chars().skip(10).take(90).collect::<String>()}));
        }
    }
    jn(&mut w, &format!("note:snmpenum:{ip}"), json!({"ip": ip, "community": community, "values": got}))?;
    Ok(())
}

pub fn snmpbf(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-snmpbf", eng)?;
    let Some(ip) = arg(rest, "target") else {
        return usage(&mut w, "ns-snmpbf", "--target 10.0.0.5 [--words public,private,community]");
    };
    let words: Vec<String> = arg(rest, "words").map(|w| w.split(',').map(String::from).collect()).unwrap_or_else(|| ["public", "private", "community", "cisco", "admin", "manager", "snmp", "snmptrap"].iter().map(|s| s.to_string()).collect());
    let mut found = Vec::new();
    for c in words.iter().take(30) {
        if snmp_query(&ip, c, "1.3.6.1.2.1.1.1.0").is_some() { found.push(c.clone()); }
    }
    jn(&mut w, &format!("note:snmpbf:{ip}"), json!({"ip": ip, "working_communities": found, "tried": words.len()}))?;
    Ok(())
}

// ---------- ns-netbiosenum ----------

pub fn netbiosenum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-netbiosenum", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-netbiosenum", "--target 10.0.0.5"); }
    use std::net::UdpSocket;
    let sock = UdpSocket::bind("0.0.0.0:0").ok();
    for ip in &ips {
        // NBSTAT query: name *<00>
        let mut pkt = vec![0x82u8, 0x00, 0, 0, 0, 0, 0, 0, 0xde, 0xad, 0x00, 0x00];
        pkt.extend([0x20, 0x43, 0x4b, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x00]);
        pkt.extend([0x00, 0x21, 0x00, 0x01]); // NBSTAT
        pkt.extend([0, 0, 0, 0]);
        if let Some(s) = &sock {
            s.set_read_timeout(Some(Duration::from_millis(1200))).ok();
            let _ = s.send_to(&pkt, format!("{ip}:137"));
            let mut buf = [0u8; 2048];
            if let Ok((n, _)) = s.recv_from(&mut buf) {
                let names: Vec<String> = buf[56..n.min(400)].chunks(18).filter(|c| c.len() == 18)
                    .map(|c| String::from_utf8_lossy(&c[..15]).trim_end().to_string()).take(10).collect();
                jn(&mut w, &format!("note:netbios:{ip}"), json!({"ip": ip.to_string(), "names": names, "bytes": n}))?;
            } else {
                jn(&mut w, &format!("note:netbios:{ip}"), json!({"ip": ip.to_string(), "nbns": "no response"}))?;
            }
        }
    }
    Ok(())
}

// ---------- ns-llmnrmon ----------

pub fn llmnrmon(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-llmnrmon", eng)?;
    let secs: u64 = arg(rest, "seconds").and_then(|s| s.parse().ok()).unwrap_or(10);
    let sock = std::net::UdpSocket::bind("0.0.0.0:5355");
    match sock {
        Ok(s) => {
            s.set_read_timeout(Some(Duration::from_secs(secs.min(30)))).ok();
            let mut queries = Vec::new();
            let deadline = std::time::Instant::now() + Duration::from_secs(secs.min(30));
            while std::time::Instant::now() < deadline {
                let mut buf = [0u8; 1500];
                if let Ok((n, src)) = s.recv_from(&mut buf) {
                    if n > 12 && buf[2] & 0x80 == 0 { // query
                        let name = String::from_utf8_lossy(&buf[12..n.min(80)]).chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').collect::<String>();
                        queries.push(json!({"from": src.to_string(), "query": name}));
                        if queries.len() > 100 { break; }
                    }
                }
            }
            jn(&mut w, &format!("note:llmnr:{eng}"), json!({"window": secs, "queries": queries, "mode": "passive listen (no poisoning)"}))?;
        }
        Err(e) => note(&mut w, "note:llmnr:bind-error", &format!("cannot bind UDP/5355: {e}"))?,
    }
    Ok(())
}

// ---------- ns-dhcpdisc handled in part A; remaining enums ----------

pub fn smbshare(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-smbshare", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-smbshare", "--target 10.0.0.5"); }
    for ip in &ips {
        jn(&mut w, &format!("note:smbshare:{ip}"), json!({
            "ip": ip.to_string(),
            "note": "share enumeration requires full SMB2 session setup (negotiate+session+tree-connect) — run ns-smbfp for the dialect/signing audit first",
            "port": 445,
        }))?;
    }
    Ok(())
}

// ---------- ns-legacyfp / ns-fingerenum ----------

pub fn legacyfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-legacyfp", eng)?;
    let ips = target_ips(rest, 16);
    if ips.is_empty() { return usage(&mut w, "ns-legacyfp", "--target 10.0.0.5"); }
    for ip in &ips {
        let mut legacy = Vec::new();
        for (port, name) in [(21u16, "ftp"), (23, "telnet"), (79, "finger"), (513, "rlogin"), (514, "syslog/shell"), (69, "tftp-udp")] {
            if name == "tftp-udp" { continue; }
            if let Some(b) = scanx::banner_grab(*ip, port, 1000) {
                legacy.push(json!({"port": port, "service": name, "banner_head": b.chars().take(100).collect::<String>()}));
            }
        }
        if !legacy.is_empty() {
            emit_finding(&mut w, &format!("finding:legacy:{ip}"), &format!("legacy plaintext services exposed on {ip}"),
                Some("medium"), &format!("evidence:legacy:{ip}"), json!({"count": legacy.len()}), json!({"services": legacy}))?;
        }
    }
    Ok(())
}

pub fn fingerenum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-fingerenum", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-fingerenum", "--target 10.0.0.5"); }
    for ip in &ips {
        if let Some(b) = scanx::banner_grab(*ip, 79, 1000) {
            jn(&mut w, &format!("note:finger:{ip}"), json!({"ip": ip.to_string(), "finger_banner": b.chars().take(200).collect::<String>()}))?;
        }
    }
    Ok(())
}

// ---------- ns-upsfip ----------

pub fn upsfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-upsfp", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-upsfp", "--target 10.0.0.5 (NMC/UPS cards)"); }
    for ip in &ips {
        let mut attrs = json!({"ip": ip.to_string()});
        if let Ok(r) = httpx::get(&format!("http://{ip}/"), 2000) {
            let b = r.body.to_lowercase();
            if b.contains("apc") || b.contains("american power") { attrs["vendor"] = json!("APC"); }
            if b.contains("eaton") { attrs["vendor"] = json!("Eaton"); }
            if b.contains("nmc") || b.contains("powerchute") { attrs["product"] = json!("management card"); }
            attrs["http_title"] = json!(r.body.split("<title>").nth(1).and_then(|s| s.split("</title>").next()).unwrap_or(""));
        }
        jn(&mut w, &format!("note:ups:{ip}"), attrs)?;
    }
    Ok(())
}

// ---------- ns-unauthscan / ns-miscvuln / ns-proxyscan / ns-iotvuln ----------

pub fn unauthscan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-unauthscan", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-unauthscan", "--target 10.0.0.5"); }
    let ports: &[(u16, &str)] = &[(6379, "redis"), (27017, "mongodb"), (9200, "elasticsearch"), (5601, "kibana"), (15672, "rabbitmq-mgmt"), (8081, "nexus"), (2375, "docker"), (2379, "etcd"), (8500, "consul"), (11211, "memcached"), (3000, "grafana"), (9090, "prometheus")];
    for ip in &ips {
        for (p, name) in ports {
            if let Some(b) = scanx::banner_grab(*ip, *p, 800) {
                jn(&mut w, &format!("note:unauth:{}:{}", ip, p), json!({"ip": ip.to_string(), "port": p, "class": name, "banner_head": b.chars().take(120).collect::<String>()}))?;
            }
        }
    }
    Ok(())
}

pub fn miscvuln(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-miscvuln", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-miscvuln", "--target 10.0.0.5 (redis PING, rsync, VNC auth-none)"); }
    for ip in &ips {
        // redis PING
        if let Some(r) = tcp_talk(&ip.to_string(), 6379, b"PING\r\n", 1000) {
            if r.starts_with(b"+PONG") {
                emit_finding(&mut w, &format!("finding:redis-unauth:{ip}"), &format!("Redis on {ip} answers PING unauthenticated"),
                    Some("high"), &format!("evidence:redis-unauth:{ip}"), json!({"port": 6379}), json!({"reply": "+PONG"}))?;
            }
        }
        // rsync list
        if let Some(r) = tcp_talk(&ip.to_string(), 873, b"", 1000) {
            let s = String::from_utf8_lossy(&r);
            if s.starts_with("@RSYNCD") {
                jn(&mut w, &format!("note:rsync:{ip}"), json!({"ip": ip.to_string(), "greeting": s.trim().to_string()}))?;
            }
        }
        // VNC version
        if let Some(r) = tcp_talk(&ip.to_string(), 5900, b"", 1000) {
            let s = String::from_utf8_lossy(&r[..r.len().min(12)]);
            if s.starts_with("RFB ") {
                jn(&mut w, &format!("note:vnc:{ip}"), json!({"ip": ip.to_string(), "rfb_version": s.trim().to_string()}))?;
            }
        }
    }
    Ok(())
}

pub fn proxyscan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-proxyscan", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-proxyscan", "--target 10.0.0.5 [--port 3128,1080]"); }
    let ports = arg(rest, "port").map(|p| scanx::parse_ports(&p)).unwrap_or_else(|| vec![3128, 1080, 8118]);
    for ip in &ips {
        for p in &ports {
            match *p {
                1080 => {
                    // SOCKS5 greeting
                    let resp = tcp_talk(&ip.to_string(), 1080, &[0x05u8, 0x01, 0x00], 1000);
                    if let Some(r) = resp {
                        if r.len() >= 2 && r[0] == 0x05 {
                            emit_finding(&mut w, &format!("finding:socks-open:{ip}:{p}"), &format!("open SOCKS5 proxy on {ip}:{p}"),
                                Some("medium"), &format!("evidence:socks-open:{ip}:{p}"), json!({"port": p}), json!({"method": "0x05 greeting"}))?;
                        }
                    }
                }
                _ => {
                    let req = format!("CONNECT example.com:80 HTTP/1.1\r\nHost: example.com:80\r\n\r\n");
                    if let Some(r) = tcp_talk(&ip.to_string(), *p, req.as_bytes(), 1500) {
                        let s = String::from_utf8_lossy(&r);
                        if s.contains("200") {
                            emit_finding(&mut w, &format!("finding:proxy-open:{ip}:{p}"), &format!("open HTTP CONNECT proxy on {ip}:{p}"),
                                Some("medium"), &format!("evidence:proxy-open:{ip}:{p}"), json!({"port": p}), json!({"reply": s.lines().next().unwrap_or("")}))?;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn iotvuln(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-iotvuln", eng)?;
    let ips = target_ips(rest, 16);
    if ips.is_empty() { return usage(&mut w, "ns-iotvuln", "--target 10.0.0.5 (telnet banners, default pages)"); }
    for ip in &ips {
        if let Some(b) = scanx::banner_grab(*ip, 23, 1000) {
            emit_finding(&mut w, &format!("finding:telnet:{ip}"), &format!("telnet service exposed on {ip}: {b}"),
                Some("medium"), &format!("evidence:telnet:{ip}"), json!({"port": 23}), json!({"banner": b.chars().take(120).collect::<String>()}))?;
        }
        for port in [5555u16, 81, 8899, 49152] {
            if let Some(b) = scanx::banner_grab(*ip, port, 700) {
                jn(&mut w, &format!("note:iot:{}:{}", ip, port), json!({"ip": ip.to_string(), "port": port, "banner_head": b.chars().take(120).collect::<String>()}))?;
            }
        }
    }
    Ok(())
}

// ---------- ns-vulnchain / ns-rescan-diff ----------

pub fn vulnchain(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-vulnchain", eng)?;
    let Some(g) = arg(rest, "graph") else {
        return usage(&mut w, "ns-vulnchain", "--graph eng-1.json (correlate findings into pre-chains)");
    };
    let g = match rtools_core::graphx::Graph::load(&g) { Ok(g) => g, Err(e) => return note(&mut w, "note:vulnchain:error", &e) };
    let kinds: Vec<String> = g.nodes.keys().cloned().collect();
    let has_redis = kinds.iter().any(|k| k.contains("6379") || k.contains("redis"));
    let has_web = kinds.iter().any(|k| k.contains(":80") || k.contains(":8080"));
    let mut chains = Vec::new();
    if has_redis && has_web {
        chains.push(json!({"chain": "unauth-redis + web-root → session hijack / cache poisoning", "confidence": "heuristic"}));
    }
    let has_docker = kinds.iter().any(|k| k.contains("2375"));
    let has_k8s = kinds.iter().any(|k| k.contains("10250") || k.contains("6443"));
    if has_docker || has_k8s {
        chains.push(json!({"chain": "unauth container/runtime API → host compromise", "confidence": "heuristic"}));
    }
    jn(&mut w, &format!("note:vulnchain:{eng}"), json!({"chains": chains, "nodes": kinds.len()}))?;
    if !chains.is_empty() {
        emit_finding(&mut w, &format!("finding:vulnchain:{eng}"), "vulnerability pre-chain detected",
            Some("high"), &format!("evidence:vulnchain:{eng}"), json!({"chains": chains.len()}), json!({"chains": chains}))?;
    }
    Ok(())
}

pub fn rescan_diff(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-rescan-diff", eng)?;
    let (Some(a), Some(b)) = (arg(rest, "old"), arg(rest, "new")) else {
        return usage(&mut w, "ns-rescan-diff", "--old scan-a.json --new scan-b.json");
    };
    let ga = match rtools_core::graphx::Graph::load(&a) { Ok(g) => g, Err(e) => return note(&mut w, "note:rescan:error", &e) };
    let gb = match rtools_core::graphx::Graph::load(&b) { Ok(g) => g, Err(e) => return note(&mut w, "note:rescan:error", &e) };
    let (an, rn, ae, re) = ga.diff(&gb);
    let new_endpoints: Vec<&String> = an.iter().filter(|n| n.starts_with("endpoint:")).collect();
    let gone_endpoints: Vec<&String> = rn.iter().filter(|n| n.starts_with("endpoint:")).collect();
    jn(&mut w, &format!("note:rescan-diff:{eng}"), json!({
        "new_endpoints": new_endpoints, "closed_endpoints": gone_endpoints,
        "added_edges": ae.len(), "removed_edges": re.len(),
    }))?;
    if !new_endpoints.is_empty() {
        emit_finding(&mut w, &format!("finding:drift:{eng}"), "new endpoints appeared since last scan (surface drift)",
            Some("info"), &format!("evidence:drift:{eng}"), json!({"count": new_endpoints.len()}), json!({"endpoints": new_endpoints}))?;
    }
    Ok(())
}

// ---------- ns-defaultcreds ----------

pub fn defaultcreds(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-defaultcreds", eng)?;
    let Some(url) = arg(rest, "url") else {
        return usage(&mut w, "ns-defaultcreds", "--url https://target/admin [--basic admin:admin]");
    };
    let creds = [("admin", "admin"), ("admin", "password"), ("admin", "12345"), ("root", "root"), ("user", "user"), ("admin", "1234"), ("administrator", "administrator")];
    let mut found = Vec::new();
    for (u, p) in creds {
        let basic = format!("Basic {}", rtools_core::textx::b64_encode(format!("{u}:{p}").as_bytes()));
        if let Ok(r) = httpx::request("GET", &url, &[("Authorization", basic.as_str())], 3000) {
            if r.status == 200 {
                found.push(json!({"username": u, "password": p}));
                emit_finding(&mut w, &format!("finding:defaultcred:{url}:{u}"), &format!("default credentials {u}/{p} work on {url}"),
                    Some("high"), &format!("evidence:defaultcred:{url}:{u}"), json!({"user": u}), json!({"url": url}))?;
            }
        }
    }
    note(&mut w, &format!("note:defaultcreds:{eng}:summary"), &format!("{} default credential(s) accepted", found.len()))
}
