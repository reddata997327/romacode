-- Converted from db/migrations/0006_activity_outbox.sql
CREATE TABLE IF NOT EXISTS activity_outbox (
    id INTEGER PRIMARY KEY,
    exploration_id INTEGER NOT NULL,
    payload TEXT NOT NULL,
    last_error TEXT,
    attempts INT NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS activity_outbox_exploration_idx ON activity_outbox (exploration_id, id);
