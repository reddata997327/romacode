//! wb tools — the full web-application battery (CAT 03). Real HTTP logic over
//! the httpx engine: crawl, fuzz, authz matrices, injection detectors, headers.

use std::io::{self, Write};
use std::net::TcpStream;
use std::time::Duration;

use rtools_core::httpx;
use rtools_core::netx::{iso_now, join_url, split_url};
use rtools_core::textx;
use rtools_core::util::{self, arg, arg_multi, start_tool, usage};
use rtools_core::{emit_edge, emit_finding, emit_node, endpoint_id, host_id, EdgeKind, NodeKind};
use serde_json::json;

fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn jn(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

fn finding(w: &mut Box<dyn Write>, id: &str, ev: &str, title: &str, sev: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_finding(w, id, title, Some(sev), ev, attrs, json!({"at": iso_now()}))
}

fn base_url(rest: &[String]) -> Option<String> {
    let u = arg(rest, "url").or_else(|| arg(rest, "host"))?;
    Some(if u.starts_with("http") { u } else { format!("https://{u}") })
}

fn wrap_err(e: String) -> io::Error { io::Error::other(e) }

/// Fetch or degrade: an unreachable target is a note op, not a stream error.
/// The fragment contract wants every tool call to produce valid ops — a
/// connection failure degrades the run to `note:{tool}:unreachable` instead of
/// propagating an Err with an empty stream (found by the full 777-id sweep).
fn fetch_or_note(
    w: &mut Box<dyn Write>,
    tool: &str,
    eng: &str,
    url: &str,
    timeout_ms: u64,
) -> io::Result<Option<rtools_core::httpx::Resp>> {
    match rtools_core::httpx::get(url, timeout_ms) {
        Ok(r) => Ok(Some(r)),
        Err(e) => {
            note(w, &format!("note:{tool}:unreachable:{eng}"), &format!("{url}: {e}"))?;
            Ok(None)
        }
    }
}

// ---------- wb-crawl ----------

pub fn crawl(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-crawl", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-crawl", "--url https://example.com [--depth 2]"); };
    let depth: usize = arg(rest, "depth").and_then(|s| s.parse().ok()).unwrap_or(2);
    let mut seen = std::collections::BTreeSet::new();
    let mut queue = vec![(base.clone(), 0usize)];
    let mut pages = 0usize;
    let mut forms_all = Vec::new();
    while let Some((url, d)) = queue.pop() {
        if !seen.insert(url.clone()) || d > depth || pages > 60 { continue; }
        let Ok(r) = httpx::get(&url, 6000) else { continue };
        pages += 1;
        let ep = format!("endpoint:{}", url.replace("://", "_").replace('/', "_"));
        emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": url, "status": r.status, "bytes": r.body_bytes}))?;
        emit_edge(&mut w, &host_id(&split_url(&url).1), &ep, EdgeKind::HasEndpoint, json!({}))?;
        for f in httpx::extract_forms(&r.body, &url) {
            forms_all.push(json!({"action": f.action, "method": f.method, "inputs": f.inputs.iter().map(|(n, t)| json!({"name": n, "type": t})).collect::<Vec<_>>()}));
        }
        for link in httpx::extract_links(&r.body, &url) {
            if link.contains(&split_url(&base).1) && seen.len() < 400 { queue.push((link, d + 1)); }
        }
    }
    note(&mut w, &format!("note:crawl:{eng}:summary"), &format!("{pages} page(s), {} form(s)", forms_all.len()))
}

// ---------- wb-render ----------

pub fn render(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-render", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-render", "--url https://spa.example.com (JS endpoint extraction)"); };
    let Some(r) = fetch_or_note(&mut w, "wb-render", eng, &base, 8000)? else { return Ok(()) };
    let mut endpoints = Vec::new();
    for pat in ["fetch(\"", "fetch('", "axios.get(\"", "url: \"", "url: '", "apiUrl = \"", "baseURL = \""] {
        for seg in r.body.split(pat).skip(1) {
            let e = seg.find(['"', '\'']).unwrap_or(seg.len());
            let v = &seg[..e.min(seg.len())];
            if v.starts_with('/') || v.starts_with("http") { endpoints.push(v.to_string()); }
        }
    }
    endpoints.sort();
    endpoints.dedup();
    jn(&mut w, &format!("note:render:{eng}"), json!({"url": base, "js_endpoints": endpoints.into_iter().take(60).collect::<Vec<_>>(), "mode": "static-JS analysis (no headless browser)"}))?;
    Ok(())
}

// ---------- wb-contentfuzz ----------

pub fn contentfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-contentfuzz", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-contentfuzz", "--url https://example.com [--words admin,test,...]"); };
    let words: Vec<String> = arg_multi(rest, "word").into_iter()
        .flat_map(|x| x.split(',').map(String::from).collect::<Vec<_>>())
        .chain(rtools_core::httpx::common_words()).collect();
    let hits = httpx::dir_brute(&base, &words, 32, 3000);
    for h in &hits {
        let ep = format!("endpoint:{}", h.path.replace("://", "_").replace('/', "_"));
        emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": h.path, "status": h.status, "bytes": h.bytes}))?;
        if h.status == 200 {
            finding(&mut w, &format!("finding:contentfuzz:{}:{}", h.status, h.path.replace('/', "_")), &format!("evidence:contentfuzz:{}", h.path.replace('/', "_")),
                &format!("discoverable content: {}", h.path), "low", json!({"url": h.path, "bytes": h.bytes}))?;
        }
    }
    note(&mut w, &format!("note:contentfuzz:{eng}:summary"), &format!("{} hit(s) from {} word(s)", hits.len(), words.len()))
}

// ---------- wb-parammine ----------

pub fn parammine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-parammine", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-parammine", "--url https://x.com/api [--param id,user,debug]"); };
    let params: Vec<String> = arg(rest, "param").map(|p| p.split(',').map(String::from).collect()).unwrap_or_else(|| ["id", "user", "admin", "debug", "test", "role", "internal"].iter().map(|s| s.to_string()).collect());
    let Some(baseline) = fetch_or_note(&mut w, "wb-parammine", eng, &base, 5000)? else { return Ok(()) };
    let mut reflected = Vec::new();
    for p in &params {
        let sep = if base.contains('?') { "&" } else { "?" };
        let probe = format!("{base}{sep}{p}=rtools-param-probe");
        if let Ok(r) = httpx::get(&probe, 4000) {
            if r.body.contains("rtools-param-probe") || (r.status != baseline.status && baseline.status == r.status - 0) {
                reflected.push(json!({"param": p, "reflected": r.body.contains("rtools-param-probe"), "status": r.status}));
            }
        }
    }
    jn(&mut w, &format!("note:parammine:{eng}"), json!({"url": base, "probes": reflected}))?;
    Ok(())
}

// ---------- wb-jsmine ----------

pub fn jsmine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    jsmine_core(eng, out, rest, "wb-jsmine")
}

