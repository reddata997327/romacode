-- Converted from db/migrations/0024_task_scope_egress.sql
CREATE TABLE IF NOT EXISTS task_scope_egress (
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('domain','cidr')),
    value TEXT NOT NULL,
    company_id INTEGER REFERENCES companies(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (task_id, kind, value)
);

CREATE INDEX IF NOT EXISTS idx_task_scope_egress_company ON task_scope_egress (company_id);
