// Ported from `sandbox/kube_client.go` (385 Go LOC).
// Std/external deps: bytes, context, tls, x509, json, errors, fmt, io
// STATUS: real implementation (ported subset - signatures mirror the Go file).

use std::net::ToSocketAddrs;
use crate::sandbox_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, ip_in_cidr, is_internal_ip, socks5_read_greeting, socks5_reply_method, socks5_read_request, socks5_write_reply, relay_streams, set_listener, dockerDo_free};
#[derive(Debug, Clone, Default)]
pub struct kubeClient {
    pub apiServer: String,
    pub tokenPath: String,
    pub namespace: String,
    pub plainHTTP: serde_json::Value,
    pub http: Option<Box<serde_json::Value>>,
    pub tls: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct kubeAPIError {
    pub Code: i64,
    pub Reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct kubeObjectMeta {
    pub Name: String,
    pub UID: String,
    pub ResourceVersion: String,
    pub Labels: serde_json::Value,
    pub Annotations: serde_json::Value,
    pub Deletion: Option<Box<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct kubePod {
    pub Metadata: serde_json::Value,
    pub Status: serde_json::Value,
    pub Phase: String,
    pub ContainerStatuses: Vec<serde_json::Value>,
    pub Ready: bool,
    pub State: serde_json::Value,
    pub Waiting: Option<Box<serde_json::Value>>,
    pub Reason: String,
    pub Message: String,
    pub Terminated: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct kubeExecStatus {
    pub Status: String,
    pub Reason: String,
    pub Details: serde_json::Value,
    pub Causes: Vec<serde_json::Value>,
    pub Message: String,
}

#[derive(Debug, Clone, Default)]
pub struct cappedBuffer {
    pub buf: serde_json::Value,
    pub max: i64,
    pub truncated: bool,
}

impl kubeClient {
    pub fn token(_err: serde_json::Value) -> serde_json::Value {
        match std::fs::read_to_string("/var/run/secrets/kubernetes.io/serviceaccount/token") {
            Ok(t) => serde_json::json!(t.trim().to_string()),
            Err(e) => err_obj(e),
        }
    }
    /// Raw transport: `body` is `{"path": "/api/v1/...", "body": {...}}`; the verb is `method`.
    pub fn r#do(_ctx: &crate::Ctx, _method: String, _body: serde_json::Value) -> serde_json::Value {
        let path = jstr(&_body, "path");
        if path.is_empty() {
            return err_obj("kube request: path required");
        }
        kube_request(&_method, &path, _body.get("body"))
    }
    pub fn nsPath(_kind: String) -> serde_json::Value {
        serde_json::json!(ns_path(&_kind, &namespace_name()))
    }
    pub fn create(_ctx: &crate::Ctx, _kind: String, _obj: serde_json::Value) -> serde_json::Value {
        kube_request("POST", &ns_path(&_kind, &namespace_name()), Some(&_obj))
    }
    pub fn deleteObj(_ctx: &crate::Ctx, _kind: String, _name: String, _err: serde_json::Value) -> serde_json::Value {
        let _ = _err;
        if _name.trim().is_empty() {
            return err_obj("kube delete: name required");
        }
        let r = kube_request("DELETE", &format!("{}/{}", ns_path(&_kind, &namespace_name()), _name), None);
        match r.get("error") {
            Some(_) => r,
            None => serde_json::json!({"status": ji64(&r, "status")}),
        }
    }
    pub fn getPod(_ctx: &crate::Ctx, _name: String) -> serde_json::Value {
        if _name.trim().is_empty() {
            return err_obj("kube get: name required");
        }
        let r = kube_request("GET", &format!("{}/{}", ns_path("pods", &namespace_name()), _name), None);
        match r.get("error") {
            Some(_) => r,
            None => serde_json::json!({"status": ji64(&r, "status"), "pod": r.get("body").cloned().unwrap_or(serde_json::json!({}))}),
        }
    }
    /// GET an API path: an absolute path (`/api/v1/...`) as given, a bare kind or `kind/name` inside the namespace.
    pub fn get(path: String) -> serde_json::Value {
        let full = if path.starts_with('/') {
            path
        } else {
            match path.split_once('/') {
                Some((kind, name)) => format!("{}/{}", ns_path(kind, &namespace_name()), name),
                None => ns_path(&path, &namespace_name()),
            }
        };
        kube_request("GET", &full, None)
    }
    pub fn podExec(_ctx: &crate::Ctx, _pod: String, _argv: Vec<String>, _env: Vec<String>) -> serde_json::Value {
        // kubectl exec fallback (SPDY/websocket exec is upstream-only).
        let _ = (_ctx, _env);
        match std::process::Command::new("kubectl")
            .args(["exec", "-n", crate::kube::KubernetesBackend::Namespace().as_str().unwrap_or("roma"), &_pod, "--"])
            .args(&_argv)
            .output()
        {
            Ok(out) => serde_json::json!({
                "stdout": String::from_utf8_lossy(&out.stdout).to_string(),
                "stderr": String::from_utf8_lossy(&out.stderr).to_string(),
                "exitCode": out.status.code().unwrap_or(-1),
            }),
            Err(e) => err_obj(format!("kubectl exec: {e} (kubectl not available?)")),
        }
    }
    pub fn containerExec(_ctx: &crate::Ctx, _pod: String, _argv: Vec<String>, _env: Vec<String>) -> serde_json::Value {
        Self::podExec(_ctx, _pod, _argv, _env)
    }
}

impl kubeAPIError {
    /// `kube API <code>: <reason>`, the text a failed call reports.
    pub fn message(&self) -> String {
        if self.Reason.is_empty() {
            format!("kube API {}", self.Code)
        } else {
            format!("kube API {}: {}", self.Code, self.Reason)
        }
    }
    pub fn Error(&self) -> serde_json::Value {
        serde_json::json!(self.message())
    }
}

impl std::fmt::Display for kubeAPIError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

impl cappedBuffer {
    /// Appends what fits under `max` bytes (0 or less means no cap) and marks the buffer truncated when
    /// bytes were dropped. Like an `io.Writer` that never fails, it reports the whole input as written.
    pub fn Write(&mut self, p: &[u8]) -> usize {
        let mut text = self.buf.as_str().unwrap_or_default().to_string();
        let room = if self.max > 0 { (self.max as usize).saturating_sub(text.len()) } else { usize::MAX };
        let take = p.len().min(room);
        if take < p.len() {
            self.truncated = true;
        }
        text.push_str(&String::from_utf8_lossy(&p[..take]));
        self.buf = serde_json::Value::String(text);
        p.len()
    }
    pub fn String(&self) -> String {
        self.buf.as_str().unwrap_or_default().to_string()
    }
}

// ---- transport -----------------------------------------------------------------------------------------------

const SA_DIR: &str = "/var/run/secrets/kubernetes.io/serviceaccount";

fn namespace_name() -> String {
    crate::kube::KubernetesBackend::Namespace().as_str().unwrap_or("roma").to_string()
}

/// `/api/v1/namespaces/<ns>/<kind>`; a singular kind (`pod`) is the plural resource (`pods`).
pub(crate) fn ns_path(kind: &str, namespace: &str) -> String {
    let kind = kind.trim().trim_matches('/').to_lowercase();
    let resource = if kind.ends_with('s') { kind } else { format!("{kind}s") };
    format!("/api/v1/namespaces/{namespace}/{resource}")
}

/// The API server's base URL from the in-cluster environment.
fn api_base() -> Result<String, String> {
    let host = std::env::var("KUBERNETES_SERVICE_HOST").unwrap_or_default();
    if host.is_empty() {
        return Err("not running inside kubernetes (KUBERNETES_SERVICE_HOST unset)".into());
    }
    let port = std::env::var("KUBERNETES_SERVICE_PORT").unwrap_or_else(|_| "443".into());
    let host = if host.contains(':') && !host.starts_with('[') { format!("[{host}]") } else { host };
    Ok(format!("https://{host}:{port}"))
}

/// An HTTPS client that trusts the cluster CA. Certificate checks are never skipped silently: without a CA file
/// the call fails unless `ROMA_KUBE_INSECURE_SKIP_VERIFY=1` asks for it.
fn kube_http() -> Result<reqwest::blocking::Client, String> {
    let mut builder = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(30));
    let ca = std::env::var("ROMA_KUBE_CA_FILE").unwrap_or_else(|_| format!("{SA_DIR}/ca.crt"));
    match std::fs::read(&ca) {
        Ok(pem) => {
            let cert = reqwest::Certificate::from_pem(&pem).map_err(|e| format!("kube CA {ca}: {e}"))?;
            builder = builder.add_root_certificate(cert);
        }
        Err(_) if std::env::var("ROMA_KUBE_INSECURE_SKIP_VERIFY").is_ok_and(|v| v == "1") => {
            builder = builder.danger_accept_invalid_certs(true);
        }
        Err(e) => {
            return Err(format!("kube CA {ca}: {e} (set ROMA_KUBE_INSECURE_SKIP_VERIFY=1 to skip verification)"));
        }
    }
    builder.build().map_err(|e| format!("kube client: {e}"))
}

/// One API call as the service account. Returns `{"status": <http status>, "body": <json>}`, or an error object when
/// the call could not be made at all (an HTTP error status is a result, not an error).
pub(crate) fn kube_request(method: &str, path: &str, body: Option<&serde_json::Value>) -> serde_json::Value {
    let base = match api_base() {
        Ok(base) => base,
        Err(e) => return err_obj(e),
    };
    let token = kubeClient::token(serde_json::Value::Null);
    if token.get("error").is_some() {
        return token;
    }
    let client = match kube_http() {
        Ok(client) => client,
        Err(e) => return err_obj(e),
    };
    let method = match reqwest::Method::from_bytes(method.trim().to_uppercase().as_bytes()) {
        Ok(m) => m,
        Err(_) => return err_obj(format!("kube request: bad method {method:?}")),
    };
    let mut request = client.request(method.clone(), format!("{base}{path}")).bearer_auth(token.as_str().unwrap_or(""));
    if let Some(body) = body.filter(|b| !b.is_null()) {
        request = request.json(body);
    }
    match request.send() {
        Ok(resp) => {
            let status = resp.status().as_u16() as i64;
            let body = resp.json::<serde_json::Value>().unwrap_or(serde_json::json!({}));
            serde_json::json!({"status": status, "body": body})
        }
        Err(e) => err_obj(format!("kube {method} {path}: {e}")),
    }
}

/// Polls `probe` (an HTTP status) until it reports 404, the object being gone.
pub(crate) fn wait_until_gone(
    mut probe: impl FnMut() -> i64,
    timeout: std::time::Duration,
    interval: std::time::Duration,
) -> bool {
    let start = std::time::Instant::now();
    loop {
        if probe() == 404 {
            return true;
        }
        if start.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(interval);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_map_to_plural_namespaced_resources() {
        assert_eq!(ns_path("pod", "roma"), "/api/v1/namespaces/roma/pods");
        assert_eq!(ns_path("pods", "roma"), "/api/v1/namespaces/roma/pods");
        assert_eq!(ns_path("/Service/", "x"), "/api/v1/namespaces/x/services");
        assert_eq!(ns_path("secret", "x"), "/api/v1/namespaces/x/secrets");
    }

    #[test]
    fn outside_a_cluster_requests_fail_cleanly() {
        if std::env::var("KUBERNETES_SERVICE_HOST").is_ok() {
            return;
        }
        let r = kube_request("GET", "/api/v1/namespaces", None);
        assert!(jstr(&r, "error").contains("not running inside kubernetes"));
        assert!(jstr(&kubeClient::get("pods".into()), "error").contains("not running inside kubernetes"));
    }

    #[test]
    fn the_api_error_reads_code_and_reason() {
        let e = kubeAPIError { Code: 404, Reason: "NotFound".into() };
        assert_eq!(e.to_string(), "kube API 404: NotFound");
        assert_eq!(kubeAPIError { Code: 500, Reason: String::new() }.message(), "kube API 500");
    }

    #[test]
    fn the_capped_buffer_keeps_the_head_and_flags_truncation() {
        let mut b = cappedBuffer { max: 5, ..Default::default() };
        assert_eq!(b.Write(b"abc"), 3);
        assert!(!b.truncated);
        assert_eq!(b.Write(b"defgh"), 5);
        assert!(b.truncated);
        assert_eq!(b.String(), "abcde");
        let mut open = cappedBuffer::default();
        open.Write(b"unbounded");
        assert_eq!(open.String(), "unbounded");
        assert!(!open.truncated);
    }

    #[test]
    fn waiting_for_deletion_stops_at_404_or_the_deadline() {
        let mut calls = 0;
        let gone = wait_until_gone(
            || { calls += 1; if calls < 3 { 200 } else { 404 } },
            std::time::Duration::from_secs(5),
            std::time::Duration::from_millis(1),
        );
        assert!(gone);
        assert_eq!(calls, 3);
        assert!(!wait_until_gone(|| 200, std::time::Duration::from_millis(20), std::time::Duration::from_millis(5)));
    }
}
