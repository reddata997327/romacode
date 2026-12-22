-- Converted from db/migrations/0003_task_scope_icp_index.sql
CREATE INDEX IF NOT EXISTS idx_ts_icp ON task_scope (value) WHERE kind = 'icp';
