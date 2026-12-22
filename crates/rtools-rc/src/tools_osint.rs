//! rc tools — OSINT half (people, mail, leaks, archives, code, docs). CAT 01.

use std::io::{self, Write};

use rtools_core::dnsx;
use rtools_core::httpx;
use rtools_core::textx::{scan_secrets, sha256_hex};
use rtools_core::util::{self, arg, arg_multi, start_tool, usage};
use rtools_core::{emit_edge, emit_finding, emit_node, host_id, EdgeKind, NodeKind};
use serde_json::json;

fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn jn(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

// ---------- rc-idtrace ----------

pub fn idtrace(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-idtrace", eng)?;
    let Some(username) = arg(rest, "user") else {
        return usage(&mut w, "rc-idtrace", "--user jane.doe (profile URL pattern matrix + live HEAD checks)");
    };
    let sites: &[&str] = &[
        "https://github.com/{u}", "https://gitlab.com/{u}", "https://x.com/{u}",
        "https://www.reddit.com/user/{u}", "https://www.instagram.com/{u}/",
        "https://medium.com/@{u}", "https://{u}.blogspot.com", "https://{u}.wordpress.com",
        "https://www.pinterest.com/{u}/", "https://t.me/{u}",
    ];
    let mut live = 0usize;
    for s in sites {
        let url = s.replace("{u}", &username);
        let mut attrs = json!({"url": url});
        if let Ok(resp) = httpx::request("HEAD", &url, &[], 4000) {
            attrs["status"] = json!(resp.status);
            if resp.status == 200 { live += 1; attrs["live"] = json!(true); }
        }
        emit_node(&mut w, &format!("note:profile:{url}"), NodeKind::Note, attrs)?;
        emit_edge(&mut w, &format!("note:profile:{url}"), &format!("actor:{username}"), EdgeKind::Mentions, json!({}))?;
    }
    emit_node(&mut w, &format!("actor:{username}"), NodeKind::Actor, json!({"handle": username, "live_profiles": live}))?;
    note(&mut w, &format!("note:idtrace:{username}:summary"), &format!("{} profile URL(s) checked, {live} live", sites.len()))
}

// ---------- rc-mailintel ----------

pub fn mailintel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-mailintel", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-mailintel", "--domain example.com [--people \"John Smith,Jane Doe\"]");
    };
    let mx = dnsx::query_any(&domain, dnsx::MX);
    let mut mx_hosts: Vec<String> = mx.iter().filter(|r| r.rtype == dnsx::MX).map(|r| r.data.clone()).collect();
    mx_hosts.sort();
    jn(&mut w, &format!("note:mailintel:mx:{domain}"), json!({"domain": domain, "mx": mx_hosts, "posture": if mx_hosts.is_empty() { "no MX" } else { "mail present" }}))?;
    let people: Vec<String> = arg_multi(rest, "people").into_iter()
        .flat_map(|p| p.split(',').map(String::from).collect::<Vec<_>>()).collect();
    let mut formats = std::collections::BTreeSet::new();
    for p in &people {
        let parts: Vec<&str> = p.split_whitespace().collect();
        if parts.len() >= 2 {
            let f = &parts[0].to_lowercase();
            let l = &parts[parts.len() - 1].to_lowercase();
            let fi = f.chars().next().map(String::from).unwrap_or_default();
            formats.insert(format!("{f}.{l}@{domain}"));
            formats.insert(format!("{f}{l}@{domain}"));
            formats.insert(format!("{fi}.{l}@{domain}"));
            formats.insert(format!("{fi}{l}@{domain}"));
        }
    }
    for (i, c) in formats.iter().enumerate().take(50) {
        emit_node(&mut w, &format!("credential:cand:{i}:{c}"), NodeKind::Credential, json!({"email": c, "kind": "format-candidate", "verified": false}))?;
        emit_edge(&mut w, &format!("credential:cand:{i}:{c}"), &host_id(&domain), EdgeKind::Mentions, json!({}))?;
    }
    note(&mut w, &format!("note:mailintel:{domain}:summary"), &format!("{} MX host(s); {} email format candidate(s) (existence not proven — no login attempts)", mx_hosts.len(), formats.len()))
}

// ---------- rc-domaintl ----------

