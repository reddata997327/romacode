// Ported from `db/llmhealth.go` (Go LLM profile health persistence).
// STATUS: real implementation.
//! llm_profile_health rows: consecutive failures, circuit-open trips, cooldown.

use crate::db::db::Store;
use crate::db::util::now_iso;

#[derive(Debug, Clone, Default)]
pub struct ProfileHealth {
    pub profile_id: i64,
    pub fails: i64,
    pub trips: i64,
    pub open_until: Option<String>,
    pub last_error: String,
    pub last_at: String,
}

impl Store {
    pub fn get_profile_health(&self, profile_id: i64) -> crate::Result<ProfileHealth> {
        self.with_conn(|c| {
            c.query_row(
                "SELECT profile_id, fails, trips, open_until, last_error, last_at
                 FROM llm_profile_health WHERE profile_id = ?1",
                rusqlite::params![profile_id],
                |r| {
                    Ok(ProfileHealth {
                        profile_id: r.get(0)?,
                        fails: r.get(1)?,
                        trips: r.get(2)?,
                        open_until: r.get(3)?,
                        last_error: r.get(4)?,
                        last_at: r.get(5)?,
                    })
                },
            )
        })
        .or_else(|_| Ok(ProfileHealth { profile_id, ..Default::default() }))
    }

    /// RecordProfileFailure bumps the fail counter; after `threshold`
    /// consecutive failures the circuit opens for `cooldown_sec`.
    pub fn record_profile_failure(&self, profile_id: i64, err: &str, threshold: i64, cooldown_sec: i64) -> crate::Result<ProfileHealth> {
        self.exec(
            "INSERT INTO llm_profile_health (profile_id, fails, trips, last_error, last_at)
             VALUES (?1, 1, 0, ?2, ?3)
             ON CONFLICT(profile_id) DO UPDATE SET fails = fails + 1, last_error = excluded.last_error, last_at = excluded.last_at",
            &[&profile_id, &err, &now_iso()],
        )?;
        let h = self.get_profile_health(profile_id)?;
        if h.fails >= threshold {
            let open_until = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64 + cooldown_sec)
                .unwrap_or(0);
            let (y, mo, d, hh, mi, ss) = crate::db::util::civil_from_unix(open_until);
            let stamp = format!("{y:04}-{mo:02}-{d:02}T{hh:02}:{mi:02}:{ss:02}Z");
            self.exec(
                "UPDATE llm_profile_health SET trips = trips + 1, open_until = ?2 WHERE profile_id = ?1",
                &[&profile_id, &stamp],
            )?;
            return self.get_profile_health(profile_id);
        }
        Ok(h)
    }

    /// RecordProfileSuccess resets the fail counter and closes the circuit.
    pub fn record_profile_success(&self, profile_id: i64) -> crate::Result<()> {
        self.exec(
            "INSERT INTO llm_profile_health (profile_id, fails, last_at) VALUES (?1, 0, ?2)
             ON CONFLICT(profile_id) DO UPDATE SET fails = 0, open_until = NULL, last_at = excluded.last_at",
            &[&profile_id, &now_iso()],
        )?;
        Ok(())
    }

    /// ProfileOpen reports whether the circuit is currently open.
    pub fn profile_open(&self, profile_id: i64) -> crate::Result<bool> {
        let h = self.get_profile_health(profile_id)?;
        let Some(open_until) = h.open_until else { return Ok(false) };
        Ok(open_until.as_str() > now_iso().as_str())
    }

    pub fn list_profile_health(&self) -> crate::Result<Vec<ProfileHealth>> {
        self.with_conn(|c| {
            let mut stmt = c.prepare(
                "SELECT profile_id, fails, trips, open_until, last_error, last_at FROM llm_profile_health ORDER BY profile_id",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(ProfileHealth {
                    profile_id: r.get(0)?,
                    fails: r.get(1)?,
                    trips: r.get(2)?,
                    open_until: r.get(3)?,
                    last_error: r.get(4)?,
                    last_at: r.get(5)?,
                })
            })?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn health_circuit() {
        let s = crate::db::db::Store::open_in_memory().unwrap();
        s.exec("INSERT INTO llm_profiles (id, name, format, model) VALUES (7, 'p', 'openai', 'm')", &[]).unwrap();
        assert!(!s.profile_open(7).unwrap());
        for _ in 0..2 { s.record_profile_failure(7, "e", 3, 3600).unwrap(); }
        assert!(!s.profile_open(7).unwrap(), "below threshold");
        s.record_profile_failure(7, "e", 3, 3600).unwrap();
        assert!(s.profile_open(7).unwrap(), "circuit opens at threshold");
        s.record_profile_success(7).unwrap();
        assert!(!s.profile_open(7).unwrap());
    }
}
