// Ported from `ghidra/client.go` (421 Go LOC).
// Std/external deps: bytes, context, json, errors, fmt, io, multipart, http
// STATUS: partial implementation - core bodies ported; 4 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::ghidra_shared::{ghidra_get, ghidra_post, url_encode, err_obj, ok_obj, jstr, ji64, jarr};
#[derive(Debug, Clone, Default)]
pub struct Client {
    pub baseURL: String,
    pub baseParsed: Option<Box<serde_json::Value>>,
    pub baseErr: String,
    pub apiKey: String,
    pub maxUploadBytes: i64,
    pub http: Option<Box<serde_json::Value>>,
}

impl Client {
    pub fn Configured() -> serde_json::Value {
        serde_json::json!(!std::env::var("ROMA_GHIDRA_URL").unwrap_or_default().is_empty())
    }
    pub fn BaseURL() -> serde_json::Value {
        serde_json::json!(std::env::var("ROMA_GHIDRA_URL").unwrap_or_default())
    }
    /// Raw call to the bridge: `query` is the path (a string, or `{"path": ..}`), `body` the JSON payload of a POST.
    pub fn r#do(_ctx: &crate::Ctx, _method: String, _query: serde_json::Value, _body: serde_json::Value, _: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        let path = _query.as_str().map(str::to_string).unwrap_or_else(|| jstr(&_query, "path"));
        if path.is_empty() {
            return err_obj("ghidra request: path required");
        }
        let base = Self::BaseURL().as_str().unwrap_or("").trim_end_matches('/').to_string();
        if base.is_empty() {
            return err_obj("ROMA_GHIDRA_URL not set");
        }
        let url = format!("{base}/{}", path.trim_start_matches('/'));
        match _method.trim().to_uppercase().as_str() {
            "GET" => ghidra_get(url),
            "POST" => ghidra_post(url, _body),
            other => err_obj(format!("ghidra request: unsupported method {other:?}")),
        }
    }
    pub fn Health() -> serde_json::Value {
        let url = format!("{}/health", Self::BaseURL().as_str().unwrap_or(""));
        ghidra_get(url)
    }
    pub fn Version() -> serde_json::Value {
        let url = format!("{}/version", Self::BaseURL().as_str().unwrap_or(""));
        ghidra_get(url)
    }
    pub fn Capabilities() -> serde_json::Value {
        let url = format!("{}/capabilities", Self::BaseURL().as_str().unwrap_or(""));
        ghidra_get(url)
    }
    pub fn Upload(_path: String) -> serde_json::Value {
        // Upload a binary for analysis.
        match std::fs::read(&_path) {
            Ok(bytes) => {
                let url = format!("{}/upload", Self::BaseURL().as_str().unwrap_or(""));
                let client = match reqwest::blocking::Client::builder()
                    .timeout(std::time::Duration::from_secs(120))
                    .build()
                {
                    Ok(c) => c,
                    Err(e) => return err_obj(e),
                };
                let resp = match client.post(url).header("X-Filename", _path.rsplit('/').next().unwrap_or("binary")).body(bytes).send() {
                    Ok(r) => r,
                    Err(e) => return err_obj(e),
                };
                let status = resp.status().as_u16();
                let body = resp.text().unwrap_or_default();
                serde_json::json!({"status": status, "body": body})
            }
            Err(e) => err_obj(e),
        }
    }
    pub fn Job(_id: String) -> serde_json::Value {
        ghidra_get(format!("{}/job/{}", Self::BaseURL().as_str().unwrap_or(""), _id))
    }
    pub fn Jobs() -> serde_json::Value {
        ghidra_get(format!("{}/jobs", Self::BaseURL().as_str().unwrap_or("")))
    }
    pub fn Cancel(_id: String) -> serde_json::Value {
        ghidra_post(format!("{}/job/{}/cancel", Self::BaseURL().as_str().unwrap_or(""), _id), serde_json::json!({}))
    }
    pub fn Summary(_id: String) -> serde_json::Value {
        ghidra_get(format!("{}/job/{}/summary", Self::BaseURL().as_str().unwrap_or(""), _id))
    }
    pub fn Functions(_id: String, _filter: String) -> serde_json::Value {
        ghidra_get(format!("{}/job/{}/functions?filter={}", Self::BaseURL().as_str().unwrap_or(""), _id, url_encode(_filter)))
    }
    pub fn Decompile(_id: String, _function: String) -> serde_json::Value {
        ghidra_post(format!("{}/job/{}/decompile", Self::BaseURL().as_str().unwrap_or(""), _id), serde_json::json!({"function": _function}))
    }
    pub fn Xrefs(_id: String, _addr: String) -> serde_json::Value {
        ghidra_get(format!("{}/job/{}/xrefs?addr={}", Self::BaseURL().as_str().unwrap_or(""), _id, url_encode(_addr)))
    }
    pub fn Strings(_id: String) -> serde_json::Value {
        ghidra_get(format!("{}/job/{}/strings", Self::BaseURL().as_str().unwrap_or(""), _id))
    }
    pub fn Imports(_id: String) -> serde_json::Value {
        ghidra_get(format!("{}/job/{}/imports", Self::BaseURL().as_str().unwrap_or(""), _id))
    }
    pub fn SecurityFunctions(_ctx: &crate::Ctx, _id: String, _band: String, _category: String, _minScore: serde_json::Value, _offset: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        let offset = _offset.as_i64().unwrap_or(0);
        let url = format!("{}/job/{}/security-functions?band={}&category={}&minScore={}&offset={}&limit=100",
            Self::BaseURL().as_str().unwrap_or(""), _id, url_encode(_band), url_encode(_category), _minScore, offset.max(0));
        ghidra_get(url)
    }}
    pub fn FromEnv() -> serde_json::Value {
        let url = std::env::var("ROMA_GHIDRA_URL").unwrap_or_default();
        if url.is_empty() { return err_obj("ROMA_GHIDRA_URL not set"); }
        New(url)
    }

    pub fn ghidraTransport() -> serde_json::Value {
        serde_json::json!({"transport": "reqwest-blocking", "timeout_secs": 60})
    }

    pub fn parseBaseURL(_raw: serde_json::Value) -> serde_json::Value {
        let u = _raw.as_str().unwrap_or("").trim().trim_end_matches(char::from(47)).to_string();
        if u.is_empty() { return err_obj("empty base URL"); }
        if !(u.starts_with("http://") || u.starts_with("https://")) { return err_obj("base URL must be http(s)"); }
        serde_json::json!(u)
    }

    pub fn sameOriginURL(_a: Option<Box<serde_json::Value>>) -> serde_json::Value {
        let u = _a.map(|b| *b).unwrap_or(serde_json::Value::Null).as_str().unwrap_or("").to_string();
        let base = Client::BaseURL().as_str().unwrap_or("").to_string();
        serde_json::json!(!base.is_empty() && u.starts_with(base.as_str()))
    }

    pub fn New(_baseURL: String) -> serde_json::Value {
        let parsed = parseBaseURL(serde_json::json!(_baseURL.clone()));
        if parsed.get("error").is_some() { return parsed; }
        serde_json::json!({"baseURL": parsed.as_str().unwrap_or("").to_string()})
    }

    pub fn trimMessage(_b: Vec<u8>) -> serde_json::Value {
        let text = String::from_utf8_lossy(&_b).trim().to_string();
        serde_json::json!(text.chars().take(1000).collect::<String>())
    }

    pub fn normalizeUpload(_resp: serde_json::Value) -> serde_json::Value {
        let mut out = _resp.clone();
        if let Some(o) = out.as_object_mut() {
            let id_val = o.get("id").cloned().unwrap_or(serde_json::Value::Null);
            o.entry("jobID".to_string()).or_insert(id_val);
        }
        out
    }

    pub fn pageQuery(_offset: i64) -> serde_json::Value {
        serde_json::json!(format!("offset={}&limit=100", _offset.max(0)))
    }

    pub fn validID(_id: String) -> serde_json::Value {
        serde_json::json!(!_id.is_empty() && _id.len() <= 64 && _id.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(45)))
    }

    pub fn validAddr(_addr: serde_json::Value) -> serde_json::Value {
        let a = _addr.as_str().unwrap_or("").trim().to_string();
        let hexbody = a.trim_start_matches("0x");
        serde_json::json!(!a.is_empty() && hexbody.chars().all(|c| c.is_ascii_hexdigit()))
    }

// const maxResponseBytes = 8 << 20 // non-literal, see Go source
// const UploadTimeout = 5 * time.Minute // non-literal, see Go source
// var ErrNotConfigured = - package-level var, see Go source
// var m map[string]any - package-level var, see Go source

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_raw_call_validates_before_it_goes_out() {
        let ctx = crate::Ctx::default();
        let none = serde_json::Value::Null;
        let r = Client::r#do(&ctx, "GET".into(), serde_json::json!(""), none.clone(), none.clone(), none.clone());
        assert!(jstr(&r, "error").contains("path required"));
        if std::env::var("ROMA_GHIDRA_URL").is_err() {
            let r = Client::r#do(&ctx, "GET".into(), serde_json::json!("/health"), none.clone(), none.clone(), none.clone());
            assert!(jstr(&r, "error").contains("ROMA_GHIDRA_URL not set"));
        }
    }
}
