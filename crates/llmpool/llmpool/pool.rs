// Ported from `llmpool/pool.go` (345 Go LOC).
// STATUS: real implementation (live engine path).
//! Pool is an llm.Provider that fails over across an ordered chain of
//! members. The one hard rule from the Go comment carries over: a member may
//! only be abandoned BEFORE any output reached the caller - in the
//! non-streaming path used here, that means request-establishment failures
//! (401/402/429/5xx, connect errors) fail over; a completed response is
//! returned as-is.

use crate::db::db::Store;
use crate::llmpool::health::{should_failover, Registry};
use serde_json::{json, Value};

/// Member is one LLM profile in the chain.
#[derive(Debug, Clone)]
pub struct Member {
    pub id: i64,
    pub name: String,
    pub model: String,
    pub format: String, // "openai" | "anthropic"
    pub base_url: String,
    pub api_key: String,
    pub priority: i64,
    pub active: bool,
    pub window_tokens: i64,
}

impl Member {
    /// api_key_hint mirrors Go's display form (first/last chars).
    pub fn api_key_hint(&self) -> String {
        let k = &self.api_key;
        if k.len() <= 8 { "****".into() }
        else { format!("{}...{}", &k[..3], &k[k.len() - 3..]) }
    }
}

/// RankActive is the Rank the caller gives the chain head so it always
/// outranks any configured priority (Go: int max - 1).
pub const RANK_ACTIVE: i64 = i64::MAX / 2;

/// ErrExhausted is returned when every member of the chain failed.
pub const ERR_EXHAUSTED: &str = "LLM failover: all profiles unavailable";

/// Pool: immutable member chain + shared health registry.
pub struct Pool {
    members: Vec<Member>,
    pub health: Registry,
    http: reqwest::blocking::Client,
}

/// CompletionRequest is the normalized single-turn request (Go:
/// llm.CompletionRequest, non-streaming path).
#[derive(Debug, Clone, Default)]
pub struct CompletionRequest {
    pub system: String,
    pub messages: Vec<(String, String)>, // (role, content); role: user|assistant
    pub max_tokens: i64,
    pub temperature: f64,
}

/// CompletionReply is the normalized response.
#[derive(Debug, Clone, Default)]
pub struct CompletionReply {
    pub text: String,
    pub model: String,
    pub profile: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub latency_ms: i64,
}

impl Pool {
    /// New builds a Pool over members already in chain order.
    pub fn new(members: Vec<Member>, health: Option<Registry>) -> Pool {
        let http = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .expect("reqwest client");
        Pool { members, health: health.unwrap_or_default(), http }
    }

    pub fn members(&self) -> &[Member] { &self.members }

    pub fn head(&self) -> Option<&Member> { self.members.first() }

    pub fn is_empty(&self) -> bool { self.members.is_empty() }

    /// FromStore reads llm_profiles and builds the chain: active first, then
    /// priority DESC (Go: db.Profiles -> llmpool chain assembly).
    pub fn from_store(store: &Store) -> crate::Result<Pool> {
        let rows: Vec<(i64, String, String, String, String, String, i64, i64, i64)> =
            store.with_conn(|c| {
                let mut stmt = c.prepare(
                    "SELECT id, name, format, COALESCE(base_url,''), model, COALESCE(api_key,''), priority, is_default, context_window_k
                     FROM llm_profiles WHERE COALESCE(pool_exclude,0) = 0 ORDER BY is_default DESC, priority DESC, id ASC",
                )?;
                let rows = stmt.query_map([], |r| {
                    Ok((
                        r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?,
                        r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?,
                    ))
                })?;
                Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
            })?;
        let members = rows
            .into_iter()
            .map(|(id, name, format, base_url, model, api_key, priority, is_default, window_k)| Member {
                id, name, format, base_url, model, api_key, priority,
                active: is_default != 0,
                window_tokens: window_k * 1000,
            })
            .collect();
        Ok(Pool::new(members, None))
    }