pub fn domaintl(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-domaintl", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-domaintl", "--domain example.com (whois + wayback timeline)");
    };
    // real whois over TCP 43
    let registrar = whois_query(domain.as_str(), "whois.iana.org");
    jn(&mut w, &format!("note:whois:{domain}"), json!({"domain": domain, "whois_head": registrar.chars().take(600).collect::<String>()}))?;
    // wayback CDX
    let url = format!("https://web.archive.org/cdx/search/cdx?url={domain}&output=json&limit=20&collapse=timestamp:4");
    match httpx::get(&url, 10000) {
        Ok(r) if r.status == 200 => {
            jn(&mut w, &format!("note:wayback:{domain}"), json!({"domain": domain, "cdx_head": r.body.chars().take(600).collect::<String>()}))?;
        }
        _ => jn(&mut w, &format!("note:wayback:{domain}"), json!({"domain": domain, "status": "cdx unavailable"}))?,
    }
    Ok(())
}

pub fn whois_query(domain: &str, server: &str) -> String {
    use std::io::{BufRead, BufReader, Write as _};
    let Ok(mut sock) = rtools_core::netx::connect_bounded((server, 43), 5000) else { return format!("whois {server} unreachable") };
    sock.set_read_timeout(Some(std::time::Duration::from_secs(6))).ok();
    let _ = sock.write_all(format!("{domain}\r\n").as_bytes());
    let reader = BufReader::new(sock);
    reader.lines().map_while(Result::ok).collect::<Vec<_>>().join("\n")
}

// ---------- rc-orgmap ----------

pub fn orgmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-orgmap", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "rc-orgmap", "--file org.csv (lines: parent,child,relationship)");
    };
    let Ok(text) = std::fs::read_to_string(&file) else {
        return note(&mut w, "note:orgmap:error", &format!("cannot read {file}"));
    };
    let mut n = 0usize;
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split(',').map(str::trim).collect();
        if cols.len() < 2 { continue; }
        n += 1;
        emit_node(&mut w, &format!("actor:org:{}", cols[0]), NodeKind::Actor, json!({"org": cols[0]}))?;
        emit_node(&mut w, &format!("actor:org:{}", cols[1]), NodeKind::Actor, json!({"org": cols[1]}))?;
        emit_edge(&mut w, &format!("actor:org:{}", cols[0]), &format!("actor:org:{}", cols[1]), EdgeKind::PartOf,
            json!({"relationship": cols.get(2).copied().unwrap_or("subsidiary")}))?;
    }
    note(&mut w, &format!("note:orgmap:{eng}:summary"), &format!("{n} org relationship(s) mapped"))
}

// ---------- rc-docmeta ----------

pub fn docmeta(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-docmeta", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "rc-docmeta", "--file document.pdf (PDF/Office metadata extraction)");
    };
    let Ok(data) = std::fs::read(&file) else {
        return note(&mut w, "note:docmeta:error", &format!("cannot read {file}"));
    };
    let text = String::from_utf8_lossy(&data);
    let mut meta = serde_json::Map::new();
    for key in ["/Author", "/Title", "/Producer", "/Creator", "/Company", "/Last-Modified", "dc:creator", "cp:lastModifiedBy"] {
        if let Some(i) = text.find(key) {
            let seg = &text[i..(i + 140).min(text.len())];
            let val: String = seg.chars().skip(key.len()).take(100).collect();
            meta.insert(key.trim_start_matches('/').to_string(), json!(val.trim()));
        }
    }
    let id = format!("evidence:docmeta:{}:{}", file.replace('/', "_"), sha256_hex(&data)[..12].to_string());
    emit_node(&mut w, &id, NodeKind::Evidence, json!({"file": file, "bytes": data.len(), "meta": meta}))?;
    if !meta.is_empty() {
        emit_finding(&mut w, &format!("finding:docmeta:{file}"), &format!("document metadata leakage in {file}"),
            Some("low"), &id, json!({"fields": meta.len()}), json!({"extracted": meta}))?;
    }
    Ok(())
}

// ---------- rc-geointel ----------

pub fn geointel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-geointel", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "rc-geointel", "--file photo.jpg (EXIF GPS + camera extraction)");
    };
    let Ok(data) = std::fs::read(&file) else {
        return note(&mut w, "note:geointel:error", &format!("cannot read {file}"));
    };
    let exif = exif_parse(&data);
    let id = format!("evidence:geointel:{}", sha256_hex(&data)[..12].to_string());
    emit_node(&mut w, &id, NodeKind::Evidence, json!({"file": file, "exif": exif}))?;
    if exif.get("gps_lat").is_some() {
        emit_finding(&mut w, &format!("finding:geointel:{file}"), &format!("geolocation data present in {file}"),
            Some("medium"), &id,
            json!({"lat": exif.get("gps_lat"), "lon": exif.get("gps_lon")}), json!({"exif": exif}))?;
    }
    Ok(())
}

