// Ported from `sandbox/client.go` (135 Go LOC).
// Std/external deps: bytes, context, json, fmt, io, http, url, strings
// STATUS: partial implementation - core bodies ported; 5 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::sandbox_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, dockerDo_free};
#[derive(Debug, Clone, Default)]
pub struct Client {
    pub baseURL: String,
    pub token: String,
    pub http: Option<Box<serde_json::Value>>,
}

impl Client {
    pub fn doJSON(_ctx: &crate::Ctx, _method: String, _reqBody: serde_json::Value) -> serde_json::Value {
        // HTTP call to the runner service.
        let _ = _ctx;
        let base = std::env::var("ROMA_RUNNER_URL").unwrap_or_else(|_| "http://127.0.0.1:8099".into());
        let url = format!("{}/exec", base);
        let client = match reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
        {
            Ok(c) => c,
            Err(e) => return err_obj(e),
        };
        let resp = match client.post(url).json(&_reqBody).send() {
            Ok(r) => r,
            Err(e) => return err_obj(format!("runner: {e}")),
        };
        let status = resp.status().as_u16() as i64;
        let body = resp.json::<serde_json::Value>().unwrap_or(serde_json::json!({}));
        serde_json::json!({"status": status, "body": body, "method": _method})
    }
    pub fn Health(_err: serde_json::Value) -> serde_json::Value {
        let base = std::env::var("ROMA_RUNNER_URL").unwrap_or_else(|_| "http://127.0.0.1:8099".into());
        let client = match reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
        {
            Ok(c) => c,
            Err(e) => return err_obj(e),
        };
        match client.get(format!("{base}/healthz")).send() {
            Ok(r) => serde_json::json!({"healthy": r.status().is_success()}),
            Err(e) => err_obj(format!("runner health: {e}")),
        }
    }
    pub fn Exec(_ctx: &crate::Ctx, _taskID: String, _req: serde_json::Value) -> serde_json::Value {
        let mut body = _req;
        body.as_object_mut().map(|o| { o.entry("task_id".to_string()).or_insert(serde_json::json!(_taskID)); });
        Self::doJSON(_ctx, "exec".to_string(), body)
    }
    pub fn Kill(_ctx: &crate::Ctx, _taskID: String) -> serde_json::Value {
        Self::doJSON(_ctx, "kill".to_string(), serde_json::json!({"task_id": _taskID}))
    }
    pub fn Delete(_ctx: &crate::Ctx, _taskID: String) -> serde_json::Value {
        Self::doJSON(_ctx, "delete".to_string(), serde_json::json!({"task_id": _taskID}))
    }
}

    pub fn NewClient(_baseURL: String) -> serde_json::Value {
        serde_json::json!({"base_url": _baseURL})
    }

// var body io.Reader - package-level var, see Go source
// var out HealthResponse - package-level var, see Go source
// var out ExecResponse - package-level var, see Go source
// var out KillResponse - package-level var, see Go source
// var out DeleteResponse - package-level var, see Go source
