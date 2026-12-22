//! rc tools — DNS & network-intelligence half (CAT 01).
//! Real DNS/whois/HTTP implementations over the rtools-core engines.

use std::io::{self, Write};

use rtools_core::dnsx::{self, DnsClient, Record};
use rtools_core::httpx;
use rtools_core::util::{run_composite, arg, arg_multi, start_tool, usage};
use rtools_core::{emit_edge, emit_finding, emit_node, host_id, ip_id, EdgeKind, NodeKind};
use serde_json::json;

fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn rec_node(w: &mut Box<dyn Write>, domain: &str, r: &Record) -> io::Result<()> {
    let id = format!("note:dns:{}:{}:{}", domain, r.kind(), r.data.replace(':', "_"));
    emit_node(w, &id, NodeKind::Note, json!({"type": r.kind(), "ttl": r.ttl, "value": r.data}))?;
    emit_edge(w, &host_id(domain), &id, EdgeKind::Exposes, json!({}))
}

// ---------- rc-subpass ----------

pub fn subpass(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-subpass", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-subpass", "--domain example.com");
    };
    emit_node(&mut w, &host_id(&domain), NodeKind::Host, json!({"name": domain, "role": "seed"}))?;
    let url = format!("https://crt.sh/?q=%25.{}&output=json", domain);
    let mut subs = Vec::new();
    match httpx::get(&url, 8000) {
        Ok(r) if r.status == 200 => {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&r.body) {
                if let Some(arr) = v.as_array() {
                    for row in arr {
                        if let Some(names) = row.get("name_value").and_then(|x| x.as_str()) {
                            for n in names.split('\n') {
                                let n = n.trim().trim_start_matches("*.").to_lowercase();
                                if n.ends_with(&format!(".{domain}")) && !subs.contains(&n) { subs.push(n); }
                            }
                        }
                    }
                }
            }
        }
        _ => note(&mut w, "note:subpass:ct-error", "crt.sh unavailable")?,
    }
    // live TLS cert SANs of the apex
    if let Ok(p) = rtools_core::tlsx::probe(&domain, 443, 3000) {
        if let Some(der) = p.cert_der {
            if let Some(info) = rtools_core::tlsx::parse_cert(&der) {
                for san in info.sans {
                    let n = san.to_lowercase();
                    if n.ends_with(&format!(".{domain}")) && !subs.contains(&n) { subs.push(n); }
                }
            }
        }
    }
    for s in subs.iter().take(500) {
        emit_node(&mut w, &host_id(s), NodeKind::Host, json!({"name": s, "source": "passive"}))?;
        emit_edge(&mut w, &host_id(&domain), &host_id(s), EdgeKind::PartOf, json!({}))?;
    }
    note(&mut w, &format!("note:subpass:{domain}:summary"), &format!("{} passive subdomain(s) (CT + live SAN)", subs.len()))
}

// ---------- rc-subbrute ----------

pub fn subbrute(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-subbrute", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-subbrute", "--domain example.com [--words a,b,c]");
    };
    let base_words: Vec<String> = arg_multi(rest, "word")
        .into_iter().flat_map(|w| w.split(',').map(String::from).collect::<Vec<_>>())
        .chain(["www","mail","api","dev","staging","test","vpn","remote","portal","admin","ns1","ns2","smtp","mx","cdn","app","beta","demo","intra","git","jenkins","jira","confluence","sso","auth","login","shop","pay","wallet","game"].iter().map(|s| s.to_string()))
        .collect();
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let mut found = 0usize;
    for word in base_words.iter().take(400) {
        let host = format!("{word}.{domain}");
        if let Ok((0, recs)) = client.query(&host, dnsx::A) {
            for r in recs.iter().filter(|r| r.rtype == dnsx::A) {
                found += 1;
                emit_node(&mut w, &host_id(&host), NodeKind::Host, json!({"name": host, "source": "brute"}))?;
                emit_node(&mut w, &ip_id(&r.data), NodeKind::Ip, json!({"addr": r.data}))?;
                emit_edge(&mut w, &host_id(&host), &ip_id(&r.data), EdgeKind::ResolvesTo, json!({}))?;
            }
        }
    }
    note(&mut w, &format!("note:subbrute:{domain}:summary"), &format!("{found} resolved subdomain(s) from brute force"))
}

