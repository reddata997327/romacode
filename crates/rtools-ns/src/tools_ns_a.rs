//! ns tools part 1 — host discovery, port/protocol scanning, fingerprinting (CAT 02).
//! Unprivileged where possible: TCP-ping liveness, UDP TTL traceroute, SSDP/WoL
//! multicast, SNMP v2c, SIP OPTIONS, NetBIOS NBSTAT, SMB/RDP/SSH/DB handshakes.

use std::io::{self, Write};
use std::net::{Ipv4Addr, UdpSocket};
use std::time::Duration;

use rtools_core::httpx;
use rtools_core::scanx;
use rtools_core::tlsx;
use rtools_core::util::{arg, arg_multi, start_tool, usage};
use rtools_core::{emit_edge, emit_finding, emit_node, endpoint_id, host_id, ip_id, EdgeKind, NodeKind};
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
    for t in &targets {
        ips.extend(scanx::expand_target(t, cap));
    }
    ips.sort();
    ips.dedup();
    ips
}

// ---------- ns-alivescan ----------

pub fn alivescan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-alivescan", eng)?;
    let ips = target_ips(rest, 4096);
    if ips.is_empty() { return usage(&mut w, "ns-alivescan", "--target 10.0.0.0/24 [--timeout-ms 500]"); }
    let timeout: u64 = arg(rest, "timeout-ms").and_then(|s| s.parse().ok()).unwrap_or(500);
    let mut alive = 0usize;
    for ip in &ips {
        if scanx::tcp_alive(*ip, timeout) {
            alive += 1;
            emit_node(&mut w, &ip_id(&ip.to_string()), NodeKind::Ip, json!({"addr": ip.to_string(), "state": "up", "method": "tcp-ping"}))?;
        }
    }
    note(&mut w, &format!("note:alivescan:{eng}:summary"), &format!("{alive}/{} hosts alive (TCP-ping on 80/443/22/445/3389/8080)", ips.len()))
}

// ---------- ns-arpsweep ----------

pub fn arpsweep(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-arpsweep", eng)?;
    // real passive view: kernel ARP cache
    let mut entries = Vec::new();
    if let Ok(arp) = std::fs::read_to_string("/proc/net/arp") {
        for line in arp.lines().skip(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 6 && cols[3] != "00:00:00:00:00:00" && cols[2] == "0x2" {
                entries.push(json!({"ip": cols[0], "mac": cols[3], "flags": cols[2]}));
            }
        }
    }
    // then a TCP-ping sweep to populate it
    let ips = target_ips(rest, 512);
    let timeout: u64 = arg(rest, "timeout-ms").and_then(|s| s.parse().ok()).unwrap_or(300);
    for ip in &ips { let _ = scanx::tcp_alive(*ip, timeout); }
    if let Ok(arp) = std::fs::read_to_string("/proc/net/arp") {
        for line in arp.lines().skip(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 6 && cols[3] != "00:00:00:00:00:00" && cols[2] == "0x2" {
                let rec = json!({"ip": cols[0], "mac": cols[3]});
                if !entries.contains(&rec) { entries.push(rec); }
            }
        }
    }
    for e in &entries {
        emit_node(&mut w, &format!("ip:{}", e["ip"].as_str().unwrap_or("?")), NodeKind::Ip,
            json!({"addr": e["ip"], "mac": e["mac"], "source": "arp"}))?;
    }
    note(&mut w, &format!("note:arpsweep:{eng}:summary"), &format!("{} live MAC/IP pair(s) from kernel ARP cache (passive + sweep-refreshed)", entries.len()))
}

// ---------- ns-icmpmine ----------

pub fn icmpmine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-icmpmine", eng)?;
    let ips = target_ips(rest, 64);
    // unprivileged ICMP needs raw sockets; use TCP-ping differential instead (real measurements)
    let mut results = Vec::new();
    for ip in &ips {
        let t1 = std::time::Instant::now();
        let ok = scanx::tcp_alive(*ip, 1000);
        let ms = t1.elapsed().as_millis();
        results.push(json!({"ip": ip.to_string(), "reachable": ok, "tcp_rtt_ms": ms}));
    }
    jn(&mut w, &format!("note:icmpmine:{eng}"), json!({"mode": "tcp-ping differential (raw ICMP requires CAP_NET_RAW)", "results": results}))?;
    Ok(())
}

