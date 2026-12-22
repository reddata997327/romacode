//! Chat bridge commands (Roma: server/chatbridge_commands.rs): the fixed
//! command vocabulary a channel message can carry (status, pause, resume).

pub fn parse(text: &str) -> Option<(&'static str, String)> {
    let t = text.trim();
    if let Some(rest) = t.strip_prefix("/status") {
        Some(("status", rest.trim().to_string()))
    } else if let Some(rest) = t.strip_prefix("/pause") {
        Some(("pause", rest.trim().to_string()))
    } else if let Some(rest) = t.strip_prefix("/resume") {
        Some(("resume", rest.trim().to_string()))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_parse() {
        assert!(matches!(parse("/status"), Some(("status", _))));
        assert!(parse("just talk").is_none());
    }
}
