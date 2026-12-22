//! Finding verification state (Roma: server/finding_verification.rs):
//! findings move recorded -> verified -> confirmed; the status read/write
//! goes through the engine store.

use super::store::Store;
use super::RomaError;

pub fn verify(store: &Store, task_id: i64, finding_id: i64) -> Result<usize, RomaError> {
    store.set_finding_status(task_id, finding_id, "verified")
}

pub fn confirm(store: &Store, task_id: i64, finding_id: i64) -> Result<usize, RomaError> {
    store.set_finding_status(task_id, finding_id, "confirmed")
}