/// Minimal JPEG EXIF parser: APP1/TIFF IFD0 + GPS IFD walk (rational values).
fn exif_parse(data: &[u8]) -> serde_json::Value {
    let mut out = serde_json::Map::new();
    let mut i = 2; // skip SOI
    while i + 4 <= data.len() {
        if data[i] != 0xFF { break; }
        let marker = data[i + 1];
        let len = ((data[i + 2] as usize) << 8) | data[i + 3] as usize;
        if marker == 0xE1 && i + 10 <= data.len() && &data[i + 4..i + 10] == b"Exif\0\0" {
            let tiff = i + 10;
            let le = &data[tiff..tiff + 2] == b"II";
            let rd16 = |b: &[u8], o: usize| -> usize { if le { ((b[o] as usize) << 8) | b[o + 1] as usize } else { ((b[o + 1] as usize) << 8) | b[o] as usize } };
            let rd32 = |b: &[u8], o: usize| -> usize { if le { u32::from_le_bytes([b[o], b[o+1], b[o+2], b[o+3]]) as usize } else { u32::from_be_bytes([b[o], b[o+1], b[o+2], b[o+3]]) as usize } };
            let ifd0 = tiff + rd32(data, tiff + 4);
            let mut gps_ifd = 0usize;
            for pass in 0..2 {
                let base = if pass == 0 { ifd0 } else { tiff + gps_ifd };
                if base == tiff && gps_ifd == 0 && pass == 1 { break; }
                if base + 2 > data.len() { break; }
                let count = rd16(data, base);
                for e in 0..count.min(120) {
                    let eo = base + 2 + e * 12;
                    if eo + 12 > data.len() { break; }
                    let tag = rd16(data, eo);
                    let typ = rd16(data, eo + 2);
                    let val_off = eo + 8;
                    let get_rational = |k: usize| -> Option<(f64, f64)> {
                        let off = if typ == 5 && 4 > 4 { rd32(data, val_off + k * 8) + tiff } else { rd32(data, val_off + k * 8) + tiff };
                        let n = rd32(data, off) as f64;
                        let d = rd32(data, off + 4) as f64;
                        if d != 0.0 { Some((n, d)) } else { None }
                    };
                    match (pass, tag) {
                        (0, 0x8825) => { gps_ifd = rd32(data, val_off); }
                        (0, 0x010F) => { let o = rd32(data, val_off) + tiff; out.insert("make".into(), json!(String::from_utf8_lossy(&data[o..o + rd32(data, val_off + 4)].to_vec()).trim_end_matches('\0'))); }
                        (0, 0x0110) => { let o = rd32(data, val_off) + tiff; out.insert("model".into(), json!(String::from_utf8_lossy(&data[o..o + rd32(data, val_off + 4)].to_vec()).trim_end_matches('\0'))); }
                        (1, 0x0002) => { if let (Some((a, b)), Some((c, d)), Some((e, f))) = (get_rational(0), get_rational(1), get_rational(2)) { out.insert("gps_lat".into(), json!(a / b + c / 60.0 + e / 3600.0)); } }
                        (1, 0x0004) => { if let (Some((a, b)), Some((c, d)), Some((e, f))) = (get_rational(0), get_rational(1), get_rational(2)) { out.insert("gps_lon".into(), json!(a / b + c / 60.0 + e / 3600.0)); } }
                        (1, 0x0001) | (1, 0x0003) => { let o = rd32(data, val_off) + tiff; out.insert(if tag == 0x0001 { "gps_lat_ref".into() } else { "gps_lon_ref".into() }, json!(String::from_utf8_lossy(&data[o..o + 2]).trim_end_matches('\0'))); }
                        _ => {}
                    }
                }
            }
            break;
        }
        if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) { i += 2; continue; }
        i += 2 + len;
    }
    serde_json::Value::Object(out)
}

// ---------- rc-socgraph ----------

pub fn socgraph(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-socgraph", eng)?;
    let Some(handles) = arg_multi(rest, "user").into_iter().next().or_else(|| arg(rest, "users")) else {
        return usage(&mut w, "rc-socgraph", "--users \"alice,bob\"");
    };
    let names: Vec<&str> = handles.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    for a in &names {
        for b in &names {
            if a != b {
                emit_edge(&mut w, &format!("actor:{a}"), &format!("actor:{b}"), EdgeKind::Mentions, json!({"link": "same-list", "list": handles}))?;
            }
        }
    }
    note(&mut w, &format!("note:socgraph:{eng}:summary"), &format!("{} actor(s) cross-linked (passive co-occurrence)", names.len()))
}

