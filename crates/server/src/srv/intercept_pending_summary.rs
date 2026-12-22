//! Intercept pending summary (Roma: server/intercept_pending_summary.rs).

pub fn summary(session: &str) -> String {
    let pending = super::intercept::list(session)
        .iter()
        .filter(|r| r.get("state").and_then(|v| v.as_str()) == Some("pending"))
        .count();
    match pending {
        0 => "no requests parked for review".into(),
        n => format!("{n} request(s) parked for review"),
    }
}
