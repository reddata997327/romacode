//! Untrusted boundary markers: tool output fed back into a model context is
//! wrapped in begin/end markers, so the conversation carries an explicit
//! boundary between the run's own instructions and observed data
//! (Roma: agent/untrusted_boundary.go).

/// WrapToolOutput: markers around the raw tool text (behavior framing only).
pub fn wrap_tool_output(body: &str) -> String {
    if body.is_empty() {
        return String::new();
    }
    format!("[tool output begins]\n{body}\n[tool output ends]")
}

/// True when a text block already carries the boundary (no double wrap).
pub fn is_wrapped(body: &str) -> bool {
    body.starts_with("[tool output begins]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_once() {
        let out = wrap_tool_output("status: 200");
        assert!(out.starts_with("[tool output begins]"));
        assert!(is_wrapped(&out));
        assert!(wrap_tool_output("").is_empty());
    }
}
