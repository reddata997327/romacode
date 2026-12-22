// Integration probe for db::db::testpg (the PostgreSQL availability probe).
// The lib tests only cover the pure scrub/host-only helpers; this one runs
// the real `SkipNoPG` probe end-to-end. The environment decides the branch,
// so the assertions stay shape-based and hold in any environment:
//   no DSN            -> {"skip": true, reason mentions the DSN knobs}
//   DSN, no psql      -> {"skip": true, reason mentions psql, dsn-host-only set}
//   DSN + psql, up    -> {"ok": true, dsn-host-only, latency_ms}
//   DSN + psql, down  -> {"ok": false, error (scrubbed), dsn-host-only}
// In every branch the JSON must never carry the DSN's password or the raw DSN.

use romacode_db::db::testpg::SkipNoPG;

/// The DSN's userinfo password, when the URL carries one (test-side parse).
fn dsn_password_of(dsn: &str) -> Option<String> {
    let rest = dsn.strip_prefix("postgres://").or_else(|| dsn.strip_prefix("postgresql://"))?;
    let authority = rest.split_once('/').map_or(rest, |(a, _)| a);
    let auth = authority.rsplit_once('@').map(|(a, _)| a)?;
    let pw = auth.split_once(':').map(|(_, p)| p)?;
    (!pw.is_empty()).then(|| pw.to_string())
}

#[test]
fn probe_shape_is_safe_in_every_environment() {
    let v = SkipNoPG(serde_json::json!(null));
    let text = v.to_string();

    // exactly one of the documented shapes
    let has_skip = v.get("skip").and_then(|x| x.as_bool()).unwrap_or(false);
    let has_ok = v.get("ok").is_some();
    assert!(has_skip ^ has_ok, "probe shape must be skip-or-ok, got {text}");

    let dsn = std::env::var("ROMA_PG_DSN").ok().filter(|d| !d.trim().is_empty());
    match (dsn.as_deref(), has_skip) {
        // no DSN configured: the skip reason must point at the DSN knobs
        (None, true) => {
            let reason = v.get("reason").and_then(|x| x.as_str()).unwrap_or("");
            assert!(reason.contains("DSN"), "skip reason must mention the DSN: {reason}");
            assert!(v.get("dsn-host-only").is_none(), "no host without a DSN: {text}");
        }
        // DSN but no psql client: skip carries the host-only view
        (Some(_), true) => {
            let reason = v.get("reason").and_then(|x| x.as_str()).unwrap_or("");
            assert!(reason.contains("psql"), "skip reason must mention psql: {reason}");
            assert!(v.get("dsn-host-only").is_some(), "skip with a DSN carries dsn-host-only: {text}");
        }
        // DSN + psql: a real result, with the host-only view alongside
        (Some(_), false) => {
            assert!(v.get("dsn-host-only").is_some(), "ok carries dsn-host-only: {text}");
            let ok = v.get("ok").and_then(|x| x.as_bool()).unwrap_or(false);
            if ok {
                assert!(v.get("latency_ms").is_some(), "ok probe reports latency: {text}");
            } else {
                assert!(v.get("error").is_some(), "failed probe reports the error: {text}");
            }
        }
        (None, false) => unreachable!("ok without a DSN is impossible"),
    }

    // the credential guarantee: no password, no raw DSN, in any branch
    if let Some(dsn) = dsn {
        if let Some(pw) = dsn_password_of(&dsn) {
            assert!(!text.contains(&pw), "probe leaked the password: {text}");
        }
        assert!(!text.contains(&dsn), "probe leaked the raw DSN: {text}");
    }
}