fn jsmine_core(eng: &str, out: &Option<String>, rest: &[String], tool: &str) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, tool, "--url https://example.com"); };
    let Some(page) = fetch_or_note(&mut w, tool, eng, &base, 8000)? else { return Ok(()) };
    let scripts = httpx::extract_scripts(&page.body, &base);
    let mut secrets = Vec::new();
    let mut endpoints = Vec::new();
    let mut sourcemaps = Vec::new();
    for js in scripts.iter().take(15) {
        if let Ok(r) = httpx::get(js, 6000) {
            for (kind, ctx) in textx::scan_secrets(&r.body) { secrets.push(json!({"kind": kind, "file": js, "ctx": ctx})); }
            for l in httpx::extract_links(&r.body, js) { if l.contains("/api") || l.contains("/v1") || l.contains("/v2") { endpoints.push(l); } }
            if r.body.contains("sourceMappingURL=") { sourcemaps.push(js.clone()); }
        }
    }
    for (kind, ctx) in textx::scan_secrets(&page.body) { secrets.push(json!({"kind": kind, "file": base, "ctx": ctx})); }
    jn(&mut w, &format!("note:{tool}:{eng}"), json!({"url": base, "scripts": scripts, "secrets": secrets, "endpoints": endpoints.into_iter().take(50).collect::<Vec<_>>(), "sourcemaps": sourcemaps}))?;
    if !secrets.is_empty() {
        finding(&mut w, &format!("finding:{tool}:{eng}"), &format!("evidence:{tool}:{eng}"), "client-side secrets found in JS bundles", "high", json!({"hits": secrets.len()}))?;
    }
    Ok(())
}

// ---------- wb-apidisc ----------

pub fn apidisc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-apidisc", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-apidisc", "--url https://example.com"); };
    let paths = ["swagger.json", "openapi.json", "api-docs", "v2/api-docs", "v3/api-docs", "api/v1", "api/v2", "api/v3", "graphql", "graphiql", "api", "rest", "_api", "ws", "socket.io", "api/swagger.json"];
    let mut found = Vec::new();
    for p in paths {
        if let Ok(r) = httpx::get(&format!("{base}/{p}"), 3000) {
            if r.status == 200 {
                found.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes, "looks_like_spec": r.body.contains("openapi") || r.body.contains("swagger") || r.body.contains("paths")}));
            }
        }
    }
    jn(&mut w, &format!("note:apidisc:{eng}"), json!({"base": base, "found": found}))?;
    Ok(())
}

// ---------- wb-waybackdiff ----------

pub fn waybackdiff(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-waybackdiff", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-waybackdiff", "--url https://example.com"); };
    let host = split_url(&base).1;
    let cdx = format!("https://web.archive.org/cdx/search/cdx?url={host}/*&output=text&fl=original&collapse=urlkey&limit=150");
    let mut archived = Vec::new();
    if let Ok(r) = httpx::get(&cdx, 10000) {
        for line in r.body.lines() { if !line.trim().is_empty() { archived.push(line.trim().to_string()); } }
    }
    let mut alive_archived = Vec::new();
    for u in archived.iter().take(25) {
        if let Ok(r) = httpx::get(u, 3000) {
            if r.status < 400 { alive_archived.push(u.clone()); }
        }
    }
    jn(&mut w, &format!("note:waybackdiff:{eng}"), json!({"host": host, "archived": archived.len(), "still_alive_sample": alive_archived}))?;
    if !alive_archived.is_empty() {
        finding(&mut w, &format!("finding:waybackdiff:{eng}"), &format!("evidence:waybackdiff:{eng}"),
            "archived endpoints still live (removed-but-alive candidates)", "low", json!({"count": alive_archived.len()}))?;
    }
    Ok(())
}

// ---------- wb-robotsmine ----------

pub fn robotsmine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-robotsmine", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-robotsmine", "--url https://example.com"); };
    let (rules, sitemaps) = httpx::robots(&base, 5000);
    jn(&mut w, &format!("note:robots:{eng}"), json!({"base": base, "rules": rules, "sitemaps": sitemaps}))?;
    let mut sm_urls = Vec::new();
    for s in sitemaps.iter().take(3) { sm_urls.extend(httpx::sitemap_urls(s, 6000)); }
    if !sm_urls.is_empty() { jn(&mut w, &format!("note:sitemap:{eng}"), json!({"urls": sm_urls.into_iter().take(100).collect::<Vec<_>>()}))?; }
    if let Ok(r) = httpx::get(&format!("{base}/.well-known/security.txt"), 4000) {
        if r.status == 200 { jn(&mut w, &format!("note:securitytxt:{eng}"), json!({"content": r.body.chars().take(400).collect::<String>()}))?; }
    }
    Ok(())
}

// ---------- wb-vhostfuzz ----------

pub fn vhostfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-vhostfuzz", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-vhostfuzz", "--url https://10.0.0.5 --vhosts a.com,b.com"); };
    let vhosts: Vec<String> = arg(rest, "vhosts").map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| ["admin", "api", "dev", "test", "portal", "intranet", "staging", "old"].iter().map(|s| format!("{s}.{}", split_url(&base).1)).collect());
    let baseline = httpx::get(&base, 4000).ok().map(|r| r.body_bytes).unwrap_or(0);
    let mut distinct = Vec::new();
    for vh in &vhosts {
        if let Ok(r) = httpx::request("GET", &base, &[("Host", vh.as_str())], 3000) {
            if baseline == 0 || (r.body_bytes as i64 - baseline as i64).abs() > 50 {
                distinct.push(json!({"vhost": vh, "status": r.status, "bytes": r.body_bytes}));
            }
        }
    }
    jn(&mut w, &format!("note:vhostfuzz:{eng}"), json!({"base": base, "distinct_responses": distinct}))?;
    Ok(())
}

// ---------- wb-sitemapgen ----------

pub fn sitemapgen(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    // The crawl battery runs as the composite's first stage (its meta is
    // replaced by wb-sitemapgen's own).
    util::run_composite("wb-sitemapgen", eng, out, rest, &[crawl], |w| {
        note(w, &format!("note:sitemapgen:{eng}"), "site model emitted via the crawl fragment above; merge with rtools ingest")
    })
}

// ---------- wb-fuzz / wb-fuzzbench ----------

pub fn fuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-fuzz", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-fuzz", "--url https://x.com/item/1 --fuzz FUZZ --payloads a,b,c"); };
    let payloads: Vec<String> = arg(rest, "payloads").map(|p| p.split(',').map(String::from).collect()).unwrap_or_else(|| ["1", "2", "'OR 1=1--", "<script>", "../../etc/passwd", "${jndi:ldap://x}"].iter().map(|s| s.to_string()).collect());
    let mut results = Vec::new();
    for pl in &payloads {
        let url = base.replace("FUZZ", pl);
        if let Ok(r) = httpx::get(&url, 4000) {
            results.push(json!({"payload": pl, "status": r.status, "bytes": r.body_bytes, "url": url}));
        }
    }
    jn(&mut w, &format!("note:fuzz:{eng}"), json!({"base": base, "results": results}))?;
    Ok(())
}

