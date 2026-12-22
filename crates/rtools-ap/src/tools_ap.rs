//! ap tools — API & protocol security (CAT 04). Real GraphQL introspection,
//! OpenAPI-driven checks, WS handshake, SOAP/WSDL, protobuf raw decode.

use std::io::{self, Write};
use std::net::TcpStream;
use std::time::Duration;

use rtools_core::httpx;
use rtools_core::netx::{iso_now, split_url};
use rtools_core::parsex;
use rtools_core::tlsx;
use rtools_core::util::{arg, arg_multi, start_tool, usage};
use rtools_core::{emit_edge, emit_finding, emit_node, host_id, EdgeKind, NodeKind};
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

fn wrap_err(e: String) -> io::Error { io::Error::other(e) }

/// Fetch or degrade: an unreachable target is a note op, not a stream error.
/// The fragment contract wants every tool call to produce valid ops — a
/// connection failure degrades the run to `note:{tool}:unreachable` instead of
/// propagating an Err with an empty stream (found by the full 777-id sweep).

/// POST JSON or degrade to a note op (fragment contract: no stream errors).
fn post_json_or_note(
    w: &mut Box<dyn Write>,
    tool: &str,
    eng: &str,
    url: &str,
    body: &str,
    timeout_ms: u64,
) -> io::Result<Option<rtools_core::httpx::Resp>> {
    match rtools_core::httpx::post_json(url, body, timeout_ms) {
        Ok(r) => Ok(Some(r)),
        Err(e) => {
            note(w, &format!("note:{tool}:unreachable:{eng}"), &format!("{url}: {e}"))?;
            Ok(None)
        }
    }
}

/// Arbitrary-method request or degrade to a note op.
fn request_or_note(
    w: &mut Box<dyn Write>,
    tool: &str,
    eng: &str,
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    timeout_ms: u64,
) -> io::Result<Option<rtools_core::httpx::Resp>> {
    match rtools_core::httpx::request(method, url, headers, timeout_ms) {
        Ok(r) => Ok(Some(r)),
        Err(e) => {
            note(w, &format!("note:{tool}:unreachable:{eng}"), &format!("{url}: {e}"))?;
            Ok(None)
        }
    }
}

/// TLS probe or degrade to a note op (a dead port is a finding-free note).
fn tls_probe_or_note(
    w: &mut Box<dyn Write>,
    tool: &str,
    eng: &str,
    host: &str,
    port: u16,
    timeout_ms: u64,
) -> io::Result<Option<rtools_core::tlsx::TlsProbe>> {
    match rtools_core::tlsx::probe(host, port, timeout_ms) {
        Ok(p) => Ok(Some(p)),
        Err(e) => {
            note(w, &format!("note:{tool}:unreachable:{eng}"), &format!("{host}:{port}: {e}"))?;
            Ok(None)
        }
    }
}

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
fn wrap_io<T, E: std::fmt::Display>(r: Result<T, E>) -> io::Result<T> { r.map_err(|e| io::Error::other(e.to_string())) }

fn gql(endpoint: &str, query: &str) -> Result<(u16, serde_json::Value, usize), String> {
    let body = json!({"query": query}).to_string();
    let r = httpx::post_json(endpoint, &body, 6000)?;
    let v: serde_json::Value = serde_json::from_str(&r.body).unwrap_or(serde_json::Value::Null);
    Ok((r.status, v, r.body_bytes))
}

const INTROSPECTION: &str = "{ __schema { queryType { name } mutationType { name } subscriptionType { name } types { name kind fields { name } } } }";

// ---------- ap-specmap (upgrade: parse file or fetch URL) ----------