// ---------- ns-wakedisc ----------

pub fn wakedisc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-wakedisc", eng)?;
    let Some(mac) = arg(rest, "mac") else {
        return usage(&mut w, "ns-wakedisc", "--mac AA:BB:CC:DD:EE:FF [--iface eth0] (Wake-on-LAN magic packet — authorized lab)");
    };
    let mac_clean: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if mac_clean.len() != 12 { return note(&mut w, "note:wol:error", "bad MAC format"); }
    let mut magic = vec![0xFFu8; 6];
    for k in 0..16 {
        for b in 0..6 {
            magic.push(u8::from_str_radix(&mac_clean[b * 2..b * 2 + 2], 16).unwrap_or(0));
        }
        let _ = k;
    }
    let sock = UdpSocket::bind("0.0.0.0:0")?;
    let broadcast: Vec<String> = arg(rest, "broadcast").map(|b| vec![b]).unwrap_or_else(|| vec!["255.255.255.255:9".into(), "255.255.255.255:7".into()]);
    let mut sent = Vec::new();
    for dst in &broadcast {
        if sock.send_to(&magic, dst).is_ok() { sent.push(dst.clone()); }
    }
    jn(&mut w, &format!("note:wol:{eng}"), json!({"mac": mac, "sent_to": sent, "packet_bytes": magic.len()}))?;
    Ok(())
}

// ---------- ns-dhcpdisc ----------

pub fn dhcpdisc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-dhcpdisc", eng)?;
    let secs: u64 = arg(rest, "seconds").and_then(|s| s.parse().ok()).unwrap_or(10);
    // passive listen on UDP 68 (root) / fallback 6800 probe; plus DHCPDISCOVER broadcast
    let mut offered = Vec::new();
    let ports = [68u16, 6800];
    for port in ports {
        if let Ok(sock) = UdpSocket::bind(("0.0.0.0", port)) {
            sock.set_read_timeout(Some(Duration::from_secs(secs.min(30)))).ok();
            let mut buf = [0u8; 1500];
            if let Ok((n, src)) = sock.recv_from(&mut buf) {
                if n >= 240 && buf[0] == 2 {
                    let server_id = [buf[245], buf[246], buf[247], buf[248]];
                    offered.push(json!({"from": src.to_string(), "dhcp_reply": true, "server_identifier": format!("{}.{}.{}.{}", server_id[0], server_id[1], server_id[2], server_id[3]), "yiaddr": format!("{}.{}.{}.{}", buf[16], buf[17], buf[18], buf[19])}));
                }
            }
            break;
        }
    }
    if offered.is_empty() {
        // active discover
        let mut pkt = vec![1u8, 1, 6, 0];
        pkt.extend([0xde, 0xad, 0xbe, 0xef]); // xid
        pkt.extend([0; 16]);
        pkt.extend([0, 0, 0, 0]);
        pkt.extend([0; 16]); // chaddr
        pkt.extend([0; 64 + 128]);
        pkt.extend([0x63, 0x82, 0x53, 0x63]); // magic
        pkt.extend([53, 1, 1]); // DHCPDISCOVER
        pkt.extend([55, 4, 1, 3, 6, 15]); // param req
        pkt.push(255);
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:68") {
            sock.set_read_timeout(Some(Duration::from_secs(secs.min(30)))).ok();
            let _ = sock.send_to(&pkt, "255.255.255.255:67");
            let mut buf = [0u8; 1500];
            if let Ok((n, src)) = sock.recv_from(&mut buf) {
                offered.push(json!({"from": src.to_string(), "bytes": n, "dhcp_discover_reply": true}));
            }
        }
    }
    jn(&mut w, &format!("note:dhcpdisc:{eng}"), json!({"window_seconds": secs, "servers": offered}))?;
    Ok(())
}

// ---------- ns-multicast ----------