// ---------- rc-subperm ----------

pub fn subperm(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-subperm", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-subperm", "--domain example.com --seeds api,dev");
    };
    let seeds: Vec<String> = arg_multi(rest, "seed").into_iter()
        .flat_map(|s| s.split(',').map(String::from).collect::<Vec<_>>()).collect();
    let mut candidates = std::collections::BTreeSet::new();
    for s in &seeds {
        for m in rtools_core::textx::mutations(s) {
            candidates.insert(m);
        }
        for other in &seeds {
            if other != s {
                candidates.insert(format!("{s}-{other}"));
                candidates.insert(format!("{s}.{other}"));
            }
        }
    }
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let mut found = 0usize;
    for c in candidates.iter().take(600) {
        let host = format!("{c}.{domain}");
        if let Ok((0, recs)) = client.query(&host, dnsx::A) {
            if recs.iter().any(|r| r.rtype == dnsx::A) {
                found += 1;
                emit_node(&mut w, &host_id(&host), NodeKind::Host, json!({"name": host, "source": "permutation"}))?;
            }
        }
    }
    note(&mut w, &format!("note:subperm:{domain}:summary"), &format!("{found} permutation hit(s)"))
}

// ---------- rc-zonewalk ----------

pub fn zonewalk(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-zonewalk", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-zonewalk", "--domain example.com (DNSSEC-signed zones only)");
    };
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let mut current = domain.clone();
    let mut walked = std::collections::BTreeSet::new();
    for _ in 0..200 {
        match client.query(&current, dnsx::NSEC) {
            Ok((0, recs)) => {
                let mut next = None;
                for r in &recs {
                    if r.rtype == dnsx::NSEC && !r.data.is_empty() {
                        walked.insert(format!("{} NSEC-> {}", current, r.data));
                        next = Some(r.data.clone());
                    }
                }
                match next {
                    Some(n) if !walked.contains(&n) && n != current => current = n,
                    _ => break,
                }
            }
            _ => break,
        }
    }
    for (i, e) in walked.iter().enumerate().take(300) {
        emit_node(&mut w, &format!("note:zonewalk:{domain}:{i}"), NodeKind::Note, json!({"nsec": e}))?;
    }
    note(&mut w, &format!("note:zonewalk:{domain}:summary"), &format!("{} NSEC link(s) walked (empty = zone not DNSSEC-signed or NSEC3)", walked.len()))
}

// ---------- rc-takeover ----------

pub fn takeover(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-takeover", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-takeover", "--domain example.com [--subs sub1,sub2]");
    };
    let subs: Vec<String> = arg_multi(rest, "sub").into_iter()
        .flat_map(|s| s.split(',').map(String::from).collect::<Vec<_>>()).collect();
    let fingerprints: &[(&str, &str, &str)] = &[
        ("s3", "NoSuchBucket", "s3-website"),
        ("gh-pages", "There isn't a GitHub Pages site here", "github.io"),
        ("heroku", "No such app", "herokuapp.com"),
        ("azure", "404 Web Site not found", "azurewebsites.net"),
        ("cloudfront", "Bad request", "cloudfront.net"),
        ("shopify", "Sorry, this shop is currently unavailable", "myshopify.com"),
        ("fastly", "Fastly error: unknown domain", "fastly.net"),
        ("pantheon", "The gods are wise", "pantheonsite.io"),
    ];
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let mut checked = 0usize;
    for sub in subs.iter().take(100) {
        let host = if sub.contains('.') { sub.clone() } else { format!("{sub}.{domain}") };
        checked += 1;
        if let Ok((_, recs)) = client.query(&host, dnsx::CNAME) {
            for r in recs.iter().filter(|r| r.rtype == dnsx::CNAME) {
                emit_edge(&mut w, &host_id(&host), &host_id(&r.data), EdgeKind::ResolvesTo, json!({"kind": "cname"}))?;
                for (svc, marker, cname_pat) in fingerprints {
                    if r.data.contains(cname_pat) {
                        if let Ok(resp) = httpx::get(&format!("http://{host}"), 4000) {
                            if resp.body.contains(marker) {
                                emit_finding(&mut w, &format!("finding:takeover:{host}"),
                                    &format!("possible {svc} subdomain takeover: {host}"),
                                    Some("high"), &format!("evidence:takeover:{host}"),
                                    json!({"service": svc, "cname": r.data}),
                                    json!({"http_status": resp.status, "marker": marker, "at": rtools_core::netx::iso_now()}))?;
                            }
                        }
                    }
                }
            }
        }
    }
    note(&mut w, &format!("note:takeover:{domain}:summary"), &format!("{checked} subdomain(s) checked for dangling CNAME takeover"))
}

