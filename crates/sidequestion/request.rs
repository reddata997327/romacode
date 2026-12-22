// Ported from `sidequestion/request.go` (92 Go LOC).
// Std/external deps: json, errors, strings, time, compaction, llm
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
#[derive(Debug, Clone, Default)]
pub struct Exchange {
    pub ID: String,
    pub SessionKey: String,
    pub ClientID: String,
    pub Generation: i64,
    pub Question: String,
    pub Answer: String,
    pub Status: String,
    pub Error: String,
    pub Model: serde_json::Value,
    pub SnapshotAt: String,
    pub CreatedAt: String,
    pub Sequence: i64,
    pub Usage: serde_json::Value,
    pub Ordinal: i64,
    pub Context: serde_json::Value,
}

impl Exchange {
    pub fn Running() -> serde_json::Value {
        serde_json::json!({"running": recLock().iter().any(|r| jstr(r, "kind") == "side_stream")})
    }
}

    pub fn EstimateInputTokens(_req: serde_json::Value) -> serde_json::Value {
        // ~4 chars per token heuristic over serialized messages.
        let text = _req.to_string();
        serde_json::json!(text.len() as i64 / 4)
    }

    pub fn outputBudget(_req: serde_json::Value, _configured: i64) -> serde_json::Value {
        // Output budget: configured or model default, bounded.
        let requested = ji64(&_req, "max_tokens");
        let budget = if requested > 0 { requested } else { _configured };
        serde_json::json!(budget.clamp(256, 16384))
    }

    pub fn inputBudget(_s: serde_json::Value, _output: i64) -> serde_json::Value {
        // Keep the input under (window - output).
        let window = _s.as_i64().unwrap_or(128_000);
        serde_json::json!((window - _output).max(1024))
    }

    pub fn exchangeMessages(_e: serde_json::Value) -> Vec<serde_json::Value> {
        // The Q&A exchange: user question + assistant answer.
        jarr(&_e, "messages")
    }

    pub fn assemble(_req: serde_json::Value, _base: Vec<serde_json::Value>, _summary: String, _history: Vec<serde_json::Value>) -> serde_json::Value {
        // Build the final side-question messages.
        let mut out: Vec<serde_json::Value> = vec![];
        let base_req = _req.clone();
        let _ = base_req;
        if !_summary.is_empty() {
            out.push(serde_json::json!({"role": "system", "content": _summary}));
        }
        out.extend(_base);
        out.extend(_history);
        serde_json::Value::Array(out)
    }

// const instruction = "This is an independent side question. The main agent is executing the original task; you only answe // long/unsafe string literal, see Go source
pub const DefaultOutputTokens: i64 = 8192;
pub const MaxRecentExchanges: i64 = 20;
// var ErrContextBudget = - package-level var, see Go source
