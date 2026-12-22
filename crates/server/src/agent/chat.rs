//! ChatAgent: a bounded multi-turn chat over the model facade with a window
//! (last N messages), an optional per-reply output cap and a non-streaming
//! path (Roma: agent/chat.go, rewritten for the roma provider stack). The
//! roma session's own turn loop is `agent::agent`; this runner is for the
//! engine-side conversations (main agent chats, side questions).

use super::provider::{LlmProvider, Reply};

pub struct ChatAgent {
    pub session_id: String,
    pub window: usize,
    pub max_turns: usize,
    pub system: String,
    pub messages: Vec<(String, String)>,
    /// Per-reply output cap in tokens (0 = no cap applied locally).
    pub max_tokens: usize,
}

impl ChatAgent {
    pub fn new(session_id: &str, system: String, window: usize) -> Self {
        ChatAgent {
            session_id: session_id.to_string(),
            window: window.max(2),
            max_turns: 1,
            system,
            messages: Vec::new(),
            max_tokens: 0,
        }
    }

    /// SetNonStreaming: the roma provider is streaming internally either way;
    /// the flag only controls whether partial text is surfaced. Kept for
    /// wire compatibility with the engine protocol.
    pub fn set_non_streaming(&mut self, _non_streaming: bool) {}

    /// SetMaxTokens sets the per-reply output cap (0 = none).
    pub fn set_max_tokens(&mut self, cap: usize) {
        self.max_tokens = cap;
    }

    /// Chat runs one bounded exchange: the user message joins the window, the
    /// model replies, the pair is recorded, the reply comes back.
    pub fn chat(&mut self, provider: &mut LlmProvider, user_text: &str) -> Result<Reply, String> {
        self.messages.push(("user".to_string(), user_text.to_string()));
        let start = self.messages.len().saturating_sub(self.window);
        let windowed: Vec<(String, String)> = self.messages[start..].to_vec();
        let reply = provider.complete(&self.system, &windowed)?;
        self.messages
            .push(("assistant".to_string(), reply.text.clone()));
        Ok(reply)
    }
}