// ---------- rc-dnsrecon ----------

pub fn dnsrecon(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-dnsrecon", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-dnsrecon", "--domain example.com [--axfr]");
    };
    emit_node(&mut w, &host_id(&domain), NodeKind::Host, json!({"name": domain}))?;
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    for rtype in [dnsx::SOA, dnsx::NS, dnsx::MX, dnsx::TXT, dnsx::CAA, dnsx::A] {
        if let Ok((0, recs)) = client.query(&domain, rtype) {
            for r in &recs { rec_node(&mut w, &domain, r)?; }
            if rtype == dnsx::TXT {
                for r in recs.iter().filter(|r| r.rtype == dnsx::TXT) {
                    let t = r.data.to_lowercase();
                    if t.contains("v=spf1") { rec_node(&mut w, &domain, r)?; }
                    if t.contains("v=dmarc1") {
                        let dmarc = format!("_dmarc.{domain}");
                        if let Ok((_, drecs)) = client.query(&dmarc, dnsx::TXT) {
                            for dr in &drecs { rec_node(&mut w, &dmarc, dr)?; }
                        }
                    }
                }
            }
        }
    }
    for sel in ["default", "k1", "google"] {
        let dkim = format!("{sel}._domainkey.{domain}");
        if let Ok((0, _)) = client.query(&dkim, dnsx::TXT) {
            note(&mut w, &format!("note:dkim:{domain}:{sel}"), &format!("DKIM selector '{sel}' present"))?;
        }
    }
    if arg(rest, "axfr").is_some() {
        match client.axfr(&domain) {
            Ok(recs) => {
                for r in &recs { rec_node(&mut w, &domain, r)?; }
                if !recs.is_empty() {
                    emit_finding(&mut w, &format!("finding:axfr:{domain}"), "AXFR zone transfer succeeded (critical DNS misconfiguration)",
                        Some("critical"), &format!("evidence:axfr:{domain}"), json!({"records": recs.len()}), json!({"at": rtools_core::netx::iso_now()}))?;
                }
            }
            Err(_) => note(&mut w, &format!("note:axfr:{domain}"), "AXFR refused (expected)")?,
        }
    }
    Ok(())
}

// ---------- rc-wildcard ----------

pub fn wildcard(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-wildcard", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-wildcard", "--domain example.com");
    };
    let ips = dnsx::wildcard_ips(&domain);
    let status = if ips.is_empty() { "no wildcard" } else { "WILDCARD ACTIVE" };
    js_note(&mut w, &format!("note:wildcard:{domain}"), json!({
        "domain": domain, "status": status, "wildcard_ips": ips.iter().cloned().collect::<Vec<_>>(),
        "hint": if ips.is_empty() { "brute-force results are trustworthy" } else { "filter these IPs from brute-force results" },
    }))?;
    Ok(())
}

