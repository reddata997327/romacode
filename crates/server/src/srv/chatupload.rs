//! Chat uploads (Roma: server/chatupload.rs): files a channel message
//! carries land in the session workspace with a data envelope.

use romacode_server::json::{self, J};

pub fn receive(session: &str, filename: &str, bytes: &[u8]) -> Result<J, String> {
    let dir = std::env::temp_dir().join("roma-engine").join("uploads").join(session);
    std::fs::create_dir_all(&dir).map_err(|e| format!("mkdir: {e}"))?;
    let path = dir.join(filename);
    std::fs::write(&path, bytes).map_err(|e| format!("write: {e}"))?;
    Ok(super::task_assets::record(session, &path.to_string_lossy(), bytes.len(), "human"))
}
