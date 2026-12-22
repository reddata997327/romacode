//! Capability: which engine tools this build exposes. The tool catalog is
//! static, but a deployment can narrow it with `ROMA_AGENT_TOOLS` (a
//! comma-separated allowlist); an unset variable means "everything"
//! (Roma: agent/capability.go). Pure build capability — no policy layer.

use super::tools::ToolSet;
use crate::json::{self, J};

/// The enabled engine tools: the catalog intersected with the allowlist.
pub fn enabled() -> Vec<&'static str> {
    let all: Vec<&'static str> = ToolSet::catalog().iter().map(|t| t.name).collect();
    match std::env::var("ROMA_AGENT_TOOLS") {
        Ok(list) if !list.trim().is_empty() => {
            let want: Vec<String> = list.split(',').map(|s| s.trim().to_string()).collect();
            all.into_iter().filter(|n| want.iter().any(|w| w == n)).collect()
        }
        _ => all,
    }
}

/// The capability document served to the operator UI.
pub fn payload() -> J {
    json::o(vec![
        ("tools", J::Arr(enabled().into_iter().map(json::s).collect())),
        ("catalog_size", json::n(ToolSet::catalog().len() as f64)),
        ("max_steps", json::n(super::agent::MAX_STEPS as f64)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_variable_enables_everything() {
        // ROMA_AGENT_TOOLS is unset in the test environment
        if std::env::var("ROMA_AGENT_TOOLS").is_err() {
            assert_eq!(enabled().len(), ToolSet::catalog().len());
        }
    }
}
