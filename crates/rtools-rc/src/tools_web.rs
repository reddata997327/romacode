//! rc tools — TLS/cert, web fingerprint, and platform-intel half. CAT 01.

use std::io::{self, Write};

use rtools_core::dnsx;
use rtools_core::httpx;
use rtools_core::tlsx;
use rtools_core::util::{arg, arg_multi, start_tool, usage};
use rtools_core::{emit_edge, emit_finding, emit_node, host_id, EdgeKind, NodeKind};
use serde_json::json;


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


fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn jn(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

fn cert_probe(w: &mut Box<dyn Write>, host: &str, port: u16) -> io::Result<Option<tlsx::CertInfo>> {
    match tlsx::probe(host, port, 4000) {
        Ok(p) => {
            if let Some(der) = p.cert_der {
                if let Some(info) = tlsx::parse_cert(&der) {
                    let id = format!("cert:{}:{}:{host}", info.serial_hex.get(..12).unwrap_or("x"), port);
                    emit_node(w, &id, NodeKind::Cert, json!({
                        "host": host, "subject_cn": info.subject_cn, "subject_o": info.subject_o,
                        "issuer_cn": info.issuer_cn, "issuer_o": info.issuer_o,
                        "not_before": info.not_before, "not_after": info.not_after,
                        "sans": info.sans, "key_bits": info.key_bits, "version": tlsx::version_str(p.negotiated_version.unwrap_or(0)),
                    }))?;
                    emit_edge(w, &host_id(host), &id, EdgeKind::Exposes, json!({}))?;
                    return Ok(Some(info));
                }
            }
        }
        Err(e) => { note(w, &format!("note:tls:{host}:error"), &format!("probe failed: {e}"))?; }
    }
    Ok(None)
}

// ---------- rc-ctmine ----------

pub fn ctmine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-ctmine", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-ctmine", "--domain example.com (full CT detail: issuers, dates)");
    };
    let url = format!("https://crt.sh/?q=%25.{domain}&output=json");
    match httpx::get(&url, 10000) {
        Ok(r) if r.status == 200 => {
            let v: serde_json::Value = serde_json::from_str(&r.body).unwrap_or_default();
            let mut issuers = std::collections::BTreeSet::new();
            if let Some(arr) = v.as_array() {
                for row in arr.iter().take(2000) {
                    if let Some(iss) = row.get("issuer_name").and_then(|x| x.as_str()) { issuers.insert(iss.to_string()); }
                }
                jn(&mut w, &format!("cert:ct:{domain}"), json!({
                    "domain": domain, "log_entries": arr.len(), "issuers": issuers.iter().cloned().collect::<Vec<_>>(),
                }))?;
            }
        }
        _ => note(&mut w, &format!("note:ctmine:{domain}:error"), "crt.sh unavailable")?,
    }
    Ok(())
}

// ---------- rc-tlsposture ----------

pub fn tlsposture(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-tlsposture", eng)?;
    let Some(host) = arg(rest, "host") else {
        return usage(&mut w, "rc-tlsposture", "--host example.com [--port 443]");
    };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(443);
    let info = cert_probe(&mut w, &host, port)?;
    // legacy protocol acceptance
    for (v, name) in [(0x0301u16, "TLS1.0"), (0x0302, "TLS1.1")] {
        if let Ok(p) = tlsx::probe_with(&host, port, 3000, v) {
            let accepted = p.negotiated_version.is_some() && p.alert.is_none();
            jn(&mut w, &format!("note:tlslegacy:{host}:{name}"), json!({"host": host, "probe": name, "accepted": accepted, "negotiated": p.negotiated_version.map(|x| tlsx::version_str(x))}))?;
            if accepted {
                emit_finding(&mut w, &format!("finding:tlslegacy:{host}:{name}"), &format!("{name} still accepted on {host}"),
                    Some("medium"), &format!("evidence:tlslegacy:{host}:{name}"), json!({"protocol": name}), json!({"at": rtools_core::netx::iso_now()}))?;
            }
        }
    }
    if let Some(i) = info {
        let days = expiry_days(&i.not_after);
        if let Some(d) = days {
            if d < 14 {
                emit_finding(&mut w, &format!("finding:tlsexpiry:{host}"), &format!("certificate for {host} expires in {d} days"),
                    Some(if d < 3 { "high" } else { "medium" }), &format!("evidence:tlsexpiry:{host}"), json!({"days": d}), json!({"not_after": i.not_after}))?;
            }
        }
    }
    Ok(())
}

