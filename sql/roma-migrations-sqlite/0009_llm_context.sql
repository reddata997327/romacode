-- Converted from db/migrations/0009_llm_context.sql
CREATE TABLE IF NOT EXISTS llm_context (
    id INTEGER PRIMARY KEY,
    ts TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    task_id TEXT,
    worker TEXT,
    model TEXT,
    profile TEXT,
    tool_count INTEGER NOT NULL DEFAULT 0,
    message_count INTEGER NOT NULL DEFAULT 0,
    system_static_bytes INTEGER NOT NULL DEFAULT 0,
    system_dynamic_bytes INTEGER NOT NULL DEFAULT 0,
    tools_bytes INTEGER NOT NULL DEFAULT 0,
    messages_user_bytes INTEGER NOT NULL DEFAULT 0,
    messages_assistant_bytes INTEGER NOT NULL DEFAULT 0,
    messages_other_bytes INTEGER NOT NULL DEFAULT 0,
    tool_result_bytes INTEGER NOT NULL DEFAULT 0,
    last_message_bytes INTEGER NOT NULL DEFAULT 0,
    input_tokens INTEGER NOT NULL DEFAULT 0,
    output_tokens INTEGER NOT NULL DEFAULT 0,
    cache_read INTEGER NOT NULL DEFAULT 0,
    cache_write INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'ok'
);

CREATE INDEX IF NOT EXISTS idx_llm_context_ts ON llm_context (ts);

CREATE INDEX IF NOT EXISTS idx_llm_context_task ON llm_context (task_id);

CREATE INDEX IF NOT EXISTS idx_llm_context_worker_model ON llm_context (worker, model);