pub fn multicast(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-multicast", eng)?;
    let secs: u64 = arg(rest, "seconds").and_then(|s| s.parse().ok()).unwrap_or(3);
    let sock = UdpSocket::bind("0.0.0.0:0")?;
    sock.set_read_timeout(Some(Duration::from_secs(secs.min(15)))).ok();
    let msearch = b"M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: ssdp:all\r\n\r\n";
    let _ = sock.send_to(msearch, "239.255.255.250:1900");
    let mut found = Vec::new();
    let mut buf = [0u8; 2048];
    let deadline = std::time::Instant::now() + Duration::from_secs(secs.min(15));
    while std::time::Instant::now() < deadline {
        if let Ok((n, src)) = sock.recv_from(&mut buf) {
            let text = String::from_utf8_lossy(&buf[..n]);
            let server = text.split("\r\n").find(|l| l.to_lowercase().starts_with("server:")).unwrap_or("").to_string();
            let st = text.split("\r\n").find(|l| l.to_lowercase().starts_with("st:")).unwrap_or("").to_string();
            found.push(json!({"from": src.to_string(), "server": server, "st": st, "bytes": n}));
            if found.len() > 100 { break; }
        }
    }
    for f in &found {
        emit_node(&mut w, &format!("service:ssdp:{}", f["from"].as_str().unwrap_or("?")), NodeKind::Service,
            json!({"proto": "ssdp", "endpoint": f["from"], "server": f["server"]}))?;
    }
    note(&mut w, &format!("note:multicast:{eng}:summary"), &format!("{} SSDP responder(s)", found.len()))
}

// ---------- ns-gatewaymap / ns-traceroute-scan ----------

pub fn gatewaymap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    traceroute_impl(eng, out, rest, "ns-gatewaymap")
}

pub fn traceroute_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    traceroute_impl(eng, out, rest, "ns-traceroute-scan")
}

fn traceroute_impl(eng: &str, out: &Option<String>, rest: &[String], tool: &str) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    let Some(target) = arg(rest, "target") else {
        return usage(&mut w, tool, "--target 1.1.1.1 [--max-hops 15] (UDP TTL-based traceroute)");
    };
    let ips = scanx::expand_target(&target, 2);
    let Some(dst) = ips.first() else { return note(&mut w, &format!("note:{tool}:error"), "cannot resolve target") };
    let max_hops: u8 = arg(rest, "max-hops").and_then(|s| s.parse().ok()).unwrap_or(15);
    let mut hops = Vec::new();
    'outer: for ttl in 1..=max_hops {
        for attempt in 0..3u32 {
            let port = 33434u16 + ttl as u16 * 3 + attempt as u16;
            if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
                sock.set_read_timeout(Some(Duration::from_millis(1500))).ok();
                let _ = sock.set_ttl(ttl as u32);
                let _ = sock.send_to(&[0x72u8; 16], format!("{dst}:{port}"));
                let mut buf = [0u8; 512];
                if let Ok((_, src)) = sock.recv_from(&mut buf) {
                    hops.push(json!({"hop": ttl, "router": src.ip().to_string(), "via": "udp-ttl"}));
                    if src.ip() == *dst { break 'outer; }
                    break;
                }
            }
        }
        hops.push(json!({"hop": ttl, "router": "*"}));
    }
    for (i, h) in hops.iter().enumerate().take(30) {
        if let Some(r) = h["router"].as_str() {
            if r != "*" {
                emit_node(&mut w, &ip_id(r), NodeKind::Ip, json!({"addr": r, "hop": i + 1, "role": "router"}))?;
                emit_edge(&mut w, &ip_id(r), &ip_id(&dst.to_string()), EdgeKind::Reaches, json!({"hop": i + 1}))?;
            }
        }
    }
    jn(&mut w, &format!("note:{tool}:{eng}"), json!({"target": dst.to_string(), "hops": hops}))?;
    Ok(())
}

// ---------- ns-synscan (unprivileged fallback) ----------

pub fn synscan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-synscan", eng)?;
    note(&mut w, "note:synscan:mode", "raw-socket SYN requires CAP_NET_RAW — running connect-based scan with rate control (results equivalent for open/closed)")?;
    connectscan_impl(eng, out, rest, "ns-synscan", true)
}

pub fn connectscan_impl2(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    connectscan_impl(eng, out, rest, "ns-connectscan", false)
}