fn expiry_days(not_after: &str) -> Option<i64> {
    // UTCTime format YYMMDDHHMMSSZ
    if not_after.len() < 12 { return None; }
    let yy: i64 = not_after.get(0..2)?.parse().ok()?;
    let year = if yy < 50 { 2000 + yy } else { 1900 + yy };
    let mm: i64 = not_after.get(2..4)?.parse().ok()?;
    let dd: i64 = not_after.get(4..6)?.parse().ok()?;
    let now = rtools_core::netx::unix_now() / 86400;
    let days = |y: i64, m: i64, d: i64| -> i64 {
        // rough day-since-epoch
        y * 365 + y / 4 - y / 100 + y / 400 + m * 30 + d
    };
    Some(days(year, mm, dd) - days(2026, 1, 1) - now as i64)
}

// ---------- rc-ja4print ----------

pub fn ja4print(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-ja4print", eng)?;
    let Some(host) = arg(rest, "host") else {
        return usage(&mut w, "rc-ja4print", "--host example.com (server-side TLS fingerprint)");
    };
    if let Ok(p) = tlsx::probe(&host, 443, 4000) {
        let ver = p.negotiated_version.map(|v| tlsx::version_str(v)).unwrap_or("-");
        let cipher = p.cipher.map(|c| format!("0x{c:04x}")).unwrap_or_else(|| "-".into());
        let fp = format!("{ver}/{cipher}");
        jn(&mut w, &format!("note:ja4:{host}"), json!({"host": host, "server_fingerprint": fp, "note": "ServerHello-derived (JA4-style server fingerprint; client JA3 requires capture mode)"}))?;
    } else {
        note(&mut w, &format!("note:ja4:{host}:error"), "no TLS handshake")?;
    }
    Ok(())
}

// ---------- rc-certcluster ----------

