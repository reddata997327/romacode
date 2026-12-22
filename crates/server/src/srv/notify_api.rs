//! Notify API (Roma: server/notify_api.rs).

pub use super::notifier::{add, list};

/// GET /api/notify — the notifier registry as a document.
pub fn api_list() -> romacode_server::json::J {
    romacode_server::json::o(vec![("items", romacode_server::json::J::Arr(list()))])
}
