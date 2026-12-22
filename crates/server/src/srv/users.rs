//! User account endpoints (migration 0029 users/user_identities/user_sessions,
//! #790 phase 2 storage-only): operator-facing list / get / create / update /
//! disable over the registry store. The persistent SQLite side lives in
//! crates/db/db/users.rs; login still runs on the Roma account + settings
//! hash, so nothing here authenticates anything yet.

use super::dto;
use super::Server;
use romacode_server::json::{self, J};

/// GET /api/users
pub fn list(srv: &Server) -> J {
    let users = srv.manager.store().list_users(500).unwrap_or_default();
    json::o(vec![("items", J::Arr(users.iter().map(|u| u.doc()).collect()))])
}

/// GET /api/users/{id}
pub fn get(srv: &Server, id: i64) -> Result<J, J> {
    let u = srv
        .manager
        .store()
        .get_user(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "user not found"))?;
    Ok(u.doc())
}

/// POST /api/users  {username, display_name?, email?, source?, password?}
pub fn create(srv: &Server, req: &J) -> Result<J, J> {
    let cu = dto::parse_create_user(req).map_err(|e| dto::err_doc(400, &e))?;
    let u = srv
        .manager
        .store()
        .create_user(&cu.username, &cu.display_name, &cu.email, cu.has_password, &cu.source)
        .map_err(|e| dto::err_doc(400, &e.0))?;
    srv.manager
        .logs
        .info(&format!("user {} created (source {})", u.username, u.source));
    Ok(u.doc())
}

/// PATCH /api/users/{id}  {display_name?, email?}
pub fn update(srv: &Server, id: i64, req: &J) -> Result<J, J> {
    let (display_name, email) = dto::parse_update_user(req).map_err(|e| dto::err_doc(400, &e))?;
    let n = srv
        .manager
        .store()
        .update_user(id, &display_name, &email)
        .map_err(dto::internal)?;
    if n == 0 {
        return Err(dto::err_doc(404, "user not found"));
    }
    srv.manager
        .store()
        .get_user(id)
        .map_err(dto::internal)?
        .map(|u| u.doc())
        .ok_or_else(|| dto::err_doc(404, "user not found"))
}

/// POST /api/users/{id}/disable  — soft-disable (disabled_at set; the
/// enable path is the same endpoint with the query flag `enable=1`).
pub fn disable(srv: &Server, id: i64, enable: bool) -> Result<J, J> {
    let n = srv
        .manager
        .store()
        .set_user_disabled(id, !enable)
        .map_err(dto::internal)?;
    if n == 0 {
        return Err(dto::err_doc(404, if enable { "user not found or not disabled" } else { "user not found or already disabled" }));
    }
    srv.manager
        .store()
        .get_user(id)
        .map_err(dto::internal)?
        .map(|u| u.doc())
        .ok_or_else(|| dto::err_doc(404, "user not found"))
}

#[cfg(test)]
mod tests {
    use super::super::store::{valid_username, Store};
    use super::super::dto;
    use romacode_server::json::{self, J};

    /// A unique username per run: the users registry is process-global and
    /// tests run in parallel within one binary.
    fn uniq(name: &str) -> String {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        format!("{name}_t{nanos}")
    }

    #[test]
    fn username_rules_gate_the_handlers() {
        assert!(valid_username("alice_1.ok").is_ok());
        assert!(valid_username("bob-2").is_ok());
        assert!(valid_username("").is_err());
        assert!(valid_username("   ").is_err());
        assert!(valid_username("-lead").is_err());
        assert!(valid_username("trail-").is_err());
        assert!(valid_username("sp ace").is_err());
        assert!(valid_username("ctrl\u{0007}x").is_err());
        assert!(valid_username(&"a".repeat(65)).is_err(), "over the 64-byte Go limit");
        // dto shape: username required, password presence -> password_set
        let ok = dto::parse_create_user(&json::o(vec![
            ("username", json::s("alice")),
            ("password", json::s("hunter2")),
        ]))
        .unwrap();
        assert!(ok.has_password);
        assert_eq!(ok.source, "local");
        assert!(dto::parse_create_user(&json::o(vec![])).is_err());
    }

    #[test]
    fn store_roundtrip_through_the_registry() {
        let st = Store::shared();
        let name = uniq("userop");
        let u = st
            .create_user(&name, "Ops User", "ops@example.com", true, "local")
            .expect("create");
        assert!(u.id > 0 && u.password_set && !u.is_disabled());

        // duplicate (any case) is rejected
        assert!(st.create_user(&name.to_uppercase(), "", "", false, "local").is_err());

        // doc projection carries no secret and marks the disabled flag
        let doc = u.doc();
        assert_eq!(doc.get("username").and_then(|v| v.as_str()), Some(name.as_str()));
        assert!(doc.get("password_set").and_then(|v| v.as_bool()).unwrap());
        assert!(doc.get("disabled_at").map(|v| matches!(v, J::Null)).unwrap_or(false));

        // update whitelist: display_name + email only
        assert_eq!(st.update_user(u.id, "Ops Renamed", "ops2@example.com").unwrap(), 1);
        let renamed = st.get_user(u.id).unwrap().unwrap();
        assert_eq!(renamed.display_name, "Ops Renamed");
        assert_eq!(renamed.email, "ops2@example.com");

        // disable / re-enable
        assert_eq!(st.set_user_disabled(u.id, true).unwrap(), 1);
        assert!(st.get_user(u.id).unwrap().unwrap().is_disabled());
        assert_eq!(st.set_user_disabled(u.id, true).unwrap(), 0, "already disabled");
        assert_eq!(st.set_user_disabled(u.id, false).unwrap(), 1);
        assert!(!st.get_user(u.id).unwrap().unwrap().is_disabled());

        // list sees it; delete removes it
        assert!(st.list_users(500).unwrap().iter().any(|x| x.id == u.id));
        assert_eq!(st.delete_user(u.id).unwrap(), 1);
        assert!(st.get_user(u.id).unwrap().is_none());
        assert_eq!(st.update_user(u.id, "x", "y").unwrap(), 0, "gone");
    }
}
