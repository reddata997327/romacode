//! Bedrock gateway shapes: the Anthropic <-> OpenAI-style chat wire
//! conversion the engine's gateway performed (Roma: agent/bedrock_gateway.go,
//! the transport replaced by roma's own provider stack; the shapes and the
//! mapping functions stay). Everything speaks `json::J`.

use crate::json::{self, J};

/// Map an Anthropic-style request document onto OpenAI chat-completions
/// messages: `{model, system, messages:[{role, content}], max_tokens}`.
pub fn anthropic_request_to_chat(req: &J) -> J {
    let system = req.get("system").and_then(|v| v.as_str()).unwrap_or("");
    let mut msgs: Vec<J> = Vec::new();
    if !system.is_empty() {
        msgs.push(json::o(vec![("role", json::s("system")), ("content", json::s(system))]));
    }
    if let Some(blocks) = req.get("messages").and_then(|m| m.as_arr()) {
        for m in blocks {
            let role = m.get("role").and_then(|v| v.as_str()).unwrap_or("user");
            let content = m.get("content").and_then(|c| c.as_arr()).map(flatten_blocks).unwrap_or_default();
            msgs.push(json::o(vec![("role", json::s(role)), ("content", json::s(&content))]));
        }
    }
    let max_tokens = req.get("max_tokens").and_then(|v| v.as_f64()).unwrap_or(2048.0);
    json::o(vec![
        ("messages", J::Arr(msgs)),
        ("max_tokens", json::n(max_tokens)),
    ])
}

/// Flatten Anthropic content blocks into one text string.
fn flatten_blocks(blocks: &[J]) -> String {
    blocks
        .iter()
        .filter(|b| b.get("type").and_then(|v| v.as_str()) == Some("text"))
        .filter_map(|b| b.get("text").and_then(|v| v.as_str()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Map an OpenAI chat-completions response back onto the Anthropic shape:
/// `{type: "message", role, content: [{type: "text", text}], stop_reason, usage}`.
pub fn chat_completion_to_anthropic(doc: &J) -> J {
    let choice = doc
        .get("choices")
        .and_then(|c| c.as_arr())
        .and_then(|c| c.first())
        .cloned()
        .unwrap_or(J::Null);
    let text = choice.get("message").and_then(|m| m.get("content")).and_then(|c| c.as_str()).unwrap_or("");
    let finish = choice.get("finish_reason").and_then(|f| f.as_str()).unwrap_or("stop");
    let usage = doc.get("usage").cloned().unwrap_or(J::Null);
    json::o(vec![
        ("type", json::s("message")),
        ("role", json::s("assistant")),
        (
            "content",
            J::Arr(vec![json::o(vec![("type", json::s("text")), ("text", json::s(text))])]),
        ),
        ("stop_reason", json::s(map_finish(finish))),
        ("usage", usage),
    ])
}

/// Finish-reason mapping (openai -> anthropic vocabulary).
pub fn map_finish(s: &str) -> String {
    match s {
        "tool_calls" => "tool_use".into(),
        "length" => "max_tokens".into(),
        "content_filter" => "end_turn".into(),
        _ => "end_turn".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_shapes() {
        let req = json::parse(r#"{"system":"s","max_tokens":99,"messages":[{"role":"user","content":[{"type":"text","text":"hi"}]}]}"#).unwrap();
        let chat = anthropic_request_to_chat(&req);
        assert_eq!(chat.get("max_tokens").and_then(|v| v.as_f64()), Some(99.0));
        let msgs = chat.get("messages").unwrap().as_arr().unwrap();
        assert_eq!(msgs[0].get("role").and_then(|r| r.as_str()), Some("system"));

        let doc = json::parse(r#"{"choices":[{"message":{"content":"hello"},"finish_reason":"tool_calls"}],"usage":{}}"#).unwrap();
        let anth = chat_completion_to_anthropic(&doc);
        assert_eq!(anth.get("stop_reason").and_then(|v| v.as_str()), Some("tool_use"));
    }
}
