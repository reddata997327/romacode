//! Data envelope: marks an artifact's provenance — operator-provided vs
//! agent-generated (Roma: agent/data_envelope.go, marker stem ROMA_DATA).
//! Envelopes live under `<session>::envelopes`.

use super::runinfo::{registry_get, registry_push};
use crate::json::{self, J};

pub const DATA_MARKER_STEM: &str = "ROMA_DATA";
pub const DATA_NONCE_BYTES: usize = 16;
pub const OPERATOR_HINT_ORIGIN: &str = "human";
pub const AGENT_CREDENTIAL_SOURCE: &str = "agent";

/// The envelope document for one artifact.
#[derive(Debug, Clone)]
pub struct DataEnvelope {
    pub marker: String,
    pub origin: String,
    pub path: String,
    pub bytes: usize,
    pub at: f64,
}

impl DataEnvelope {
    /// Seal an artifact: origin is `human` (operator-provided) or `agent`.
    pub fn seal(origin: &str, path: &str, bytes: usize) -> DataEnvelope {
        DataEnvelope {
            marker: format!("{DATA_MARKER_STEM}-{}", nonce()),
            origin: origin.to_string(),
            path: path.to_string(),
            bytes,
            at: crate::json::now_ms(),
        }
    }

    /// Record the envelope in the session's registry.
    pub fn store(&self, session: &str) -> usize {
        registry_push(
            &format!("{session}::envelopes"),
            json::o(vec![
                ("marker", json::s(&self.marker)),
                ("origin", json::s(&self.origin)),
                ("path", json::s(&self.path)),
                ("bytes", json::n(self.bytes as f64)),
                ("at", json::n(self.at)),
            ]),
        )
    }
}

/// A non-cryptographic but unique-enough local nonce (time + counter).
fn nonce() -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{:016x}", crate::json::now_ms().to_bits() ^ n.rotate_left(16))
}

/// Envelopes recorded for one session.
pub fn list(session: &str) -> Vec<J> {
    registry_get(&format!("{session}::envelopes"))
}
