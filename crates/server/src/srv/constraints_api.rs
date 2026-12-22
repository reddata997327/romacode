//! Constraints API (Roma: server/constraints_api.rs): read the constraint
//! set a run is under.

pub fn get(session: &str) -> romacode_server::json::J {
    let (max_steps, run_seconds, work_root) = romacode_server::agent::constraints::of(session);
    romacode_server::json::o(vec![
        ("max_steps", romacode_server::json::n(max_steps as f64)),
        ("run_seconds", romacode_server::json::n(run_seconds as f64)),
        ("work_root", romacode_server::json::s(&work_root)),
    ])
}
