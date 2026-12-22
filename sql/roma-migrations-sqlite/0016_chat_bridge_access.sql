-- Converted from db/migrations/0016_chat_bridge_access.sql
ALTER TABLE chat_bridges ADD COLUMN allowed_users TEXT NOT NULL DEFAULT '';

CREATE TABLE IF NOT EXISTS chat_bridge_chats (
    kind TEXT NOT NULL REFERENCES chat_bridges(kind) ON DELETE CASCADE,
    chat_id TEXT NOT NULL,
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (kind, chat_id)
);

CREATE INDEX IF NOT EXISTS chat_bridge_chats_task_idx ON chat_bridge_chats (task_id);