pub fn certcluster(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-certcluster", eng)?;
    let hosts: Vec<String> = arg_multi(rest, "host").into_iter()
        .flat_map(|h| h.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if hosts.is_empty() {
        return usage(&mut w, "rc-certcluster", "--host a.com --host b.com (cluster by issuer/SAN overlap)");
    }
    let mut infos: Vec<(String, tlsx::CertInfo)> = Vec::new();
    for h in hosts.iter().take(20) {
        if let Some(info) = cert_probe(&mut w, h, 443)? { infos.push((h.clone(), info)); }
    }
    for i in 0..infos.len() {
        for j in (i + 1)..infos.len() {
            let (a, ca) = &infos[i];
            let (b, cb) = &infos[j];
            let shared: Vec<&String> = ca.sans.iter().filter(|s| cb.sans.contains(s)).collect();
            if ca.issuer_o == cb.issuer_o && !ca.issuer_o.is_empty() {
                jn(&mut w, &format!("note:certcluster:{eng}:{i}:{j}"), json!({
                    "a": a, "b": b, "shared_issuer": ca.issuer_o, "shared_sans": shared,
                    "inference": "possible shared infrastructure",
                }))?;
            }
        }
    }
    Ok(())
}

// ---------- rc-ocspcheck ----------

pub fn ocspcheck(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-ocspcheck", eng)?;
    let Some(host) = arg(rest, "host") else {
        return usage(&mut w, "rc-ocspcheck", "--host example.com (AIA/OCSP + CRL presence from cert)");
    };
    if let Ok(p) = tlsx::probe(&host, 443, 4000) {
        if let Some(der) = p.cert_der {
            // search DER for OCSP AIA OID 1.3.6.1.5.5.7.1.1 => 2b 06 01 05 05 07 01 01 and CRL DP 55 1d 1f
            let has_ocsp = find_der_seq(&der, &[0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x01, 0x01]);
            let has_crl = find_der_seq(&der, &[0x55, 0x1d, 0x1f]);
            jn(&mut w, &format!("note:ocsp:{host}"), json!({
                "host": host, "ocsp_aia_present": has_ocsp, "crl_dp_present": has_crl,
                "stapling": "requires multi-connection sampling — not in single-probe mode",
            }))?;
        }
    }
    Ok(())
}

fn find_der_seq(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

// ---------- rc-tlsleak ----------

pub fn tlsleak(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-tlsleak", eng)?;
    let Some(host) = arg(rest, "host") else {
        return usage(&mut w, "rc-tlsleak", "--host vpn.example.com (internal names in SANs)");
    };
    if let Ok(p) = tlsx::probe(&host, 443, 4000) {
        if let Some(der) = p.cert_der {
            if let Some(info) = tlsx::parse_cert(&der) {
                let internal: Vec<&String> = info.sans.iter()
                    .filter(|s| s.contains("internal") || s.contains(".local") || s.contains("corp") || s.contains("dev") || s.contains("staging") || s.contains(".lan") || s.contains("intra"))
                    .collect();
                jn(&mut w, &format!("note:tlsleak:{host}"), json!({"host": host, "sans": info.sans, "internal_hints": internal}))?;
                if !internal.is_empty() {
                    emit_finding(&mut w, &format!("finding:tlsleak:{host}"), &format!("internal hostnames leaked in certificate of {host}"),
                        Some("low"), &format!("evidence:tlsleak:{host}"), json!({"count": internal.len()}), json!({"sans": internal}))?;
                }
            }
        }
    }
    Ok(())
}

// ---------- rc-hstsaudit ----------

pub fn hstsaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-hstsaudit", eng)?;
    let Some(url) = arg(rest, "url").or_else(|| arg(rest, "host")) else {
        return usage(&mut w, "rc-hstsaudit", "--url https://example.com");
    };
    let url = if url.starts_with("http") { url } else { format!("https://{url}") };
    match httpx::get(&url, 6000) {
        Ok(r) => {
            let hsts = r.header("strict-transport-security").unwrap_or("").to_string();
            let max_age: u64 = hsts.split("max-age=").nth(1)
                .and_then(|s| s.split(';').next()).and_then(|s| s.replace('"', "").parse().ok()).unwrap_or(0);
            let preloaded = hsts.contains("preload");
            jn(&mut w, &format!("note:hsts:{url}"), json!({
                "url": url, "hsts": hsts, "max_age": max_age, "include_subdomains": hsts.contains("includeSubDomains"), "preload": preloaded,
                "grade": if max_age >= 15768000 && preloaded { "A+" } else if max_age >= 15768000 { "A" } else if max_age > 0 { "B" } else { "F" },
            }))?;
            if max_age == 0 {
                emit_finding(&mut w, &format!("finding:hsts:{url}"), "HSTS not deployed",
                    Some("low"), &format!("evidence:hsts:{url}"), json!({}), json!({"url": url}))?;
            }
        }
        Err(e) => note(&mut w, &format!("note:hsts:{url}:error"), &e)?,
    }
    Ok(())
}

// ---------- rc-certwatch ----------

pub fn certwatch(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-certwatch", eng)?;
    let (Some(a), Some(b)) = (arg(rest, "old"), arg(rest, "new")) else {
        return usage(&mut w, "rc-certwatch", "--old ct-snapshot-a.json --new ct-snapshot-b.json (delta alert)");
    };
    let load = |p: &str| -> std::collections::BTreeSet<String> {
        std::fs::read_to_string(p).map(|t| t.lines().map(String::from).collect()).unwrap_or_default()
    };
    let old = load(&a);
    let new = load(&b);
    let added: Vec<String> = new.difference(&old).cloned().collect();
    jn(&mut w, &format!("note:certwatch:{eng}"), json!({"added": added, "removed": old.difference(&new).count()}))?;
    if !added.is_empty() {
        emit_finding(&mut w, &format!("finding:certwatch:{eng}"), "new certificate names appeared in CT logs",
            Some("info"), &format!("evidence:certwatch:{eng}"), json!({"new_names": added.len()}), json!({"added": added}))?;
    }
    Ok(())
}

// ---------- rc-bucketprobe ----------

pub fn bucketprobe(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-bucketprobe", eng)?;
    let Some(base) = arg(rest, "name") else {
        return usage(&mut w, "rc-bucketprobe", "--name acme-assets (public read-only bucket permutation probe)");
    };
    let perms = rtools_core::textx::mutations(&base);
    let mut found = 0usize;
    for p in perms.iter().take(40) {
        let url = format!("https://{p}.s3.amazonaws.com");
        match httpx::get(&url, 4000) {
            Ok(r) if r.status == 200 || r.status == 403 => {
                found += 1;
                let public = r.status == 200;
                jn(&mut w, &format!("endpoint:bucket:{p}"), json!({"bucket": p, "url": url, "status": r.status, "public_list": public}))?;
                if public {
                    emit_finding(&mut w, &format!("finding:bucket:{p}"), &format!("publicly listable S3 bucket: {p}"),
                        Some("medium"), &format!("evidence:bucket:{p}"), json!({"url": url}), json!({"status": r.status}))?;
                }
            }
            _ => {}
        }
    }
    note(&mut w, &format!("note:bucketprobe:{eng}:summary"), &format!("{found} bucket(s) responded (200/403)"))
}

// ---------- rc-jsleak ----------

pub fn jsleak(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-jsleak", eng)?;
    let Some(url) = arg(rest, "url") else {
        return usage(&mut w, "rc-jsleak", "--url https://example.com (page + linked JS mining)");
    };
    let Some(page) = fetch_or_note(&mut w, "rc-jsleak", eng, &url, 8000)? else { return Ok(()) };
    let scripts = httpx::extract_scripts(&page.body, &url);
    let mut secrets = Vec::new();
    let mut endpoints = Vec::new();
    for js in scripts.iter().take(12) {
        if let Ok(r) = httpx::get(js, 8000) {
            for (kind, ctx) in rtools_core::textx::scan_secrets(&r.body) {
                secrets.push(json!({"kind": kind, "file": js, "ctx": ctx}));
            }
            for l in rtools_core::httpx::extract_links(&r.body, js) {
                if l.contains("/api") || l.contains("endpoint") || l.contains(".json") { endpoints.push(l); }
            }
        }
    }
    for (kind, ctx) in rtools_core::textx::scan_secrets(&page.body) {
        secrets.push(json!({"kind": kind, "file": url, "ctx": ctx}));
    }
    jn(&mut w, &format!("note:jsleak:{eng}"), json!({"url": url, "scripts": scripts, "secret_hits": secrets, "api_hints": endpoints.into_iter().take(40).collect::<Vec<_>>()}))?;
    if !secrets.is_empty() {
        emit_finding(&mut w, &format!("finding:jsleak:{eng}"), "secrets embedded in client-side JS",
            Some("high"), &format!("evidence:jsleak:{eng}"), json!({"hits": secrets.len()}), json!({"secrets": secrets}))?;
    }
    Ok(())
}

// ---------- rc-webfp ----------

pub fn webfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-webfp", eng)?;
    let Some(url) = arg(rest, "url").or_else(|| arg(rest, "host")) else {
        return usage(&mut w, "rc-webfp", "--url https://example.com");
    };
    let url = if url.starts_with("http") { url } else { format!("https://{url}") };
    let Some(r) = fetch_or_note(&mut w, "rc-webfp", eng, &url, 8000)? else { return Ok(()) };
    let server = r.header("server").unwrap_or("").to_string();
    let xpb = r.header("x-powered-by").unwrap_or("").to_string();
    let generator = r.body.split("name=\"generator\"").nth(1)
        .and_then(|s| s.split('>').next()).and_then(|s| s.split("content=\"").nth(1)).and_then(|s| s.split('"').next()).unwrap_or("").to_string();
    let cookies: Vec<String> = r.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case("set-cookie")).map(|(_, v)| v.clone()).collect();
    jn(&mut w, &format!("note:webfp:{url}"), json!({
        "url": url, "status": r.status, "server": server, "x_powered_by": xpb, "generator": generator,
        "cookies": cookies, "content_type": r.content_type, "bytes": r.body_bytes,
    }))?;
    Ok(())
}