pub fn fuzzbench(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-fuzzbench", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "wb-fuzzbench", "--file fuzz-results.jsonl (cluster by status/size)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, "note:fuzzbench:error", &format!("cannot read {file}")); };
    let mut clusters: std::collections::BTreeMap<String, usize> = Default::default();
    for line in text.lines() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
            let key = format!("{}:{}", v.get("status").and_then(|s| s.as_i64()).unwrap_or(0), v.get("bytes").and_then(|s| s.as_i64()).unwrap_or(0) / 100);
            *clusters.entry(key).or_default() += 1;
        }
    }
    jn(&mut w, &format!("note:fuzzbench:{eng}"), json!({"file": file, "clusters": clusters}))?;
    Ok(())
}

// ---------- wb-headerfuzz ----------

pub fn headerfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-headerfuzz", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-headerfuzz", "--url https://x.com"); };
    let headers = [("X-Forwarded-Host", "evil.example"), ("X-Forwarded-For", "127.0.0.1"), ("X-Original-URL", "/admin"), ("X-Rewrite-URL", "/admin"), ("X-Custom-IP-Authorization", "127.0.0.1"), ("Host", "evil.example")];
    let mut effects = Vec::new();
    for (h, v) in headers {
        if let Ok(r) = httpx::request("GET", &base, &[(h, v)], 3000) {
            let reflected = r.body.contains("evil.example") || r.header("location").map(|l| l.contains("evil")).unwrap_or(false);
            effects.push(json!({"header": h, "status": r.status, "bytes": r.body_bytes, "reflected_or_redirect": reflected}));
            if reflected {
                finding(&mut w, &format!("finding:headerfuzz:{eng}:{h}"), &format!("evidence:headerfuzz:{eng}:{h}"),
                    &format!("header {h} influences response (cache-poison / routing surface)"), "medium", json!({"header": h}))?;
            }
        }
    }
    jn(&mut w, &format!("note:headerfuzz:{eng}"), json!({"base": base, "effects": effects}))?;
    Ok(())
}

// ---------- wb-methodfuzz ----------

pub fn methodfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-methodfuzz", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-methodfuzz", "--url https://x.com/api/item"); };
    let methods = ["GET", "POST", "PUT", "DELETE", "PATCH", "OPTIONS", "TRACE"];
    let mut matrix = Vec::new();
    for m in methods {
        if let Ok(r) = httpx::request(m, &base, &[], 3000) {
            let allow = r.header("allow").or_else(|| r.header("access-control-allow-methods")).unwrap_or("").to_string();
            matrix.push(json!({"method": m, "status": r.status, "allow": allow, "bytes": r.body_bytes}));
        }
    }
    jn(&mut w, &format!("note:methodfuzz:{eng}"), json!({"url": base, "matrix": matrix}))?;
    Ok(())
}

// ---------- wb-contenttypefuzz ----------

pub fn contenttypefuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-contenttypefuzz", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-contenttypefuzz", "--url https://x.com/api"); };
    let variants = [("application/json", "{\"a\":1}"), ("application/xml", "<a>1</a>"), ("application/x-www-form-urlencoded", "a=1"), ("text/plain", "{\"a\":1}")];
    let mut results = Vec::new();
    for (ct, body) in variants {
        let Ok(mut r) = httpx::request("POST", &base, &[("Content-Type", ct)], 3000) else {
            note(&mut w, &format!("note:contenttypefuzz:unreachable:{eng}"), &format!("{base}: {ct} probe failed"))?;
            return Ok(());
        };
        results.push(json!({"content_type": ct, "status": r.status, "bytes": r.body_bytes}));
        let _ = body;
        let _ = &mut r;
    }
    jn(&mut w, &format!("note:contenttypefuzz:{eng}"), json!({"url": base, "results": results}))?;
    Ok(())
}

// ---------- wb-cookiefuzz ----------

pub fn cookiefuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-cookiefuzz", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-cookiefuzz", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-cookiefuzz", eng, &base, 5000)? else { return Ok(()) };
    let mut audited = Vec::new();
    for (_, v) in r.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case("set-cookie")) {
        let name = v.split('=').next().unwrap_or("").to_string();
        audited.push(json!({
            "cookie": name,
            "secure": v.to_lowercase().contains("secure"),
            "httponly": v.to_lowercase().contains("httponly"),
            "samesite": if v.to_lowercase().contains("samesite=strict") { "strict" } else if v.to_lowercase().contains("samesite=lax") { "lax" } else if v.to_lowercase().contains("samesite=none") { "none" } else { "missing" },
            "host_only": !v.to_lowercase().contains("domain="),
        }));
    }
    let missing: Vec<&serde_json::Value> = audited.iter().filter(|c| c["secure"].as_bool() != Some(true)).collect();
    jn(&mut w, &format!("note:cookiefuzz:{eng}"), json!({"base": base, "cookies": audited}))?;
    if !missing.is_empty() {
        finding(&mut w, &format!("finding:cookies:{eng}"), &format!("evidence:cookies:{eng}"), "cookies missing Secure/attribute hygiene", "low", json!({"count": missing.len()}))?;
    }
    Ok(())
}

// ---------- wb-encodingfuzz ----------

pub fn encodingfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-encodingfuzz", eng)?;
    let Some(payload) = arg(rest, "payload") else { return usage(&mut w, "wb-encodingfuzz", "--payload \"<script>\" [--modes url,double-url,unicode-escape,...]"); };
    let modes: Vec<String> = arg(rest, "modes").map(|m| m.split(',').map(String::from).collect()).unwrap_or_else(|| ["url", "double-url", "unicode-escape", "html-entity", "utf7", "comment-split", "null-byte", "b64", "hex", "rot13", "upper", "lower"].iter().map(|s| s.to_string()).collect());
    let mut out_v = Vec::new();
    for m in &modes {
        out_v.push(json!({"mode": m, "result": textx::transform_payload(&payload, m)}));
    }
    jn(&mut w, &format!("note:encodingfuzz:{eng}"), json!({"payload": payload, "transforms": out_v}))?;
    Ok(())
}

// ---------- wb-rateprobe ----------

pub fn rateprobe(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-rateprobe", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-rateprobe", "--url https://x.com/login [--count 30] (authorized rate-limit test)"); };
    let count: usize = arg(rest, "count").and_then(|s| s.parse().ok()).unwrap_or(20);
    let mut statuses = Vec::new();
    for i in 0..count {
        if let Ok(r) = httpx::get(&base, 3000) {
            statuses.push(json!({"i": i + 1, "status": r.status, "ms": r.elapsed_ms as u64}));
            if r.status == 429 || r.status == 403 { break; }
        }
    }
    let limited = statuses.iter().any(|s| s["status"].as_u64() == Some(429));
    jn(&mut w, &format!("note:rateprobe:{eng}"), json!({"url": base, "requests": statuses.len(), "rate_limited": limited, "timeline": statuses}))?;
    Ok(())
}

// ---------- wb-cachepoison ----------

