//! Finding groups (Roma: server/findings_groups.rs): group findings by
//! vulnclass for the report view.

use super::store::Store;
use super::RomaError;
use std::collections::HashMap;

pub fn groups(store: &Store, task_id: i64) -> Result<Vec<(String, Vec<String>)>, RomaError> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for f in store.list_findings(task_id)? {
        map.entry(f.vulnclass.clone()).or_default().push(f.name);
    }
    let mut out: Vec<(String, Vec<String>)> = map.into_iter().collect();
    out.sort();
    Ok(out)
}