// ---------- rc-wafdetect ----------

pub fn wafdetect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-wafdetect", eng)?;
    let Some(url) = arg(rest, "url").or_else(|| arg(rest, "host")) else {
        return usage(&mut w, "rc-wafdetect", "--url https://example.com");
    };
    let url = if url.starts_with("http") { url } else { format!("https://{url}") };
    let Some(r) = fetch_or_note(&mut w, "rc-wafdetect", eng, &url, 8000)? else { return Ok(()) };
    let probe_url = format!("{url}/?rtools-probe=<script>alert(1)</script>");
    let p = httpx::get(&probe_url, 6000).ok();
    let mut wafs = Vec::new();
    let (headers, body) = (r.headers.clone(), r.body.clone());
    let hdr_all = headers.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(" | ");
    if hdr_all.to_lowercase().contains("cloudflare") || body.contains("Attention Required! | Cloudflare") || body.contains("cf-ray") { wafs.push("cloudflare"); }
    if hdr_all.to_lowercase().contains("x-sucuri") { wafs.push("sucuri"); }
    if body.contains("Access Denied") && body.contains("Imperva") || hdr_all.to_lowercase().contains("imperva") { wafs.push("imperva/incapsula"); }
    if body.contains("akamai") || hdr_all.to_lowercase().contains("x-akamai") { wafs.push("akamai"); }
    if let Some(p) = p {
        if p.status == 403 || p.status == 406 || p.status == 429 || p.status == 418 {
            wafs.push("challenge/block on suspicious payload");
        }
        let pb = p.body.to_lowercase();
        if pb.contains("captcha") { wafs.push("captcha challenge"); }
    }
    jn(&mut w, &format!("note:waf:{url}"), json!({"url": url, "detected": wafs, "header_probe": !hdr_all.is_empty()}))?;
    Ok(())
}

