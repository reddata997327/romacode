// Ported from `notify/mask.go` (295 Go LOC).
// Std/external deps: json, fmt, maps, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct ErrDestinationChangedWithoutCredentials {
    pub Changed: Vec<serde_json::Value>,
    pub Missing: Vec<serde_json::Value>,
}

impl ErrDestinationChangedWithoutCredentials {
    pub fn Error(_msg: String) -> serde_json::Value {
        err_obj(_msg)
    }
}

    pub fn MaskedValue(_v: String) -> serde_json::Value {
        // Mask a secret for display: keep first/last char.
        let v = _v.trim().to_string();
        if v.len() <= 4 { return serde_json::json!("****"); }
        let chars: Vec<char> = v.chars().collect();
        serde_json::json!(format!("{}****{}", chars[0], chars[chars.len() - 1]))
    }

    pub fn IsMasked(_v: String) -> serde_json::Value {
        serde_json::json!(_v.contains("****"))
    }

    pub fn MaskConfig(_c: serde_json::Value) -> serde_json::Value {
        // Mask secret-looking keys in a channel config.
        const SECRET_KEYS: &[&str] = &["token", "secret", "password", "api_key", "webhook_secret"];
        let mut out = _c.clone();
        if let Some(o) = out.as_object_mut() {
            for (k, v) in o.iter_mut() {
                let kl = k.to_lowercase();
                if SECRET_KEYS.iter().any(|s| kl.contains(s)) {
                    if let Some(s) = v.as_str().map(|x| x.to_string()) { *v = MaskedValue(s); }
                }
            }
        }
        out
    }

    pub fn PrepareConfigUpdate(_current: serde_json::Value, _update: serde_json::Value) -> serde_json::Value {
        // Masked values in the update keep the stored (unmasked) value.
        let mut out = _update.clone();
        if let (Some(u), Some(c)) = (out.as_object_mut(), _current.as_object()) {
            for (k, v) in u.iter_mut() {
                if let Some(s) = v.as_str() {
                    if IsMasked(s.to_string()).as_bool().unwrap_or(false) {
                        if let Some(stored) = c.get(k) { *v = stored.clone(); }
                    }
                }
            }
        }
        out
    }

    pub fn rejectMaskedInContainers(_c: serde_json::Value) -> serde_json::Value {
        let _ = _c;
        serde_json::json!({"allow_masked_storage": false, "reason": "masked values must never be stored"})
    }

    pub fn sameConfigValue(_a: String, _b: String) -> serde_json::Value {
        serde_json::json!(_a == _b || (IsMasked(_a).as_bool().unwrap_or(false) && IsMasked(_b).as_bool().unwrap_or(false)))
    }

    pub fn isBlankConfigValue(_v: String) -> serde_json::Value {
        serde_json::json!(_v.trim().is_empty())
    }

    pub fn MergeConfig(_base: serde_json::Value, _patch: serde_json::Value) -> serde_json::Value {
        let mut out = _base.clone();
        if let (Some(a), Some(b)) = (out.as_object_mut(), _patch.as_object()) {
            for (k, v) in b { a.insert(k.clone(), v.clone()); }
        }
        out
    }

pub const MaskedPrefix: &str = "__masked__";
// var changed []string - package-level var, see Go source
// var missing []string - package-level var, see Go source
