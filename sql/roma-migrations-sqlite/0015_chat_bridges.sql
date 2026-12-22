-- Converted from db/migrations/0015_chat_bridges.sql
CREATE TABLE IF NOT EXISTS chat_bridges (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL UNIQUE,
    enabled INTEGER NOT NULL DEFAULT false,
    config TEXT NOT NULL DEFAULT '[]',
    allowed_chats TEXT NOT NULL DEFAULT '',
    poll_offset INTEGER NOT NULL DEFAULT 0,
    config_version INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