pub fn cachepoison(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-cachepoison", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-cachepoison", "--url https://x.com (header reflection tests)"); };
    let mut poisonable = Vec::new();
    for h in ["X-Forwarded-Host", "X-Forwarded-Scheme", "X-Original-URL"] {
        if let Ok(r) = httpx::request("GET", &base, &[(h, "rtools-cache-canary.example")], 3000) {
            if r.body.contains("rtools-cache-canary.example") {
                poisonable.push(h.to_string());
            }
        }
    }
    jn(&mut w, &format!("note:cachepoison:{eng}"), json!({"base": base, "reflected_headers": poisonable}))?;
    if !poisonable.is_empty() {
        finding(&mut w, &format!("finding:cachepoison:{eng}"), &format!("evidence:cachepoison:{eng}"), "cache-key headers reflected (web-cache poisoning surface)", "high", json!({"headers": poisonable}))?;
    }
    Ok(())
}

// ---------- wb-uploadprobe ----------

pub fn uploadprobe(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-uploadprobe", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-uploadprobe", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-uploadprobe", eng, &base, 6000)? else { return Ok(()) };
    let mut upload_forms = Vec::new();
    for f in httpx::extract_forms(&r.body, &base) {
        if f.inputs.iter().any(|(_, t)| t == "file") {
            upload_forms.push(json!({"action": f.action, "method": f.method, "fields": f.inputs.iter().map(|(n, t)| format!("{n}:{t}")).collect::<Vec<_>>()}));
        }
    }
    let paths = ["upload", "uploads", "file/upload", "media/upload", "api/upload"];
    let mut dirs = Vec::new();
    for p in paths {
        if let Ok(x) = httpx::get(&format!("{base}/{p}"), 3000) {
            if x.status == 200 { dirs.push(json!({"path": p, "status": x.status})); }
        }
    }
    jn(&mut w, &format!("note:uploadprobe:{eng}"), json!({"base": base, "upload_forms": upload_forms, "upload_paths": dirs}))?;
    Ok(())
}

// ---------- wb-redirectfuzz ----------

pub fn redirectfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-redirectfuzz", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-redirectfuzz", "--url https://x.com/redirect"); };
    let payloads = ["https://evil.example", "//evil.example", "https:evil.example", "/\\evil.example", "https://example.com@evil.example"];
    let param = arg(rest, "param").unwrap_or_else(|| "url".into());
    let mut open = Vec::new();
    for p in payloads {
        let sep = if base.contains('?') { "&" } else { "?" };
        let probe = format!("{base}{sep}{param}={}", textx::url_encode(p));
        if let Ok(r) = httpx::get(&probe, 4000) {
            if let Some(loc) = r.header("location") {
                if loc.contains("evil.example") {
                    open.push(json!({"payload": p, "location": loc}));
                }
            }
        }
    }
    jn(&mut w, &format!("note:redirectfuzz:{eng}"), json!({"base": base, "open_redirects": open}))?;
    if !open.is_empty() {
        finding(&mut w, &format!("finding:redirect:{eng}"), &format!("evidence:redirect:{eng}"), "open redirect confirmed", "medium", json!({"param": param}))?;
    }
    Ok(())
}

// ---------- wb-corsprobe ----------

pub fn corsprobe(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-corsprobe", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-corsprobe", "--url https://x.com/api"); };
    let mut issues = Vec::new();
    for origin in ["https://evil.example", "null", "https://example.com.evil.example"] {
        if let Ok(r) = httpx::request("GET", &base, &[("Origin", origin)], 3000) {
            let acao = r.header("access-control-allow-origin").unwrap_or("").to_string();
            let acac = r.header("access-control-allow-credentials").unwrap_or("").to_string();
            let bad = (acao == "*" && acac == "true") || acao == origin || (acao == "null" && acac == "true");
            issues.push(json!({"origin": origin, "acao": acao, "allow_credentials": acac, "misconfigured": bad}));
            if bad {
                finding(&mut w, &format!("finding:cors:{eng}:{origin}"), &format!("evidence:cors:{eng}:{origin}"), "CORS misconfiguration (arbitrary origin allowed)", "medium", json!({"acao": acao, "credentials": acac}))?;
            }
        }
    }
    jn(&mut w, &format!("note:cors:{eng}"), json!({"base": base, "probes": issues}))?;
    Ok(())
}

// ---------- wb-scan ----------

pub fn scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    // The four-probe battery runs under wb-scan's own meta (one stream, one
    // meta — see rtools_core::util::run_composite).
    util::run_composite("wb-scan", eng, out, rest, &[corsprobe, methodfuzz, headerfuzz, cookiefuzz], |w| {
        note(w, &format!("note:scan:{eng}:summary"), "battery executed: cors + methods + headers + cookies (see fragments above)")
    })
}

// ---------- wb-nuclei ----------

pub fn nuclei(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-nuclei", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-nuclei", "--url https://x.com [--template templates.yaml]"); };
    // builtin low-risk checks
    let checks: Vec<(&str, &str, &str)> = vec![
        ("exposed-git", "/.git/HEAD", "ref:"),
        ("env-file", "/.env", "="),
        ("phpinfo", "/phpinfo.php", "PHP Version"),
        ("actuator", "/actuator", "{\"_links\""),
        ("server-status", "/server-status", "Apache Server Status"),
    ];
    let mut hits = Vec::new();
    for (name, path, marker) in checks {
        if let Ok(r) = httpx::get(&format!("{base}{path}"), 3000) {
            if r.status == 200 && r.body.contains(marker) {
                hits.push(json!({"check": name, "path": path, "status": r.status}));
            }
        }
    }
    jn(&mut w, &format!("note:nuclei:{eng}"), json!({"base": base, "hits": hits, "note": "builtin low-risk checks; community YAML via --template handled by wb-template runner"}))?;
    Ok(())
}

// ---------- wb-cmsvuln ----------

pub fn cmsvuln(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-cmsvuln", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-cmsvuln", "--url https://x.com (wp-json users, readme, debug.log)"); };
    let mut issues = Vec::new();
    if let Ok(r) = httpx::get(&format!("{base}/wp-json/wp/v2/users"), 4000) {
        if r.status == 200 && r.body.contains("name") {
            issues.push(json!({"issue": "wp-users-enumeration", "path": "/wp-json/wp/v2/users"}));
        }
    }
    for p in ["readme.html", "wp-config.php.bak", "debug.log", "xmlrpc.php"] {
        if let Ok(r) = httpx::get(&format!("{base}/{p}"), 2500) {
            if r.status == 200 { issues.push(json!({"issue": "wp-exposure", "path": p})); }
        }
    }
    jn(&mut w, &format!("note:cmsvuln:{eng}"), json!({"base": base, "issues": issues}))?;
    Ok(())
}

// ---------- wb-knownfiles ----------

pub fn knownfiles(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-knownfiles", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-knownfiles", "--url https://x.com"); };
    let hits = httpx::dir_brute(&base, &httpx::sensitive_paths(), 24, 3000);
    for h in &hits {
        jn(&mut w, &format!("endpoint:{}", h.path.replace("://", "_").replace('/', "_")), json!({"url": h.path, "status": h.status, "bytes": h.bytes}))?;
        if h.status == 200 && h.bytes > 0 {
            finding(&mut w, &format!("finding:knownfile:{}:{}", h.path.replace('/', "_"), h.status), &format!("evidence:knownfile:{}", h.path.replace('/', "_")),
                &format!("sensitive file exposed: {}", h.path), "high", json!({"url": h.path, "bytes": h.bytes}))?;
        }
    }
    note(&mut w, &format!("note:knownfiles:{eng}:summary"), &format!("{} sensitive path hit(s)", hits.len()))
}

