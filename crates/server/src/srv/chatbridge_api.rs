//! Chat bridge API surface (Roma: server/chatbridge_api.rs).

pub use super::chatbridge::{connect, inbound, list};

/// GET /api/chatbridge — the bridge list as an API document.
pub fn api_list() -> romacode_server::json::J {
    romacode_server::json::o(vec![("items", romacode_server::json::J::Arr(list()))])
}