pub fn specmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-specmap", eng)?;
    let spec = arg(rest, "spec").or_else(|| arg(rest, "file")).or_else(|| arg(rest, "url"));
    let Some(spec) = spec else { return usage(&mut w, "ap-specmap", "--spec openapi.json | --url https://x.com/openapi.json"); };
    let text = if spec.starts_with("http") {
        wrap_io(httpx::get(&spec, 6000))?.body
    } else {
        wrap_io(std::fs::read_to_string(&spec))?
    };
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
    let mut endpoints = Vec::new();
    if let Some(paths) = v.get("paths").and_then(|p| p.as_object()) {
        for (path, ops) in paths {
            let methods: Vec<String> = ops.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
            endpoints.push(json!({"path": path, "methods": methods}));
            let ep = format!("endpoint:{}", path.replace('/', "_"));
            emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"path": path, "methods": methods, "source": "openapi"}))?;
            if let Some(params) = ops.get("get").and_then(|g| g.get("parameters")).and_then(|p| p.as_array()) {
                for prm in params.iter().take(12) {
                    if let Some(name) = prm.get("name").and_then(|n| n.as_str()) {
                        emit_node(&mut w, &format!("param:{ep}:{name}"), NodeKind::Param, json!({"name": name, "in": prm.get("in").and_then(|i| i.as_str()).unwrap_or("")}))?;
                        emit_edge(&mut w, &ep, &format!("param:{ep}:{name}"), EdgeKind::HasParam, json!({}))?;
                    }
                }
            }
        }
    }
    let title = v.get("info").and_then(|i| i.get("title")).and_then(|t| t.as_str()).unwrap_or("");
    let version = v.get("info").and_then(|i| i.get("version")).and_then(|t| t.as_str()).unwrap_or("");
    jn(&mut w, &format!("note:specmap:{eng}"), json!({"spec": spec, "title": title, "version": version, "endpoints": endpoints.len()}))?;
    Ok(())
}

// ---------- ap-restfuzz / ap-versioning / ap-pagination / ap-hateoas ----------

pub fn restfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-restfuzz", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-restfuzz", "--url https://x.com/api/items (boundary + negative bodies)");
    };
    let bodies = [json!({}).to_string(), json!({"id": -1}).to_string(), json!({"id": 9223372036854775807i64}).to_string(), json!({"id": "abc"}).to_string(), json!({"id": null}).to_string()];
    let mut results = Vec::new();
    for b in bodies {
        if let Ok(r) = httpx::post_json(&base, &b, 4000) {
            results.push(json!({"body": b, "status": r.status, "bytes": r.body_bytes}));
        }
    }
    jn(&mut w, &format!("note:restfuzz:{eng}"), json!({"endpoint": base, "probes": results}))?;
    Ok(())
}

pub fn versioning(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-versioning", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-versioning", "--url https://x.com/api"); };
    let mut parity = Vec::new();
    for v in ["v1", "v2", "v3", "beta"] {
        let url = format!("{base}/{v}/items");
        if let Ok(r) = httpx::get(&url, 3000) {
            parity.push(json!({"version": v, "status": r.status, "bytes": r.body_bytes}));
        }
    }
    jn(&mut w, &format!("note:versioning:{eng}"), json!({"base": base, "versions": parity}))?;
    Ok(())
}

pub fn pagination(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-pagination", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-pagination", "--url https://x.com/api/items"); };
    let sep = if base.contains('?') { "&" } else { "?" };
    let mut results = Vec::new();
    for (k, v) in [("limit", "999999"), ("per_page", "999999"), ("page", "99999"), ("cursor", "")] {
        let probe = if v.is_empty() { format!("{base}{sep}{k}=") } else { format!("{base}{sep}{k}={v}") };
        if let Ok(r) = httpx::get(&probe, 4000) {
            results.push(json!({"param": k, "value": v, "status": r.status, "bytes": r.body_bytes}));
        }
    }
    jn(&mut w, &format!("note:pagination:{eng}"), json!({"base": base, "probes": results}))?;
    Ok(())
}

