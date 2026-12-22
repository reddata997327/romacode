// Ported from `egress/checkpoint.go` (98 Go LOC).
// Std/external deps: bytes, fmt, io, http, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct BotCheckpoint {
    pub Provider: String,
    pub Reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct checkpointBody {
    pub prefix: Option<Box<serde_json::Value>>,
    pub err: String,
}

impl BotCheckpoint {
    pub fn Error() -> serde_json::Value {
        serde_json::json!({"checkpoint": "error"})
    }
}

impl checkpointBody {
    pub fn Read(_r: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"body_head": _r.as_str().unwrap_or("").chars().take(512).collect::<String>()})
    }
}

    pub fn DetectBotCheckpoint(_statusCode: i64, _h: serde_json::Value, _body: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        let status_hit = botCheckpointStatus(_statusCode).as_bool().unwrap_or(false);
        let header_hit = ["cf-mitigated", "x-akamai-transform", "x-perimeterx"].iter()
            .any(|n| !checkpointHeader(_h.clone(), n.to_string()).as_str().unwrap_or("").is_empty());
        let body = _body.as_str().unwrap_or("").to_lowercase();
        const MARKERS: &[&str] = &["checking your browser", "attention required", "just a moment", "access denied", "verify you are human"];
        let body_hit = MARKERS.iter().any(|m| body.contains(m));
        serde_json::json!({"detected": status_hit || header_hit || body_hit, "status": status_hit, "header": header_hit, "body": body_hit})
    }

    pub fn botCheckpointStatus(_code: i64) -> serde_json::Value {
        serde_json::json!(matches!(_code, 403 | 429 | 503))
    }

    pub fn checkpointHeader(_h: serde_json::Value, _name: String) -> serde_json::Value {
        serde_json::json!(_h.get(&_name).and_then(|v| v.as_str()).unwrap_or("").to_string())
    }

    pub fn detectResponseBotCheckpoint(_resp: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        let status = ji64(&_resp, "status");
        let headers = _resp.get("headers").cloned().unwrap_or(serde_json::json!({}));
        let body = jstr(&_resp, "body");
        DetectBotCheckpoint(status, headers, serde_json::json!(body), serde_json::Value::Null)
    }

// const maxCheckpointBodyPrefix = 8 << 10 // non-literal, see Go source

// ---- local helpers (egress/checkpoint) -------------------------------------
pub fn ji64(v: &serde_json::Value, k: &str) -> i64 { v.get(k).and_then(|x| x.as_i64()).unwrap_or(0) }
pub fn jstr(v: &serde_json::Value, k: &str) -> String { v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string() }
