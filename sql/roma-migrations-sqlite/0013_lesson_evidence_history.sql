-- Converted from db/migrations/0013_lesson_evidence_history.sql
ALTER TABLE rsi_lesson_evidence ADD COLUMN id INTEGER;

CREATE UNIQUE INDEX IF NOT EXISTS uq_rsi_lesson_evidence_live ON rsi_lesson_evidence (lesson_id, source_kind, source_id) WHERE withdrawn_at IS NULL;