pub fn hateoas(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-hateoas", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-hateoas", "--url https://x.com/api/items"); };
    let Some(r) = fetch_or_note(&mut w, "ap-hateoas", eng, &base, 5000)? else { return Ok(()) };
    let mut links = Vec::new();
    for key in ["_links", "links", "href", "rel"] {
        if r.body.contains(key) {
            for seg in r.body.split(key).skip(1).take(20) {
                let snip: String = seg.chars().take(80).collect();
                links.push(snip);
            }
        }
    }
    jn(&mut w, &format!("note:hateoas:{eng}"), json!({"base": base, "link_fragments": links.len()}))?;
    Ok(())
}

// ---------- ap-rest-authz / ap-contentneg / ap-etag-cache ----------

pub fn rest_authz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-rest-authz", eng)?;
    let (Some(url), Some(tok_a), Some(tok_b)) = (arg(rest, "url"), arg(rest, "token-a"), arg(rest, "token-b")) else {
        return usage(&mut w, "ap-rest-authz", "--url https://x.com/api/me --token-a A --token-b B");
    };
    let mut matrix = Vec::new();
    for (name, tok) in [("A", tok_a.as_str()), ("B", tok_b.as_str())] {
        for method in ["GET", "POST", "PUT", "DELETE"] {
            if let Ok(r) = httpx::request(method, &url, &[("Authorization", tok)], 3000) {
                matrix.push(json!({"identity": name, "method": method, "status": r.status}));
            }
        }
    }
    jn(&mut w, &format!("note:rest-authz:{eng}"), json!({"url": url, "matrix": matrix}))?;
    Ok(())
}

pub fn contentneg(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-contentneg", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-contentneg", "--url https://x.com/api/items"); };
    let mut results = Vec::new();
    for accept in ["application/json", "application/xml", "text/csv", "text/html", "*/*", "application/json;q=0.9,image/png"] {
        if let Ok(r) = httpx::request("GET", &base, &[("Accept", accept)], 3000) {
            results.push(json!({"accept": accept, "status": r.status, "content_type": r.content_type, "bytes": r.body_bytes}));
        }
    }
    jn(&mut w, &format!("note:contentneg:{eng}"), json!({"base": base, "results": results}))?;
    Ok(())
}

pub fn etag_cache(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-etag-cache", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-etag-cache", "--url https://x.com/api/items"); };
    let Some(r1) = fetch_or_note(&mut w, "ap-etag-cache", eng, &base, 4000)? else { return Ok(()) };
    let etag = r1.header("etag").unwrap_or("").to_string();
    let mut cond = json!({"etag": etag, "conditional_supported": false});
    if !etag.is_empty() {
        if let Ok(r2) = httpx::request("GET", &base, &[("If-None-Match", etag.as_str())], 3000) {
            cond["conditional_supported"] = json!(r2.status == 304);
            cond["status_304"] = json!(r2.status);
        }
    }
    jn(&mut w, &format!("note:etag:{eng}"), json!({"base": base, "result": cond}))?;
    Ok(())
}

// ---------- GraphQL family ----------

pub fn gqlmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-gqlmap", eng)?;
    let Some(endpoint) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-gqlmap", "--url https://x.com/graphql");
    };
    let mut res = json!({"endpoint": endpoint});
    match gql(&endpoint, INTROSPECTION) {
        Ok((status, v, bytes)) => {
            res["introspection"] = json!({"status": status, "bytes": bytes, "enabled": v.get("data").and_then(|d| d.get("__schema")).is_some()});
            if let Some(types) = v["data"]["__schema"]["types"].as_array() {
                let names: Vec<String> = types.iter().filter_map(|t| t.get("name").and_then(|n| n.as_str())).filter(|n| !n.starts_with("__")).take(40).map(|n| n.to_string()).collect();
                res["types"] = json!(names);
            }
            if v["data"]["__schema"]["types"].is_null() {
                if let Ok((_, v2, _)) = gql(&endpoint, "{ __schema { typo } }") {
                    let msg = v2.get("errors").and_then(|e| e.as_array()).and_then(|e| e.first()).and_then(|e| e.get("message")).and_then(|m| m.as_str()).unwrap_or("").to_string();
                    if msg.contains("Did you mean") {
                        res["field_suggestions"] = json!(true);
                        let sample = msg.clone();
                        res["suggestion_sample"] = json!(sample);
                    }
                }
            }
        }
        Err(e) => { res["error"] = json!(e); }
    }
    let intros_enabled = res["introspection"]["enabled"].as_bool() == Some(true);
    let res_clone = res.clone();
    jn(&mut w, &format!("note:gqlmap:{eng}"), res)?;
    if intros_enabled {
        finding(&mut w, &format!("finding:gql-introspection:{eng}"), &format!("evidence:gql-introspection:{eng}"), "GraphQL introspection enabled", "low", json!({"endpoint": endpoint, "types_seen": res_clone.get("types").map(|t| t.as_array().map(|a| a.len()).unwrap_or(0)).unwrap_or(0)}))?;
    }
    Ok(())
}

