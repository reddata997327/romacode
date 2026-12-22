//! Task archives (Roma: server/task_archives.rs): the list of archived
//! tasks (done/failed/timeout tasks whose rows moved to the archive slot).

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn list() -> Vec<J> {
    registry_get("engine::archives")
}

pub fn archive(task_doc: &J) -> usize {
    registry_push("engine::archives", task_doc.clone())
}
