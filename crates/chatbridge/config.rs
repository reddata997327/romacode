// Ported from `chatbridge/config.go` (73 Go LOC).
// Internal deps: notify
// Std/external deps: errors, fmt
// STATUS: real implementation - secret masking (MaskConfig), masked-value
//   merge (PrepareConfigUpdate) and real validation (ValidateConfig: token
//   presence, chat-id/user-id allowlist parse with the MaxAllowed* caps, poll
//   timeout bounds). Go's exact field set is approximated (hand-rolled checks,
//   no regex).

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};

    pub fn MaskConfig(_kind: String, _cfg: serde_json::Value) -> serde_json::Value {
        // Mask token/secret keys per bridge kind (Go's secretKey name set).
        const SECRET_KEYS: &[&str] = &["password", "passwd", "passphrase", "pwd", "secret", "token", "apikey", "api_key", "access_key", "private_key", "client_secret"];
        let mut out = _cfg.clone();
        if let Some(o) = out.as_object_mut() {
            for (k, v) in o.iter_mut() {
                let kl = k.to_lowercase();
                if SECRET_KEYS.iter().any(|s| kl.contains(s)) {
                    if let Some(s) = v.as_str().map(|x| x.to_string()) {
                        if s.len() <= 4 { *v = serde_json::json!("****"); }
                        else {
                            let chars: Vec<char> = s.chars().collect();
                            *v = serde_json::json!(format!("{}****{}", chars[0], chars[chars.len() - 1]));
                        }
                    }
                }
            }
        }
        serde_json::json!({"kind": _kind, "config": out})
    }

    pub fn PrepareConfigUpdate(_kind: String, _stored: serde_json::Value, _update: serde_json::Value) -> serde_json::Value {
        // Masked update values keep the stored secrets.
        let mut out = _update.clone();
        if let (Some(u), Some(s)) = (out.as_object_mut(), _stored.as_object()) {
            for (k, v) in u.iter_mut() {
                if let Some(txt) = v.as_str() {
                    if txt.contains("****") {
                        if let Some(stored_v) = s.get(k) { *v = stored_v.clone(); }
                    }
                }
            }
        }
        serde_json::json!({"kind": _kind, "config": out})
    }

    pub fn ValidateConfig(_kind: String, _cfg: serde_json::Value) -> serde_json::Value {
        // Real validation: token presence (per registered transport), the
        // chat-id/user-id allowlists (numeric ids, MaxAllowed* caps) and the
        // poll-timeout bounds.
        let mut errors: Vec<String> = vec![];
        let kind = _kind.trim().to_lowercase();
        if kind.is_empty() {
            errors.push("bridge kind required".to_string());
        } else if kind == crate::telegram::KindTelegram {
            let token = crate::telegram::RetryAfterError::cfgString(_cfg.clone(), "token".to_string()).as_str().unwrap_or("").to_string();
            if token.trim().is_empty() { errors.push("telegram: token required".to_string()); }
        } else if !crate::bridge::Kinds().iter().any(|v| v.as_str() == Some(kind.as_str())) {
            errors.push(format!("bridge kind not registered: {kind}"));
        }
        // Chat-id allowlist: ids parse as non-zero integers (negative group
        // ids allowed), at most MaxAllowedChats entries.
        let chats = jarr(&_cfg, "allowed_chats");
        if chats.len() as i64 > crate::bridge::MaxAllowedChats {
            errors.push(format!("allowed_chats: too many entries ({} > {})", chats.len(), crate::bridge::MaxAllowedChats));
        }
        for (i, c) in chats.iter().enumerate() {
            match c.as_str().map(|s| s.trim().parse::<i64>()) {
                Some(Ok(n)) if n != 0 => {}
                _ => errors.push(format!("allowed_chats[{i}] is not a chat id: {}", c)),
            }
        }
        // User allowlist: positive ids, at most MaxAllowedUsers entries.
        let users = jarr(&_cfg, "allowed_users");
        if users.len() as i64 > crate::bridge::MaxAllowedUsers {
            errors.push(format!("allowed_users: too many entries ({} > {})", users.len(), crate::bridge::MaxAllowedUsers));
        }
        for (i, u) in users.iter().enumerate() {
            match u.as_str().map(|s| s.trim().parse::<i64>()) {
                Some(Ok(n)) if n > 0 => {}
                _ => errors.push(format!("allowed_users[{i}] is not a user id: {}", u)),
            }
        }
        // Poll timeout bounds (long-poll seconds; Telegram caps at 50).
        for key in ["poll_timeout_secs", "poll_timeout"] {
            if let Some(n) = _cfg.get(key).and_then(|v| v.as_i64()) {
                if n < 1 || n > 120 {
                    errors.push(format!("{key} out of bounds (1..=120): {n}"));
                }
            }
        }
        serde_json::json!({"kind": _kind, "valid": errors.is_empty(), "errors": errors})
    }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_config_hides_secret_values() {
        let m = MaskConfig("telegram".to_string(), serde_json::json!({"token": "12345:ABCdefGHI", "allowed_chats": ["1"]}));
        let cfg = m.get("config").cloned().unwrap_or_default();
        assert_eq!(jstr(&cfg, "token"), "1****I");
        assert_eq!(jarr(&cfg, "allowed_chats"), vec![serde_json::json!("1")]);
        let m = MaskConfig("telegram".to_string(), serde_json::json!({"token": "x"}));
        assert_eq!(m.pointer("/config/token").and_then(|v| v.as_str()), Some("****"));
    }

    #[test]
    fn prepare_config_update_keeps_stored_secrets() {
        let stored = serde_json::json!({"token": "real-token-value"});
        let p = PrepareConfigUpdate("telegram".to_string(), stored, serde_json::json!({"token": "r****e", "allowed_chats": ["7"]}));
        let cfg = p.get("config").cloned().unwrap_or_default();
        assert_eq!(jstr(&cfg, "token"), "real-token-value", "masked value replaced with stored secret");
        assert_eq!(jarr(&cfg, "allowed_chats"), vec![serde_json::json!("7")], "non-secret update passes through");
    }

    #[test]
    fn validate_config_checks_token_chats_and_bounds() {
        let bad = ValidateConfig("telegram".to_string(), serde_json::json!({}));
        assert_eq!(bad.get("valid").and_then(|v| v.as_bool()), Some(false));
        let errs = jarr(&bad, "errors");
        assert!(errs.iter().any(|e| e.as_str().unwrap_or_default().contains("token required")), "token presence checked: {errs:?}");

        let bad = ValidateConfig("telegram".to_string(), serde_json::json!({
            "token": "12345:abc",
            "allowed_chats": ["123", "0", "abc"],
            "allowed_users": ["-5"],
            "poll_timeout_secs": 500,
        }));
        assert_eq!(bad.get("valid").and_then(|v| v.as_bool()), Some(false));
        let errs = jarr(&bad, "errors");
        assert!(errs.iter().any(|e| e.as_str().unwrap_or_default().contains("allowed_chats[1]")), "zero chat id flagged: {errs:?}");
        assert!(errs.iter().any(|e| e.as_str().unwrap_or_default().contains("allowed_chats[2]")), "non-numeric chat id flagged");
        assert!(errs.iter().any(|e| e.as_str().unwrap_or_default().contains("allowed_users[0]")), "negative user id flagged");
        assert!(errs.iter().any(|e| e.as_str().unwrap_or_default().contains("poll_timeout_secs")), "poll timeout bounds checked");

        let many: Vec<String> = (0..51).map(|i| i.to_string()).collect();
        let bad = ValidateConfig("telegram".to_string(), serde_json::json!({"token": "t", "allowed_chats": many}));
        assert!(jarr(&bad, "errors").iter().any(|e| e.as_str().unwrap_or_default().contains("too many entries")), "cap enforced");

        let good = ValidateConfig("telegram".to_string(), serde_json::json!({"token": "12345:abc", "allowed_chats": ["123", "-456"], "poll_timeout": 25}));
        assert_eq!(good.get("valid").and_then(|v| v.as_bool()), Some(true), "valid config passes: {good}");

        let bad = ValidateConfig("".to_string(), serde_json::json!({}));
        assert!(jarr(&bad, "errors").iter().any(|e| e.as_str().unwrap_or_default().contains("bridge kind required")));
    }
}