// ---------- rc-jobintel ----------

pub fn jobintel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-jobintel", eng)?;
    let Some(file) = arg(rest, "file") else {
        return usage(&mut w, "rc-jobintel", "--file postings.txt (tech-stack + security-team inference)");
    };
    let Ok(text) = std::fs::read_to_string(&file) else {
        return note(&mut w, "note:jobintel:error", &format!("cannot read {file}"));
    };
    let tech = ["aws","azure","gcp","kubernetes","docker","terraform","splunk","crowdstrike","sentinel","okta","activedirectory","burp","metasploit","nessus","datadog","confluence","jira","servicenow","salesforce","sap","oracle","netezza","casino","rgs","psp","kyc","aml"];
    let lower = text.to_lowercase();
    let mut found = Vec::new();
    for t in tech {
        if lower.contains(t) { found.push(t); emit_node(&mut w, &format!("note:tech:{t}"), NodeKind::Note, json!({"tech": t, "source": file}))?; }
    }
    let security_team = lower.contains("security engineer") || lower.contains("appsec") || lower.contains("penetration");
    jn(&mut w, &format!("note:jobintel:summary:{eng}"), json!({"stack": found, "security_team_postings": security_team}))?;
    Ok(())
}

// ---------- rc-codetrace ----------

pub fn codetrace(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-codetrace", eng)?;
    let Some(dir) = arg(rest, "dir") else {
        return usage(&mut w, "rc-codetrace", "--dir /path/to/repo (commit emails + secret scan)");
    };
    let dir2 = dir.clone();
    let git_dir = format!("{dir}/.git/logs/HEAD");
    let mut authors = std::collections::BTreeSet::new();
    if let Ok(log) = std::fs::read_to_string(&git_dir) {
        for line in log.lines() {
            if let Some(i) = line.find('<') {
                if let Some(j) = line[i..].find('>') {
                    authors.insert(line[i + 1..i + j].to_string());
                }
            }
        }
    }
    let mut secret_hits = 0usize;
    let entries = std::fs::read_dir(&dir2);
    if let Ok(es) = entries {
        for e in es.flatten().take(200) {
            if let Ok(text) = std::fs::read_to_string(e.path()) {
                for (kind, ctx) in scan_secrets(&text) {
                    secret_hits += 1;
                    emit_finding(&mut w, &format!("finding:codetrack:{}:{secret_hits}", e.path().display()),
                        &format!("{kind} pattern in {}", e.file_name().to_string_lossy()),
                        Some("high"), &format!("evidence:codetrack:{secret_hits}"),
                        json!({"kind": kind}), json!({"file": e.path().display().to_string(), "ctx": ctx}))?;
                }
            }
        }
    }
    jn(&mut w, &format!("note:codetrace:{eng}"), json!({"dir": dir2, "commit_emails": authors.iter().cloned().collect::<Vec<_>>(), "secret_hits": secret_hits}))?;
    Ok(())
}

// ---------- rc-webarchive ----------

pub fn webarchive(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-webarchive", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-webarchive", "--domain example.com [--limit 200]");
    };
    let limit: usize = arg(rest, "limit").and_then(|s| s.parse().ok()).unwrap_or(200);
    let url = format!("https://web.archive.org/cdx/search/cdx?url=*.{domain}/*&output=text&fl=original&collapse=urlkey&limit={limit}");
    let mut urls = 0usize;
    if let Ok(r) = httpx::get(&url, 12000) {
        for line in r.body.lines() {
            let u = line.trim();
            if u.is_empty() { continue; }
            urls += 1;
            emit_node(&mut w, &format!("endpoint:archive:{urls}"), NodeKind::Endpoint, json!({"url": u, "source": "wayback"}))?;
        }
    } else {
        note(&mut w, "note:webarchive:error", "CDX unavailable")?;
    }
    note(&mut w, &format!("note:webarchive:{domain}:summary"), &format!("{urls} archived endpoint(s)"))
}

// ---------- rc-peoplegraph ----------

