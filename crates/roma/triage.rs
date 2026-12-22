// Ported from `agent/triage.go`.
// STATUS: real implementation.
//! Severity triage: normalize model-provided severities and derive priority.

pub const SEVERITIES: [&str; 5] = ["info", "low", "medium", "high", "critical"];

/// Normalize maps a free-form severity to the canonical enum (unknown -> low).
pub fn normalize(sev: &str) -> String {
    let s = sev.trim().to_lowercase();
    match s.as_str() {
        "info" | "informational" | "none" => "info".into(),
        "low" | "minor" => "low".into(),
        "medium" | "med" | "moderate" => "medium".into(),
        "high" | "major" => "high".into(),
        "critical" | "crit" | "severe" => "critical".into(),
        _ => "low".into(),
    }
}

/// Priority orders severities for the report and dedup pool.
pub fn priority(sev: &str) -> i64 {
    match normalize(sev).as_str() {
        "critical" => 5,
        "high" => 4,
        "medium" => 3,
        "low" => 2,
        _ => 1,
    }
}

/// NeedsApproval: high/critical findings require operator confirmation
/// before report release (Go: triage gate).
pub fn needs_approval(sev: &str) -> bool {
    matches!(normalize(sev).as_str(), "high" | "critical")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triage() {
        assert_eq!(normalize("CRITICAL"), "critical");
        assert_eq!(normalize("moderate"), "medium");
        assert_eq!(normalize("bogus"), "low");
        assert_eq!(priority("high"), 4);
        assert!(needs_approval("critical"));
        assert!(!needs_approval("low"));
    }
}
