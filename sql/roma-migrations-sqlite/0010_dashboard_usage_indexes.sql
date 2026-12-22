-- Converted from db/migrations/0010_dashboard_usage_indexes.sql
CREATE INDEX IF NOT EXISTS idx_act_result_created ON activity (created_at) WHERE kind = 'result';

CREATE INDEX IF NOT EXISTS idx_conv_act_result ON conversation_activities (conversation_id) WHERE kind = 'result';

CREATE INDEX IF NOT EXISTS idx_llm_usage_judge_ts ON llm_usage (ts) WHERE worker = 'judge';