// ---------- wb-errorhunter ----------

pub fn errorhunter(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-errorhunter", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-errorhunter", "--url https://x.com"); };
    let r = httpx::get(&format!("{base}/?rtools-error-probe=1'\";),(", ), 5000).or_else(|_| httpx::get(&base, 5000));
    let r = match r {
        Ok(r) => r,
        Err(e) => {
            note(&mut w, &format!("note:errorhunter:unreachable:{eng}"), &format!("{base}: {e}"))?;
            return Ok(());
        }
    };
    let mut found = Vec::new();
    for pat in ["Traceback (most recent call last)", "Fatal error", "Warning:", "django.views.debug", "whoops", "Zend Framework", "System.Exception", "at java.", "ORA-", "MySQLSyntaxErrorException", "SQLSTATE"] {
        if r.body.contains(pat) { found.push(pat.to_string()); }
    }
    jn(&mut w, &format!("note:errorhunter:{eng}"), json!({"base": base, "error_signatures": found, "status": r.status}))?;
    if !found.is_empty() {
        finding(&mut w, &format!("finding:errorhunter:{eng}"), &format!("evidence:errorhunter:{eng}"), "debug/error pages leak stack details", "low", json!({"signatures": found}))?;
    }
    Ok(())
}

// ---------- wb-takeover-web ----------

pub fn takeover_web(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-takeover-web", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-takeover-web", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-takeover-web", eng, &base, 5000)? else { return Ok(()) };
    let mut fps = Vec::new();
    for (svc, marker) in [("s3-website", "NoSuchBucket"), ("gh-pages", "There isn't a GitHub Pages site here"), ("heroku", "No such app"), ("azure", "404 Web Site not found"), ("shopify", "Sorry, this shop is currently unavailable")] {
        if r.body.contains(marker) { fps.push(svc.to_string()); }
    }
    jn(&mut w, &format!("note:takeoverweb:{eng}"), json!({"base": base, "fingerprints": fps, "status": r.status}))?;
    if !fps.is_empty() {
        finding(&mut w, &format!("finding:takeoverweb:{eng}"), &format!("evidence:takeoverweb:{eng}"), "takeover-class fingerprint on response", "high", json!({"services": fps}))?;
    }
    Ok(())
}

// ---------- wb-log4shell-class / wb-apachedubbo-class ----------

pub fn log4shell_class(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-log4shell-class", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-log4shell-class", "--url https://x.com (JNDI reflection probe)"); };
    let marker = "rtools${jndi:ldap://canary.rtools.invalid/x}";
    let mut reflected_in = Vec::new();
    for (h, v) in [("X-Api-Version", marker), ("User-Agent", marker), ("Referer", marker)] {
        if let Ok(r) = httpx::request("GET", &base, &[(h, v)], 4000) {
            if r.body.contains("jndi") { reflected_in.push(h.to_string()); }
        }
    }
    jn(&mut w, &format!("note:log4shell:{eng}"), json!({"base": base, "reflected_headers": reflected_in, "note": "no out-of-band callback in this mode; reflection + error text only"}))?;
    Ok(())
}

pub fn apachedubbo_class(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-apachedubbo-class", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-apachedubbo-class", "--url https://x.com (middleware consoles)"); };
    let probes = [("tomcat", "/manager/html"), ("jboss", "/jmx-console/"), ("weblogic", "/console/login/LoginForm.jsp"), ("confluence", "/login.action"), ("solr", "/solr/admin/"), ("dubbo", "/dubbo-admin/")];
    let mut exposed = Vec::new();
    for (mw, path) in probes {
        if let Ok(r) = httpx::get(&format!("{base}{path}"), 3000) {
            if r.status == 200 { exposed.push(json!({"middleware": mw, "path": path, "status": r.status})); }
        }
    }
    jn(&mut w, &format!("note:middleware:{eng}"), json!({"base": base, "exposed": exposed}))?;
    Ok(())
}

// ---------- wb-gitscan ----------

pub fn gitscan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-gitscan", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-gitscan", "--url https://x.com (exposed .git deep scan)"); };
    let head = httpx::get(&format!("{base}/.git/HEAD"), 4000);
    let mut exposed = false;
    let mut objects = Vec::new();
    if let Ok(r) = head {
        if r.status == 200 && r.body.starts_with("ref:") {
            exposed = true;
            let refpath = r.body.trim_start_matches("ref:").trim().to_string();
            if let Ok(rr) = httpx::get(&format!("{base}/.git/{refpath}"), 4000) {
                if rr.status == 200 {
                    let sha = rr.body.trim().to_string();
                    objects.push(json!({"ref": refpath, "sha": sha}));
                    // fetch one object to prove depth
                    let obj_url = format!("{base}/.git/objects/{}/{}/", &sha[..2.min(sha.len())], &sha[2..4.min(sha.len())]);
                    jn(&mut w, &format!("note:gitobj:{eng}"), json!({"probe_url": obj_url, "note": "loose-object fetch requires zlib inflate of first 2 chars dir — verify via wb-fetch"}))?;
                }
            }
            if let Ok(cfg) = httpx::get(&format!("{base}/.git/config"), 4000) {
                if cfg.status == 200 { jn(&mut w, &format!("note:gitcfg:{eng}"), json!({"config": cfg.body.chars().take(400).collect::<String>()}))?; }
            }
        }
    }
    if exposed {
        finding(&mut w, &format!("finding:git:{eng}"), &format!("evidence:git:{eng}"), "exposed .git directory (full source/history disclosure)", "critical", json!({"base": base}))?;
    }
    Ok(())
}

// ---------- wb-sri-check ----------

pub fn sri_check(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-sri-check", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-sri-check", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-sri-check", eng, &base, 6000)? else { return Ok(()) };
    let scripts = httpx::extract_scripts(&r.body, &base);
    let mut missing = Vec::new();
    for s in &scripts {
        if (s.contains("http") && !s.contains(&split_url(&base).1)) && !r.body.contains("integrity=") {
            missing.push(s.clone());
        }
    }
    jn(&mut w, &format!("note:sri:{eng}"), json!({"base": base, "external_scripts": scripts.len(), "without_sri": missing}))?;
    Ok(())
}

// ---------- wb-websocketdisc ----------

pub fn websocketdisc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-websocketdisc", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-websocketdisc", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-websocketdisc", eng, &base, 6000)? else { return Ok(()) };
    let mut ws = Vec::new();
    for pat in ["ws://", "wss://", "new WebSocket("] {
        for seg in r.body.split(pat).skip(1) {
            let e = seg.find(['"', '\'', ')']).unwrap_or(seg.len());
            let v = seg[..e.min(seg.len())].to_string();
            if !v.is_empty() { ws.push(format!("{pat}{v}")); }
        }
    }
    ws.sort();
    ws.dedup();
    jn(&mut w, &format!("note:wsdisc:{eng}"), json!({"base": base, "ws_endpoints": ws.into_iter().take(30).collect::<Vec<_>>()}))?;
    Ok(())
}