// ---------- rc-cmsdetect ----------

pub fn cmsdetect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-cmsdetect", eng)?;
    let Some(url) = arg(rest, "url").or_else(|| arg(rest, "host")) else {
        return usage(&mut w, "rc-cmsdetect", "--url https://example.com");
    };
    let url = if url.starts_with("http") { url } else { format!("https://{url}") };
    let Some(r) = fetch_or_note(&mut w, "rc-cmsdetect", eng, &url, 8000)? else { return Ok(()) };
    let mut cms: &str = "";
    if r.body.contains("wp-content") || r.body.contains("wp-json") { cms = "wordpress"; }
    else if r.body.contains("Drupal.settings") || r.body.contains("drupal.js") { cms = "drupal"; }
    else if r.body.contains("Joomla") || r.body.contains("/media/jui/") { cms = "joomla"; }
    else if r.body.contains("typo3") { cms = "typo3"; }
    else if r.body.contains("magento") { cms = "magento"; }
    else if r.body.contains("shopify") { cms = "shopify"; }
    if cms == "wordpress" {
        if let Ok(wpv) = httpx::get(&format!("{url}/wp-json/"), 5000) {
            if wpv.status == 200 {
                jn(&mut w, &format!("note:cms:{url}:wpjson"), json!({"wp_rest_api": "open", "body_head": wpv.body.chars().take(200).collect::<String>()}))?;
            }
        }
    }
    jn(&mut w, &format!("note:cms:{url}"), json!({"url": url, "cms": if cms.is_empty() { "none detected".to_string() } else { cms.to_string() }}))?;
    Ok(())
}

// ---------- rc-framefp ----------

