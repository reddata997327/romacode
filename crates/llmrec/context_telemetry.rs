// Ported from `llmrec/context_telemetry.go` (171 Go LOC).
// Internal deps: db
// Std/external deps: json, slog, os, strings, llm
// STATUS: partial implementation - MeasureContext (per-segment byte counts)
//   and the env flag are real; Go's slog-emitted ContextMetrics sink is not
//   ported (no metrics exporter is linked in this crate).

#[derive(Debug, Clone, Default)]
pub struct ContextMetrics {
    pub ToolCount: i64,
    pub MessageCount: i64,
    pub SystemStaticBytes: i64,
    pub SystemDynamicBytes: i64,
    pub ToolsBytes: i64,
    pub MessagesUserBytes: i64,
    pub MessagesAssistantBytes: i64,
    pub MessagesOtherBytes: i64,
    pub ToolResultBytes: i64,
    pub LastMessageBytes: i64,
}

// methods on `Recorder` (defined in another file of this package): recordContext()

    pub fn ContextTelemetryEnabled() -> serde_json::Value {
        serde_json::json!(std::env::var("ROMA_CONTEXT_TELEMETRY").map(|v| v == "1" || v == "true").unwrap_or(false))
    }

    pub fn MeasureContext(_req: serde_json::Value) -> serde_json::Value {
        // Measure serialized request size per segment key.
        let mut out = serde_json::Map::new();
        if let Some(o) = _req.as_object() {
            for (k, v) in o {
                let bytes = v.to_string().len() as i64;
                out.insert(k.clone(), serde_json::json!(bytes));
            }
        }
        serde_json::Value::Object(out)
    }

    pub fn joinedSegmentBytes(_segs: Vec<String>) -> serde_json::Value {
        serde_json::json!(_segs.join("").len() as i64)
    }

pub const ContextTelemetryEnv: &str = "Roma_CONTEXT_TELEMETRY";
// var m ContextMetrics - package-level var, see Go source
// var msgBytes int64 - package-level var, see Go source
// var total int64 - package-level var, see Go source
