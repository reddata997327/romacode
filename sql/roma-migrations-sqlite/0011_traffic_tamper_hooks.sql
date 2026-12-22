-- Converted from db/migrations/0011_traffic_tamper_hooks.sql
CREATE TABLE IF NOT EXISTS traffic_tamper_hooks (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT false,
    phase TEXT NOT NULL CHECK (phase IN ('request', 'response')),
    priority INTEGER NOT NULL DEFAULT 0,
    matchers TEXT NOT NULL DEFAULT '[]',
    source TEXT NOT NULL,
    source_sha256 TEXT NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    note TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE IF NOT EXISTS traffic_tamper_hook_versions (
    id INTEGER PRIMARY KEY,
    hook_id INTEGER NOT NULL REFERENCES traffic_tamper_hooks(id) ON DELETE CASCADE,
    version INTEGER NOT NULL,
    name TEXT NOT NULL,
    phase TEXT NOT NULL CHECK (phase IN ('request', 'response')),
    priority INTEGER NOT NULL DEFAULT 0,
    matchers TEXT NOT NULL DEFAULT '[]',
    source TEXT NOT NULL,
    source_sha256 TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE (hook_id, version)
);

CREATE INDEX IF NOT EXISTS idx_tamper_hook_versions_hook ON traffic_tamper_hook_versions (hook_id, version DESC);
