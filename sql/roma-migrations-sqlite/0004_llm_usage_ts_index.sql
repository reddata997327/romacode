-- Converted from db/migrations/0004_llm_usage_ts_index.sql
CREATE INDEX IF NOT EXISTS idx_llm_usage_ts ON llm_usage (ts);