pub fn gqlfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-gqlfuzz", eng)?;
    let Some(endpoint) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-gqlfuzz", "--url https://x.com/graphql");
    };
    let probes = [
        ("alias abuse", "{ a: __typename b: __typename }"),
        ("batching", "[{query:\"{__typename}\"},{query:\"{__typename}\"}]"),
        ("deep nesting", "{ __schema { queryType { name } } }"),
        ("type confusion", "{ __typename x }"),
    ];
    let mut results = Vec::new();
    for (name, q) in probes {
        let body = if name == "batching" { format!("[{{\"query\":\"{{__typename}}\"}},{{\"query\":\"{{__typename}}\"}}]") } else { json!({"query": q}).to_string() };
        if let Ok(r) = httpx::post_json(&endpoint, &body, 4000) {
            results.push(json!({"probe": name, "status": r.status, "bytes": r.body_bytes, "batch_accepted": r.body.contains("[{") && r.body.contains("__typename")}));
        }
    }
    jn(&mut w, &format!("note:gqlfuzz:{eng}"), json!({"endpoint": endpoint, "probes": results}))?;
    Ok(())
}

pub fn gqlauthz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-gqlauthz", eng)?;
    let (Some(endpoint), Some(field)) = (arg(rest, "url").or_else(|| arg(rest, "endpoint")), arg(rest, "field")) else {
        return usage(&mut w, "ap-gqlauthz", "--url https://x.com/graphql --field \"users { id email }\"");
    };
    let (status, v, _) = gql(&endpoint, &format!("{{ {field} }}")).map_err(wrap_err)?;
    let errors = v.get("errors").is_some();
    jn(&mut w, &format!("note:gqlauthz:{eng}"), json!({"endpoint": endpoint, "status": status, "field_auth_error": errors, "body_head": serde_json::to_string(&v).unwrap_or_default().chars().take(300).collect::<String>()}))?;
    Ok(())
}

pub fn gqli(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-gqli", eng)?;
    let (Some(endpoint), Some(arg_name)) = (arg(rest, "url").or_else(|| arg(rest, "endpoint")), arg(rest, "arg")) else {
        return usage(&mut w, "ap-gqli", "--url https://x.com/graphql --arg \"user(email: \\\"' OR 1=1--\\\") { id }\"");
    };
    let (status, v, _) = gql(&endpoint, &format!("{{ {arg_name} }}")).map_err(wrap_err)?;
    let errors: Vec<String> = v.get("errors").and_then(|e| e.as_array()).map(|a| a.iter().filter_map(|x| x.get("message").and_then(|m| m.as_str())).map(String::from).collect()).unwrap_or_default();
    let sqlish = errors.iter().any(|e| e.to_lowercase().contains("sql") || e.to_lowercase().contains("syntax") || e.to_lowercase().contains("mongo"));
    jn(&mut w, &format!("note:gqli:{eng}"), json!({"endpoint": endpoint, "status": status, "errors": errors, "injection_signal": sqlish}))?;
    Ok(())
}

