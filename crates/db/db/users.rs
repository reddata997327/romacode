// Ported from `db/users.go` (373 Go LOC).
// STATUS: real implementation. Storage-only read/write layer for the tables
// migration 0029_users.sql created (`users`, `user_identities`, `user_sessions`
// — #790 phase 2): nothing in login reads these yet, the handlers exist so the
// move ("a later change moves login and session checks onto these tables")
// only swaps the query source. Parameterized statements only.
//!
//! Shapes mirror the migration: a user has a source ('local' | 'oidc' | 'saml'
//! | 'ldap' | 'scim'), only a local account carries a password_hash and only a
//! local account can be the break-glass one; an identity links one user to one
//! (provider_id, subject) pair; a session is valid while revoked_at IS NULL,
//! expires_at > now and its user is not disabled.

use crate::db::db::Store;
use crate::db::util::now_iso;
use rusqlite::{OptionalExtension, Row};

pub const UserSourceLocal: &str = "local";
pub const UserSourceOIDC: &str = "oidc";
pub const UserSourceSAML: &str = "saml";
pub const UserSourceLDAP: &str = "ldap";
pub const UserSourceSCIM: &str = "scim";
pub const UsernameMaxChars: i64 = 128;
pub const SessionUserAgentMax: i64 = 512;
pub const SessionClientIPMax: i64 = 64;

/// The sources the SQL CHECK constraint accepts (users_source_valid).
pub const USER_SOURCES: [&str; 5] = [UserSourceLocal, UserSourceOIDC, UserSourceSAML, UserSourceLDAP, UserSourceSCIM];

/// One `users` row (password_hash kept out of the JSON projection).
#[derive(Debug, Clone, Default)]
pub struct UserRow {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub email: Option<String>,
    pub password_hash: Option<String>,
    pub source: String,
    pub is_break_glass: bool,
    pub disabled_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub last_login_at: Option<String>,
}

impl UserRow {
    /// The JSON projection handlers serve: no password_hash, disabled as a bool.
    pub fn doc(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "username": self.username,
            "display_name": self.display_name,
            "email": self.email,
            "source": self.source,
            "is_break_glass": self.is_break_glass,
            "disabled": self.disabled_at.is_some(),
            "disabled_at": self.disabled_at,
            "created_at": self.created_at,
            "updated_at": self.updated_at,
            "last_login_at": self.last_login_at,
            "password_set": self.password_hash.is_some(),
        })
    }
}

/// One `user_identities` row (the (provider_id, subject) link).
#[derive(Debug, Clone, Default)]
pub struct UserIdentityRow {
    pub id: i64,
    pub user_id: i64,
    pub provider_id: String,
    pub subject: String,
    pub created_at: String,
}

/// One `user_sessions` row; `user_disabled` comes from the users join.
#[derive(Debug, Clone, Default)]
pub struct UserSessionRow {
    pub id: String,
    pub user_id: i64,
    pub created_at: String,
    pub expires_at: String,
    pub last_seen_at: String,
    pub revoked_at: Option<String>,
    pub user_agent: String,
    pub client_ip: String,
    pub user_disabled: bool,
}

impl UserSessionRow {
    /// Valid while revoked_at IS NULL, expires_at > now and the user is not
    /// disabled (the migration comment's rule). ISO timestamps compare as strings.
    pub fn valid_at(&self, now: &str) -> bool {
        self.revoked_at.is_none() && self.expires_at.as_str() > now && !self.user_disabled
    }
}

/// Port of the Go `validUsername` helper: non-blank, no control characters,
/// at most UsernameMaxChars bytes, ASCII letters/digits/`-`/`_`/`.`, and no
/// leading or trailing `-`. Returns the trimmed username or the reason.
pub fn validate_username(username: &str) -> crate::Result<String> {
    let u = username.trim();
    if u.is_empty() {
        return Err(crate::RomaError("username is required".into()));
    }
    if u.len() as i64 > UsernameMaxChars {
        return Err(crate::RomaError(format!("username is longer than {UsernameMaxChars} bytes")));
    }
    if u.chars().any(|c| c.is_control()) {
        return Err(crate::RomaError("username must not contain control characters".into()));
    }
    if !u.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.') {
        return Err(crate::RomaError(
            "username may only contain ASCII letters, digits, '-', '_' and '.'".into(),
        ));
    }
    if u.starts_with('-') || u.ends_with('-') {
        return Err(crate::RomaError("username must not start or end with '-'".into()));
    }
    Ok(u.to_string())
}

