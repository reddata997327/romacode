//! Noise profile: tags low-signal tool outputs so a runner skips re-reading
//! them (Roma: agent/noise_profile.go). The header marks the text; the
//! profile counts how noisy a tool has been for the run.

pub const NOISE_PROFILE_HEADER: &str = "[Noise profile: ";

/// Tag an output as low-signal with the per-tool repetition count.
pub fn tag(tool: &str, repeats: usize) -> String {
    format!("{NOISE_PROFILE_HEADER}{tool}: {repeats} near-identical outputs]")
}

/// The tool's noise score for the run: output digests seen more than once.
pub fn score(session: &str, tool: &str) -> usize {
    super::runinfo::registry_get(&format!("{session}::noise"))
        .into_iter()
        .filter(|r| r.get("tool").and_then(|v| v.as_str()) == Some(tool))
        .map(|r| r.get("repeats").and_then(|v| v.as_f64()).unwrap_or(0.0) as usize)
        .sum()
}

/// Record one more output of a tool (digest-based near-identity).
pub fn record_output(session: &str, tool: &str, output_digest: &str) {
    let slot = format!("{session}::noise");
    let mut rows = super::runinfo::registry_get(&slot);
    let mut found = false;
    for r in rows.iter_mut() {
        if r.get("tool").and_then(|v| v.as_str()) == Some(tool)
            && r.get("digest").and_then(|v| v.as_str()) == Some(output_digest)
        {
            let repeats = r.get("repeats").and_then(|v| v.as_f64()).unwrap_or(0.0) + 1.0;
            r.set("repeats", crate::json::n(repeats));
            found = true;
        }
    }
    if !found {
        rows.push(crate::json::o(vec![
            ("tool", crate::json::s(tool)),
            ("digest", crate::json::s(output_digest)),
            ("repeats", crate::json::n(1.0)),
        ]));
    }
    super::runinfo::registry_set(&slot, rows);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_and_scores() {
        let t = tag("list", 3);
        assert!(t.starts_with("[Noise profile: list: 3"));
        record_output("t-noise", "list", "abc");
        record_output("t-noise", "list", "abc");
        assert_eq!(score("t-noise", "list"), 2);
    }
}
