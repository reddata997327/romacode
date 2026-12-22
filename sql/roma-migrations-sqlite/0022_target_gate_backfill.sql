-- Converted from db/migrations/0022_target_gate_backfill.sql
ALTER TABLE tasks ADD COLUMN target_gate_opt_out INTEGER NOT NULL DEFAULT FALSE;
