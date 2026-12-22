//! Chat mentions (Roma: server/chat_mentions.rs): @agent mentions in chat
//! messages route to the engine chat endpoint.

pub fn parse(message: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in message.split_whitespace() {
        if let Some(agent) = word.strip_prefix('@') {
            let agent = agent.trim_matches(|c: char| !c.is_alphanumeric() && c != '-');
            if !agent.is_empty() {
                out.push(agent.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mentions_parse() {
        assert_eq!(parse("hello @mainagent please check"), vec!["mainagent".to_string()]);
        assert!(parse("no mentions here").is_empty());
    }
}