const USER_COLS: &str = "id, username, display_name, email, password_hash, source, is_break_glass, disabled_at, created_at, updated_at, last_login_at";

fn user_from_row(r: &Row) -> rusqlite::Result<UserRow> {
    Ok(UserRow {
        id: r.get("id")?,
        username: r.get("username")?,
        display_name: r.get("display_name")?,
        email: r.get("email")?,
        password_hash: r.get("password_hash")?,
        source: r.get("source")?,
        is_break_glass: r.get::<_, i64>("is_break_glass")? != 0,
        disabled_at: r.get("disabled_at")?,
        created_at: r.get::<_, Option<String>>("created_at")?.unwrap_or_default(),
        updated_at: r.get::<_, Option<String>>("updated_at")?.unwrap_or_default(),
        last_login_at: r.get("last_login_at")?,
    })
}

impl Store {
    /// CreateUser inserts one account. Mirrors the table rules the SQLite
    /// conversion dropped: source whitelist, password only for a local
    /// account, break-glass only for a local account, case-insensitive unique
    /// username (uq_users_username_lower parity).
    pub fn create_user(
        &self,
        username: &str,
        display_name: &str,
        email: Option<&str>,
        password_hash: Option<&str>,
        source: &str,
        is_break_glass: bool,
    ) -> crate::Result<UserRow> {
        let username = validate_username(username)?;
        if !USER_SOURCES.contains(&source) {
            return Err(crate::RomaError(format!("invalid user source {source:?}")));
        }
        // users_password_local_only: an account from an identity provider must
        // not gain a second way in.
        let password_hash = if source == UserSourceLocal { password_hash } else { None };
        if is_break_glass && source != UserSourceLocal {
            return Err(crate::RomaError("the break-glass account must be a local user".into()));
        }
        if self.get_user_by_username(&username)?.is_some() {
            return Err(crate::RomaError("username already exists (users_username_key)".into()));
        }
        let now = now_iso();
        self.exec(
            "INSERT INTO users (username, display_name, email, password_hash, source, is_break_glass, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
            &[
                &username,
                &display_name,
                &email,
                &password_hash,
                &source,
                &(is_break_glass as i64),
                &now,
            ],
        )?;
        let id = self.last_id()?;
        self.get_user(id)?.ok_or_else(|| crate::RomaError("user row vanished after insert".into()))
    }

