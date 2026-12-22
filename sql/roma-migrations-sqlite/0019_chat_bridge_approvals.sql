-- Converted from db/migrations/0019_chat_bridge_approvals.sql
CREATE TABLE IF NOT EXISTS chat_bridge_approvals (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL REFERENCES chat_bridges(kind) ON DELETE CASCADE,
    chat_id TEXT NOT NULL,
    pending_id INTEGER NOT NULL REFERENCES intercept_pending(id) ON DELETE CASCADE,
    nonce_hash TEXT NOT NULL UNIQUE,
    message_id TEXT NOT NULL DEFAULT '',
    message_text TEXT NOT NULL DEFAULT '',
    expires_at TEXT NOT NULL,
    closed_at TEXT,
    closed_by TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE (kind, chat_id, pending_id)
);

CREATE INDEX IF NOT EXISTS chat_bridge_approvals_open_idx ON chat_bridge_approvals (kind) WHERE closed_at IS NULL;

ALTER TABLE chat_bridge_chats ADD COLUMN chat_type TEXT NOT NULL DEFAULT '';
