//! Update check (Roma: server/update_check.rs): compare the running build
//! version against a release note supplied by the operator (no outbound
//! call from here).

pub fn check(current: &str, latest: &str) -> romacode_server::json::J {
    let up_to_date = version_key(current) >= version_key(latest);
    romacode_server::json::o(vec![
        ("current", romacode_server::json::s(current)),
        ("latest", romacode_server::json::s(latest)),
        ("up_to_date", romacode_server::json::b(up_to_date)),
    ])
}

fn version_key(v: &str) -> Vec<u64> {
    v.trim_start_matches('v')
        .split('.')
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(check("0.1.1", "0.1.0").get("up_to_date").and_then(|v| v.as_bool()).unwrap());
        assert!(!check("0.1.0", "0.2.0").get("up_to_date").and_then(|v| v.as_bool()).unwrap());
    }
}
