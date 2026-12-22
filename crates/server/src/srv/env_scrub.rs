//! Env scrub (Roma: server/env_scrub.rs): scrub a captured command output
//! of anything that looks like an embedded secret.

pub fn scrub(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let lower = line.to_lowercase();
        if (lower.contains("password=") || lower.contains("api_key=") || lower.contains("token="))
            && lower.contains('=')
        {
            let (key, _) = line.split_once('=').unwrap_or((line, ""));
            out.push_str(&format!("{key}=[scrubbed]"));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrubs_assignments() {
        assert_eq!(scrub("api_key=abc123\nx=1"), "api_key=[scrubbed]\nx=1\n");
    }
}
