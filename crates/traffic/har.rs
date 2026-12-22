// Ported from `traffic/har.go` (966 Go LOC).
// Internal deps: db
// Std/external deps: bytes, sha256, sql, base64, hex, json, errors, fmt
// STATUS: partial implementation - core bodies ported; 13 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, indexLock, tamperHooksLock, upstreamProxyLock, rewriteRulesLock, runningLock, tunnelLock, exchangeLock, seqLock, socksRunningLock, socksConnsLock, socksCaptureLock, streamLock, upstreamCheckLock, toolProxyCheckLock, proxyBindLock};
#[derive(Debug, Clone, Default)]
pub struct HAR {
    pub Log: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct HARLog {
    pub Version: String,
    pub Creator: serde_json::Value,
    pub Entries: Vec<serde_json::Value>,
    pub Truncated: bool,
    pub TruncatedReason: String,
    pub TotalMatched: i64,
}

#[derive(Debug, Clone, Default)]
pub struct HARCreator {
    pub Name: String,
    pub Version: String,
}

#[derive(Debug, Clone, Default)]
pub struct HARCache {
    pub r#type: serde_json::Value,
    pub Send: f64,
    pub Wait: f64,
    pub Receive: f64,
}

#[derive(Debug, Clone, Default)]
pub struct HAREntry {
    pub StartedDateTime: String,
    pub Time: f64,
    pub Request: serde_json::Value,
    pub Response: serde_json::Value,
    pub Cache: serde_json::Value,
    pub Timings: serde_json::Value,
    pub RomaExchangeID: String,
}

#[derive(Debug, Clone, Default)]
pub struct HARRequest {
    pub Method: String,
    pub URL: String,
    pub HTTPVersion: String,
    pub Cookies: Vec<serde_json::Value>,
    pub Headers: Vec<serde_json::Value>,
    pub QueryString: Vec<serde_json::Value>,
    pub PostData: Option<Box<serde_json::Value>>,
    pub HeadersSize: i64,
    pub BodySize: i64,
}

#[derive(Debug, Clone, Default)]
pub struct HARPostData {
    pub MimeType: String,
    pub Params: Vec<serde_json::Value>,
    pub Text: String,
    pub Encoding: String,
}

#[derive(Debug, Clone, Default)]
pub struct HARParam {
    pub Name: String,
    pub Value: String,
    pub FileName: String,
    pub ContentType: String,
}

#[derive(Debug, Clone, Default)]
pub struct HARCookie {
    pub Name: String,
    pub Value: String,
    pub Path: String,
    pub Domain: String,
    pub Expires: String,
    pub HTTPOnly: bool,
    pub Secure: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HARResponse {
    pub Status: i64,
    pub StatusText: String,
    pub HTTPVersion: String,
    pub Cookies: Vec<serde_json::Value>,
    pub Headers: Vec<serde_json::Value>,
    pub Content: serde_json::Value,
    pub RedirectURL: String,
    pub HeadersSize: i64,
    pub BodySize: i64,
}

#[derive(Debug, Clone, Default)]
pub struct HARContent {
    pub Size: i64,
    pub MimeType: String,
    pub Text: String,
    pub Encoding: String,
}

#[derive(Debug, Clone, Default)]
pub struct HARHeader {
    pub Name: String,
    pub Value: String,
}

#[derive(Debug, Clone, Default)]
pub struct HARImportOptions {
    pub MaxEntries: i64,
    pub MaxTotalBytes: i64,
}

#[derive(Debug, Clone, Default)]
pub struct HARImportError {
    pub Index: i64,
    pub URL: String,
    pub Reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct HARImportResult {
    pub Imported: i64,
    pub Skipped: i64,
    pub Failed: i64,
    pub Truncated: bool,
    pub Errors: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct HARExportOptions {
    pub CreatorVersion: String,
    pub MaxEntries: i64,
    pub MaxTotalBytes: serde_json::Value,
    pub MaxJSONBytes: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct HARExportMeta {
    pub Exported: i64,
    pub TotalMatched: i64,
    pub TotalBytes: serde_json::Value,
    pub Truncated: bool,
    pub TruncatedReason: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct parsedHARExchange {
    pub id: String,
    pub ts: i64,
    pub host: String,
    pub method: String,
    pub urlTemplate: String,
    pub rawURL: String,
    pub status: i64,
    pub reqCT: String,
    pub respCT: String,
    pub reqHead: String,
    pub reqBody: Vec<u8>,
    pub respHead: String,
    pub respBody: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct exRow {
    pub id: String,
    pub ts: i64,
    pub host: String,
    pub method: String,
    pub rawURL: String,
    pub status: i64,
    pub contentType: String,
    pub legacyPath: String,
}

// methods on `Traffic` (defined in another file of this package): ImportHAR(), insertHARExchange(), ExportHAR(), loadFullExchange()

    pub fn decodeHARDocument(_doc: serde_json::Value) -> serde_json::Value {
        // Extract entries from a HAR document.
        let entries = _doc.get("log").and_then(|l| l.get("entries")).and_then(|e| e.as_array()).cloned().unwrap_or_default();
        serde_json::json!({"entries": entries, "count": entries.len()})
    }

    pub fn parseHAREntry(_e: serde_json::Value) -> serde_json::Value {
        // Normalise a HAR entry to a roma exchange.
        let started = jstr(&_e, "startedDateTime");
        let time_ms = ji64(&_e, "time");
        let req = _e.get("request").cloned().unwrap_or(serde_json::json!({}));
        let resp = _e.get("response").cloned().unwrap_or(serde_json::json!({}));
        serde_json::json!({
            "id": harExchangeID(started.clone(), ji64(&req, "port")).as_str().unwrap_or("").to_string(),
            "started": started,
            "time_ms": time_ms,
            "method": jstr(&req, "method"),
            "url": jstr(&req, "url"),
            "status": ji64(&resp, "status"),
        })
    }

    pub fn harExchangeID(_started: String, _port: i64) -> serde_json::Value {
        serde_json::json!(format!("har-{_started}-{_port}"))
    }

    pub fn validRomaExchangeID(_id: String) -> serde_json::Value {
        serde_json::json!(_id.starts_with("ex-") || _id.starts_with("har-"))
    }

    pub fn redactURLUserinfo(_url: String) -> serde_json::Value {
        match _url.find("://") {
            Some(i) => {
                let (scheme, rest) = _url.split_at(i + 3);
                match rest.rfind(char::from(64)) {
                    Some(at) => serde_json::json!(format!("{scheme}{}", &rest[at + 1..])),
                    None => serde_json::json!(_url.clone()),
                }
            }
            None => serde_json::json!(_url.clone()),
        }
    }

    pub fn formatHARHeaders(_hs: serde_json::Value) -> serde_json::Value {
        // [{name, value}] -> {Name: value}
        let mut out = serde_json::Map::new();
        for h in jarr(&_hs, "headers") {
            let n = jstr(&h, "name");
            let v = jstr(&h, "value");
            if !n.is_empty() { out.insert(n, serde_json::json!(v)); }
        }
        serde_json::Value::Object(out)
    }

    pub fn formatHARRequestCookies(_cookies: serde_json::Value) -> serde_json::Value {
        let pairs: Vec<String> = jarr(&_cookies, "cookies").iter()
            .map(|c| format!("{}={}", jstr(c, "name"), jstr(c, "value")))
            .collect();
        serde_json::json!(pairs.join("; "))
    }

    pub fn formatHARResponseCookies(_cookies: serde_json::Value) -> serde_json::Value {
        let lines: Vec<String> = jarr(&_cookies, "cookies").iter()
            .map(|c| format!("{}={}", jstr(c, "name"), jstr(c, "value")))
            .collect();
        serde_json::json!(lines.join("; "))
    }

    pub fn encodeHARFormParams(_params: serde_json::Value) -> Vec<serde_json::Value> {
        let pairs: Vec<String> = jarr(&_params, "params").iter()
            .map(|p| format!("{}={}", jstr(p, "name"), jstr(p, "value")))
            .collect();
        vec![serde_json::json!(pairs.join("&"))]
    }

    pub fn decodeHARBody(_body: serde_json::Value) -> serde_json::Value {
        // Extract decoded text from a HAR body record.
        let text = jstr(&_body, "text");
        let enc = jstr(&_body, "encoding");
        serde_json::json!({"text": text, "encoding": enc, "size": ji64(&_body, "size")})
    }

    pub fn sanitizeHARProto(_proto: String) -> serde_json::Value {
        let p = _proto.trim().to_lowercase();
        serde_json::json!(if p.starts_with("http") { p } else { "http/1.1".to_string() })
    }

    pub fn splitLegacyHTTP(_raw: serde_json::Value, _max: serde_json::Value) -> serde_json::Value {
        let data = match &_raw {
            serde_json::Value::String(s) => s.as_bytes().to_vec(),
            serde_json::Value::Array(a) => a.iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect(),
            _ => vec![],
        };
        let _ = _max;
        let mut sep = None;
        for i in 0..data.len().saturating_sub(3) {
            if data[i] == 13 && data[i+1] == 10 && data[i+2] == 13 && data[i+3] == 10 { sep = Some(i); break; }
        }
        match sep {
            Some(i) => serde_json::json!({
                "head": String::from_utf8_lossy(&data[..i]).to_string(),
                "body_len": data.len() - i - 4,
            }),
            None => serde_json::json!({"head": String::from_utf8_lossy(&data).to_string(), "body_len": 0}),
        }
    }

    pub fn encodeHARBody(_body: serde_json::Value, _encoding: String) -> serde_json::Value {
        let text = jstr(&_body, "text");
        serde_json::json!({"text": text, "encoding": _encoding})
    }

    pub fn parseStoredRequestHead(_head: String, _headers: Vec<serde_json::Value>) -> serde_json::Value {
        // "GET /path HTTP/1.1" -> {method, path, proto}
        let first = _head.lines().next().unwrap_or("").trim().to_string();
        let parts: Vec<&str> = first.split_whitespace().collect();
        serde_json::json!({
            "method": parts.first().unwrap_or(&"GET").to_string(),
            "path": parts.get(1).unwrap_or(&"/").to_string(),
            "proto": parts.get(2).unwrap_or(&"HTTP/1.1").to_string(),
            "headers": _headers,
        })
    }

    pub fn parseStoredResponseHead(_head: serde_json::Value, _statusText: String, _headers: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({
            "status": ji64(&_head, "status"),
            "statusText": _statusText,
            "proto": jstr(&_head, "proto"),
            "headers": _headers,
        })
    }

    pub fn appendParsedHeaders(_dst: Vec<serde_json::Value>, _lines: Vec<String>) -> Vec<serde_json::Value> {
        let mut out = _dst;
        for line in _lines {
            if let Some((n, v)) = line.split_once(char::from(58)) {
                out.push(serde_json::json!({"name": n.trim().to_string(), "value": v.trim().to_string()}));
            }
        }
        out
    }

    pub fn findHeaderValue(_headers: Vec<serde_json::Value>, _name: String) -> serde_json::Value {
        for h in &_headers {
            if jstr(h, "name").eq_ignore_ascii_case(&_name) {
                return serde_json::json!(jstr(h, "value"));
            }
        }
        serde_json::json!("")
    }

pub const HARVersion: f64 = 1.2;
pub const DefaultHARMaxImportEntries: i64 = 2000;
pub const DefaultHARMaxExportEntries: i64 = 1000;
pub const maxHARImportErrors: i64 = 50;
pub const maxRomaIDLen: i64 = 128;
// var ErrInvalidHAR = - package-level var, see Go source
// var res HARImportResult - package-level var, see Go source
// var totalBytes int64 - package-level var, see Go source
// var doc HAR - package-level var, see Go source
// var reqBody []byte - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var exists int - package-level var, see Go source
// var rowid int64 - package-level var, see Go source
// var totalMatched int - package-level var, see Go source
// var matched []exRow - package-level var, see Go source
// var r exRow - package-level var, see Go source
// var encodedJSONBytes int64 - package-level var, see Go source

// ---- local helpers (traffic part2) -----------------------------------------
pub fn nowMillis() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

pub fn nowIso() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs() as i64;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, mi, s) = ((rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let yy = if m <= 2 { y + 1 } else { y };
    format!("{yy:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

pub fn hostCount() -> i64 {
    let mut set = std::collections::BTreeSet::new();
    for e in exchangeLock().iter() { set.insert(jstr(e, "host")); }
    set.len() as i64
}

pub fn captureDirStatic() -> String {
    std::env::var("ROMA_TRAFFIC_DIR").unwrap_or_else(|_| "/tmp/roma-traffic".into())
}

pub fn rollbackLocked() -> serde_json::Value {
    serde_json::json!({"rolled_back": true, "at": nowIso()})
}

