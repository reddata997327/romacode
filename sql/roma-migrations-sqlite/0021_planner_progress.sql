-- Converted from db/migrations/0021_planner_progress.sql
CREATE TABLE IF NOT EXISTS planner_progress (
    exploration_id INTEGER PRIMARY KEY REFERENCES explorations(id) ON DELETE CASCADE,
    state TEXT NOT NULL CHECK(state IN ('active','waiting','stalled','needs_attention','retrying')),
    reason TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    failures INTEGER NOT NULL DEFAULT 0,
    next_check_at TEXT,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
