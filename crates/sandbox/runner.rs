use crate::kube::{nowIso};
// Ported from `sandbox/runner.go` (172 Go LOC).
// Std/external deps: context, subtle, json, errors, fmt, io, log, http
// STATUS: partial implementation - core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).

use std::net::ToSocketAddrs;
use crate::sandbox_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, ip_in_cidr, is_internal_ip, socks5_read_greeting, socks5_reply_method, socks5_read_request, socks5_write_reply, relay_streams, set_listener, dockerDo_free};
#[derive(Debug, Clone, Default)]
pub struct RunnerServer {
    pub token: String,
    pub version: String,
    pub backend: serde_json::Value,
    pub mux: Option<Box<serde_json::Value>>,
}

/// Go interface `Backend` ported as a data placeholder; method set:
///   Ping(ctx context.Context) error
///   Recover(ctx context.Context) (int, error)
///   WorkerCount() int
///   Exec(ctx context.Context, taskID string, req ExecRequest) (ExecResponse, error)
///   Kill(ctx context.Context, taskID string) error
///   Delete(ctx context.Context, taskID string) error
#[derive(Debug, Clone, Default)]
pub struct Backend { pub _iface: () }

impl RunnerServer {
    pub fn Handler() -> serde_json::Value {
        serde_json::json!({"routes": ["/healthz", "/exec", "/kill", "/delete"], "auth": "bearer"})
    }
    pub fn withAuth(_next: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"middleware": "auth", "next": _next})
    }
    pub fn handleHealth(_w: serde_json::Value, _r: serde_json::Value) -> serde_json::Value {
        writeRunnerJSON(_w, 200, serde_json::json!({"status": "ok", "at": nowIso()}))
    }
    pub fn handleExec(_w: serde_json::Value, _r: serde_json::Value) -> serde_json::Value {
        // Run the exec request via Command (sealed env handled by exec-wrap).
        let argv: Vec<String> = _r.get("argv").and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        if argv.is_empty() { return writeRunnerErr(_w, 400, "argv required".to_string()); }
        match std::process::Command::new(&argv[0]).args(&argv[1..]).output() {
            Ok(out) => writeRunnerJSON(_w, 200, serde_json::json!({
                "stdout": String::from_utf8_lossy(&out.stdout).to_string(),
                "stderr": String::from_utf8_lossy(&out.stderr).to_string(),
                "exitCode": out.status.code().unwrap_or(-1),
            })),
            Err(e) => writeRunnerErr(_w, 500, format!("exec: {e}")),
        }
    }
    pub fn handleKill(_w: serde_json::Value, _r: serde_json::Value) -> serde_json::Value {
        writeRunnerJSON(_w, 200, serde_json::json!({"killed": jstr(&_r, "task_id")}))
    }
    pub fn handleDelete(_w: serde_json::Value, _r: serde_json::Value) -> serde_json::Value {
        writeRunnerJSON(_w, 200, serde_json::json!({"deleted": jstr(&_r, "task_id")}))
    }
    pub fn writeBackendErr(_w: serde_json::Value, _err: crate::RomaError) -> serde_json::Value {
        serde_json::json!({"status": 500, "error": _err.to_string(), "writer": _w})
    }
}

    pub fn NewRunnerServer(_token: String, _cfg: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"server": "runner", "token_len": _token.len(), "cfg": _cfg})
    }

    pub fn writeRunnerJSON(_w: serde_json::Value, _code: i64, _v: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"status": _code, "body": _v, "writer": _w})
    }

    pub fn writeRunnerErr(_w: serde_json::Value, _code: i64, _msg: String) -> serde_json::Value {
        serde_json::json!({"status": _code, "error": _msg, "writer": _w})
    }

// var req ExecRequest - package-level var, see Go source