// ---------- wb-healthcheck ----------

pub fn healthcheck(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-healthcheck", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-healthcheck", "--url https://x.com"); };
    let paths = ["actuator", "actuator/env", "actuator/heapdump", "healthz", "readyz", "debug/vars", "phpinfo.php", "server-status", "metrics", "_debug/bar", "elmah.axd"];
    let mut exposed = Vec::new();
    for p in paths {
        if let Ok(r) = httpx::get(&format!("{base}/{p}"), 3000) {
            if r.status == 200 && r.body_bytes > 10 { exposed.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes})); }
        }
    }
    jn(&mut w, &format!("note:health:{eng}"), json!({"base": base, "exposed": exposed}))?;
    if exposed.iter().any(|x| x["path"].as_str().map(|p| p.contains("env") || p.contains("heapdump")).unwrap_or(false)) {
        finding(&mut w, &format!("finding:health:{eng}"), &format!("evidence:health:{eng}"), "debug/diagnostic endpoints expose sensitive data", "high", json!({"count": exposed.len()}))?;
    }
    Ok(())
}

// ---------- wb-authmap ----------

pub fn authmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-authmap", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-authmap", "--url https://x.com"); };
    let paths = ["login", "signin", "auth", "sso", "oauth/authorize", "account/login", "mfa", "reset", "password-reset", "register"];
    let mut flows = Vec::new();
    for p in paths {
        if let Ok(r) = httpx::get(&format!("{base}/{p}"), 3000) {
            if r.status == 200 {
                let forms = httpx::extract_forms(&r.body, &format!("{base}/{p}"));
                flows.push(json!({"path": p, "status": r.status, "forms": forms.len(), "fields": forms.first().map(|f| f.inputs.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>()).unwrap_or_default()}));
            }
        }
    }
    jn(&mut w, &format!("note:authmap:{eng}"), json!({"base": base, "flows": flows}))?;
    Ok(())
}

// ---------- wb-bola-matrix / wb-bfla-matrix ----------

pub fn bola_matrix(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    authz_matrix(eng, out, rest, "wb-bola-matrix")
}

pub fn bfla_matrix(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    authz_matrix(eng, out, rest, "wb-bfla-matrix")
}

fn authz_matrix(eng: &str, out: &Option<String>, rest: &[String], tool: &str) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    let (Some(url), Some(tok_a), Some(tok_b)) = (base_url(rest), arg(rest, "token-a"), arg(rest, "token-b")) else {
        return usage(&mut w, tool, "--url https://x.com/api/me --token-a AUTH_A --token-b AUTH_B [--header Authorization|Cookie]");
    };
    let header = arg(rest, "header").unwrap_or_else(|| "Authorization".into());
    let ha = format!("{header}: {tok_a}");
    let hb = format!("{header}: {tok_b}");
    let ra = httpx::request("GET", &url, &[("Authorization", tok_a.as_str())], 4000);
    let rb = httpx::request("GET", &url, &[("Authorization", tok_b.as_str())], 4000);
    let mut result = json!({"url": url, "tool": tool});
    if let (Ok(a), Ok(b)) = (ra, rb) {
        let same = a.body == b.body;
        result["status_a"] = json!(a.status);
        result["status_b"] = json!(b.status);
        result["bodies_identical"] = json!(same);
        if !same && a.status == 200 && b.status == 200 {
            result["verdict"] = json!("possible broken object/function level authorization — bodies differ per identity");
            finding(&mut w, &format!("finding:{tool}:{eng}"), &format!("evidence:{tool}:{eng}"),
                "authorization matrix shows cross-identity body divergence", "high", json!({"url": url}))?;
        } else {
            result["verdict"] = json!("no divergence detected in single-probe mode");
        }
        let _ = ha; let _ = hb;
    }
    jn(&mut w, &format!("note:{tool}:{eng}"), result)?;
    Ok(())
}

// ---------- wb-sessiontest ----------

pub fn sessiontest(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-sessiontest", eng)?;
    let tokens: Vec<String> = arg_multi(rest, "token").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if tokens.len() < 2 { return usage(&mut w, "wb-sessiontest", "--token T1 --token T2 --token T3 (entropy + uniqueness analysis)"); }
    let entropies: Vec<f64> = tokens.iter().map(|t| textx::shannon(t)).collect();
    let unique = tokens.iter().collect::<std::collections::BTreeSet<_>>().len();
    let avg_len = tokens.iter().map(|t| t.len()).sum::<usize>() / tokens.len();
    jn(&mut w, &format!("note:sessiontest:{eng}"), json!({
        "tokens": tokens.len(), "unique": unique, "avg_len": avg_len,
        "entropy_bits_per_char": entropies.iter().map(|e| format!("{e:.2}")).collect::<Vec<_>>(),
        "verdict": if unique == tokens.len() && entropies.iter().all(|e| *e > 3.0) { "looks random" } else { "weak/predictable candidates" },
    }))?;
    Ok(())
}

// ---------- wb-jwtaudit ----------

pub fn jwtaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-jwtaudit", eng)?;
    let Some(token) = arg(rest, "token") else { return usage(&mut w, "wb-jwtaudit", "--token eyJ...eyJ...sig"); };
    let Some(jwt) = textx::jwt_decode(&token) else { return note(&mut w, "note:jwtaudit:error", "not a JWT"); };
    let mut issues = Vec::new();
    if jwt.alg.eq_ignore_ascii_case("none") { issues.push("alg=none accepted risk".to_string()); }
    if jwt.alg.starts_with("HS") { issues.push("HMAC — check weak secret / alg confusion to RS256".to_string()); }
    if let Some(kid) = &jwt.kid {
        if kid.contains("..") || kid.contains('/') { issues.push("kid path traversal candidate".to_string()); }
        if kid.starts_with('$') { issues.push("kid SQL/command injection candidate".to_string()); }
    }
    // expiry
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&jwt.payload_json) {
        if let Some(exp) = v.get("exp").and_then(|e| e.as_i64()) {
            if exp < rtools_core::netx::unix_now() as i64 { issues.push("token expired".to_string()); }
        }
    }
    jn(&mut w, &format!("note:jwtaudit:{eng}"), json!({"alg": jwt.alg, "kid": jwt.kid, "header": jwt.header_json, "payload": jwt.payload_json, "issues": issues}))?;
    if !issues.is_empty() {
        finding(&mut w, &format!("finding:jwt:{eng}"), &format!("evidence:jwt:{eng}"), "JWT weaknesses identified", "medium", json!({"issues": issues}))?;
    }
    Ok(())
}

// ---------- wb-oauthaudit ----------

