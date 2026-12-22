//! Retarget (Roma: server/retarget.rs): move a task's run to another roma
//! session (the registries are session-keyed, so retarget = a key rename of
//! the goal nodes).

pub fn retarget(from_session: &str, to_session: &str) -> usize {
    let rows = romacode_server::agent::runinfo::registry_get(from_session);
    let n = rows.len();
    romacode_server::agent::runinfo::registry_set(to_session, rows);
    romacode_server::agent::runinfo::registry_set(from_session, vec![]);
    n
}