pub fn peoplegraph(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let (Some(names), Some(domain)) = (arg_multi(rest, "name").into_iter().next(), arg(rest, "domain")) else {
        let mut w = start_tool(out, "rc-peoplegraph", eng)?;
        return usage(&mut w, "rc-peoplegraph", "--name \"John Smith\" --name \"Jane Doe\" --domain example.com");
    };
    // Email-intel battery reused as the composite's first stage (its meta is
    // replaced by rc-peoplegraph's own).
    util::run_composite("rc-peoplegraph", eng, out, rest, &[mailintel], move |w| {
        for (i, n) in names.split(',').map(str::trim).filter(|s| !s.is_empty()).enumerate() {
            emit_node(w, &format!("actor:{i}:{n}"), NodeKind::Actor, json!({"name": n, "domain": domain}))?;
        }
        Ok(())
    })
}

// ---------- rc-darkwatch / rc-stealerwatch ----------

pub fn darkwatch(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    watchlist(eng, out, rest, "rc-darkwatch")
}

pub fn stealerwatch(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    watchlist(eng, out, rest, "rc-stealerwatch")
}

fn watchlist(eng: &str, out: &Option<String>, rest: &[String], tool: &str) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    let Some(terms) = arg(rest, "terms") else {
        return usage(&mut w, tool, "--terms \"acme.com,CFO name,brand\"");
    };
    let file = arg(rest, "state").unwrap_or_else(|| format!("{tool}-{eng}.jsonl"));
    let mut seen: Vec<serde_json::Value> = std::fs::read_to_string(&file).ok()
        .map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default();
    for t in terms.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        seen.push(serde_json::json!({"term": t, "added": rtools_core::netx::iso_now(), "hits_metadata_only": true}));
        emit_node(&mut w, &format!("note:watch:{t}"), NodeKind::Note, json!({"watch_term": t, "policy": "metadata-only, authorized watchlist"}))?;
    }
    let mut txt = String::new();
    for s in &seen { txt.push_str(&serde_json::to_string(s).unwrap_or_default()); txt.push('\n'); }
    let _ = std::fs::write(&file, txt);
    note(&mut w, &format!("note:{tool}:{eng}:summary"), &format!("{} watch term(s) registered; state: {file}", seen.len()))
}

// ---------- rc-breachcheck ----------

pub fn breachcheck(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-breachcheck", eng)?;
    let emails: Vec<String> = arg_multi(rest, "email").into_iter()
        .flat_map(|e| e.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if emails.is_empty() {
        return usage(&mut w, "rc-breachcheck", "--email a@x.com [--key HIBP_KEY] (or --file breach-report.txt)");
    }
    let key = arg(rest, "key");
    for email in emails.iter().take(50) {
        let mut attrs = json!({"email": email});
        if let Some(k) = key.as_ref() {
            match httpx::request("GET", &format!("https://haveibeenpwned.com/api/v3/breach/{email}"), &[("hibp-api-key", k.as_str()), ("user-agent", "rtools")], 8000) {
                Ok(r) => { attrs["http_status"] = json!(r.status); if r.status == 200 { attrs["breaches"] = json!(true); } }
                Err(e) => { attrs["error"] = json!(e); }
            }
        } else {
            attrs["mode"] = json!("no API key — shape check only");
        }
        jn(&mut w, &format!("note:breach:{email}"), attrs)?;
    }
    Ok(())
}

// ---------- rc-pastemine / rc-forumleak / rc-configleak ----------

pub fn pastemine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    searchmine(eng, out, rest, "rc-pastemine", "site:pastebin.com OR site:ghostbin.co")
}

pub fn forumleak(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    searchmine(eng, out, rest, "rc-forumleak", "inurl:forum OR inurl:dev.to OR site:stackoverflow.com")
}

pub fn configleak(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    searchmine(eng, out, rest, "rc-configleak", "inurl:.env OR inurl:.git OR inurl:swagger.json")
}

fn searchmine(eng: &str, out: &Option<String>, rest: &[String], tool: &str, dork: &str) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    let Some(term) = arg(rest, "term") else {
        return usage(&mut w, tool, &format!("--term acme.com (passive search: {dork})"));
    };
    let url = format!("https://html.duckduckgo.com/html/?q={}", rtools_core::textx::url_encode(&format!("{dork} {term}")));
    match httpx::get(&url, 8000) {
        Ok(r) if r.status == 200 => {
            let links = httpx::extract_links(&r.body, "https://duckduckgo.com");
            let hits: Vec<&String> = links.iter().filter(|l| l.contains("uddg=") || l.contains("pastebin") || l.contains(term.as_str())).take(30).collect();
            for (i, l) in hits.iter().enumerate() {
                emit_node(&mut w, &format!("endpoint:search:{tool}:{i}"), NodeKind::Endpoint, json!({"url": l.to_string(), "query": term, "source": "passive-index"}))?;
            }
            note(&mut w, &format!("note:{tool}:{term}:summary"), &format!("{} passive index hit(s)", hits.len()))
        }
        _ => note(&mut w, &format!("note:{tool}:error"), "search backend unavailable (passive mode)")
    }
}

