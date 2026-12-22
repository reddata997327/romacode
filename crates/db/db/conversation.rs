// Ported from `db/conversation.go` (Go conversation CRUD; live subset).
// STATUS: real implementation.
//! Conversations: the human-facing chat sessions with the main agent.

use crate::db::db::Store;
use crate::db::store::Conversation;
use crate::db::util::now_iso;
use rusqlite::{OptionalExtension, Row};

fn conv_from_row(r: &Row) -> rusqlite::Result<Conversation> {
    Ok(Conversation {
        id: r.get("id")?,
        agent_key: r.get::<_, Option<String>>("agent_key")?.unwrap_or_default(),
        title: r.get::<_, Option<String>>("title")?.unwrap_or_default(),
        task_id: None, // conversations link via conversation_activities; kept simple
        created_at: r.get::<_, Option<String>>("created_at")?.unwrap_or_default(),
        updated_at: r.get::<_, Option<String>>("updated_at")?.unwrap_or_default(),
    })
}

impl Store {
    pub fn create_conversation(&self, agent_key: &str, title: &str) -> crate::Result<i64> {
        let now = now_iso();
        self.exec(
            "INSERT INTO conversations (agent_key, title, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
            &[&agent_key, &title, &now],
        )?;
        self.last_id()
    }

    pub fn list_conversations(&self, limit: i64) -> crate::Result<Vec<Conversation>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, agent_key, title, created_at, updated_at FROM conversations ORDER BY updated_at DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(rusqlite::params![limit], conv_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }

    pub fn get_conversation(&self, id: i64) -> crate::Result<Option<Conversation>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, agent_key, title, created_at, updated_at FROM conversations WHERE id = ?1",
            )?;
            stmt.query_row(rusqlite::params![id], conv_from_row).optional().map_err(|e| e.into())
        })
    }

    /// AppendChatMessage stores one human/assistant exchange in
    /// conversation_activities (worker=role, kind='text', summary=content).
    pub fn append_chat_message(&self, conversation_id: i64, role: &str, text: &str) -> crate::Result<i64> {
        self.exec(
            "INSERT INTO conversation_activities (conversation_id, worker, kind, summary) VALUES (?1, ?2, 'text', ?3)",
            &[&conversation_id, &role, &text],
        )?;
        self.exec(
            "UPDATE conversations SET updated_at = ?2 WHERE id = ?1",
            &[&conversation_id, &now_iso()],
        )?;
        self.last_id()
    }

    /// ChatHistory returns (role, text, created_at) in order.
    pub fn chat_history(&self, conversation_id: i64, limit: i64) -> crate::Result<Vec<(String, String, String)>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT COALESCE(worker,''), COALESCE(summary,''), COALESCE(created_at,'') FROM conversation_activities
                 WHERE conversation_id = ?1 ORDER BY id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(rusqlite::params![conversation_id, limit], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
            })?;
            let mut out: Vec<(String, String, String)> = rows.filter_map(|r| r.ok()).collect();
            out.reverse();
            Ok(out)
        })
    }

    pub fn delete_conversation(&self, id: i64) -> crate::Result<usize> {
        self.exec("DELETE FROM conversations WHERE id = ?1", &[&id])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversation_roundtrip() {
        let s = crate::db::db::Store::open_in_memory().unwrap();
        let id = s.create_conversation("mainagent", "probe").unwrap();
        s.append_chat_message(id, "human", "ping").unwrap();
        s.append_chat_message(id, "assistant", "pong").unwrap();
        let h = s.chat_history(id, 10).unwrap();
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].0, "human");
        assert_eq!(h[1].1, "pong");
    }
}