pub fn framefp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-framefp", eng)?;
    let Some(url) = arg(rest, "url").or_else(|| arg(rest, "host")) else {
        return usage(&mut w, "rc-framefp", "--url https://example.com");
    };
    let url = if url.starts_with("http") { url } else { format!("https://{url}") };
    let Some(r) = fetch_or_note(&mut w, "rc-framefp", eng, &url, 8000)? else { return Ok(()) };
    let mut frames = Vec::new();
    if r.body.contains("__NEXT_DATA__") { frames.push("next.js"); }
    if r.body.contains("wp-content") { frames.push("wordpress/php"); }
    if r.header("x-powered-by").map(|h| h.contains("Express")).unwrap_or(false) { frames.push("express"); }
    if r.header("set-cookie").map(|h| h.contains("laravel_session")).unwrap_or(false) { frames.push("laravel"); }
    if r.header("set-cookie").map(|h| h.contains("csrftoken")).unwrap_or(false) { frames.push("django"); }
    if r.body.contains("_nuxt") { frames.push("nuxt"); }
    if r.body.contains("/webpack/") || r.body.contains("chunk-vendors") { frames.push("vue/webpack SPA"); }
    jn(&mut w, &format!("note:framefp:{url}"), json!({"url": url, "frameworks": frames}))?;
    Ok(())
}

// ---------- rc-apifind ----------

pub fn apifind(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-apifind", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else {
        return usage(&mut w, "rc-apifind", "--url https://example.com");
    };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let paths = ["swagger.json", "openapi.json", "api-docs", "v2/api-docs", "api/v1", "api/v2", "graphql", "graphiql", "api/graphql", "swagger/", "swagger-ui.html", "ws", "socket.io"];
    let mut hits = Vec::new();
    for p in paths {
        if let Ok(r) = httpx::get(&format!("{base}/{p}"), 4000) {
            if r.status == 200 && (r.body.contains("swagger") || r.body.contains("openapi") || r.body.contains("graphiql") || p.starts_with("api") || p == "graphql") {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
            }
        }
    }
    jn(&mut w, &format!("note:apifind:{base}"), json!({"base": base, "api_surface": hits}))?;
    Ok(())
}

// ---------- rc-mailfp ----------

pub fn mailfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-mailfp", eng)?;
    let Some(domain) = arg(rest, "domain") else {
        return usage(&mut w, "rc-mailfp", "--domain example.com");
    };
    let mx = dnsx::query_any(&domain, dnsx::MX);
    let mut provider = "unknown".to_string();
    for r in &mx {
        let d = r.data.to_lowercase();
        if d.contains("google") { provider = "google-workspace".into(); }
        if d.contains("outlook") || d.contains("protection.outlook") { provider = "microsoft-365".into(); }
        if d.contains("pphosted") || d.contains("proofpoint") { provider = "proofpoint".into(); }
        if d.contains("mimecast") { provider = "mimecast".into(); }
        if d.contains("iphmx") || d.contains("cisco") { provider = "cisco-esa".into(); }
        if d.contains("yandex") { provider = "yandex".into(); }
    }
    jn(&mut w, &format!("note:mailfp:{domain}"), json!({"domain": domain, "provider": provider, "mx": mx.iter().map(|r| r.data.clone()).collect::<Vec<_>>()}))?;
    Ok(())
}

// ---------- rc-vpnfp ----------

pub fn vpnfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-vpnfp", eng)?;
    let Some(host) = arg(rest, "host") else {
        return usage(&mut w, "rc-vpnfp", "--host vpn.example.com");
    };
    let probes = ["/global-protect", "/remote/login", "/ssl-vpn", "/vpn/index.html", "/+CSCOE+/logon.html", "/dana-na/auth/url_default/welcome.cgi", "/my.policy"];
    let mut hits = Vec::new();
    for p in probes {
        if let Ok(r) = httpx::get(&format!("https://{host}{p}"), 4000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status}));
            }
        }
    }
    let mut vendor = String::from("unknown");
    let hstr = format!("{hits:?}");
    if hstr.contains("global-protect") { vendor = "palo-alto".to_string(); }
    if hstr.contains("remote/login") { vendor = "fortinet".to_string(); }
    if hstr.contains("CSCOE") || hstr.contains("dana-na") { vendor = "cisco".to_string(); }
    if hstr.contains("my.policy") { vendor = "f5-bigip".to_string(); }
    jn(&mut w, &format!("note:vpnfp:{host}"), json!({"host": host, "vendor": vendor, "hits": hits}))?;
    Ok(())
}