fn js_note(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

// ---------- rc-ptrsweep ----------

pub fn ptrsweep(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-ptrsweep", eng)?;
    let Some(cidr) = arg(rest, "cidr") else {
        return usage(&mut w, "rc-ptrsweep", "--cidr 10.0.0.0/24 [--cap 256]");
    };
    let cap: usize = arg(rest, "cap").and_then(|s| s.parse().ok()).unwrap_or(256);
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let ips = rtools_core::netx::iter_cidr(&cidr, cap);
    let mut named = 0usize;
    for ip in &ips {
        let ptr = ip_to_ptr(ip);
        if let Ok((0, recs)) = client.query(&ptr, dnsx::PTR) {
            for r in recs.iter().filter(|r| r.rtype == dnsx::PTR) {
                named += 1;
                emit_node(&mut w, &ip_id(&ip.to_string()), NodeKind::Ip, json!({"addr": ip.to_string(), "ptr": r.data}))?;
                emit_node(&mut w, &host_id(&r.data), NodeKind::Host, json!({"name": r.data}))?;
                emit_edge(&mut w, &ip_id(&ip.to_string()), &host_id(&r.data), EdgeKind::ResolvesTo, json!({"reverse": true}))?;
            }
        }
    }
    note(&mut w, &format!("note:ptrsweep:{cidr}:summary"), &format!("{}/{} addresses have PTR records", named, ips.len()))
}

fn ip_to_ptr(ip: &std::net::IpAddr) -> String {
    match ip {
        std::net::IpAddr::V4(v4) => format!("{}.in-addr.arpa", v4.octets().iter().rev().map(|o| o.to_string()).collect::<Vec<_>>().join(".")),
        std::net::IpAddr::V6(v6) => {
            let nibbles: Vec<String> = format!("{:x}", u128::from_be_bytes(v6.octets())).chars().filter(|c| *c != ':').map(|c| c.to_string()).collect();
            format!("{}.ip6.arpa", nibbles.into_iter().rev().collect::<Vec<_>>().join("."))
        }
    }
}

// ---------- rc-dnsgraph ----------

pub fn dnsgraph(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-dnsgraph", eng)?;
    let domains: Vec<String> = arg_multi(rest, "domain").into_iter()
        .flat_map(|d| d.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if domains.is_empty() {
        return usage(&mut w, "rc-dnsgraph", "--domain a.com --domain b.com (cluster shared NS/MX)");
    }
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let mut ns_map: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    let mut mx_map: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for d in &domains {
        if let Ok((0, recs)) = client.query(d, dnsx::NS) {
            let ns: Vec<String> = recs.iter().filter(|r| r.rtype == dnsx::NS).map(|r| r.data.clone()).collect();
            ns_map.insert(d.clone(), ns.clone());
            for n in &ns {
                emit_node(&mut w, &host_id(n), NodeKind::Host, json!({"name": n, "role": "nameserver"}))?;
                emit_edge(&mut w, &host_id(d), &host_id(n), EdgeKind::ResolvesTo, json!({"kind": "ns"}))?;
            }
        }
        if let Ok((0, recs)) = client.query(d, dnsx::MX) {
            let mx: Vec<String> = recs.iter().filter(|r| r.rtype == dnsx::MX).map(|r| r.data.split_whitespace().last().unwrap_or("").to_string()).collect();
            mx_map.insert(d.clone(), mx.clone());
        }
    }
    // clusters: domains sharing an NS
    let mut clusters: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for (d, ns) in &ns_map {
        for n in ns { clusters.entry(n.clone()).or_default().push(d.clone()); }
    }
    let shared: Vec<_> = clusters.iter().filter(|(_, v)| v.len() > 1).collect();
    if !shared.is_empty() {
        for (ns, ds) in &shared {
            js_note(&mut w, &format!("note:nscluster:{ns}"), json!({"nameserver": ns, "domains": ds, "inference": "shared infrastructure cluster"}))?;
        }
        emit_finding(&mut w, &format!("finding:nscluster:{eng}"), "domains share nameservers (infrastructure clustering)",
            Some("info"), &format!("evidence:nscluster:{eng}"),
            json!({"clusters": shared.iter().map(|(k, v)| json!({"ns": k, "domains": v})).collect::<Vec<_>>()}),
            json!({"at": rtools_core::netx::iso_now()}))?;
    }
    Ok(())
}

// ---------- rc-caacheck ----------

pub fn caacheck(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-caacheck", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-caacheck", "--domain example.com");
    };
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let mut found = false;
    for zone in [domain.clone(), format!("_{domain}")] {
        if let Ok((0, recs)) = client.query(&zone, dnsx::CAA) {
            for r in recs.iter().filter(|r| r.rtype == dnsx::CAA) {
                found = true;
                js_note(&mut w, &format!("note:caa:{domain}"), json!({"zone": zone, "record": r.data}))?;
            }
        }
    }
    if !found {
        js_note(&mut w, &format!("note:caa:{domain}"), json!({"status": "no CAA records — any CA may issue", "risk": "low"}))?;
    }
    Ok(())
}

