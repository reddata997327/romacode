-- Roma SQLite schema (auto-converted from db/schema.postgres.sql)
-- The PostgreSQL DDL is preserved unchanged in db/schema.postgres.sql.
-- Conversion: types mapped (BIGSERIAL->INTEGER, TIMESTAMPTZ->TEXT, JSONB->TEXT,
-- arrays->JSON TEXT), plpgsql functions/triggers dropped, expression indexes skipped.

PRAGMA journal_mode=WAL;
PRAGMA foreign_keys=ON;

CREATE TABLE IF NOT EXISTS companies (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    nkey TEXT NOT NULL UNIQUE,
    logo TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_companies_nkey ON companies (nkey);

CREATE TABLE IF NOT EXISTS assets (
    id INTEGER PRIMARY KEY,
    type TEXT NOT NULL CHECK (type IN (
                        'root_domain','ip','subdomain','app','service','endpoint'
                    )),
    company_id INTEGER REFERENCES companies(id) ON DELETE SET NULL,
    company_source TEXT NOT NULL DEFAULT 'explicit'
                    CHECK (company_source IN ('explicit','scope')),
    task_ids TEXT NOT NULL DEFAULT '[]',
    domain TEXT,
    root_domain TEXT,
    ip TEXT,
    c_segment TEXT,
    port INTEGER CHECK (port BETWEEN 1 AND 65535),
    icp TEXT,
    bound_domains TEXT  NOT NULL DEFAULT '[]',
    open_ports TEXT NOT NULL DEFAULT '[]',
    record_type TEXT,
    record_value TEXT,
    bundle_id TEXT,
    app_name TEXT,
    category TEXT,
    app_description TEXT,
    app_icp TEXT,
    url TEXT,
    service_type TEXT CHECK (service_type IN ('http','other')),
    service_name TEXT,
    favicon_mmh3 TEXT,
    status_code INTEGER,
    content_length INTEGER,
    page_title TEXT,
    technologies TEXT  NOT NULL DEFAULT '[]',
    auth TEXT NOT NULL DEFAULT '[]',
    method TEXT,
    params TEXT NOT NULL DEFAULT '[]',
    extra TEXT   NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    last_seen TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_av2_root_domain ON assets (domain) WHERE type = 'root_domain';

CREATE UNIQUE INDEX IF NOT EXISTS uq_av2_ip ON assets (ip) WHERE type = 'ip';

CREATE UNIQUE INDEX IF NOT EXISTS uq_av2_subdomain ON assets (domain, COALESCE(record_type,'')) WHERE type = 'subdomain';

CREATE UNIQUE INDEX IF NOT EXISTS uq_av2_app_bundle ON assets (bundle_id) WHERE type = 'app' AND bundle_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uq_av2_app_name ON assets (app_name) WHERE type = 'app' AND bundle_id IS NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uq_av2_service_http ON assets (url) WHERE type = 'service' AND service_type = 'http';

CREATE UNIQUE INDEX IF NOT EXISTS uq_av2_service_other ON assets (COALESCE(domain,''), COALESCE(ip,''), port, service_name) WHERE type = 'service' AND service_type = 'other';

CREATE UNIQUE INDEX IF NOT EXISTS uq_av2_endpoint ON assets (url, method) WHERE type = 'endpoint';

CREATE INDEX IF NOT EXISTS idx_av2_company ON assets (company_id) WHERE company_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_av2_company_type ON assets (company_id, type) WHERE company_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_av2_domain ON assets (domain) WHERE domain IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_av2_root_domain ON assets (root_domain) WHERE root_domain IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_av2_ip ON assets (ip) WHERE ip IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_av2_last_seen ON assets (last_seen DESC);

CREATE INDEX IF NOT EXISTS idx_av2_type_seen ON assets (type, last_seen DESC);

ALTER TABLE assets ADD COLUMN company_source TEXT;

CREATE TABLE IF NOT EXISTS company_scope (
    id INTEGER PRIMARY KEY,
    company_id INTEGER NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('domain','ip','cidr','icp','keyword')),
    domain TEXT,
    net TEXT,
    value TEXT,
    raw TEXT NOT NULL,
    reason TEXT,
    approved_by_operator INTEGER NOT NULL DEFAULT FALSE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    CONSTRAINT uq_sv2_domain UNIQUE (company_id, domain),
    CONSTRAINT uq_sv2_net    UNIQUE (company_id, net),
    CONSTRAINT ck_company_scope_payload CHECK (
        (kind = 'domain' AND domain IS NOT NULL AND net IS NULL AND value IS NULL)
        OR (kind IN ('ip','cidr') AND domain IS NULL AND net IS NOT NULL AND value IS NULL)
        OR (kind IN ('icp','keyword') AND domain IS NULL AND net IS NULL AND value IS NOT NULL)
    )
);

ALTER TABLE company_scope ADD COLUMN value TEXT;

CREATE INDEX IF NOT EXISTS idx_sv2_domain ON company_scope (domain) WHERE kind = 'domain';

CREATE UNIQUE INDEX IF NOT EXISTS uq_sv2_value ON company_scope (company_id, kind, value) WHERE kind IN ('icp','keyword');

CREATE INDEX IF NOT EXISTS idx_sv2_icp ON company_scope (value) WHERE kind = 'icp';

CREATE INDEX IF NOT EXISTS idx_sv2_company ON company_scope (company_id);

CREATE TABLE IF NOT EXISTS explorations (
    id INTEGER PRIMARY KEY,
    description TEXT,
    goal TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open'
                  CHECK (status IN ('open','achieved','failed')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

ALTER TABLE explorations ADD COLUMN round_no INTEGER NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS exploration_nodes (
    id INTEGER PRIMARY KEY,
    exploration_id INTEGER NOT NULL REFERENCES explorations(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    payload TEXT NOT NULL DEFAULT '[]',
    priority INT  NOT NULL DEFAULT 0,
    state TEXT NOT NULL DEFAULT 'open',
    origin TEXT,
    owner TEXT,
    blocked_reason TEXT,
    delete_reason TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    completed_at TEXT
);

ALTER TABLE exploration_nodes ADD COLUMN blocked_reason TEXT;

ALTER TABLE exploration_nodes ADD COLUMN delete_reason TEXT;

ALTER TABLE exploration_nodes ADD COLUMN content_version  INT    NOT NULL DEFAULT 0;

ALTER TABLE exploration_nodes ADD COLUMN cold_since_round INTEGER;

ALTER TABLE exploration_nodes ADD COLUMN last_heartbeat_at TEXT;

ALTER TABLE exploration_nodes ADD COLUMN unclaim_token     TEXT;

CREATE INDEX IF NOT EXISTS idx_expnodes_part ON exploration_nodes (exploration_id, kind);

CREATE INDEX IF NOT EXISTS idx_expnodes_frontier ON exploration_nodes (exploration_id, priority DESC) WHERE kind='intent' AND state='open';

CREATE TABLE IF NOT EXISTS exploration_edges (
    exploration_id INTEGER NOT NULL REFERENCES explorations(id) ON DELETE CASCADE,
    src_id INTEGER NOT NULL REFERENCES exploration_nodes(id) ON DELETE CASCADE,
    dst_id INTEGER NOT NULL REFERENCES exploration_nodes(id) ON DELETE CASCADE,
    rel TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (exploration_id, src_id, rel, dst_id),
    CONSTRAINT ck_edge_noself CHECK (src_id <> dst_id),
    CONSTRAINT ck_edge_rel CHECK (rel IN ('spawns','derived_from','yields','proves','covers'))
);

CREATE INDEX IF NOT EXISTS idx_expedges_src ON exploration_edges (src_id, rel);

CREATE INDEX IF NOT EXISTS idx_expedges_dst ON exploration_edges (dst_id, rel);

CREATE TABLE IF NOT EXISTS exploration_anchors (
    node_id INTEGER NOT NULL REFERENCES exploration_nodes(id) ON DELETE CASCADE,
    asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    PRIMARY KEY (node_id, asset_id)
);

CREATE INDEX IF NOT EXISTS idx_anchor_asset ON exploration_anchors (asset_id);

CREATE TABLE IF NOT EXISTS task_constraints (
    id INTEGER PRIMARY KEY,
    exploration_id INTEGER NOT NULL REFERENCES explorations(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('allow','deny')),
    text TEXT NOT NULL,
    origin TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_task_constraints_exp ON task_constraints (exploration_id);

CREATE TABLE IF NOT EXISTS activity (
    id INTEGER PRIMARY KEY,
    exploration_id INTEGER NOT NULL REFERENCES explorations(id) ON DELETE CASCADE,
    node_id INTEGER REFERENCES exploration_nodes(id) ON DELETE SET NULL,
    worker TEXT,
    kind TEXT,
    tool TEXT,
    tool_use_id TEXT,
    is_error INTEGER NOT NULL DEFAULT false,
    summary TEXT,
    detail TEXT,
    metadata TEXT NOT NULL DEFAULT '[]',
    input_tokens INTEGER,
    output_tokens INTEGER,
    cache_read_tokens INTEGER,
    cache_write_tokens INTEGER,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

ALTER TABLE activity ADD COLUMN metadata TEXT NOT NULL DEFAULT '[]';

ALTER TABLE activity ADD COLUMN main_seg INTEGER;

CREATE INDEX IF NOT EXISTS idx_act_node ON activity (exploration_id, node_id, id);

CREATE INDEX IF NOT EXISTS idx_act_since ON activity (exploration_id, id);

CREATE INDEX IF NOT EXISTS idx_act_tool_call ON activity (exploration_id, tool_use_id, id) WHERE kind IN ('tool_use', 'tool_result');

CREATE INDEX IF NOT EXISTS idx_act_worker ON activity (exploration_id, worker, id);

CREATE INDEX IF NOT EXISTS idx_act_main_seg ON activity (exploration_id, main_seg, id) WHERE worker='mainagent';

CREATE INDEX IF NOT EXISTS idx_act_result_usage ON activity (exploration_id) WHERE kind='result';

CREATE INDEX IF NOT EXISTS idx_act_latest ON activity (exploration_id, created_at DESC);

CREATE TABLE IF NOT EXISTS main_sessions (
    exploration_id INTEGER NOT NULL REFERENCES explorations(id) ON DELETE CASCADE,
    seq INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (exploration_id, seq)
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE IF NOT EXISTS llm_profiles (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    format TEXT NOT NULL CHECK (format IN ('openai','anthropic','openai-responses','ollama','bedrock-gateway')),
    base_url TEXT,
    proxy TEXT,
    model TEXT NOT NULL,
    api_key TEXT,
    api_key_hint TEXT,
    rate_per_second REAL NOT NULL DEFAULT 0,
    rate_per_minute REAL NOT NULL DEFAULT 0,
    context_window_k INTEGER NOT NULL DEFAULT 0,
    reasoning_effort TEXT NOT NULL DEFAULT '',
    thinking_type TEXT NOT NULL DEFAULT '',
    is_default INTEGER NOT NULL DEFAULT false,
    priority INTEGER NOT NULL DEFAULT 0,
    pool_exclude INTEGER NOT NULL DEFAULT false,
    streaming INTEGER NOT NULL DEFAULT true,
    max_tokens INTEGER NOT NULL DEFAULT 0,
    max_tokens_field TEXT NOT NULL DEFAULT '',
    session_header_key TEXT NOT NULL DEFAULT '',
    user_agent TEXT NOT NULL DEFAULT '',
    custom_headers TEXT NOT NULL DEFAULT '',
    retry_connect_attempts INTEGER NOT NULL DEFAULT 0,
    retry_connect_interval_ms INTEGER NOT NULL DEFAULT 0,
    retry_empty_attempts INTEGER NOT NULL DEFAULT 0,
    retry_empty_interval_ms INTEGER NOT NULL DEFAULT 0,
    retry_stream_attempts INTEGER NOT NULL DEFAULT 0,
    retry_stream_interval_ms INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_llm_one_default ON llm_profiles (is_default) WHERE is_default;

ALTER TABLE llm_profiles ADD COLUMN priority     INTEGER NOT NULL DEFAULT 0;

ALTER TABLE llm_profiles ADD COLUMN pool_exclude INTEGER NOT NULL DEFAULT false;

ALTER TABLE llm_profiles ADD COLUMN streaming    INTEGER NOT NULL DEFAULT true;

ALTER TABLE llm_profiles ADD COLUMN max_tokens       INTEGER NOT NULL DEFAULT 0;

ALTER TABLE llm_profiles ADD COLUMN max_tokens_field TEXT    NOT NULL DEFAULT '';

ALTER TABLE llm_profiles ADD COLUMN session_header_key TEXT NOT NULL DEFAULT '';

ALTER TABLE llm_profiles ADD COLUMN user_agent TEXT NOT NULL DEFAULT '';

ALTER TABLE llm_profiles ADD COLUMN custom_headers TEXT NOT NULL DEFAULT '';

ALTER TABLE llm_profiles ADD COLUMN retry_connect_attempts    INTEGER NOT NULL DEFAULT 0;

ALTER TABLE llm_profiles ADD COLUMN retry_connect_interval_ms INTEGER NOT NULL DEFAULT 0;

ALTER TABLE llm_profiles ADD COLUMN retry_empty_attempts      INTEGER NOT NULL DEFAULT 0;

ALTER TABLE llm_profiles ADD COLUMN retry_empty_interval_ms   INTEGER NOT NULL DEFAULT 0;

ALTER TABLE llm_profiles ADD COLUMN retry_stream_attempts     INTEGER NOT NULL DEFAULT 0;

ALTER TABLE llm_profiles ADD COLUMN retry_stream_interval_ms  INTEGER NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS llm_profile_health (
    profile_id INTEGER PRIMARY KEY REFERENCES llm_profiles(id) ON DELETE CASCADE,
    fails INTEGER NOT NULL DEFAULT 0,
    trips INTEGER NOT NULL DEFAULT 0,
    open_until TEXT,
    last_error TEXT NOT NULL DEFAULT '',
    last_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE IF NOT EXISTS task_categories (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    nkey TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_task_categories_name ON task_categories (name, id);

CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL DEFAULT '',
    category_id INTEGER REFERENCES task_categories(id) ON DELETE SET NULL,
    description TEXT NOT NULL,
    goal TEXT NOT NULL,
    exploration_id INTEGER NOT NULL UNIQUE
                     REFERENCES explorations(id) ON DELETE RESTRICT,
    status TEXT NOT NULL DEFAULT 'created'
                     CHECK (status IN ('created','running','paused','done','failed','timeout')),
    paused INTEGER NOT NULL DEFAULT false,
    queued INTEGER NOT NULL DEFAULT false,
    queued_at TEXT,
    queue_mode TEXT NOT NULL DEFAULT '',
    llm_profile_id INTEGER REFERENCES llm_profiles(id) ON DELETE SET NULL,
    active_llm_profile_id INTEGER REFERENCES llm_profiles(id) ON DELETE SET NULL,
    llm_chain_revision INTEGER NOT NULL DEFAULT 0,
    llm_rotate INTEGER NOT NULL DEFAULT false,
    company_id INTEGER REFERENCES companies(id) ON DELETE SET NULL,
    parent_ref TEXT,
    timeout_seconds INTEGER NOT NULL DEFAULT 0,
    plan_heartbeat_seconds INTEGER NOT NULL DEFAULT 300,
    plan_quiet_mode INTEGER NOT NULL DEFAULT true,
    coverage_enabled INTEGER NOT NULL DEFAULT true,
    pinned_at TEXT,
    first_run_at TEXT,
    deadline_at TEXT,
    archived_at TEXT,
    deleted_at TEXT,
    completed_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_tasks_alive ON tasks (created_at DESC) WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks (status) WHERE deleted_at IS NULL;

ALTER TABLE tasks ADD COLUMN plan_heartbeat_seconds INTEGER NOT NULL DEFAULT 300;

ALTER TABLE tasks ADD COLUMN plan_quiet_mode INTEGER NOT NULL DEFAULT true;

ALTER TABLE tasks ADD COLUMN target_gate INTEGER NOT NULL DEFAULT false;

ALTER TABLE tasks ADD COLUMN target_gate_opt_out INTEGER NOT NULL DEFAULT false;

ALTER TABLE tasks ADD COLUMN llm_rotate INTEGER NOT NULL DEFAULT false;

ALTER TABLE tasks ADD COLUMN queued INTEGER NOT NULL DEFAULT false;

ALTER TABLE tasks ADD COLUMN coverage_enabled INTEGER NOT NULL DEFAULT true;

ALTER TABLE tasks ADD COLUMN queued_at TEXT;

ALTER TABLE tasks ADD COLUMN queue_mode TEXT NOT NULL DEFAULT '';

ALTER TABLE tasks ADD COLUMN paused_at TEXT;

ALTER TABLE tasks ADD COLUMN name TEXT NOT NULL DEFAULT '';

ALTER TABLE tasks ADD COLUMN pinned_at TEXT;

ALTER TABLE tasks ADD COLUMN llm_chain_revision INTEGER NOT NULL DEFAULT 0;

ALTER TABLE tasks ADD COLUMN archived_at TEXT;

CREATE INDEX IF NOT EXISTS idx_tasks_category ON tasks (category_id, created_at DESC) WHERE deleted_at IS NULL AND category_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_tasks_pinned ON tasks (pinned_at DESC) WHERE deleted_at IS NULL AND pinned_at IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_tasks_archived ON tasks (archived_at DESC) WHERE archived_at IS NOT NULL;

CREATE TABLE IF NOT EXISTS task_archives (
    id INTEGER PRIMARY KEY,
    task_id INTEGER NOT NULL UNIQUE REFERENCES tasks(id) ON DELETE CASCADE,
    state TEXT NOT NULL DEFAULT 'archive_queued' CHECK (state IN (
                                   'archive_queued','archiving','archive_failed','ready',
                                   'restore_queued','restoring','restore_failed',
                                   'delete_queued','deleting','delete_failed'
                               )),
    phase TEXT NOT NULL DEFAULT 'queued',
    progress INTEGER NOT NULL DEFAULT 0 CHECK (progress BETWEEN 0 AND 100),
    error TEXT NOT NULL DEFAULT '',
    warnings TEXT NOT NULL DEFAULT '',
    format_version INTEGER NOT NULL DEFAULT 2,
    archive_path TEXT NOT NULL DEFAULT '',
    sha256 TEXT NOT NULL DEFAULT '',
    original_size INTEGER NOT NULL DEFAULT 0,
    compressed_size INTEGER NOT NULL DEFAULT 0,
    task_name TEXT NOT NULL DEFAULT '',
    task_description TEXT NOT NULL DEFAULT '',
    task_goal TEXT NOT NULL DEFAULT '',
    original_status TEXT NOT NULL DEFAULT '',
    category_id_snapshot INTEGER,
    category_name_snapshot TEXT NOT NULL DEFAULT '',
    source_task_ids TEXT NOT NULL DEFAULT '[]',
    remaining_timeout_seconds INTEGER NOT NULL DEFAULT 0,
    data_counts TEXT NOT NULL DEFAULT '[]',
    aggregate_stats TEXT NOT NULL DEFAULT '[]',
    archived_at TEXT,
    requested_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_task_archives_state ON task_archives (state, requested_at, id);

CREATE INDEX IF NOT EXISTS idx_task_archives_archived ON task_archives (archived_at DESC, id DESC);

CREATE TABLE IF NOT EXISTS task_templates (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    nkey TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL,
    goal TEXT NOT NULL,
    category_id INTEGER REFERENCES task_categories(id) ON DELETE SET NULL,
    intercept_rules TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

ALTER TABLE task_templates ADD COLUMN intercept_rules TEXT NOT NULL DEFAULT '';

CREATE INDEX IF NOT EXISTS idx_task_templates_updated ON task_templates (updated_at DESC, id DESC);

CREATE TABLE IF NOT EXISTS task_relations (
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    source_task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (task_id, source_task_id),
    CONSTRAINT ck_task_relation_not_self CHECK (task_id <> source_task_id)
);

CREATE INDEX IF NOT EXISTS idx_task_relations_source ON task_relations (source_task_id);

CREATE TABLE IF NOT EXISTS task_asset_links (
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    source TEXT NOT NULL DEFAULT 'system',
    source_summary TEXT NOT NULL DEFAULT '',
    source_node_id INTEGER REFERENCES exploration_nodes(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (task_id, asset_id)
);

CREATE INDEX IF NOT EXISTS idx_task_asset_links_asset ON task_asset_links (asset_id, task_id);

CREATE INDEX IF NOT EXISTS idx_task_asset_links_node ON task_asset_links (source_node_id) WHERE source_node_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS task_llm_profiles (
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    profile_id INTEGER NOT NULL REFERENCES llm_profiles(id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK (position >= 0),
    status TEXT NOT NULL DEFAULT 'ready'
                       CHECK (status IN ('ready','quota_exhausted')),
    last_error TEXT,
    exhausted_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (task_id, profile_id),
    UNIQUE (task_id, position)
);

CREATE INDEX IF NOT EXISTS idx_task_llm_profiles_order ON task_llm_profiles (task_id, position);

CREATE INDEX IF NOT EXISTS idx_task_llm_profiles_profile ON task_llm_profiles (profile_id, task_id);

CREATE INDEX IF NOT EXISTS idx_tasks_llm_profile ON tasks (llm_profile_id) WHERE llm_profile_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_tasks_active_llm_profile ON tasks (active_llm_profile_id) WHERE active_llm_profile_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS task_scope (
    id INTEGER PRIMARY KEY,
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('company','root_domain','subdomain','ip','cidr','icp','keyword')),
    company_id INTEGER REFERENCES companies(id) ON DELETE CASCADE,
    domain TEXT,
    net TEXT,
    value TEXT,
    source TEXT NOT NULL DEFAULT 'auto' CHECK (source IN ('auto','agent','manual')),
    reason TEXT,
    expanded INTEGER NOT NULL DEFAULT FALSE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

ALTER TABLE task_scope ADD COLUMN expanded INTEGER NOT NULL DEFAULT FALSE;

ALTER TABLE task_scope ADD COLUMN approved_by_operator INTEGER NOT NULL DEFAULT FALSE;

ALTER TABLE task_scope ADD COLUMN value TEXT;

DROP INDEX IF EXISTS uq_task_scope;

CREATE INDEX IF NOT EXISTS idx_ts_domain ON task_scope (domain) WHERE kind IN ('root_domain','subdomain');

CREATE INDEX IF NOT EXISTS idx_ts_company ON task_scope (company_id) WHERE kind = 'company';

CREATE TABLE IF NOT EXISTS task_scope_egress (
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('domain','cidr')),
    value TEXT NOT NULL,
    company_id INTEGER REFERENCES companies(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (task_id, kind, value)
);

CREATE INDEX IF NOT EXISTS idx_task_scope_egress_company ON task_scope_egress (company_id);

CREATE TABLE IF NOT EXISTS agents (
    id INTEGER PRIMARY KEY,
    key TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT,
    role TEXT NOT NULL,
    builtin INTEGER NOT NULL DEFAULT true,
    enabled INTEGER NOT NULL DEFAULT true,
    llm_profile_id INTEGER REFERENCES llm_profiles(id) ON DELETE SET NULL,
    current_prompt_id INTEGER,
    max_turns INTEGER NOT NULL DEFAULT 0,
    run_seconds INTEGER NOT NULL DEFAULT 1200,
    web_search INTEGER NOT NULL DEFAULT false,
    interactive_shell INTEGER NOT NULL DEFAULT false,
    wrapup_prompt TEXT NOT NULL DEFAULT '',
    wrapup_max_turns INTEGER NOT NULL DEFAULT 0,
    task_timeout_wrapup_prompt TEXT NOT NULL DEFAULT '',
    task_timeout_wrapup_max_turns INTEGER NOT NULL DEFAULT 0,
    trigger_run_mode TEXT    NOT NULL DEFAULT 'serial'  CHECK (trigger_run_mode IN ('serial','parallel')),
    trigger_merge_mode TEXT    NOT NULL DEFAULT 'all' CHECK (trigger_merge_mode IN ('by_task','all','none')),
    trigger_max_parallel INTEGER NOT NULL DEFAULT 5,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    CONSTRAINT agents_role_ck CHECK (role IN ('goals','main','planner','worker','assistant'))
);

ALTER TABLE agents ADD COLUMN trigger_run_mode     TEXT    NOT NULL DEFAULT 'serial';

ALTER TABLE agents ADD COLUMN trigger_merge_mode   TEXT    NOT NULL DEFAULT 'all';

ALTER TABLE agents ADD COLUMN trigger_max_parallel INTEGER NOT NULL DEFAULT 5;

CREATE INDEX IF NOT EXISTS idx_agents_llm_profile ON agents (llm_profile_id) WHERE llm_profile_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS agent_prompts (
    id INTEGER PRIMARY KEY,
    agent_id INTEGER NOT NULL REFERENCES agents(id) ON DELETE CASCADE,
    version INT NOT NULL,
    template_text TEXT NOT NULL,
    note TEXT,
    updated_by TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE (agent_id, version)
);

CREATE TABLE IF NOT EXISTS agent_prompt_vars (
    id INTEGER PRIMARY KEY,
    agent_id INTEGER NOT NULL REFERENCES agents(id) ON DELETE CASCADE,
    var_name TEXT NOT NULL,
    description TEXT,
    example TEXT,
    source TEXT NOT NULL CHECK (source IN ('exploration','runtime','distilled')),
    UNIQUE (agent_id, var_name)
);

CREATE TABLE IF NOT EXISTS mcp_servers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    transport TEXT NOT NULL CHECK (transport IN ('stdio','http','sse')),
    command TEXT,
    args TEXT NOT NULL DEFAULT '',
    env TEXT NOT NULL DEFAULT '[]',
    url TEXT,
    enabled INTEGER NOT NULL DEFAULT true,
    insecure INTEGER NOT NULL DEFAULT false,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

ALTER TABLE mcp_servers ADD COLUMN insecure INTEGER NOT NULL DEFAULT false;

ALTER TABLE mcp_servers ADD COLUMN timeout_seconds INT NOT NULL DEFAULT 120;

ALTER TABLE mcp_servers ADD COLUMN last_connect_at TEXT;

ALTER TABLE mcp_servers ADD COLUMN last_connect_ok INTEGER;

ALTER TABLE mcp_servers ADD COLUMN last_connect_err TEXT;

CREATE TABLE IF NOT EXISTS mcp_tools_cache (
    id INTEGER PRIMARY KEY,
    server_id INTEGER NOT NULL REFERENCES mcp_servers(id) ON DELETE CASCADE,
    tool_name TEXT NOT NULL,
    description TEXT,
    schema TEXT,
    discovered_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE (server_id, tool_name)
);

CREATE TABLE IF NOT EXISTS agent_visibility (
    agent_id INTEGER NOT NULL REFERENCES agents(id) ON DELETE CASCADE,
    resource_kind TEXT   NOT NULL CHECK (resource_kind IN ('mcp')),
    resource_id INTEGER NOT NULL,
    mcp_tool_name TEXT   NOT NULL DEFAULT '',
    enabled INTEGER NOT NULL DEFAULT true,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (agent_id, resource_kind, resource_id, mcp_tool_name)
);

CREATE INDEX IF NOT EXISTS idx_vis_resource ON agent_visibility (resource_kind, resource_id);

CREATE TABLE IF NOT EXISTS agent_skill_visibility (
    agent_id INTEGER NOT NULL REFERENCES agents(id) ON DELETE CASCADE,
    skill_name TEXT   NOT NULL,
    enabled INTEGER NOT NULL DEFAULT true,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (agent_id, skill_name)
);

CREATE INDEX IF NOT EXISTS idx_askv_skill ON agent_skill_visibility (skill_name);

CREATE TABLE IF NOT EXISTS skill_usage (
    id INTEGER PRIMARY KEY,
    ts TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    skill TEXT NOT NULL,
    agent_key TEXT,
    task_id INTEGER,
    exploration_id INTEGER,
    intent_id INTEGER,
    session_id TEXT,
    args_len INTEGER NOT NULL DEFAULT 0,
    found INTEGER NOT NULL DEFAULT true
);

CREATE INDEX IF NOT EXISTS idx_skill_usage_skill ON skill_usage (skill, ts DESC);

CREATE INDEX IF NOT EXISTS idx_skill_usage_task ON skill_usage (task_id);

CREATE TABLE IF NOT EXISTS tool_usage (
    id INTEGER PRIMARY KEY,
    ts TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    tool_key TEXT NOT NULL,
    agent_key TEXT,
    task_id INTEGER,
    exploration_id INTEGER,
    intent_id INTEGER,
    session_id TEXT
);

CREATE INDEX IF NOT EXISTS idx_tool_usage_tool ON tool_usage (tool_key, ts DESC);

CREATE INDEX IF NOT EXISTS idx_tool_usage_task ON tool_usage (task_id);

CREATE TABLE IF NOT EXISTS tools (
    key TEXT PRIMARY KEY,
    system INTEGER NOT NULL DEFAULT true,
    description TEXT    NOT NULL DEFAULT '',
    schema TEXT   NOT NULL DEFAULT '[]',
    agents TEXT   NOT NULL DEFAULT '',
    enabled INTEGER NOT NULL DEFAULT true,
    kind TEXT    NOT NULL DEFAULT 'builtin',
    exec TEXT   NOT NULL DEFAULT '[]',
    deferred INTEGER NOT NULL DEFAULT false,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE IF NOT EXISTS conversations (
    id INTEGER PRIMARY KEY,
    agent_key TEXT NOT NULL,
    title TEXT NOT NULL DEFAULT '',
    llm_profile_id INTEGER REFERENCES llm_profiles(id) ON DELETE SET NULL,
    pinned_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

ALTER TABLE conversations ADD COLUMN pinned_at TEXT;

ALTER TABLE conversations ADD COLUMN target_gate INTEGER NOT NULL DEFAULT false;

CREATE INDEX IF NOT EXISTS idx_conversations_llm_profile ON conversations (llm_profile_id) WHERE llm_profile_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_conversations_pinned ON conversations (pinned_at DESC) WHERE pinned_at IS NOT NULL;

CREATE TABLE IF NOT EXISTS conversation_activities (
    id INTEGER PRIMARY KEY,
    conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    worker TEXT,
    kind TEXT,
    tool TEXT,
    tool_use_id TEXT,
    is_error INTEGER NOT NULL DEFAULT false,
    summary TEXT,
    detail TEXT,
    input_tokens INTEGER,
    output_tokens INTEGER,
    cache_read_tokens INTEGER,
    cache_write_tokens INTEGER,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_conv_act ON conversation_activities (conversation_id, id);

CREATE INDEX IF NOT EXISTS idx_conv_act_tool_call ON conversation_activities (conversation_id, tool_use_id, id) WHERE kind IN ('tool_use', 'tool_result');

CREATE TABLE IF NOT EXISTS agent_triggers (
    id INTEGER PRIMARY KEY,
    agent_key TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT true,
    interval_sec INTEGER NOT NULL DEFAULT 0,
    on_finding INTEGER NOT NULL DEFAULT false,
    on_goal_met INTEGER NOT NULL DEFAULT false,
    on_task_timeout INTEGER NOT NULL DEFAULT false,
    on_tool_call INTEGER NOT NULL DEFAULT false,
    on_task_create INTEGER NOT NULL DEFAULT false,
    interval_message TEXT NOT NULL DEFAULT '',
    finding_message TEXT NOT NULL DEFAULT '',
    goal_message TEXT NOT NULL DEFAULT '',
    task_timeout_message TEXT NOT NULL DEFAULT '',
    tool_call_message TEXT NOT NULL DEFAULT '',
    task_create_message TEXT NOT NULL DEFAULT '',
    tool_names TEXT NOT NULL DEFAULT '',
    last_fire TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_agent_triggers_agent ON agent_triggers (agent_key);

ALTER TABLE agent_triggers ADD COLUMN on_tool_call        INTEGER NOT NULL DEFAULT false;

ALTER TABLE agent_triggers ADD COLUMN tool_call_message   TEXT    NOT NULL DEFAULT '';

ALTER TABLE agent_triggers ADD COLUMN tool_names          TEXT    NOT NULL DEFAULT '';

ALTER TABLE agent_triggers ADD COLUMN on_task_create      INTEGER NOT NULL DEFAULT false;

ALTER TABLE agent_triggers ADD COLUMN task_create_message TEXT    NOT NULL DEFAULT '';

CREATE TABLE IF NOT EXISTS scheduler_state (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS intercept_rules (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT true,
    priority INTEGER NOT NULL DEFAULT 0,
    match_target TEXT NOT NULL CHECK (match_target IN ('tool_name', 'tool_input')),
    match_type TEXT NOT NULL CHECK (match_type IN ('string', 'regex', 'argv')),
    pattern TEXT NOT NULL,
    action TEXT NOT NULL CHECK (action IN ('allow', 'deny', 'ask')),
    message TEXT NOT NULL DEFAULT '',
    timeout_enabled INTEGER NOT NULL DEFAULT true,
    timeout_seconds INTEGER NOT NULL DEFAULT 60,
    timeout_action TEXT    NOT NULL DEFAULT 'deny',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE IF NOT EXISTS intercept_pending (
    id INTEGER PRIMARY KEY,
    rule_id INTEGER REFERENCES intercept_rules(id) ON DELETE SET NULL,
    conversation_id INTEGER REFERENCES conversations(id) ON DELETE CASCADE,
    task_id TEXT,
    agent_name TEXT NOT NULL DEFAULT '',
    tool_name TEXT NOT NULL,
    tool_input TEXT NOT NULL DEFAULT '[]',
    status TEXT NOT NULL DEFAULT 'pending'
                        CHECK (status IN ('pending', 'allowed', 'denied', 'timeout')),
    reason TEXT NOT NULL DEFAULT '',
    decided_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_intercept_pending_status ON intercept_pending (status, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_intercept_pending_task ON intercept_pending (task_id, created_at DESC);

ALTER TABLE intercept_pending ADD COLUMN reason TEXT NOT NULL DEFAULT '';

ALTER TABLE intercept_pending ADD COLUMN audit TEXT;

ALTER TABLE intercept_pending ADD COLUMN decision_source TEXT NOT NULL DEFAULT '';

ALTER TABLE intercept_pending ADD COLUMN decided_by TEXT NOT NULL DEFAULT '';

ALTER TABLE intercept_pending ADD COLUMN target_key TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS uq_intercept_pending_target ON intercept_pending (COALESCE(task_id,''), COALESCE(conversation_id,0), target_key) WHERE status = 'pending' AND target_key IS NOT NULL;

CREATE TABLE IF NOT EXISTS target_pins (
    id INTEGER PRIMARY KEY,
    task_id INTEGER,
    conversation_id INTEGER,
    host TEXT NOT NULL,
    port INTEGER NOT NULL DEFAULT 0,
    version INTEGER NOT NULL DEFAULT 1,
    pinned_ips TEXT NOT NULL DEFAULT '[]',
    resolver TEXT NOT NULL DEFAULT '',
    resolved_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    status TEXT NOT NULL DEFAULT 'active',
    intercept_id INTEGER,
    decided_by TEXT NOT NULL DEFAULT '',
    decided_from TEXT NOT NULL DEFAULT '',
    name_only_effective INTEGER NOT NULL DEFAULT false,
    revoked_at TEXT,
    revoked_reason TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_target_pins_active ON target_pins (COALESCE(task_id,0), COALESCE(conversation_id,0), host, port) WHERE status = 'active';

CREATE INDEX IF NOT EXISTS idx_target_pins_scope ON target_pins (task_id, conversation_id, status);

CREATE TABLE IF NOT EXISTS target_gate_exemption_log (
    id INTEGER PRIMARY KEY,
    changed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    changed_by TEXT NOT NULL DEFAULT '',
    before TEXT,
    after TEXT,
    digest TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS findings (
    id INTEGER PRIMARY KEY,
    task_id INTEGER REFERENCES tasks(id) ON DELETE SET NULL,
    node_id INTEGER REFERENCES exploration_nodes(id) ON DELETE SET NULL,
    vulnclass TEXT NOT NULL DEFAULT '',
    name TEXT NOT NULL DEFAULT '',
    severity TEXT NOT NULL DEFAULT '',
    summary TEXT NOT NULL DEFAULT '',
    evidence TEXT NOT NULL DEFAULT '',
    worker TEXT NOT NULL DEFAULT '',
    asset_ids TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'pending',
    report TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

ALTER TABLE findings ADD COLUMN status TEXT NOT NULL DEFAULT 'pending';

ALTER TABLE findings ADD COLUMN name   TEXT NOT NULL DEFAULT '';

ALTER TABLE findings ADD COLUMN report TEXT NOT NULL DEFAULT '';

CREATE INDEX IF NOT EXISTS idx_findings_task ON findings (task_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_findings_time ON findings (created_at DESC);

CREATE INDEX IF NOT EXISTS idx_findings_status ON findings (status, created_at DESC);

CREATE TABLE IF NOT EXISTS finding_retests (
    id INTEGER PRIMARY KEY,
    finding_id INTEGER NOT NULL REFERENCES findings(id) ON DELETE CASCADE,
    conversation_id INTEGER UNIQUE REFERENCES conversations(id) ON DELETE SET NULL,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','running','completed','failed','stopped')),
    verdict TEXT NOT NULL DEFAULT '' CHECK (verdict IN ('','reproduced','fixed','inconclusive')),
    notes TEXT NOT NULL DEFAULT '',
    snapshot TEXT NOT NULL,
    summary TEXT NOT NULL DEFAULT '',
    evidence TEXT NOT NULL DEFAULT '',
    error TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    started_at TEXT,
    finished_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_finding_retests_history ON finding_retests (finding_id, id DESC);

CREATE UNIQUE INDEX IF NOT EXISTS idx_finding_retests_active ON finding_retests (finding_id) WHERE status IN ('pending','running');

ALTER TABLE findings ADD COLUMN evidence_version INTEGER NOT NULL DEFAULT 0;

ALTER TABLE findings ADD COLUMN report_evidence_version INTEGER NOT NULL DEFAULT 0;

ALTER TABLE findings ADD COLUMN poe_level INTEGER NOT NULL DEFAULT 0;

ALTER TABLE findings ADD COLUMN verification_status TEXT NOT NULL DEFAULT 'unverified';

ALTER TABLE findings ADD COLUMN verification_note TEXT NOT NULL DEFAULT '';

ALTER TABLE findings ADD COLUMN counterevidence TEXT NOT NULL DEFAULT '';

ALTER TABLE findings ADD COLUMN confidence_rationale TEXT NOT NULL DEFAULT '';

ALTER TABLE findings ADD COLUMN report_state TEXT NOT NULL DEFAULT 'none';

CREATE INDEX IF NOT EXISTS idx_findings_report_state ON findings (report_state, created_at DESC);

CREATE TABLE IF NOT EXISTS traffic_evidence_snapshots (
    id TEXT PRIMARY KEY,
    source_traffic_id TEXT NOT NULL,
    captured_at INTEGER NOT NULL,
    url TEXT NOT NULL,
    method TEXT NOT NULL,
    status INTEGER NOT NULL,
    content_type TEXT NOT NULL DEFAULT '',
    req_head TEXT NOT NULL,
    resp_head TEXT NOT NULL,
    req_hash TEXT NOT NULL,
    resp_hash TEXT NOT NULL,
    req_len INTEGER NOT NULL,
    resp_len INTEGER NOT NULL,
    unreferenced_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE IF NOT EXISTS finding_traffic_bindings (
    id INTEGER PRIMARY KEY,
    finding_id INTEGER NOT NULL REFERENCES findings(id) ON DELETE CASCADE,
    snapshot_id TEXT NOT NULL REFERENCES traffic_evidence_snapshots(id),
    role TEXT NOT NULL DEFAULT 'supporting',
    note TEXT NOT NULL DEFAULT '',
    position INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE(finding_id, snapshot_id)
);

CREATE INDEX IF NOT EXISTS idx_finding_traffic_order ON finding_traffic_bindings (finding_id, position, id);

CREATE INDEX IF NOT EXISTS idx_finding_traffic_snapshot ON finding_traffic_bindings (snapshot_id);

CREATE TABLE IF NOT EXISTS server_logs (
    id INTEGER PRIMARY KEY,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    level TEXT NOT NULL DEFAULT 'info',
    tag TEXT NOT NULL DEFAULT '',
    text TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_server_logs_id ON server_logs (id DESC);

CREATE TABLE IF NOT EXISTS side_question_sessions (
    session_key TEXT PRIMARY KEY,
    conversation_id INTEGER REFERENCES conversations(id) ON DELETE CASCADE,
    task_id INTEGER REFERENCES tasks(id) ON DELETE CASCADE,
    exploration_id INTEGER REFERENCES explorations(id) ON DELETE CASCADE,
    intent_id INTEGER REFERENCES exploration_nodes(id) ON DELETE CASCADE,
    run_id INTEGER NOT NULL,
    version INTEGER NOT NULL,
    snapshot TEXT NOT NULL,
    generation INTEGER NOT NULL DEFAULT 0,
    CHECK ((conversation_id IS NOT NULL AND task_id IS NULL AND exploration_id IS NULL AND intent_id IS NULL)
        OR (conversation_id IS NULL AND task_id IS NOT NULL AND exploration_id IS NOT NULL))
);

CREATE INDEX IF NOT EXISTS idx_side_sessions_conv ON side_question_sessions (conversation_id);

CREATE INDEX IF NOT EXISTS idx_side_sessions_task ON side_question_sessions (task_id);

CREATE INDEX IF NOT EXISTS idx_side_sessions_exp ON side_question_sessions (exploration_id);

CREATE INDEX IF NOT EXISTS idx_side_sessions_intent ON side_question_sessions (intent_id);

CREATE TABLE IF NOT EXISTS side_question_requests (
    id TEXT PRIMARY KEY,
    ordinal INTEGER UNIQUE,
    session_key TEXT NOT NULL REFERENCES side_question_sessions(session_key) ON DELETE CASCADE,
    generation INTEGER NOT NULL,
    client_id TEXT NOT NULL,
    question TEXT NOT NULL,
    answer TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL CHECK(status IN ('running','completed','failed','cancelled','interrupted')),
    error TEXT NOT NULL DEFAULT '',
    model TEXT NOT NULL,
    snapshot_at TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    sequence INTEGER NOT NULL DEFAULT 0,
    usage TEXT NOT NULL DEFAULT '[]',
    UNIQUE(session_key,generation,client_id)
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_side_request_running ON side_question_requests (session_key) WHERE status='running';

CREATE INDEX IF NOT EXISTS idx_side_requests_history ON side_question_requests (session_key,ordinal DESC);

ALTER TABLE side_question_sessions ADD COLUMN memory TEXT NOT NULL DEFAULT '[]';

ALTER TABLE side_question_requests ADD COLUMN context_info TEXT NOT NULL DEFAULT '[]';

CREATE TABLE IF NOT EXISTS asset_intercept_rules (
    id INTEGER PRIMARY KEY,
    enabled INTEGER NOT NULL DEFAULT true,
    kind TEXT NOT NULL CHECK (kind IN (
                    'exact_domain', 'exact_ip', 'exact_url', 'domain_suffix',
                    'fuzzy_domain', 'fuzzy_ip', 'fuzzy_url',
                    'cidr')),
    pattern TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    builtin INTEGER NOT NULL DEFAULT false,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_asset_intercept_enabled ON asset_intercept_rules (enabled);

CREATE TABLE IF NOT EXISTS task_intercept_rules (
    id INTEGER PRIMARY KEY,
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    enabled INTEGER NOT NULL DEFAULT true,
    action TEXT NOT NULL DEFAULT 'block' CHECK (action IN ('block','allow')),
    kind TEXT NOT NULL CHECK (kind IN (
                    'exact_domain', 'exact_ip', 'exact_url', 'domain_suffix',
                    'fuzzy_domain', 'fuzzy_ip', 'fuzzy_url',
                    'cidr')),
    pattern TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_task_intercept_task ON task_intercept_rules (task_id);

CREATE TABLE IF NOT EXISTS task_credentials (
    id INTEGER PRIMARY KEY,
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    domain TEXT NOT NULL,
    username TEXT NOT NULL,
    password TEXT NOT NULL DEFAULT '',
    source TEXT NOT NULL DEFAULT 'user' CHECK (source IN ('user','agent')),
    note TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE (task_id, domain, username)
);

ALTER TABLE task_intercept_rules ADD COLUMN action TEXT NOT NULL DEFAULT 'block';

CREATE TABLE IF NOT EXISTS notification_channels (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT true,
    config TEXT NOT NULL DEFAULT '[]',
    mode TEXT NOT NULL DEFAULT 'realtime',
    filter TEXT NOT NULL DEFAULT '[]',
    rate_per_min INTEGER NOT NULL DEFAULT 20,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE IF NOT EXISTS notification_events (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL,
    finding_id INTEGER NOT NULL,
    snapshot TEXT NOT NULL,
    fanned_out INTEGER NOT NULL DEFAULT false,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_notification_events_pending ON notification_events (id) WHERE NOT fanned_out;

CREATE TABLE IF NOT EXISTS notification_deliveries (
    id INTEGER PRIMARY KEY,
    event_id INTEGER NOT NULL REFERENCES notification_events(id) ON DELETE CASCADE,
    channel_id INTEGER NOT NULL REFERENCES notification_channels(id) ON DELETE CASCADE,
    state TEXT NOT NULL DEFAULT 'pending',
    attempts INTEGER NOT NULL DEFAULT 0,
    next_attempt_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    last_error TEXT NOT NULL DEFAULT '',
    batch_id INTEGER,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    sent_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_notification_deliveries_due ON notification_deliveries (next_attempt_at) WHERE state='pending';

CREATE INDEX IF NOT EXISTS idx_notification_deliveries_history ON notification_deliveries (id DESC);

CREATE INDEX IF NOT EXISTS idx_notification_deliveries_batch ON notification_deliveries (batch_id) WHERE batch_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_notification_deliveries_channel ON notification_deliveries (channel_id, id DESC);

ALTER TABLE llm_profiles ADD COLUMN price_input_per_m REAL;

ALTER TABLE llm_profiles ADD COLUMN price_output_per_m REAL;

ALTER TABLE llm_profiles ADD COLUMN price_cache_read_per_m REAL;

ALTER TABLE llm_profiles ADD COLUMN price_cache_write_per_m REAL;

CREATE TABLE IF NOT EXISTS rsi_lessons (
    id INTEGER PRIMARY KEY,
    dedupe_key TEXT NOT NULL UNIQUE,
    kind TEXT NOT NULL CHECK (kind IN ('positive','negative','caution')),
    cue TEXT NOT NULL,
    action TEXT NOT NULL,
    category_id INTEGER REFERENCES task_categories(id) ON DELETE SET NULL,
    company_id INTEGER REFERENCES companies(id) ON DELETE SET NULL,
    status TEXT NOT NULL DEFAULT 'candidate'
                CHECK (status IN ('candidate','adopted','retired')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_rsi_lessons_scope ON rsi_lessons (company_id, category_id, status);

CREATE INDEX IF NOT EXISTS idx_rsi_lessons_kind ON rsi_lessons (kind, updated_at DESC);

CREATE TABLE IF NOT EXISTS rsi_lesson_evidence (
    id INTEGER PRIMARY KEY,
    lesson_id INTEGER NOT NULL REFERENCES rsi_lessons(id) ON DELETE CASCADE,
    source_kind TEXT NOT NULL,
    source_id INTEGER NOT NULL,
    detail TEXT NOT NULL DEFAULT '',
    withdrawn_at TEXT
);

ALTER TABLE rsi_lesson_evidence ADD COLUMN withdrawn_at TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS uq_rsi_lesson_evidence_live ON rsi_lesson_evidence (lesson_id, source_kind, source_id) WHERE withdrawn_at IS NULL;

CREATE TABLE IF NOT EXISTS rsi_lesson_usage (
    lesson_id INTEGER NOT NULL REFERENCES rsi_lessons(id) ON DELETE CASCADE,
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    mode TEXT NOT NULL CHECK (mode IN ('shadow','inject')),
    shown_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (lesson_id, task_id, mode)
);

CREATE TABLE IF NOT EXISTS coverage_ledger (
    id INTEGER PRIMARY KEY,
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    surface TEXT NOT NULL,
    risk_area TEXT NOT NULL,
    outcome TEXT NOT NULL
                CHECK (outcome IN ('reported','no_issue_found','ruled_out','not_applicable','needs_follow_up')),
    evidence TEXT NOT NULL DEFAULT '',
    reason TEXT NOT NULL DEFAULT '',
    worker TEXT NOT NULL DEFAULT '',
    intent_id INTEGER,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE (task_id, surface, risk_area)
);

CREATE TABLE IF NOT EXISTS coverage_ledger_history (
    id INTEGER PRIMARY KEY,
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    surface TEXT NOT NULL,
    risk_area TEXT NOT NULL,
    outcome TEXT NOT NULL,
    evidence TEXT NOT NULL DEFAULT '',
    reason TEXT NOT NULL DEFAULT '',
    worker TEXT NOT NULL DEFAULT '',
    intent_id INTEGER,
    recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_coverage_ledger_history_task ON coverage_ledger_history (task_id, id);

ALTER TABLE tasks ADD COLUMN end_reason TEXT NOT NULL DEFAULT '';