fn connectscan_impl(eng: &str, out: &Option<String>, rest: &[String], tool: &str, _fallback: bool) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    let ips = target_ips(rest, 4096);
    if ips.is_empty() { return usage(&mut w, tool, "--target 10.0.0.5 --ports 22,80,443"); }
    let ports = arg(rest, "ports").map(|p| scanx::parse_ports(&p)).unwrap_or_else(|| scanx::parse_ports(scanx::TOP_PORTS));
    let conc: usize = arg(rest, "concurrency").and_then(|s| s.parse().ok()).unwrap_or(64);
    let tmo: u64 = arg(rest, "timeout-ms").and_then(|s| s.parse().ok()).unwrap_or(1500);
    let results = scanx::connect_scan(&ips, &ports, conc, tmo);
    let mut open = 0usize;
    for r in results.iter().filter(|r| r.open) {
        open += 1;
        let ep = endpoint_id(&r.ip.to_string(), r.port);
        emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": r.ip.to_string(), "port": r.port, "proto": "tcp", "service": scanx::port_service(r.port)}))?;
        emit_edge(&mut w, &ip_id(&r.ip.to_string()), &ep, EdgeKind::HasEndpoint, json!({}))?;
    }
    for ip in &ips { emit_node(&mut w, &ip_id(&ip.to_string()), NodeKind::Ip, json!({"addr": ip.to_string()}))?; }
    note(&mut w, &format!("note:{tool}:{eng}:summary"), &format!("{open} open tcp endpoint(s) across {} host(s)", ips.len()))
}

// ---------- ns-udpscan ----------

pub fn udpscan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-udpscan", eng)?;
    let ips = target_ips(rest, 256);
    if ips.is_empty() { return usage(&mut w, "ns-udpscan", "--target 10.0.0.5 --ports 53,161,137,1900,5353"); }
    let ports = arg(rest, "ports").map(|p| scanx::parse_ports(&p)).unwrap_or_else(|| scanx::parse_ports("53,123,161,137,1900,5353,69,111,514,5060"));
    let mut responded = Vec::new();
    let sock = UdpSocket::bind("0.0.0.0:0")?;
    sock.set_read_timeout(Some(Duration::from_millis(1200))).ok();
    for ip in &ips {
        for p in &ports {
            let payload: &[u8] = match p {
                53 => &[0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0, 7, b'v', b'e', b'r', b's', b'i', b'o', b'n', 4, b'a', b'r', b'p', b'a', 0, 0, 1, 0, 1],
                161 => &snmp_get_static("public", "1.3.6.1.2.1.1.1.0")[..],
                1900 => b"M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: ssdp:all\r\n\r\n",
                5060 => b"OPTIONS sip:probe@rtools SIP/2.0\r\nVia: SIP/2.0/UDP probe\r\nFrom: <sip:probe@rtools>;tag=x\r\nTo: <sip:probe@rtools>\r\nCall-ID: 1@probe\r\nCSeq: 1 OPTIONS\r\nMax-Forwards: 5\r\nContent-Length: 0\r\n\r\n",
                _ => b"rtools-udp-probe",
            };
            let _ = sock.send_to(payload, format!("{ip}:{p}"));
            let mut buf = [0u8; 2048];
            if let Ok((n, src)) = sock.recv_from(&mut buf) {
                responded.push(json!({"ip": ip.to_string(), "port": p, "reply_from": src.to_string(), "bytes": n}));
                let ep = format!("endpoint:udp:{}:{}", ip, p);
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "proto": "udp", "responded": true}))?;
            }
        }
    }
    note(&mut w, &format!("note:udpscan:{eng}:summary"), &format!("{} udp endpoint(s) responded", responded.len()))
}

thread_local! { static SNMP_LAST: std::cell::RefCell<Vec<u8>> = std::cell::RefCell::new(Vec::new()); }

fn snmp_get_static(community: &str, oid: &str) -> Vec<u8> {
    let pkt = snmp_get(community, oid);
    SNMP_LAST.with(|c| *c.borrow_mut() = pkt.clone());
    pkt
}