// ---------- rc-githubleak ----------

pub fn githubleak(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-githubleak", eng)?;
    let Some(dir) = arg(rest, "dir") else {
        return usage(&mut w, "rc-githubleak", "--dir /path/to/clones-root (scans *.md, *.json, *.yml, *.env, .git dirs)");
    };
    let mut scanned = 0usize;
    let mut hits = 0usize;
    scan_tree(std::path::Path::new(&dir), &mut w, eng, &mut scanned, &mut hits, 0)?;
    note(&mut w, &format!("note:githubleak:{eng}:summary"), &format!("{scanned} file(s) scanned, {hits} secret hit(s)"))
}

fn scan_tree(dir: &std::path::Path, w: &mut Box<dyn Write>, eng: &str, scanned: &mut usize, hits: &mut usize, depth: u8) -> io::Result<()> {
    if depth > 6 { return Ok(()); }
    if let Ok(es) = std::fs::read_dir(dir) {
        for e in es.flatten().take(300) {
            let p = e.path();
            if p.is_dir() {
                scan_tree(&p, w, eng, scanned, hits, depth + 1)?;
            } else if p.extension().map(|x| x == "md" || x == "json" || x == "yml" || x == "yaml" || x == "env" || x == "txt" || x == "py" || x == "js").unwrap_or(false) {
                if let Ok(text) = std::fs::read_to_string(&p) {
                    *scanned += 1;
                    for (kind, ctx) in scan_secrets(&text) {
                        *hits += 1;
                        emit_finding(w, &format!("finding:ghleak:{}:{hits}", p.display()), &format!("{kind} in {}", p.display()),
                            Some("high"), &format!("evidence:ghleak:{hits}"), json!({"kind": kind}), json!({"file": p.display().to_string(), "ctx": ctx}))?;
                    }
                }
            }
        }
    }
    Ok(())
}

// ---------- rc-dockerleak ----------

pub fn dockerleak(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-dockerleak", eng)?;
    let Some(org) = arg(rest, "org") else {
        return usage(&mut w, "rc-dockerleak", "--org acme (Docker Hub public registry listing)");
    };
    let url = format!("https://hub.docker.com/v2/repositories/{org}/?page_size=25");
    match httpx::get(&url, 8000) {
        Ok(r) if r.status == 200 => {
            let v: serde_json::Value = serde_json::from_str(&r.body).unwrap_or_default();
            let count = v.get("count").and_then(|c| c.as_i64()).unwrap_or(0);
            let names: Vec<String> = v.get("results").and_then(|r| r.as_array()).map(|a| {
                a.iter().filter_map(|x| x.get("name").and_then(|n| n.as_str()).map(String::from)).collect()
            }).unwrap_or_default();
            jn(&mut w, &format!("note:docker:{org}"), json!({"org": org, "public_repos": count, "names": names}))?;
        }
        _ => jn(&mut w, &format!("note:docker:{org}"), json!({"org": org, "status": "registry lookup failed"}))?,
    }
    Ok(())
}

// ---------- rc-pkgconfuse ----------

pub fn pkgconfuse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-pkgconfuse", eng)?;
    let Some(names) = arg(rest, "names") else {
        return usage(&mut w, "rc-pkgconfuse", "--names internal-pkg-a,internal-pkg-b (npm registry squat check)");
    };
    for name in names.split(',').map(str::trim).filter(|s| !s.is_empty()).take(50) {
        let url = format!("https://registry.npmjs.org/{name}");
        let mut attrs = json!({"package": name});
        match httpx::get(&url, 6000) {
            Ok(r) => {
                if r.status == 200 {
                    attrs["publicly_taken"] = json!(true);
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&r.body) {
                        attrs["latest"] = json!(v.get("dist-tags").and_then(|d| d.get("latest")).and_then(|l| l.as_str()));
                    }
                } else {
                    attrs["publicly_taken"] = json!(false);
                }
            }
            Err(e) => { attrs["error"] = json!(e); }
        }
        jn(&mut w, &format!("note:pkg:{name}"), attrs)?;
    }
    Ok(())
}
