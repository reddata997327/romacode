-- Converted from db/migrations/0005_traffic_rewrite_rules.sql
CREATE TABLE IF NOT EXISTS traffic_rewrite_rules (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT false,
    phase TEXT NOT NULL CHECK (phase IN ('request', 'response')),
    priority INTEGER NOT NULL DEFAULT 0,
    matchers TEXT NOT NULL,
    actions TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