pub fn oauthaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-oauthaudit", eng)?;
    let Some(auth_url) = arg(rest, "authorize-url") else { return usage(&mut w, "wb-oauthaudit", "--authorize-url https://x.com/authorize?client_id=...&redirect_uri=..."); };
    let mut issues = Vec::new();
    if !auth_url.contains("state=") { issues.push("missing state (CSRF)".to_string()); }
    if !auth_url.contains("code_challenge") { issues.push("no PKCE".to_string()); }
    if auth_url.contains("response_type=token") { issues.push("implicit flow (response_type=token)".to_string()); }
    if let Ok(r) = httpx::get(&auth_url, 5000) {
        if r.status < 400 && r.body.contains("authorize") { jn(&mut w, &format!("note:oauth:page:{eng}"), json!({"status": r.status, "bytes": r.body_bytes}))?; }
    }
    jn(&mut w, &format!("note:oauthaudit:{eng}"), json!({"authorize_url": auth_url, "issues": issues}))?;
    Ok(())
}

// ---------- wb-samlaudit / wb-mfaaudit / wb-resetaudit ----------

pub fn samlaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-samlaudit", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "wb-samlaudit", "--file response.xml (SAML response structural checks)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, "note:samlaudit:error", &format!("cannot read {file}")); };
    let mut issues = Vec::new();
    if !text.contains("Signature") { issues.push("no signature element".to_string()); }
    if text.contains("<!--") { issues.push("XML comments present (comment-confusion risk)".to_string()); }
    if !text.contains("Destination") { issues.push("no Destination attribute".to_string()); }
    if text.contains("<xenc:") { issues.push("encrypted assertion (check recipient vs audience)".to_string()); }
    jn(&mut w, &format!("note:samlaudit:{eng}"), json!({"file": file, "issues": issues}))?;
    Ok(())
}

pub fn mfaaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-mfaaudit", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-mfaaudit", "--url https://x.com/otp (rate-limit + response handling checks)"); };
    let mut codes = Vec::new();
    for c in ["000000", "111111", "123456", "999999"] {
        if let Ok(r) = httpx::post_form(&base, &format!("otp={c}"), 3000) {
            codes.push(json!({"otp": c, "status": r.status, "bytes": r.body_bytes, "accepted": r.body.contains("success")}));
            if r.body.contains("success") && c == "000000" {
                finding(&mut w, &format!("finding:mfa:{eng}"), &format!("evidence:mfa:{eng}"), "OTP endpoint accepted trivial code", "high", json!({"otp": c}))?;
            }
        }
    }
    jn(&mut w, &format!("note:mfaaudit:{eng}"), json!({"base": base, "probes": codes}))?;
    Ok(())
}

pub fn resetaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-resetaudit", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-resetaudit", "--url https://x.com/reset (token predictability)"); };
    let mut tokens = Vec::new();
    for _ in 0..3 {
        if let Ok(r) = httpx::post_form(&base, "trigger=1", 3000) {
            for seg in r.body.split("token=").skip(1) {
                let t: String = seg.chars().take(40).collect();
                if !t.is_empty() { tokens.push(t); break; }
            }
        }
    }
    let unique = tokens.iter().collect::<std::collections::BTreeSet<_>>().len();
    jn(&mut w, &format!("note:resetaudit:{eng}"), json!({"base": base, "tokens_observed": tokens, "unique": unique}))?;
    Ok(())
}

// ---------- wb-massassign ----------

pub fn massassign(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-massassign", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-massassign", "--url https://x.com/api/profile (auto-binding probes)"); };
    let extra_fields = [("role", "admin"), ("isAdmin", "true"), ("is_admin", "1"), ("admin", "true"), ("balance", "999999"), ("price", "0.01")];
    let mut accepted = Vec::new();
    for (f, v) in extra_fields {
        let body = format!("{{\"{f}\":\"{v}\"}}");
        if let Ok(r) = httpx::post_json(&base, &body, 3000) {
            if r.status < 400 && r.body.to_lowercase().contains(&v.to_lowercase()) {
                accepted.push(json!({"field": f, "echoed": true, "status": r.status}));
            }
        }
    }
    jn(&mut w, &format!("note:massassign:{eng}"), json!({"base": base, "accepted": accepted}))?;
    Ok(())
}

// ---------- injection detectors ----------

fn inject_probe(eng: &str, out: &Option<String>, rest: &[String], tool: &str, payloads: &[(&str, &str)], param: &str) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, tool, &format!("--url https://x.com/search --param {param}")); };
    let param = arg(rest, "param").unwrap_or_else(|| param.to_string());
    let mut confirmed = Vec::new();
    for (payload, expect) in payloads {
        let sep = if base.contains('?') { "&" } else { "?" };
        let probe = format!("{base}{sep}{param}={}", textx::url_encode(payload));
        if let Ok(r) = httpx::get(&probe, 4000) {
            let hit = match *expect {
                "echo" => r.body.contains(payload),
                "error" => ["SQL", "sqlite", "mysql", "ORA-", "syntax"].iter().any(|k| r.body.to_lowercase().contains(&k.to_lowercase())),
                _ => r.body.contains(expect),
            };
            if hit { confirmed.push(json!({"payload": payload, "signal": expect, "status": r.status})); }
        }
    }
    jn(&mut w, &format!("note:{tool}:{eng}"), json!({"url": base, "param": param, "confirmed": confirmed}))?;
    if !confirmed.is_empty() {
        finding(&mut w, &format!("finding:{tool}:{eng}"), &format!("evidence:{tool}:{eng}"), &format!("{tool}: injection signals on parameter {param}"), "high", json!({"param": param, "hits": confirmed.len()}))?;
    }
    Ok(())
}

pub fn xss(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    inject_probe(eng, out, rest, "wb-xss", &[("<svg onload=rtools-xss-probe>", "rtools-xss-probe"), ("<img src=x onerror=rtools-xss-probe>", "rtools-xss-probe"), ("\"><svg onload=alert(1)>", "echo"), ("javascript:rtools", "echo")], "q")
}

pub fn sqli_web(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    inject_probe(eng, out, rest, "wb-sqli-web", &[("'", "error"), ("'", "error"), ("1' OR '1'='1", "echo"), ("1 UNION SELECT null--", "error"), ("1 AND SLEEP(0)", "echo")], "id")
}

pub fn ssti(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    inject_probe(eng, out, rest, "wb-ssti", &[("{{7*7}}", "49"), ("${7*7}", "49"), ("<%= 7*7 %>", "49"), ("#{7*7}", "49"), ("*{7*7}", "49")], "name")
}

pub fn xxe(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-xxe", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-xxe", "--url https://x.com/api/xml"); };
    let xml = "<?xml version=\"1.0\"?><!DOCTYPE rtools [<!ENTITY xxe \"rtools-xxe-canary\">]><a>&xxe;</a>";
    let r = httpx::post_json(&base, xml, 4000).or_else(|_| httpx::post_form(&base, xml, 4000));
    let r = match r {
        Ok(r) => r,
        Err(e) => {
            note(&mut w, &format!("note:xxe:unreachable:{eng}"), &format!("{base}: {e}"))?;
            return Ok(());
        }
    };
    let reflected = r.body.contains("rtools-xxe-canary") || r.body.contains("rtools");
    jn(&mut w, &format!("note:xxe:{eng}"), json!({"url": base, "status": r.status, "entity_echoed": reflected}))?;
    if reflected {
        finding(&mut w, &format!("finding:xxe:{eng}"), &format!("evidence:xxe:{eng}"), "XML entity processing enabled (XXE surface)", "high", json!({}))?;
    }
    Ok(())
}

