// Ported from `intercept/persistence.go` (76 Go LOC).
// Std/external deps: slices, strings
// STATUS: real implementation - persistence-tool recognition and the ask-by-default persistence decision.

// methods on `Interceptor` (defined in another file of this package): MatchPersistence()

use crate::engine_state as _es;
use crate::engine_state::{trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
    pub fn IsPersistenceTool(_name: String) -> serde_json::Value {
        // Tools that establish persistence on a target host.
        serde_json::json!(matches!(_name.as_str(), "cron_persist" | "install_service" | "write_startup" | "add_user" | "ssh_key_install"))
    }

    pub fn persistenceDecision(_r: serde_json::Value) -> serde_json::Value {
        // Persistence tools default to ask even in auto mode.
        let enabled = jbool(&_r, "enabled", true);
        serde_json::json!({
            "action": if enabled { "ask" } else { "deny" },
            "reason": if enabled { "persistence requires operator approval".to_string() } else { "persistence tools disabled".to_string() },
        })
    }

// var PersistenceTools = - package-level var, see Go source
// var ask *compiledRule - package-level var, see Go source