// ---------- rc-dohprobe ----------

pub fn dohprobe(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-dohprobe", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-dohprobe", "--domain example.com");
    };
    let resolvers = ["https://dns.google/resolve", "https://cloudflare-dns.com/dns-query", "https://dns.quad9.net/dns-query"];
    for r in resolvers {
        let url = format!("{r}?name={domain}&type=A");
        match httpx::get(&url, 5000) {
            Ok(resp) if resp.status == 200 => {
                let ok = resp.body.contains("\"Status\":0") || resp.body.contains("\"Answer\"");
                js_note(&mut w, &format!("note:doh:{r}"), json!({"resolver": r, "works": ok, "status": resp.status}))?;
            }
            _ => js_note(&mut w, &format!("note:doh:{r}"), json!({"resolver": r, "works": false}))?,
        }
    }
    Ok(())
}

// ---------- rc-asnmap / rc-netscope ----------

pub fn asnmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-asnmap", eng)?;
    let target = arg(rest, "target").or_else(|| arg(rest, "ip")).or_else(|| arg(rest, "domain"));
    let Some(target) = target else {
        return usage(&mut w, "rc-asnmap", "--target 1.2.3.4 | --domain example.com");
    };
    let ips = if target.parse::<std::net::IpAddr>().is_ok() { vec![target.clone()] } else { dnsx::resolve(&target) };
    for ip in ips.iter().take(5) {
        if let Some(asn) = cymru_asn(ip) {
            js_note(&mut w, &format!("note:asn:{ip}"), json!({"ip": ip, "asn": asn}))?;
            emit_edge(&mut w, &ip_id(ip), &format!("note:asn:{ip}"), EdgeKind::Mentions, json!({}))?;
        }
    }
    Ok(())
}

/// Team Cymru ASN whois lookup over TCP 43 (real protocol).
///
/// The connect is bounded (5s): a filtered/blocked whois port must degrade the
/// tool to its no-ASN note, not hang it for the kernel's ~2-minute TCP
/// timeout (found by the full 777-id sweep).
fn cymru_asn(ip: &str) -> Option<String> {
    use std::io::{BufRead, BufReader};
    use std::net::ToSocketAddrs;
    let addr = ("whois.cymru.com", 43u16).to_socket_addrs().ok()?.next()?;
    let mut sock = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(5)).ok()?;
    sock.set_read_timeout(Some(std::time::Duration::from_secs(5))).ok();
    sock.set_write_timeout(Some(std::time::Duration::from_secs(5))).ok();
    use std::io::Write as _;
    sock.write_all(format!(" -v {ip}\n").as_bytes()).ok()?;
    let reader = BufReader::new(sock);
    for line in reader.lines().flatten() {
        if line.contains('|') && !line.starts_with("Bulk") && !line.contains("Error") {
            return Some(line);
        }
    }
    None
}