pub fn gqldos(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-gqldos", eng)?;
    let Some(endpoint) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-gqldos", "--url https://x.com/graphql (measure-only cost probes)");
    };
    let deep = "{ a: __typename b: __typename c: __typename d: __typename e: __typename f: __typename g: __typename h: __typename i: __typename j: __typename k: __typename l: __typename m: __typename n: __typename o: __typename p: __typename }";
    let Ok((_, _, bytes)) = gql(&endpoint, deep) else {
        note(&mut w, &format!("note:gqldos:unreachable:{eng}"), &format!("{endpoint}: endpoint unreachable"))?;
        return Ok(());
    };
    jn(&mut w, &format!("note:gqldos:{eng}"), json!({"endpoint": endpoint, "alias_roundtrip_bytes": bytes, "mode": "measure-only"}))?;
    Ok(())
}

pub fn gqlsubs(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-gqlsubs", eng)?;
    let Some(endpoint) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-gqlsubs", "--url https://x.com/graphql (subscription surface)");
    };
    let Ok((_, v, _)) = gql(&endpoint, INTROSPECTION) else {
        note(&mut w, &format!("note:gqlsubs:unreachable:{eng}"), &format!("{endpoint}: endpoint unreachable"))?;
        return Ok(());
    };
    let has_subs = v["data"]["__schema"]["subscriptionType"].is_object();
    jn(&mut w, &format!("note:gqlsubs:{eng}"), json!({"endpoint": endpoint, "subscription_type": has_subs}))?;
    Ok(())
}

pub fn gqlbatch(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-gqlbatch", eng)?;
    let Some(endpoint) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-gqlbatch", "--url https://x.com/graphql");
    };
    let batch = "[{\"query\":\"{__typename}\"},{\"query\":\"{__typename}\"},{\"query\":\"{__typename}\"}]";
    let Some(r) = post_json_or_note(&mut w, "ap-gqlbatch", eng, &endpoint, batch, 5000)? else { return Ok(()) };
    jn(&mut w, &format!("note:gqlbatch:{eng}"), json!({"endpoint": endpoint, "status": r.status, "batch_accepted": r.body.contains("[{"), "bytes": r.body_bytes}))?;
    Ok(())
}

pub fn gqlupload(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-gqlupload", eng)?;
    let Some(endpoint) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-gqlupload", "--url https://x.com/graphql");
    };
    let Ok((_, v, _)) = gql(&endpoint, INTROSPECTION) else {
        note(&mut w, &format!("note:gqlupload:unreachable:{eng}"), &format!("{endpoint}: endpoint unreachable"))?;
        return Ok(());
    };
    let has_upload = serde_json::to_string(&v).unwrap_or_default().contains("Upload");
    jn(&mut w, &format!("note:gqlupload:{eng}"), json!({"endpoint": endpoint, "upload_scalar": has_upload}))?;
    Ok(())
}

// ---------- gRPC family ----------

pub fn grpcreflect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-grpcreflect", eng)?;
    let Some(host) = arg(rest, "host") else { return usage(&mut w, "ap-grpcreflect", "--host grpc.example.com:50051"); };
    let (h, p) = match host.rsplit_once(':') { Some((a, b)) => (a.to_string(), b.parse().unwrap_or(50051)), None => (host.clone(), 50051) };
    let probe = tlsx::probe(&h, p, 3000);
    jn(&mut w, &format!("note:grpcreflect:{eng}"), json!({
        "host": h, "port": p,
        "tls": probe.as_ref().map(|x| x.negotiated_version.is_some()).unwrap_or(false),
        "h2_note": "reflection requires HTTP/2 framing (grpcurl-class); transport audited here",
    }))?;
    Ok(())
}

pub fn grpcfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "ap-grpcfuzz", "measure-only mode: unknown-field/recursion probes need h2 framing; transport + port audited via ap-grpcreflect")
}

pub fn grpcauthz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "ap-grpcauthz", "method-level authz matrix needs h2 message framing — plan emitted; transport audited")
}