// ---------- rc-iotsurface ----------

pub fn iotsurface(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-iotsurface", eng)?;
    let Some(target) = arg(rest, "target") else {
        return usage(&mut w, "rc-iotsurface", "--target 10.0.0.5 (banner-driven IoT fingerprint)");
    };
    let ips = rtools_core::scanx::expand_target(&target, 8);
    let ports = [80, 443, 5555, 8000, 8080, 1883, 5683, 9100, 23];
    let mut found = Vec::new();
    for ip in &ips {
        for p in ports {
            if let Some(banner) = rtools_core::scanx::banner_grab(*ip, p, 800) {
                let b = banner.to_lowercase();
                let mut tag = String::new();
                for (pat, name) in [("mikrotik", "router"), ("busybox", "embedded"), ("boa", "camera/iot-httpd"), ("net surfa", "camera"), ("hikvision", "camera"), ("dahua", "camera"), ("upnp", "iot-upnp"), ("mqtt", "mqtt-broker")] {
                    if b.contains(pat) { tag = name.into(); }
                }
                found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": banner.chars().take(120).collect::<String>(), "tag": tag}));
            }
        }
    }
    jn(&mut w, &format!("note:iotsurface:{eng}"), json!({"target": target, "findings": found}))?;
    Ok(())
}

// ---------- rc-payfp ----------

pub fn payfp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-payfp", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else {
        return usage(&mut w, "rc-payfp", "--url https://casino.example (PSP/RGS/wallet surface)");
    };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let paths = ["/payment", "/payments", "/deposit", "/withdraw", "/api/wallet", "/wallet/balance", "/api/player/balance", "/api/bet", "/api/game/launch", "/psp/callback"];
    let mut hits = Vec::new();
    for p in paths {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 4000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
            }
        }
    }
    let Some(page) = fetch_or_note(&mut w, "rc-payfp", eng, &base, 6000)? else { return Ok(()) };
    let mut psp = Vec::new();
    for (pat, name) in [("stripe", "stripe"), ("paypal", "paypal"), ("adyen", "adyen"), ("trustly", "trustly"), ("skrill", "skrill"), ("neteller", "neteller"), ("astroframe", "paysafe"), ("quickpay", "quickpay")] {
        if page.body.to_lowercase().contains(pat) { psp.push(name); }
    }
    jn(&mut w, &format!("note:payfp:{base}"), json!({"base": base, "money_paths": hits, "psp_hints": psp}))?;
    Ok(())
}

// ---------- rc-screenshot ----------

pub fn screenshot(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "rc-screenshot", eng)?;
    let Some(url) = arg(rest, "url") else {
        return usage(&mut w, "rc-screenshot", "--url https://example.com [--out dir] (HTML snapshot; no browser)");
    };
    let Some(r) = fetch_or_note(&mut w, "rc-screenshot", eng, &url, 8000)? else { return Ok(()) };
    let title = r.body.split("<title>").nth(1).and_then(|s| s.split("</title>").next()).unwrap_or("").to_string();
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{}/snapshot-{}-{}.html", outdir, rtools_core::netx::unix_now(), url.replace("://", "_").replace('/', "_").chars().take(60).collect::<String>());
    let saved = std::fs::write(&fname, &r.body).is_ok();
    jn(&mut w, &format!("endpoint:snapshot:{url}"), json!({
        "url": url, "status": r.status, "title": title, "bytes": r.body_bytes,
        "html_saved_to": if saved { fname } else { "(not saved)".into() },
        "mode": "html-snapshot (headless browser not bundled)",
    }))?;
    Ok(())
}
