//! The engine config shim (Roma: config/config.rs, the two helpers the
//! server layer used). Values come from the environment; no DSN is stored.

/// redact masks anything that looks like a secret in a config document.
pub fn redact(value: &romacode_server::json::J) -> romacode_server::json::J {
    let mut out = value.clone();
    redact_in(&mut out);
    out
}

fn redact_in(v: &mut romacode_server::json::J) {
    use romacode_server::json::J;
    match v {
        J::Obj(pairs) => {
            for (k, val) in pairs.iter_mut() {
                if k.to_lowercase().contains("key") || k.to_lowercase().contains("secret") || k.to_lowercase().contains("token") {
                    if let J::Str(s) = val {
                        *val = J::Str(romacode_server::agent::tools_creds::mask(s));
                        continue;
                    }
                }
                redact_in(val);
            }
        }
        J::Arr(items) => {
            for item in items.iter_mut() {
                redact_in(item);
            }
        }
        _ => {}
    }
}

/// postgres_dsn: the DSN roma's SQL memory runs on (env-derived, redacted
/// source marker), the Roma config's postgres_dsn counterpart.
pub fn postgres_dsn() -> (String, String) {
    match std::env::var("ROMACODE_DATABASE_URL") {
        Ok(v) if !v.is_empty() => (v, "ROMACODE_DATABASE_URL".to_string()),
        _ => (String::new(), "unset".to_string()),
    }
}