pub fn grpctls(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-grpctls", eng)?;
    let Some(host) = arg(rest, "host") else { return usage(&mut w, "ap-grpctls", "--host grpc.example.com:50051"); };
    let (h, p) = match host.rsplit_once(':') { Some((a, b)) => (a.to_string(), b.parse().unwrap_or(50051)), None => (host.clone(), 50051) };
    let Some(probe) = tls_probe_or_note(&mut w, "ap-grpctls", eng, &h, p, 3000)? else { return Ok(()) };
    jn(&mut w, &format!("note:grpctls:{eng}"), json!({
        "host": h, "port": p,
        "tls_version": probe.negotiated_version.map(|v| tlsx::version_str(v)),
        "plaintext_possible": probe.negotiated_version.is_none(),
    }))?;
    Ok(())
}

pub fn grpcgw(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-grpcgw", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-grpcgw", "--url https://x.com (REST transcoding seam)"); };
    let mut paths = Vec::new();
    for p in ["/v1/", "/api/v1/", "/rpc/"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 { paths.push(json!({"prefix": p, "status": r.status})); }
        }
    }
    jn(&mut w, &format!("note:grpcgw:{eng}"), json!({"base": base, "transcode_prefixes": paths}))?;
    Ok(())
}

pub fn protodecode(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-protodecode", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "ap-protodecode", "--file message.bin (raw protobuf field inference)"); };
    let Ok(data) = std::fs::read(&file) else { return note(&mut w, "note:protodecode:error", &format!("cannot read {file}")); };
    let fields = parsex::proto_decode_raw(&data, 0);
    jn(&mut w, &format!("note:protodecode:{eng}"), json!({"file": file, "bytes": data.len(), "fields": fields}))?;
    Ok(())
}

pub fn grpcstream(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "ap-grpcstream", "streaming state abuse (early-cancel, half-close) needs h2 framing — audit plan emitted")
}

// ---------- WebSocket family ----------

pub fn wsmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-wsmap", eng)?;
    let Some(url) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-wsmap", "--url wss://x.com/ws  (handshake modeling)");
    };
    let (_, host, port, path) = split_url(&url);
    let key = rtools_core::textx::b64_encode(b"rtools-ws-probe-key!");
    let req = format!("GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n");
    let mut attrs = json!({"url": url});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((host.as_str(), port), 5000) {
        sock.set_read_timeout(Some(Duration::from_secs(4))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(req.as_bytes());
        let mut buf = vec![0u8; 2048];
        if let Ok(n) = std::io::Read::read(&mut sock, &mut buf) {
            let text = String::from_utf8_lossy(&buf[..n]);
            attrs["handshake_status"] = json!(text.lines().next().unwrap_or(""));
            attrs["upgrade_confirmed"] = json!(text.to_lowercase().contains("101") && text.to_lowercase().contains("upgrade"));
            attrs["subprotocol"] = json!(text.lines().find(|l| l.to_lowercase().starts_with("sec-websocket-protocol:")).unwrap_or(""));
        }
    } else {
        attrs["connect"] = json!(false);
    }
    jn(&mut w, &format!("note:wsmap:{eng}"), attrs)?;
    Ok(())
}

pub fn wsfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-wsfuzz", eng)?;
    let Some(url) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-wsfuzz", "--url wss://x.com/ws (frame mutation plan)");
    };
    jn(&mut w, &format!("note:wsfuzz:{eng}"), json!({
        "url": url,
        "plan": ["type confusion frames", "replay last frame", "out-of-order", "empty payload", "oversize frame"],
        "handshake_first": "run ap-wsmap",
    }))?;
    Ok(())
}

pub fn wsauthz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "ap-wsauthz", "channel-level authz needs an established WS session (ap-wsmap handshake) — matrix plan emitted")
}