    /// Complete runs the failover loop (Go: Pool.Stream, non-streaming path).
    pub fn complete(&self, req: &CompletionRequest) -> crate::Result<CompletionReply> {
        if self.members.is_empty() {
            return Err(crate::RomaError(ERR_EXHAUSTED.into()));
        }
        let mut last_err = crate::RomaError(ERR_EXHAUSTED.into());
        for m in &self.members {
            if self.health.is_open(m.id) {
                continue; // circuit open: skip rather than fail
            }
            match self.complete_member(m, req) {
                Ok(reply) => {
                    self.health.record_success(m.id);
                    return Ok(reply);
                }
                Err(e) => {
                    if should_failover(&e) {
                        self.health.record_failure(m.id, &e.0);
                        last_err = e;
                        continue;
                    }
                    return Err(e);
                }
            }
        }
        Err(last_err)
    }

    /// complete_member calls one provider (openai chat completions or
    /// anthropic messages), normalizing the reply.
    fn complete_member(&self, m: &Member, req: &CompletionRequest) -> crate::Result<CompletionReply> {
        let started = std::time::Instant::now();
        let (url, body, headers) = match m.format.as_str() {
            "anthropic" => {
                let mut msgs = Vec::new();
                for (role, content) in &req.messages {
                    msgs.push(json!({"role": role, "content": content}));
                }
                (
                    format!("{}/v1/messages", m.base_url.trim_end_matches('/')),
                    json!({
                        "model": m.model,
                        "max_tokens": if req.max_tokens > 0 { req.max_tokens } else { 1024 },
                        "system": req.system,
                        "messages": msgs,
                    }),
                    vec![
                        ("x-api-key", m.api_key.clone()),
                        ("anthropic-version", "2023-06-01".to_string()),
                    ],
                )
            }
            // default: openai-compatible chat completions (nvidia NIM, ollama,
            // bedrock-gateway proxies, ...)
            _ => {
                let mut msgs = Vec::new();
                if !req.system.is_empty() {
                    msgs.push(json!({"role": "system", "content": req.system}));
                }
                for (role, content) in &req.messages {
                    msgs.push(json!({"role": role, "content": content}));
                }
                let mut b = json!({"model": m.model, "messages": msgs, "stream": false});
                if req.max_tokens > 0 {
                    b["max_tokens"] = json!(req.max_tokens);
                }
                if req.temperature > 0.0 {
                    b["temperature"] = json!(req.temperature);
                }
                (
                    format!("{}/v1/chat/completions", m.base_url.trim_end_matches('/')),
                    b,
                    vec![("Authorization", format!("Bearer {}", m.api_key))],
                )
            }
        };

        let mut r = self.http.post(&url);
        for (k, v) in headers {
            r = r.header(k, v);
        }
        let resp = r
            .json(&body)
            .send()
            .map_err(|e| crate::RomaError(format!("establish: {e}")))?;

        let status = resp.status().as_u16();
        let text = resp.text().map_err(|e| crate::RomaError(format!("read: {e}")))?;
        let latency_ms = started.elapsed().as_millis() as i64;

        if status >= 400 {
            let snippet: String = text.chars().take(300).collect();
            return Err(crate::RomaError(format!("status {status}: {snippet}")));
        }
        let v: Value = serde_json::from_str(&text)
            .map_err(|e| crate::RomaError(format!("decode: {e}")))?;

        let (out_text, in_tok, out_tok) = if m.format == "anthropic" {
            let content = v["content"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter(|c| c["type"] == "text")
                        .filter_map(|c| c["text"].as_str())
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            (
                content,
                v["usage"]["input_tokens"].as_i64().unwrap_or(0),
                v["usage"]["output_tokens"].as_i64().unwrap_or(0),
            )
        } else {
            (
                v["choices"][0]["message"]["content"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                v["usage"]["prompt_tokens"].as_i64().unwrap_or(0),
                v["usage"]["completion_tokens"].as_i64().unwrap_or(0),
            )
        };
        if out_text.is_empty() {
            return Err(crate::RomaError("empty completion".into()));
        }
        Ok(CompletionReply {
            text: out_text,
            model: m.model.clone(),
            profile: m.name.clone(),
            input_tokens: in_tok,
            output_tokens: out_tok,
            latency_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_pool_errors() {
        let p = Pool::new(vec![], None);
        assert!(p.is_empty());
        let err = p.complete(&CompletionRequest::default()).unwrap_err();
        assert_eq!(err.0, ERR_EXHAUSTED);
    }
}
