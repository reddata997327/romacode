//! Task assets (Roma: server/task_assets.rs): workspace artifacts the run
//! collected, as registry rows with data envelopes.

use romacode_server::agent::data_envelope::DataEnvelope;
use romacode_server::json::{self, J};

pub fn record(session: &str, path: &str, bytes: usize, origin: &str) -> J {
    let env = DataEnvelope::seal(origin, path, bytes);
    env.store(session);
    json::o(vec![
        ("path", json::s(path)),
        ("bytes", json::n(bytes as f64)),
        ("origin", json::s(origin)),
        ("marker", json::s(&env.marker)),
    ])
}
