-- Converted from db/migrations/0027_intercept_pending_summary.sql
CREATE INDEX IF NOT EXISTS idx_intercept_pending_task_agent ON intercept_pending (task_id, agent_name) WHERE status = 'pending';