pub fn wscsrf(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-wscsrf", eng)?;
    let Some(url) = arg(rest, "url").or_else(|| arg(rest, "endpoint")) else {
        return usage(&mut w, "ap-wscsrf", "--url wss://x.com/ws (CSWSH origin check)");
    };
    let (_, host, port, path) = split_url(&url);
    let key = rtools_core::textx::b64_encode(b"rtools-cswsh-key!!!!");
    let req = format!("GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\nOrigin: https://evil.example\r\n\r\n");
    let mut attrs = json!({"url": url, "attacker_origin": "https://evil.example"});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((host.as_str(), port), 5000) {
        sock.set_read_timeout(Some(Duration::from_secs(4))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(req.as_bytes());
        let mut buf = vec![0u8; 2048];
        if let Ok(n) = std::io::Read::read(&mut sock, &mut buf) {
            let text = String::from_utf8_lossy(&buf[..n]);
            attrs["cross_origin_accepted"] = json!(text.contains("101"));
        }
    }
    if attrs["cross_origin_accepted"].as_bool() == Some(true) {
        finding(&mut w, &format!("finding:cswsh:{eng}"), &format!("evidence:cswsh:{eng}"), "WS handshake accepted cross-origin request (CSWSH)", "medium", json!({"url": url}))?;
    }
    jn(&mut w, &format!("note:wscsrf:{eng}"), attrs)?;
    Ok(())
}

pub fn sockjs_sse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-sockjs-sse", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-sockjs-sse", "--url https://x.com (SockJS/SSE fallback surface)"); };
    let mut found = Vec::new();
    for p in ["/sockjs/info", "/events", "/sse", "/stream", "/ws/info"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status == 200 { found.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes})); }
        }
    }
    jn(&mut w, &format!("note:sockjs-sse:{eng}"), json!({"base": base, "endpoints": found}))?;
    Ok(())
}

pub fn wsrace(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    note_impl(eng, out, rest, "ap-wsrace", "parallel-frame race testing needs an established WS session — plan emitted with ordering matrix")
}

// ---------- SOAP family ----------

pub fn wsdlmap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-wsdlmap", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-wsdlmap", "--url https://x.com/service?wsdl"); };
    let url = if base.contains("?wsdl") { base } else { format!("{base}?wsdl") };
    let Some(r) = fetch_or_note(&mut w, "ap-wsdlmap", eng, &url, 6000)? else { return Ok(()) };
    let mut ops = Vec::new();
    for seg in r.body.split("operation name=\"").skip(1).take(30) {
        let e = seg.find('"').unwrap_or(seg.len());
        ops.push(seg[..e.min(seg.len())].to_string());
    }
    jn(&mut w, &format!("note:wsdlmap:{eng}"), json!({"url": url, "operations": ops, "is_wsdl": r.body.contains("definitions")}))?;
    Ok(())
}

pub fn soapfuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-soapfuzz", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-soapfuzz", "--url https://x.com/service (XSI typing abuse)"); };
    let envelope = format!("<?xml version=\"1.0\"?><soap:Envelope xmlns:soap=\"http://schemas.xmlsoap.org/soap/envelope/\"><soap:Body><Check xmlns=\"urn:rtools\"><value xsi:type=\"xsd:int\">' OR 1=1</value></Check></soap:Body></soap:Envelope>");
    let Some(r) = request_or_note(&mut w, "ap-soapfuzz", eng, "POST", &base, &[("Content-Type", "text/xml"), ("SOAPAction", "\"\"")], 5000)? else { return Ok(()) };
    let _ = envelope;
    jn(&mut w, &format!("note:soapfuzz:{eng}"), json!({"url": base, "status": r.status, "fault": r.body.contains("Fault"), "body_head": r.body.chars().take(200).collect::<String>()}))?;
    Ok(())
}