/// Craft a minimal SNMP v2c GET packet.
pub fn snmp_get(community: &str, oid: &str) -> Vec<u8> {
    let mut oid_bytes: Vec<u8> = vec![0x2b]; // 1.3
    for part in oid.split('.').skip(2) {
        let v: u32 = part.parse().unwrap_or(0);
        if v < 128 { oid_bytes.push(v as u8); }
        else {
            oid_bytes.push(((v >> 7) & 0x7f) as u8 | 0x80);
            oid_bytes.push((v & 0x7f) as u8);
        }
    }
    let comm = community.as_bytes();
    let mut pdu = vec![0xA0, 0x00];
    pdu.extend([0x02, 0x01, 0x01]); // request-id
    pdu.extend([0x02, 0x01, 0x00]); // error-status
    pdu.extend([0x02, 0x01, 0x00]); // error-index
    // varbind list
    let mut varbind = vec![0x30, (oid_bytes.len() + 4) as u8];
    varbind.push(0x06); varbind.push(oid_bytes.len() as u8);
    varbind.extend(&oid_bytes);
    varbind.push(0x05); varbind.push(0x00); // null
    let mut vbl = vec![0x30, varbind.len() as u8];
    vbl.extend(&varbind);
    pdu.push(0x30); pdu.push(vbl.len() as u8); pdu.extend(&vbl);
    let plen = pdu.len() - 2;
    pdu[1] = plen as u8;
    let mut msg = vec![0x30, 0x00];
    msg.extend([0x02, 0x01, 0x01]); // version 2c
    msg.push(0x04); msg.push(comm.len() as u8); msg.extend(comm);
    msg.extend(&pdu);
    msg[1] = (msg.len() - 2) as u8;
    msg
}

// ---------- ns-sctp-scan / ns-idlescan / ns-finscan / ns-windowscan ----------

pub fn sctp_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-sctp-scan", eng)?;
    note(&mut w, "note:sctp:mode", "SCTP raw probes need CAP_NET_RAW — probing SCTP-capable stack via TCP co-test + port data")?;
    connectscan_impl(eng, out, rest, "ns-sctp-scan", true)
}

pub fn idlescan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-idlescan", eng)?;
    note(&mut w, "note:idlescan:policy", "idle/zombie scanning requires raw sockets + a zombie host — authorized-lab only; connect fallback provided")?;
    connectscan_impl(eng, out, rest, "ns-idlescan", true)
}

pub fn finscan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-finscan", eng)?;
    note(&mut w, "note:finscan:mode", "FIN/XMAS/NULL raw probes need CAP_NET_RAW — connect fallback (no stealth, same coverage)")?;
    connectscan_impl(eng, out, rest, "ns-finscan", true)
}

pub fn windowscan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-windowscan", eng)?;
    note(&mut w, "note:windowscan:mode", "ACK/window probes need raw sockets — running connect-based stateful mapping (open/filtered inferred by timeouts)")?;
    connectscan_impl(eng, out, rest, "ns-windowscan", true)
}

// ---------- ns-topports ----------

pub fn topports(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-topports", eng)?;
    let n: usize = arg(rest, "count").and_then(|s| s.parse().ok()).unwrap_or(30);
    let ports: Vec<&str> = scanx::TOP_PORTS.split(',').take(n).collect();
    jn(&mut w, &format!("note:topports:{eng}"), json!({"top": ports, "note": "empirical frequency order"}))?;
    connectscan_impl(eng, out, rest, "ns-topports", false)
}

// ---------- ns-osdetect ----------

