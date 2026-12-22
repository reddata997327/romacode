-- Converted from db/migrations/0023_task_scope_operator_approval.sql
ALTER TABLE task_scope ADD COLUMN approved_by_operator INTEGER NOT NULL DEFAULT FALSE;