pub fn netscope(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let Some(seed) = arg(rest, "domain") else {
        let mut w = start_tool(out, "rc-netscope", eng)?;
        return usage(&mut w, "rc-netscope", "--domain example.com (CT + ASN expansion)");
    };
    // Passive subdomain discovery reused as the composite's first battery
    // (its meta is replaced by rc-netscope's own).
    run_composite("rc-netscope", eng, out, rest, &[subpass], move |w| {
        let ips = dnsx::resolve(&seed);
        for ip in &ips {
            if let Some(asn) = cymru_asn(ip) {
                js_note(w, &format!("note:netscope:asn:{ip}"), json!({"seed": seed, "ip": ip, "asn_line": asn}))?;
            }
        }
        Ok(())
    })
}

// ---------- rc-bgpwatch ----------

pub fn bgpwatch(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-bgpwatch", eng)?;
    let Some(prefix) = arg(rest, "prefix") else {
        return usage(&mut w, "rc-bgpwatch", "--prefix 1.2.3.0/24 (RIPEstat context)");
    };
    let url = format!("https://stat.ripe.net/data/rpki-validation/data.json?resource={prefix}");
    match httpx::get(&url, 6000) {
        Ok(r) if r.status == 200 => {
            js_note(&mut w, &format!("note:bgp:{prefix}"), json!({"prefix": prefix, "ripeststat_status": r.status, "body_head": r.body.chars().take(400).collect::<String>()}))?;
        }
        Ok(r) => js_note(&mut w, &format!("note:bgp:{prefix}"), json!({"prefix": prefix, "status": r.status}))?,
        Err(e) => js_note(&mut w, &format!("note:bgp:{prefix}"), json!({"prefix": prefix, "error": e}))?,
    }
    Ok(())
}

// ---------- rc-cloudranges ----------

pub fn cloudranges(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-cloudranges", eng)?;
    let Some(ip) = arg(rest, "ip") else {
        return usage(&mut w, "rc-cloudranges", "--ip 52.1.2.3 (AWS/GCP/Azure public range check)");
    };
    match httpx::get("https://ip-ranges.amazonaws.com/ip-ranges.json", 10000) {
        Ok(r) if r.status == 200 => {
            let v: serde_json::Value = serde_json::from_str(&r.body).unwrap_or_default();
            let mut hit = String::new();
            if let Some(prefixes) = v.get("prefixes").and_then(|p| p.as_array()) {
                for p in prefixes {
                    let range = p.get("ip_prefix").and_then(|x| x.as_str()).unwrap_or("");
                    if cidr_contains(range, ip.as_str()) { hit = format!("AWS {}", p.get("region").and_then(|x| x.as_str()).unwrap_or("?")); break; }
                }
            }
            js_note(&mut w, &format!("note:cloudranges:{ip}"), json!({"ip": ip, "provider": if hit.is_empty() { "not in AWS ranges".to_string() } else { hit }}))?;
        }
        _ => js_note(&mut w, &format!("note:cloudranges:{ip}"), json!({"ip": ip, "error": "ip-ranges fetch failed"}))?,
    }
    Ok(())
}

fn cidr_contains(cidr: &str, ip: &str) -> bool {
    let (Some((base, plen)), Ok(target)) = (cidr.split_once('/'), ip.parse::<std::net::Ipv4Addr>()) else { return false };
    let Ok(base_v4) = base.parse::<std::net::Ipv4Addr>() else { return false };
    let Ok(p) = plen.parse::<u8>() else { return false };
    let mask = if p == 0 { 0 } else { !0u32 << (32 - p.min(32)) };
    (u32::from(base_v4) & mask) == (u32::from(target) & mask)
}

// ---------- rc-cdndetect ----------