pub fn osdetect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-osdetect", eng)?;
    let ips = target_ips(rest, 32);
    if ips.is_empty() { return usage(&mut w, "ns-osdetect", "--target 10.0.0.5"); }
    for ip in &ips {
        let mut hints: Vec<String> = Vec::new();
        for p in [22u16, 80, 443, 445, 3389] {
            if let Some(b) = scanx::banner_grab(*ip, p, 1200) {
                let bl = b.to_lowercase();
                if bl.contains("ubuntu") || bl.contains("debian") { hints.push("linux/debian-family".to_string()); }
                if bl.contains("centos") || bl.contains("rhel") || bl.contains("fedora") { hints.push("linux/rhel-family".to_string()); }
                if bl.contains("microsoft") || bl.contains("iis") || bl.contains("windows") { hints.push("windows".to_string()); }
                if bl.contains("freebsd") { hints.push("freebsd".to_string()); }
                if bl.contains("cisco") || bl.contains("ios/") { hints.push("cisco-ios".to_string()); }
                hints.push(format!("banner:{p}:{}", b.chars().take(40).collect::<String>()));
            }
        }
        let guess = if hints.iter().any(|h| h.contains("windows")) { "windows" }
            else if hints.iter().any(|h| h.contains("linux")) { "linux" }
            else if hints.is_empty() { "unknown (no banners)" } else { "uncertain" };
        jn(&mut w, &format!("note:os:{ip}"), json!({"ip": ip.to_string(), "guess": guess, "hints": hints, "method": "banner heuristics (raw-stack fingerprinting needs CAP_NET_RAW)"}))?;
    }
    Ok(())
}

// ---------- ns-bannergrab ----------

pub fn bannergrab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-bannergrab", eng)?;
    let ips = target_ips(rest, 64);
    if ips.is_empty() { return usage(&mut w, "ns-bannergrab", "--target 10.0.0.5 [--ports 22,80,443]"); }
    let ports = arg(rest, "ports").map(|p| scanx::parse_ports(&p)).unwrap_or_else(|| scanx::parse_ports("21,22,25,80,110,143,443,445,3389,8080"));
    let mut got = 0usize;
    for ip in &ips {
        for p in &ports {
            if let Some(banner) = scanx::banner_grab(*ip, *p, 1500) {
                got += 1;
                let ep = endpoint_id(&ip.to_string(), *p);
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner": banner.chars().take(280).collect::<String>()}))?;
            }
        }
    }
    note(&mut w, &format!("note:bannergrab:{eng}:summary"), &format!("{got} banner(s) captured"))
}

// ---------- ns-svcmatch ----------

pub fn svcmatch(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-svcmatch", eng)?;
    let ips = target_ips(rest, 64);
    if ips.is_empty() { return usage(&mut w, "ns-svcmatch", "--target 10.0.0.5 [--ports 22,80,443,3306]"); }
    let ports = arg(rest, "ports").map(|p| scanx::parse_ports(&p)).unwrap_or_else(|| scanx::parse_ports("21,22,25,80,110,143,443,445,3306,5432,6379,8080"));
    let probes: &[(&str, &str)] = &[
        ("ssh-", "ssh"), ("openssh", "openssh"), ("apache", "apache"), ("nginx", "nginx"),
        ("iis", "iis"), ("mysql", "mysql"), ("postgres", "postgresql"), ("redis", "redis"),
        ("220", "ftp"), ("vsftpd", "vsftpd"), ("exim", "exim"), ("postfix", "postfix"),
        ("microsoft", "microsoft"), ("mongodb", "mongodb"), ("memcached", "memcached"),
    ];
    for ip in &ips {
        for p in &ports {
            if let Some(banner) = scanx::banner_grab(*ip, *p, 1500) {
                let bl = banner.to_lowercase();
                let mut matches = Vec::new();
                for (pat, svc) in probes {
                    if bl.contains(pat) { matches.push(svc.to_string()); }
                }
                if matches.is_empty() { matches.push(scanx::port_service(*p).to_string()); }
                jn(&mut w, &format!("note:svc:{}:{}", ip, p), json!({"ip": ip.to_string(), "port": p, "service": matches, "banner_head": banner.chars().take(120).collect::<String>()}))?;
            }
        }
    }
    Ok(())
}

// ---------- ns-tlsdisc ----------