    /// GetUserByID (SELECT one by id).
    pub fn get_user(&self, id: i64) -> crate::Result<Option<UserRow>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&format!("SELECT {USER_COLS} FROM users WHERE id = ?1"))?;
            stmt.query_row(rusqlite::params![id], user_from_row).optional()
        })
    }

    /// GetUserByUsername — uniqueness is case-insensitive, so the lookup is too.
    pub fn get_user_by_username(&self, username: &str) -> crate::Result<Option<UserRow>> {
        self.with_conn(|conn| {
            let mut stmt =
                conn.prepare(&format!("SELECT {USER_COLS} FROM users WHERE lower(username) = lower(?1)"))?;
            stmt.query_row(rusqlite::params![username.trim()], user_from_row).optional()
        })
    }

    /// ListUsers with pagination (SELECT list, oldest first; limit <= 0 means
    /// the 200-row default).
    pub fn list_users(&self, limit: i64, offset: i64) -> crate::Result<Vec<UserRow>> {
        let limit = if limit <= 0 { 200 } else { limit };
        let offset = offset.max(0);
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {USER_COLS} FROM users ORDER BY id ASC LIMIT ?1 OFFSET ?2"
            ))?;
            let rows = stmt.query_map(rusqlite::params![limit, offset], user_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }

    /// UpdateUserMeta — whitelist-style UPDATE of the two editable fields
    /// (display_name, email); everything else goes through dedicated setters.
    pub fn set_user_profile(
        &self,
        id: i64,
        display_name: &str,
        email: Option<&str>,
    ) -> crate::Result<usize> {
        self.exec(
            "UPDATE users SET display_name = ?2, email = ?3, updated_at = ?4 WHERE id = ?1",
            &[&id, &display_name, &email, &now_iso()],
        )
    }

    /// SetUserPassword (whitelist: the hash column only). A non-local account
    /// must not gain a local password (users_password_local_only).
    pub fn set_user_password(&self, id: i64, password_hash: Option<&str>) -> crate::Result<usize> {
        let user = self
            .get_user(id)?
            .ok_or_else(|| crate::RomaError(format!("user {id} not found")))?;
        if password_hash.is_some() && user.source != UserSourceLocal {
            return Err(crate::RomaError(
                "only a local account can have a password (users_password_local_only)".into(),
            ));
        }
        self.exec(
            "UPDATE users SET password_hash = ?2, updated_at = ?3 WHERE id = ?1",
            &[&id, &password_hash, &now_iso()],
        )
    }

    /// DisableUser / re-enable (soft-disable: disabled_at set or cleared).
    pub fn set_user_disabled(&self, id: i64, disabled: bool) -> crate::Result<usize> {
        let now = now_iso();
        if disabled {
            self.exec(
                "UPDATE users SET disabled_at = ?2, updated_at = ?2 WHERE id = ?1 AND disabled_at IS NULL",
                &[&id, &now],
            )
        } else {
            self.exec(
                "UPDATE users SET disabled_at = NULL, updated_at = ?2 WHERE id = ?1",
                &[&id, &now],
            )
        }
    }

    /// TouchUserLogin stamps last_login_at (whitelist: that column only).
    pub fn touch_user_login(&self, id: i64) -> crate::Result<usize> {
        self.exec(
            "UPDATE users SET last_login_at = ?2, updated_at = ?2 WHERE id = ?1",
            &[&id, &now_iso()],
        )
    }

    /// DeleteUser removes the account; sessions and identities go with it
    /// (ON DELETE CASCADE). Hard delete — history tables must not reference
    /// users(id) with CASCADE (see the migration comment).
    pub fn delete_user(&self, id: i64) -> crate::Result<usize> {
        self.exec("DELETE FROM users WHERE id = ?1", &[&id])
    }

    /// LinkIdentity records a (provider_id, subject) -> user_id link; the
    /// unique constraint is the Go userUniqueViolation surface.
    pub fn link_identity(&self, user_id: i64, provider_id: &str, subject: &str) -> crate::Result<i64> {
        if provider_id.trim().is_empty() {
            return Err(crate::RomaError("provider_id must not be blank".into()));
        }
        if subject.trim().is_empty() {
            return Err(crate::RomaError("subject must not be blank".into()));
        }
        if self.get_user(user_id)?.is_none() {
            return Err(crate::RomaError(format!("user {user_id} not found")));
        }
        if self.get_user_by_identity(provider_id, subject)?.is_some() {
            return Err(crate::RomaError(
                "identity already linked (uq_user_identities_provider_subject)".into(),
            ));
        }
        self.exec(
            "INSERT INTO user_identities (user_id, provider_id, subject, created_at) VALUES (?1, ?2, ?3, ?4)",
            &[&user_id, &provider_id.trim(), &subject.trim(), &now_iso()],
        )?;
        self.last_id()
    }

    /// GetUserByIdentity — a login through a provider finds the user by
    /// (provider_id, subject) only, never by email or username.
    pub fn get_user_by_identity(&self, provider_id: &str, subject: &str) -> crate::Result<Option<UserRow>> {
        self.with_conn(|conn| {
            conn.query_row(
                // USER_COLS qualified: both sides of the join have an id.
                "SELECT u.id, u.username, u.display_name, u.email, u.password_hash, u.source,
                        u.is_break_glass, u.disabled_at, u.created_at, u.updated_at, u.last_login_at
                 FROM users u JOIN user_identities i ON i.user_id = u.id
                 WHERE i.provider_id = ?1 AND i.subject = ?2",
                rusqlite::params![provider_id.trim(), subject.trim()],
                user_from_row,
            )
            .optional()
        })
    }

    /// CreateSession records one issued session token (id = the token's jti).
    /// user_agent / client_ip are truncated to the octet limits the CHECK
    /// constraints enforce (user_sessions_user_agent_len / client_ip_len).
    pub fn create_session(
        &self,
        id: &str,
        user_id: i64,
        expires_at: &str,
        user_agent: &str,
        client_ip: &str,
    ) -> crate::Result<()> {
        if id.trim().is_empty() {
            return Err(crate::RomaError("session id must not be blank".into()));
        }
        if self.get_user(user_id)?.is_none() {
            return Err(crate::RomaError(format!("user {user_id} not found")));
        }
        let ua = trunc_utf8(user_agent, SessionUserAgentMax.max(0) as usize);
        let ip = trunc_utf8(client_ip, SessionClientIPMax.max(0) as usize);
        let now = now_iso();
        self.exec(
            "INSERT INTO user_sessions (id, user_id, created_at, expires_at, last_seen_at, user_agent, client_ip)
             VALUES (?1, ?2, ?3, ?4, ?3, ?5, ?6)",
            &[&id.trim(), &user_id, &now, &expires_at, &ua, &ip],
        )?;
        Ok(())
    }

    /// GetSession reads one token row plus the disabled flag of its user
    /// (a session is invalid when its user is disabled).
    pub fn get_session(&self, id: &str) -> crate::Result<Option<UserSessionRow>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT s.id, s.user_id, s.created_at, s.expires_at, s.last_seen_at, s.revoked_at,
                        s.user_agent, s.client_ip, u.disabled_at IS NOT NULL AS user_disabled
                 FROM user_sessions s JOIN users u ON u.id = s.user_id WHERE s.id = ?1",
                rusqlite::params![id.trim()],
                |r| {
                    Ok(UserSessionRow {
                        id: r.get("id")?,
                        user_id: r.get("user_id")?,
                        created_at: r.get::<_, Option<String>>("created_at")?.unwrap_or_default(),
                        expires_at: r.get::<_, Option<String>>("expires_at")?.unwrap_or_default(),
                        last_seen_at: r.get::<_, Option<String>>("last_seen_at")?.unwrap_or_default(),
                        revoked_at: r.get("revoked_at")?,
                        user_agent: r.get("user_agent")?,
                        client_ip: r.get("client_ip")?,
                        user_disabled: r.get::<_, i64>("user_disabled")? != 0,
                    })
                },
            )
            .optional()
        })
    }

    /// TouchSession refreshes last_seen_at (whitelist: that column).
    pub fn touch_session(&self, id: &str) -> crate::Result<usize> {
        self.exec(
            "UPDATE user_sessions SET last_seen_at = ?2 WHERE id = ?1",
            &[&id.trim(), &now_iso()],
        )
    }

    /// RevokeSession stamps revoked_at (kept until expiry so a revoked token
    /// stays recognised as revoked).
    pub fn revoke_session(&self, id: &str) -> crate::Result<usize> {
        self.exec(
            "UPDATE user_sessions SET revoked_at = ?2 WHERE id = ?1 AND revoked_at IS NULL",
            &[&id.trim(), &now_iso()],
        )
    }

    /// RevokeUserSessions revokes every still-active token of one account
    /// (the disable path calls this so disabled users are logged out).
    pub fn revoke_user_sessions(&self, user_id: i64) -> crate::Result<usize> {
        self.exec(
            "UPDATE user_sessions SET revoked_at = ?2 WHERE user_id = ?1 AND revoked_at IS NULL",
            &[&user_id, &now_iso()],
        )
    }

    /// DeleteExpiredSessions clears every token already past its expiry.
    pub fn delete_expired_sessions(&self) -> crate::Result<usize> {
        self.exec("DELETE FROM user_sessions WHERE expires_at < ?1", &[&now_iso()])
    }
}

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_lifecycle() {
        let s = Store::open_in_memory().unwrap();
        let u = s
            .create_user("alice", "Alice A", Some("a@example.com"), Some("bh1"), UserSourceLocal, false)
            .unwrap();
        assert!(u.id > 0);
        assert_eq!(u.source, UserSourceLocal);
        assert!(!u.doc()["disabled"].as_bool().unwrap());

        // case-insensitive uniqueness + lookup
        assert!(s.get_user_by_username("ALICE").unwrap().is_some());
        assert!(s.create_user("Alice", "", None, None, UserSourceLocal, false).is_err());

        // source whitelist + password/break-glass table rules
        assert!(s.create_user("svc", "", None, None, "kerberos", false).is_err());
        let oidc = s.create_user("oidc-user", "", None, None, UserSourceOIDC, false).unwrap();
        assert!(oidc.password_hash.is_none());
        assert!(s.set_user_password(oidc.id, Some("bh2")).is_err(), "non-local cannot gain a password");
        assert!(s.create_user("bg", "", Some("bg@x"), Some("bh3"), UserSourceOIDC, true).is_err());

        // list pagination
        assert_eq!(s.list_users(1, 0).unwrap().len(), 1);
        assert!(s.list_users(100, 0).unwrap().len() >= 2);

        // whitelist-style updates
        s.set_user_profile(u.id, "Alice B", Some("b@example.com")).unwrap();
        let u2 = s.get_user(u.id).unwrap().unwrap();
        assert_eq!(u2.display_name, "Alice B");
        assert_eq!(u2.email.as_deref(), Some("b@example.com"));
        s.set_user_password(u.id, Some("bh-new")).unwrap();
        assert_eq!(s.get_user(u.id).unwrap().unwrap().password_hash.as_deref(), Some("bh-new"));
        s.touch_user_login(u.id).unwrap();
        assert!(s.get_user(u.id).unwrap().unwrap().last_login_at.is_some());

        // soft-disable + re-enable
        assert_eq!(s.set_user_disabled(u.id, true).unwrap(), 1);
        assert!(s.get_user(u.id).unwrap().unwrap().disabled_at.is_some());
        assert_eq!(s.set_user_disabled(u.id, true).unwrap(), 0, "already disabled");
        s.set_user_disabled(u.id, false).unwrap();
        assert!(s.get_user(u.id).unwrap().unwrap().disabled_at.is_none());

        // delete cascades sessions + identities
        s.create_session("sess-del", u.id, "2999-01-01T00:00:00.000Z", "ua", "1.2.3.4").unwrap();
        s.link_identity(u.id, "oidc", "sub-del").unwrap();
        assert_eq!(s.delete_user(u.id).unwrap(), 1);
        assert!(s.get_user(u.id).unwrap().is_none());
        assert!(s.get_session("sess-del").unwrap().is_none());
        assert!(s.get_user_by_identity("oidc", "sub-del").unwrap().is_none());
    }

    #[test]
    fn sessions_and_identities() {
        let s = Store::open_in_memory().unwrap();
        let u = s.create_user("bob", "", None, Some("bh"), UserSourceLocal, false).unwrap();

        // sessions
        s.create_session("tok-1", u.id, "2999-01-01T00:00:00.000Z", "ua", "10.0.0.1").unwrap();
        let sess = s.get_session("tok-1").unwrap().unwrap();
        assert_eq!(sess.user_id, u.id);
        assert!(!sess.user_disabled);
        assert!(sess.valid_at(&now_iso()));
        s.touch_session("tok-1").unwrap();

        // a disabled user invalidates its sessions
        s.set_user_disabled(u.id, true).unwrap();
        assert!(!s.get_session("tok-1").unwrap().unwrap().valid_at(&now_iso()));
        s.set_user_disabled(u.id, false).unwrap();

        // revocation sticks
        s.revoke_session("tok-1").unwrap();
        let revoked = s.get_session("tok-1").unwrap().unwrap();
        assert!(revoked.revoked_at.is_some());
        assert!(!revoked.valid_at(&now_iso()));
        assert_eq!(s.revoke_session("tok-1").unwrap(), 0, "already revoked");

        // bulk revoke + expiry sweep
        s.create_session("tok-2", u.id, "2999-01-01T00:00:00.000Z", "", "").unwrap();
        s.create_session("tok-3", u.id, "2000-01-01T00:00:00.000Z", "", "").unwrap();
        assert_eq!(s.revoke_user_sessions(u.id).unwrap(), 2, "tok-1 stays revoked");
        assert!(s.delete_expired_sessions().unwrap() >= 1, "expired tok-3 goes");
        assert!(s.get_session("tok-3").unwrap().is_none());
        assert!(s.get_session("tok-2").unwrap().is_some(), "live sessions survive the sweep");

        // identities
        s.link_identity(u.id, "saml", "NameID-1").unwrap();
        let found = s.get_user_by_identity("saml", "NameID-1").unwrap().unwrap();
        assert_eq!(found.id, u.id);
        assert!(s.get_user_by_identity("saml", "nope").unwrap().is_none());
        assert!(s.link_identity(u.id, "saml", "NameID-1").is_err(), "unique (provider, subject)");
        assert!(s.link_identity(424_242, "saml", "NameID-2").is_err(), "unknown user");
    }

    #[test]
    fn username_rules() {
        assert!(validate_username("alice_1.ok").is_ok());
        assert!(validate_username("").is_err());
        assert!(validate_username("   ").is_err());
        assert!(validate_username("-lead").is_err());
        assert!(validate_username("trail-").is_err());
        assert!(validate_username("sp ace").is_err());
        assert!(validate_username("ctrl\u{0007}").is_err());
        let long = "a".repeat(UsernameMaxChars as usize + 1);
        assert!(validate_username(&long).is_err());
    }
}