pub fn cdndetect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-cdndetect", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-cdndetect", "--domain example.com");
    };
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let cdns: &[(&str, &str)] = &[("cloudflare", "cloudflare"), ("cloudfront", "cloudfront"), ("akamai", "akamai"), ("fastly", "fastly"), ("imperva", "imperva"), ("stackpath", "stackpath"), ("cdn77", "cdn77")];
    let mut detected = String::new();
    if let Ok((_, recs)) = client.query(&domain, dnsx::CNAME) {
        for r in recs.iter().filter(|r| r.rtype == dnsx::CNAME) {
            for (name, pat) in cdns {
                if r.data.contains(pat) { detected = name.to_string(); }
            }
        }
    }
    let ips = dnsx::resolve(&domain);
    if detected.is_empty() {
        for ip in &ips {
            if let Some(line) = cymru_asn(ip) {
                let l = line.to_lowercase();
                for (name, pat) in cdns {
                    if l.contains(pat) { detected = name.to_string(); }
                }
            }
        }
    }
    js_note(&mut w, &format!("note:cdn:{domain}"), json!({"domain": domain, "cdn": if detected.is_empty() { "none detected".to_string() } else { detected }, "ips": ips}))?;
    Ok(())
}

// ---------- rc-ipv6scope ----------

pub fn ipv6scope(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-ipv6scope", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-ipv6scope", "--domain example.com");
    };
    let client = DnsClient::new(&DnsClient::system_servers().first().cloned().unwrap_or_else(|| "1.1.1.1".into()));
    let mut v6 = 0usize;
    for host in [domain.clone(), format!("www.{domain}"), format!("mail.{domain}")] {
        if let Ok((0, recs)) = client.query(&host, dnsx::AAAA) {
            for r in recs.iter().filter(|r| r.rtype == dnsx::AAAA) {
                v6 += 1;
                emit_node(&mut w, &format!("ip:{}", r.data), NodeKind::Ip, json!({"addr": r.data, "family": 6}))?;
                emit_edge(&mut w, &host_id(&host), &format!("ip:{}", r.data), EdgeKind::ResolvesTo, json!({}))?;
            }
        }
    }
    js_note(&mut w, &format!("note:ipv6scope:{domain}"), json!({"aaaa_records": v6, "surface": if v6 > 0 { "dual-stack" } else { "v4-only detected" }}))
}

// ---------- rc-roaaudit ----------

pub fn roaaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-roaaudit", eng)?;
    let Some(prefix) = arg(rest, "prefix") else {
        return usage(&mut w, "rc-roaaudit", "--prefix 1.2.3.0/24");
    };
    let url = format!("https://stat.ripe.net/data/rpki-validation/data.json?resource={prefix}");
    match httpx::get(&url, 6000) {
        Ok(r) if r.status == 200 => js_note(&mut w, &format!("note:roa:{prefix}"), json!({"prefix": prefix, "api": "RIPEstat rpki-validation", "status": r.status, "body_head": r.body.chars().take(300).collect::<String>()}))?,
        Ok(r) => js_note(&mut w, &format!("note:roa:{prefix}"), json!({"prefix": prefix, "status": r.status}))?,
        Err(e) => js_note(&mut w, &format!("note:roa:{prefix}"), json!({"error": e}))?,
    }
    Ok(())
}

// ---------- rc-lgtrace ----------

pub fn lgtrace(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-lgtrace", eng)?;
    let Some(target) = arg(rest, "target") else {
        return usage(&mut w, "rc-lgtrace", "--target example.com (RIPEstat looking glass, zero packets to target)");
    };
    let url = format!("https://stat.ripe.net/data/looking-glass/data.json?resource={target}");
    match httpx::get(&url, 8000) {
        Ok(r) if r.status == 200 => js_note(&mut w, &format!("note:lg:{target}"), json!({"target": target, "status": r.status, "body_head": r.body.chars().take(500).collect::<String>()}))?,
        Ok(r) => js_note(&mut w, &format!("note:lg:{target}"), json!({"target": target, "status": r.status}))?,
        Err(e) => js_note(&mut w, &format!("note:lg:{target}"), json!({"error": e}))?,
    }
    Ok(())
}