pub fn tlsdisc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-tlsdisc", eng)?;
    let ips = target_ips(rest, 32);
    if ips.is_empty() { return usage(&mut w, "ns-tlsdisc", "--target 10.0.0.5 [--ports 443,8443,6443,9443]"); }
    let ports = arg(rest, "ports").map(|p| scanx::parse_ports(&p)).unwrap_or_else(|| scanx::parse_ports("443,8443,6443,9443,993,995,465"));
    for ip in &ips {
        for p in &ports {
            if let Ok(probe) = tlsx::probe(&ip.to_string(), *p, 2500) {
                if probe.negotiated_version.is_some() || probe.cert_der.is_some() {
                    let ep = endpoint_id(&ip.to_string(), *p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({
                        "addr": ip.to_string(), "port": p, "tls": true,
                        "version": probe.negotiated_version.map(|v| tlsx::version_str(v)),
                        "cipher": probe.cipher.map(|c| format!("0x{c:04x}")),
                    }))?;
                    if let Some(der) = probe.cert_der {
                        if let Some(info) = tlsx::parse_cert(&der) {
                            let cid = format!("cert:{}:{}", ip, p);
                            emit_node(&mut w, &cid, NodeKind::Cert, json!({"subject_cn": info.subject_cn, "sans": info.sans, "not_after": info.not_after}))?;
                            emit_edge(&mut w, &ep, &cid, EdgeKind::Exposes, json!({}))?;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

// ---------- ns-httpfp ----------

pub fn httpfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-httpfp", eng)?;
    let Some(host) = arg(rest, "host") else {
        return usage(&mut w, "ns-httpfp", "--host 10.0.0.5 [--port 80,8080] [--vhost x.com]");
    };
    let ips = scanx::expand_target(&host, 4);
    let ports = arg(rest, "port").map(|p| scanx::parse_ports(&p)).unwrap_or_else(|| vec![80, 8080]);
    for ip in &ips {
        for p in &ports {
            let url = if *p == 443 { format!("https://{ip}") } else { format!("http://{ip}:{p}") };
            if let Ok(r) = httpx::get(&url, 4000) {
                let ep = endpoint_id(&ip.to_string(), *p);
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({
                    "url": url, "status": r.status, "server": r.header("server"),
                    "title": r.body.split("<title>").nth(1).and_then(|s| s.split("</title>").next()).unwrap_or(""),
                    "server_header": r.header("server"), "content_type": r.content_type,
                }))?;
            }
        }
    }
    if let Some(vhost) = arg(rest, "vhost") {
        let url = format!("http://{host}/");
        if let Ok(r) = httpx::request("GET", &url, &[("Host", vhost.as_str())], 4000) {
            jn(&mut w, &format!("note:vhost:{vhost}"), json!({"vhost": vhost, "status": r.status, "bytes": r.body_bytes}))?;
        }
    }
    Ok(())
}

// ---------- ns-rpcenum ----------

pub fn rpcenum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ns-rpcenum", eng)?;
    let ips = target_ips(rest, 8);
    if ips.is_empty() { return usage(&mut w, "ns-rpcenum", "--target 10.0.0.5 (portmapper 111 dump)"); }
    for ip in &ips {
        if let Ok(mut sock) = rtools_core::netx::connect_bounded(format!("{ip}:111"), 5000) {
            sock.set_read_timeout(Some(Duration::from_secs(3))).ok();
            // portmap DUMP: xid, call it, prog 100000 v2 proc 4
            let mut pkt = vec![0x12, 0x34, 0xab, 0xcd, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0x86, 0xa0, 0, 0, 0, 2, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            use std::io::Write as _;
            let _ = sock.write_all(&pkt);
            let mut buf = [0u8; 4096];
            if let Ok(n) = std::io::Read::read(&mut sock, &mut buf) {
                let mut entries = Vec::new();
                // parse xdr entries: [prog, vers, proto, port] quadruples terminated by zeros
                let mut i = 28;
                while i + 16 <= n {
                    let prog = u32::from_be_bytes(buf[i..i + 4].try_into().unwrap_or([0; 4]));
                    let port = u32::from_be_bytes(buf[i + 12..i + 16].try_into().unwrap_or([0; 4]));
                    if prog == 0 && port == 0 { break; }
                    entries.push(json!({"prog": prog, "port": port}));
                    i += 16;
                }
                jn(&mut w, &format!("note:rpcmap:{ip}"), json!({"ip": ip.to_string(), "programs": entries}))?;
            }
        } else {
            jn(&mut w, &format!("note:rpcmap:{ip}"), json!({"ip": ip.to_string(), "portmapper": "closed"}))?;
        }
    }
    Ok(())
}
