//! Target gate posture (Roma: server/target_gate_posture.rs): the recorded
//! posture of a target's gate (see agent gate_constant) — open / constant /
//! unknown.

pub use romacode_server::agent::gate_constant;

pub fn posture(session: &str, host: &str, path: &str) -> &'static str {
    let overview = gate_constant::overview(session);
    let route = format!("{host}{path}");
    if overview.contains(&route) {
        if overview.contains("identical responses") {
            "constant"
        } else {
            "observed"
        }
    } else {
        "unknown"
    }
}