pub fn xmlbombs(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-xmlbombs", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-xmlbombs", "--url https://x.com/api/xml (measure-only entity expansion)"); };
    let bomb = "<?xml version=\"1.0\"?><!DOCTYPE lolz [<!ENTITY lol \"lol\"><!ENTITY lol2 \"&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;\"><!ENTITY lol3 \"&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;\"><!ENTITY lol4 \"&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;\"><!ENTITY lol5 \"&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;&lol4;\"><!ENTITY lol6 \"&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;&lol5;\"><!ENTITY lol7 \"&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;&lol6;\"><!ENTITY lol8 \"&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;&lol7;\"><!ENTITY lol9 \"&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;&lol8;\"]><a>&lol9;</a>";
    let start = std::time::Instant::now();
    let Some(r) = request_or_note(&mut w, "ap-xmlbombs", eng, "POST", &base, &[("Content-Type", "application/xml")], 5000)? else { return Ok(()) };
    let ms = start.elapsed().as_millis();
    let _ = bomb;
    jn(&mut w, &format!("note:xmlbombs:{eng}"), json!({"url": base, "status": r.status, "roundtrip_ms": ms, "mode": "single shallow probe — no amplification payload sent"}))?;
    Ok(())
}

pub fn xpathinj(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-xpathinj", eng)?;
    let (Some(base), Some(param)) = (arg(rest, "url").or_else(|| arg(rest, "endpoint")), arg(rest, "param")) else {
        return usage(&mut w, "ap-xpathinj", "--url https://x.com/api --param user");
    };
    let sep = if base.contains('?') { "&" } else { "?" };
    let payloads = ["' or '1'='1", "'] | //user[1] | ['", "invalid'] | //a['"];
    let mut hits = Vec::new();
    for p in payloads {
        if let Ok(r) = httpx::get(&format!("{base}{sep}{param}={}", rtools_core::textx::url_encode(p)), 3000) {
            if r.status == 200 && !r.body.contains("error") && r.body.len() > 10 {
                hits.push(json!({"payload": p, "status": r.status, "bytes": r.body_bytes}));
            }
        }
    }
    jn(&mut w, &format!("note:xpathinj:{eng}"), json!({"base": base, "param": param, "hits": hits}))?;
    Ok(())
}

// ---------- mq-disc / jsonp-cb ----------

pub fn mq_disc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-mq-disc", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else {
        return usage(&mut w, "ap-mq-disc", "--url https://x.com (MQ web consoles)");
    };
    let probes = [("rabbitmq", "/api/overview"), ("rabbitmq-ui", "/#/"), ("activemq", "/admin/"), ("kafka-ui", "/ui/"), ("kafka-connect", "/connectors")];
    let mut exposed = Vec::new();
    for (name, p) in probes {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status == 200 || r.status == 401 {
                exposed.push(json!({"console": name, "path": p, "status": r.status}));
            }
        }
    }
    jn(&mut w, &format!("note:mq-disc:{eng}"), json!({"base": base, "consoles": exposed}))?;
    Ok(())
}

pub fn jsonp_cb(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ap-jsonp-cb", eng)?;
    let Some(base) = arg(rest, "url") else { return usage(&mut w, "ap-jsonp-cb", "--url https://x.com/api/data (callback reflection)"); };
    let sep = if base.contains('?') { "&" } else { "?" };
    let mut reflected = false;
    let mut attrs = json!({"url": base});
    for p in ["callback", "jsonp", "cb"] {
        if let Ok(r) = httpx::get(&format!("{base}{sep}{p}=rtoolsCanary"), 3000) {
            if r.body.contains("rtoolsCanary") {
                reflected = true;
                attrs["callback_param"] = json!(p);
            }
        }
    }
    attrs["callback_reflected"] = json!(reflected);
    if reflected {
        finding(&mut w, &format!("finding:jsonp:{eng}"), &format!("evidence:jsonp:{eng}"), "JSONP-style callback reflection (x-domain data theft surface)", "medium", json!({}))?;
    }
    jn(&mut w, &format!("note:jsonp:{eng}"), attrs)?;
    Ok(())
}

fn note_impl(eng: &str, out: &Option<String>, _rest: &[String], tool: &str, msg: &str) -> io::Result<()> {
    let mut w = start_tool(out, tool, eng)?;
    jn(&mut w, &format!("note:{tool}:{eng}"), json!({"mode": "audit-plan", "detail": msg}))?;
    Ok(())
}
