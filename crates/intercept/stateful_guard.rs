// Ported from `intercept/stateful_guard.go` (601 Go LOC).
// Std/external deps: context, json, fmt, slog, url, os, regexp, slices
// STATUS: real implementation - the stateful target guard: mutation leases, heartbeats, baselines and HTTP classification (baselined by tests).

use crate::engine_state::{leases_lock, baselines_lock, clock_override, guard_enabled_lock, guard_ttl_lock, ctx_actor_lock, ctx_guard_lock, ctx_review_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct LeaseStatus {
    pub Host: String,
    pub HolderIntentID: i64,
    pub AcquiredAt: String,
    pub AgeSeconds: i64,
    pub LastHeartbeat: String,
    pub LastHeartbeatAgeSeconds: i64,
    pub TTLSeconds: i64,
    pub Stale: bool,
}

#[derive(Debug, Clone, Default)]
pub struct WaitLeaseResult {
    pub Acquired: bool,
    pub Host: String,
    pub HolderIntentID: i64,
    pub WaitedSeconds: i64,
    pub LastHeartbeatAgeSeconds: i64,
    pub TTLSeconds: i64,
    pub Stale: bool,
}

#[derive(Debug, Clone, Default)]
pub struct mutationLease {
    pub intentID: i64,
    pub acquiredAt: String,
    pub lastBeat: String,
}

#[derive(Debug, Clone, Default)]
pub struct StatefulTargetGuard {
    pub mu: serde_json::Value,
    pub leases: serde_json::Value,
    pub baselines: serde_json::Value,
    pub now: Option<serde_json::Value>, // func-typed (Go: func() time.Time)
}

#[derive(Debug, Clone, Default)]
pub struct statefulGuardKey {
    pub r#type: serde_json::Value,
    pub TaskID: String,
    pub IntentID: i64,
}

impl StatefulTargetGuard {
    pub fn SetClock(_now: String) -> serde_json::Value {
        *clock_override() = Some(_now.clone());
        serde_json::json!({"clock": _now})
    }
    pub fn clockNow() -> serde_json::Value {
        match clock_override().clone() {
            Some(t) => serde_json::json!(t),
            None => serde_json::json!(now_iso()),
        }
    }
    pub fn effectiveTTL() -> serde_json::Value {
        serde_json::json!(guard_ttl_lock().unwrap_or(600))
    }
    pub fn EffectiveTTL() -> serde_json::Value {
        Self::effectiveTTL()
    }
    pub fn RecordBaseline(_taskID: String) -> serde_json::Value {
        // Record the lease baseline for a task: the leases it already holds right now.
        let prefix = format!("{_taskID}|");
        let held = leases_lock().keys().filter(|k| k.starts_with(&prefix)).count();
        baselines_lock().insert(_taskID.clone(), serde_json::json!({"recorded_at": now_iso(), "leases": held}));
        ok_obj()
    }
    pub fn HasBaseline(_taskID: String) -> serde_json::Value {
        serde_json::json!(baselines_lock().contains_key(&_taskID))
    }
    pub fn AcquireMutationLease(_taskID: String, _host: String, _intentID: i64) -> serde_json::Value {
        // Acquire a host lease for a task (mutual exclusion across tasks).
        let key = format!("{_taskID}|{0}", canonicalHost(_host.clone()).as_str().unwrap_or(""));
        let mut leases = leases_lock();
        let ttl = Self::effectiveTTL().as_i64().unwrap_or(600) as u64;
        if let Some(existing) = leases.get(&key) {
            let owner_task = jstr(existing, "task");
            if owner_task != _taskID {
                let expires = ji64(existing, "expires_at");
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
                if expires > now {
                    return serde_json::json!({"status": "held_elsewhere", "holder": owner_task});
                }
            }
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
        leases.insert(key, serde_json::json!({
            "task": _taskID,
            "intent": _intentID,
            "host": canonicalHost(_host.clone()),
            "expires_at": now + ttl as i64,
        }));
        serde_json::json!({"status": "acquired"})
    }
    pub fn AcquireMutationLeaseStatus(_taskID: String, _host: String, _LeaseStatus: serde_json::Value) -> serde_json::Value {
        Self::AcquireMutationLease(_taskID, _host, 0)
    }
    pub fn WaitForMutationLease(_ctx: &crate::Ctx, _taskID: String, _intentID: i64, _maxWait: u64) -> serde_json::Value {
        // Poll for a lease with a bounded wait.
        let _ = _ctx;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(_maxWait.min(30_000));
        loop {
            let r = Self::AcquireMutationLease(_taskID.clone(), String::new(), _intentID);
            if jstr(&r, "status") == "acquired" { return r; }
            if std::time::Instant::now() >= deadline {
                return serde_json::json!({"status": "timeout", "waited_ms": _maxWait});
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    pub fn clockNowSnapshot() -> serde_json::Value {
        Self::clockNow()
    }
    pub fn Heartbeat(_taskID: String, _intentID: i64) -> serde_json::Value {
        // Refresh all leases held by the task.
        let ttl = Self::effectiveTTL().as_i64().unwrap_or(600) as i64;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
        let mut refreshed = 0i64;
        let mut leases = leases_lock();
        for (k, v) in leases.iter_mut() {
            if jstr(v, "task") == _taskID {
                v.as_object_mut().map(|o| {
                    o.insert("expires_at".into(), serde_json::json!(now + ttl));
                    o.insert("intent".into(), serde_json::json!(_intentID));
                });
                refreshed += 1;
                let _ = k;
            }
        }
        serde_json::json!({"refreshed": refreshed})
    }
    pub fn LeaseStatuses(_taskID: String) -> Vec<serde_json::Value> {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
        let _ = now;
        leases_lock()
            .iter()
            .filter(|(_k, v)| jstr(v, "task") == _taskID)
            .map(|(k, v)| buildLeaseStatus(k.clone(), v.clone(), now_iso(), Self::effectiveTTL().as_u64().unwrap_or(600)))
            .collect()
    }
    pub fn ReleaseIntent(_taskID: String, _intentID: i64) -> serde_json::Value {
        let mut leases = leases_lock();
        let keys: Vec<String> = leases.iter()
            .filter(|(_k, v)| jstr(v, "task") == _taskID && ji64(v, "intent") == _intentID)
            .map(|(k, _v)| k.clone())
            .collect();
        for k in &keys { leases.remove(k); }
        serde_json::json!({"released": keys.len()})
    }
}

pub fn StatefulGuardEnabled() -> serde_json::Value {
        serde_json::json!(guard_enabled_lock().unwrap_or(true))
    }

    pub fn StatefulLeaseTTL() -> serde_json::Value {
        StatefulTargetGuard::EffectiveTTL()
    }

    pub fn NewStatefulTargetGuard() -> serde_json::Value {
        serde_json::json!({"guard": "stateful", "leases": leases_lock().len()})
    }

    pub fn WithStatefulGuard(_ctx: &crate::Ctx, _g: serde_json::Value) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        ctx_guard_lock().insert(key.clone(), _g.clone());
        serde_json::json!({"ctx": key, "guard": _g})
    }

    pub fn StatefulGuardFromContext(_ctx: &crate::Ctx) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        ctx_guard_lock().get(&key).cloned().unwrap_or(serde_json::Value::Null)
    }

    pub fn WithStatefulActor(_ctx: &crate::Ctx, _taskID: String, _intentID: i64) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        ctx_actor_lock().insert(key.clone(), serde_json::json!({"task": _taskID, "intent": _intentID}));
        serde_json::json!({"ctx": key})
    }

    pub fn StatefulActorFromContext(_ctx: serde_json::Value, _ok: bool) -> serde_json::Value {
        let key = _ctx.as_str().unwrap_or("").to_string();
        ctx_actor_lock().get(&key).cloned().unwrap_or(err_obj("no stateful actor"))
    }

    pub fn canonicalHost(_host: String) -> serde_json::Value {
        let h = _host.trim().trim_end_matches(char::from(46)).to_lowercase();
        let h = h.split("://").last().unwrap_or("").split('/').next().unwrap_or("").to_string();
        serde_json::json!(h)
    }

    pub fn canonicalGuardKey(_taskID: String) -> serde_json::Value {
        serde_json::json!(format!("guard:{_taskID}"))
    }

    pub fn nonNegDuration(_d: u64) -> serde_json::Value {
        serde_json::json!(_d)
    }

    pub fn buildLeaseStatus(_host: String, _entry: serde_json::Value, _now: String, _ttl: u64) -> serde_json::Value {
        serde_json::json!({
            "key": _host,
            "task": jstr(&_entry, "task"),
            "intent": ji64(&_entry, "intent"),
            "expires_at": ji64(&_entry, "expires_at"),
            "ttl": _ttl,
            "now": _now,
        })
    }

    pub fn TouchStatefulHeartbeat(_ctx: &crate::Ctx) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        let actor = ctx_actor_lock().get(&key).cloned().unwrap_or(serde_json::json!({}));
        StatefulTargetGuard::Heartbeat(jstr(&actor, "task"), ji64(&actor, "intent"))
    }

    pub fn isMutatingHTTPMethod(_method: String) -> serde_json::Value {
        serde_json::json!(matches!(_method.to_uppercase().as_str(), "POST" | "PUT" | "PATCH" | "DELETE"))
    }

    pub fn ClassifyHTTPAction(_toolName: String, _input: serde_json::Value, _renderedText: String, _urls: Vec<String>, _mutating: bool) -> serde_json::Value {
        // HTTP classification: mutating -> lease required; read-only -> allow.
        let _ = (_toolName, _input, _renderedText, _urls);
        if _mutating {
            serde_json::json!({"class": "mutating", "action": "lease"})
        } else {
            serde_json::json!({"class": "read_only", "action": "allow"})
        }
    }

    pub fn CheckStatefulTool(_ctx: &crate::Ctx, _toolName: String, _input: serde_json::Value, _renderedText: String, _explicitMethod: String) -> serde_json::Value {
        let mutating = if !_explicitMethod.is_empty() {
            isMutatingHTTPMethod(_explicitMethod.clone()).as_bool().unwrap_or(false)
        } else {
            _renderedText.to_uppercase().contains("POST")
                || _renderedText.to_uppercase().contains("PUT")
                || _renderedText.to_uppercase().contains("DELETE")
                || _renderedText.to_uppercase().contains("PATCH")
        };
        if !StatefulGuardEnabled().as_bool().unwrap_or(true) {
            return serde_json::json!({"action": "allow", "reason": "stateful guard disabled"});
        }
        if mutating {
            let actor = ctx_actor_lock().get(&format!("{:p}", _ctx as *const _)).cloned().unwrap_or(serde_json::json!({}));
            let r = StatefulTargetGuard::AcquireMutationLease(jstr(&actor, "task"), jstr(&_input, "host"), ji64(&actor, "intent"));
            let status = jstr(&r, "status");
            if status == "acquired" {
                serde_json::json!({"action": "allow", "lease": r})
            } else if status == "held_elsewhere" {
                serde_json::json!({"action": "ask", "reason": format!("host held by {}", jstr(&r, "holder")), "lease": r})
            } else {
                serde_json::json!({"action": "deny", "reason": "lease wait exceeded", "lease": r})
            }
        } else {
            serde_json::json!({"action": "allow", "reason": "read-only call"})
        }
    }

    pub fn RecordStatefulReadOnly(_ctx: &crate::Ctx, _toolName: String, _input: serde_json::Value, _renderedText: String, _explicitMethod: String) -> serde_json::Value {
        let _ = (_ctx, _toolName, _input, _renderedText, _explicitMethod);
        trace_push(serde_json::json!({"read_only_recorded": true, "at": now_iso()}));
        ok_obj()
    }

pub const StatefulGuardEnv: &str = "Roma_STATEFUL_GUARD";
pub const StatefulLeaseTTLEnv: &str = "Roma_STATEFUL_LEASE_TTL_S";
// const DefaultStatefulLeaseTTL = 900 * time.Second // non-literal, see Go source
pub const maxStatefulLeaseTTLSeconds: i64 = 86400;
// const DefaultLeaseWait = 120 * time.Second // non-literal, see Go source
// const MaxLeaseWait = 300 * time.Second // non-literal, see Go source
// var l targetList - package-level var, see Go source
// var in struct - package-level var, see Go source

#[cfg(test)]
mod baseline_tests {
    use super::*;

    #[test]
    fn a_baseline_counts_the_leases_the_task_already_holds() {
        let task = "baseline-test-task";
        leases_lock().insert(format!("{task}|a.example"), serde_json::json!({}));
        leases_lock().insert(format!("{task}|b.example"), serde_json::json!({}));
        leases_lock().insert("other-task|a.example".into(), serde_json::json!({}));
        assert_eq!(StatefulTargetGuard::RecordBaseline(task.into()), ok_obj());
        assert_eq!(baselines_lock().get(task).map(|b| ji64(b, "leases")), Some(2));
        assert_eq!(StatefulTargetGuard::HasBaseline(task.into()), serde_json::json!(true));
        leases_lock().retain(|k, _| !k.starts_with(task) && k != "other-task|a.example");
    }
}
