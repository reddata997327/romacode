-- Converted from db/migrations/0007_finding_report_state.sql
ALTER TABLE findings ADD COLUMN report_state TEXT NOT NULL DEFAULT 'none';

CREATE INDEX IF NOT EXISTS idx_findings_report_state ON findings (report_state, created_at DESC);