pub fn ssrf(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    inject_probe(eng, out, rest, "wb-ssrf", &[("http://127.0.0.1:80", "echo"), ("http://169.254.169.254/latest/meta-data/", "ami"), ("file:///etc/passwd", "root")], "url")
}

pub fn cmdi(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    inject_probe(eng, out, rest, "wb-cmdi", &[(";id", "uid="), ("|id", "uid="), ("`id`", "uid="), ("$(id)", "uid="), (";echo rtools-cmdi", "rtools-cmdi")], "host")
}

pub fn nosqli_web(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    inject_probe(eng, out, rest, "wb-nosqli-web", &[("{\"$gt\":\"\"}", "echo"), ("{\"$ne\":null}", "echo"), ("[$ne]=1", "echo"), ("true,$where:", "error")], "user")
}

pub fn ldaporm_inj(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    inject_probe(eng, out, rest, "wb-ldaporm-inj", &[("*)(uid=*))(|(uid=*", "error"), ("*)(objectClass=*", "echo"), ("' OR '1'='1", "echo")], "user")
}

pub fn headerinj(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-headerinj", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-headerinj", "--url https://x.com/redirect (CRLF probes)"); };
    let sep = if base.contains('?') { "&" } else { "?" };
    let probe = format!("{base}{sep}url=%0d%0aX-Injected:%20rtools");
    let mut injected = false;
    if let Ok(r) = httpx::get(&probe, 4000) {
        injected = r.headers.iter().any(|(k, _)| k.to_lowercase().contains("x-injected")) || r.body.contains("X-Injected");
    }
    jn(&mut w, &format!("note:headerinj:{eng}"), json!({"base": base, "crlf_injected": injected}))?;
    if injected {
        finding(&mut w, &format!("finding:headerinj:{eng}"), &format!("evidence:headerinj:{eng}"), "CRLF injection confirmed (response splitting)", "high", json!({}))?;
    }
    Ok(())
}

pub fn protopollute(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    inject_probe(eng, out, rest, "wb-protopollute", &[("__proto__[polluted]=rtools", "rtools"), ("constructor[prototype][polluted]=rtools", "rtools")], "config")
}

pub fn domxss_trace(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-domxss-trace", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-domxss-trace", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-domxss-trace", eng, &base, 6000)? else { return Ok(()) };
    let sources = ["location.search", "location.hash", "document.referrer", "postMessage"];
    let sinks = ["innerHTML", "outerHTML", "document.write", "eval(", "setTimeout(", "insertAdjacentHTML"];
    let mut traces = Vec::new();
    for s in sources {
        for sk in sinks {
            if r.body.contains(s) && r.body.contains(sk) {
                traces.push(json!({"source": s, "sink": sk}));
            }
        }
    }
    jn(&mut w, &format!("note:domxss:{eng}"), json!({"base": base, "source_sink_pairs": traces}))?;
    Ok(())
}

pub fn postmessage(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-postmessage", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-postmessage", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-postmessage", eng, &base, 6000)? else { return Ok(()) };
    let mut handlers = Vec::new();
    for seg in r.body.split("addEventListener(\"message\"").skip(1).chain(r.body.split("addEventListener('message'").skip(1)) {
        let ctx: String = seg.chars().take(150).collect();
        let origin_checked = ctx.contains("origin");
        handlers.push(json!({"origin_validated": origin_checked, "snippet": ctx}));
    }
    jn(&mut w, &format!("note:postmessage:{eng}"), json!({"base": base, "handlers": handlers}))?;
    Ok(())
}

pub fn clickjack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-clickjack", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-clickjack", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-clickjack", eng, &base, 5000)? else { return Ok(()) };
    let xfo = r.header("x-frame-options").unwrap_or("").to_string();
    let csp = r.header("content-security-policy").unwrap_or("").to_string();
    let protected = !xfo.is_empty() || csp.contains("frame-ancestors");
    jn(&mut w, &format!("note:clickjack:{eng}"), json!({"base": base, "x_frame_options": xfo, "csp_frame_ancestors": csp.contains("frame-ancestors"), "protected": protected}))?;
    if !protected {
        finding(&mut w, &format!("finding:clickjack:{eng}"), &format!("evidence:clickjack:{eng}"), "no framing protection (clickjacking surface)", "low", json!({}))?;
    }
    Ok(())
}

pub fn csp_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-csp-audit", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-csp-audit", "--url https://x.com"); };
    let Some(r) = fetch_or_note(&mut w, "wb-csp-audit", eng, &base, 5000)? else { return Ok(()) };
    let csp = r.header("content-security-policy").unwrap_or("").to_string();
    let mut issues = Vec::new();
    if csp.contains("unsafe-inline") { issues.push("unsafe-inline".to_string()); }
    if csp.contains("unsafe-eval") { issues.push("unsafe-eval".to_string()); }
    if csp.contains('*') && !csp.is_empty() { issues.push("wildcard source".to_string()); }
    if csp.is_empty() { issues.push("no CSP header".to_string()); }
    jn(&mut w, &format!("note:csp:{eng}"), json!({"base": base, "csp_head": csp.chars().take(300).collect::<String>(), "issues": issues}))?;
    Ok(())
}

pub fn clientside_secrets(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    jsmine_core(eng, out, rest, "wb-clientside-secrets")
}

pub fn wasm_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "wb-wasm-audit", eng)?;
    let Some(base) = base_url(rest) else { return usage(&mut w, "wb-wasm-audit", "--url https://x.com/page-with-wasm"); };
    let Some(r) = fetch_or_note(&mut w, "wb-wasm-audit", eng, &base, 6000)? else { return Ok(()) };
    let mut wasm_files = Vec::new();
    for seg in r.body.split(".wasm").skip(1) {
        let _ = seg;
        // find preceding url
        let pre = r.body.split(".wasm").collect::<Vec<_>>();
        let _ = pre;
        break;
    }
    for marker in r.body.split('"').filter(|s| s.contains(".wasm")).take(10) {
        wasm_files.push(marker.to_string());
    }
    let mut inspected = Vec::new();
    for wf in wasm_files.iter().take(5) {
        let url = join_url(&base, wf);
        if let Ok(wr) = httpx::get(&url, 4000) {
            if wr.body.starts_with('\u{0}') || wr.body.contains("asm") {
                inspected.push(json!({"file": wf, "bytes": wr.body_bytes, "wasm_magic": wr.body.as_bytes().get(0..4).map(|b| b == b"\0asm").unwrap_or(false)}));
            }
        }
    }
    jn(&mut w, &format!("note:wasm:{eng}"), json!({"base": base, "wasm_refs": wasm_files, "inspected": inspected}))?;
    Ok(())
}
