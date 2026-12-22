-- =====================================================================================================================
-- romacode long-term memory: THE DATABASE (PostgreSQL 12+)
--
-- Everything the compaction agent learns about a project lands here, so a later task (or a later session) can see
-- what was decided, touched, broken and fixed. Apply once:   psql "$ROMACODE_DATABASE_URL" -f postgresql.sql
-- (the server applies it by itself the first time it connects, every statement is idempotent).
--
-- Flow
--   task runs -> context reaches 95% / 97% -> compaction agent writes the 7-heading summary
--             -> in the background the same agent extracts KEY POINTS (kind + key + value) from the session
--             -> points go to  memory_points,  the summary to  compactions + compaction_sections,
--                data that came in from outside (web, MCP, saved by the agent) goes to  data_records
--             -> every write is ALSO appended to  <store>/memory/<project>/*.sql  (replayable if the database is down)
--   agent.sql (the agent-facing file) turns this into read functions the agent calls while it works.
--
-- WHERE EACH KEY GOES  (table key_catalog below is the single source of truth; the compaction agent is given it)
--   heading 1  Project & Goal            kinds: goal, stack, project
--   heading 2  Decisions & Constraints   kinds: decision, constraint, preference
--   heading 3  Files & Code Touched      kinds: file
--   heading 4  Commands, Errors & Fixes  kinds: command, error, fix
--   heading 5  Current State             kinds: state
--   heading 6  Open Tasks & Next Steps   kinds: task, next_step
--   heading 7  Key Facts to Remember     kinds: fact, data
-- =====================================================================================================================

create schema if not exists romacode;
set search_path = romacode, public;

-- ---------------------------------------------------------------------------------------------- projects & sessions
-- One project = one working directory. Memory is shared by every session of the same project.
create table if not exists projects (
    id          bigserial primary key,
    directory   text        not null unique,          -- absolute project path, the project key
    name        text        not null,                 -- last path segment
    created_at  timestamptz not null default now(),
    updated_at  timestamptz not null default now()
);

create table if not exists sessions (
    id          text        primary key,              -- romacode session id (ses_...)
    project_id  bigint      not null references projects(id) on delete cascade,
    title       text,
    provider_id text,
    model_id    text,
    first_seen  timestamptz not null default now(),
    last_seen   timestamptz not null default now()
);
create index if not exists sessions_project_idx on sessions(project_id, last_seen desc);

-- ------------------------------------------------------------------------------------------------------- key catalog
-- Which kind of point belongs under which of the 7 summary headings, and how its key is written.
create table if not exists key_catalog (
    kind        text     primary key,
    heading_no  smallint not null check (heading_no between 1 and 7),
    heading     text     not null,
    key_pattern text     not null,                    -- how the key is spelled
    description text     not null,                    -- what the value holds
    example_key text     not null,
    example_value text   not null
);

insert into key_catalog (kind, heading_no, heading, key_pattern, description, example_key, example_value) values
 ('goal',       1, 'Project & Goal',           'goal.<short-name>',        'What the user wants built or fixed, in one or two sentences.',                  'goal.main',              'Add automatic compaction at 95%/97% of a 100k window.'),
 ('stack',      1, 'Project & Goal',           'stack.<part>',             'Language, framework, tool or service the project is built on.',                  'stack.language',         'Rust 2024, ratatui-style TUI, std-only server.'),
 ('project',    1, 'Project & Goal',           'project.<aspect>',         'Layout, entry points, how to build/run/test the project.',                       'project.build',          'cargo build --release -p romacode-cli'),
 ('decision',   2, 'Decisions & Constraints',  'decision.<topic>',         'A choice that was made and why; do not reopen it without a reason.',             'decision.memory_store',  'PostgreSQL through psql, no driver crate, to keep the server std-only.'),
 ('constraint', 2, 'Decisions & Constraints',  'constraint.<topic>',       'A hard limit: must / must not / only.',                                          'constraint.no_deps',     'The server crate must stay dependency-free.'),
 ('preference', 2, 'Decisions & Constraints',  'preference.<topic>',       'How the user wants things done (style, tone, tools).',                           'preference.colors',      'Compaction rows use the info color, meter turns amber at 95%.'),
 ('file',       3, 'Files & Code Touched',     'file.<relative/path>',     'A file created or changed, and what changed in it.',                             'file.crates/server/src/lib.rs', 'build_history() added; agent loop swaps to the summary.'),
 ('command',    4, 'Commands, Errors & Fixes', 'command.<name>',           'A command worth re-running (build, test, deploy) with its flags.',               'command.test',           'cargo test -p romacode-server'),
 ('error',      4, 'Commands, Errors & Fixes', 'error.<short-id>',         'An error that happened: message and where.',                                     'error.edition2024',      'rustc 1.75 cannot parse edition = "2024"; needs 1.85+.'),
 ('fix',        4, 'Commands, Errors & Fixes', 'fix.<short-id>',           'What fixed an error (use the same short-id as the error).',                      'fix.edition2024',        'Compile the std-only server crate alone with rustc --edition 2021.'),
 ('state',      5, 'Current State',            'state.<aspect>',           'Where the work stands right now; replaced on every compaction.',                 'state.server',           'Server compiles, 29 tests pass; TUI not compiled yet.'),
 ('task',       6, 'Open Tasks & Next Steps',  'task.<short-name>',        'Work that is still open (status becomes done when finished).',                   'task.tui_build',         'Build the TUI with a 1.85+ toolchain and check the new colors.'),
 ('next_step',  6, 'Open Tasks & Next Steps',  'next.<n>',                 'The very next action, in order.',                                                'next.1',                 'Run cargo build on the workspace.'),
 ('fact',       7, 'Key Facts to Remember',    'fact.<topic>',             'A stable fact: name, path, id, version, port, credential location (never the secret).', 'fact.window',       '100000 tokens = 100% of the context window.'),
 ('data',       7, 'Key Facts to Remember',    'data.<source>.<name>',     'Data that came in from outside (web page, API answer, MCP result), shortened.',  'data.web.psql_docs',     'psql reads the connection string from PGDATABASE.')
on conflict (kind) do update set
    heading_no = excluded.heading_no, heading = excluded.heading, key_pattern = excluded.key_pattern,
    description = excluded.description, example_key = excluded.example_key, example_value = excluded.example_value;

-- ------------------------------------------------------------------------------------------------------ compactions
-- One row per finished compaction (manual or automatic) with the full 7-heading summary.
create table if not exists compactions (
    id            text        primary key,            -- the compaction message id (msg_...)
    project_id    bigint      not null references projects(id) on delete cascade,
    session_id    text        references sessions(id) on delete set null,
    reason        text        not null check (reason in ('manual', 'auto')),
    summary       text        not null,
    export_file   text,                                -- the .sql file this compaction was also written to
    created_at    timestamptz not null default now()
);
create index if not exists compactions_project_idx on compactions(project_id, created_at desc);

-- The summary split by heading, so one heading can be read alone.
create table if not exists compaction_sections (
    compaction_id text     not null references compactions(id) on delete cascade,
    heading_no    smallint not null check (heading_no between 1 and 7),
    title         text     not null,
    body          text     not null,
    primary key (compaction_id, heading_no)
);

-- ------------------------------------------------------------------------------------------------------ the points
-- The key points the compaction agent records in the background: one row = one fact the project keeps.
create table if not exists memory_points (
    id            bigserial   primary key,
    project_id    bigint      not null references projects(id) on delete cascade,
    session_id    text        references sessions(id) on delete set null,
    compaction_id text        references compactions(id) on delete set null,
    kind          text        not null references key_catalog(kind),
    heading_no    smallint    not null check (heading_no between 1 and 7),   -- copied from key_catalog
    key           text        not null check (length(key) between 1 and 200),
    value         text        not null,
    importance    smallint    not null default 3 check (importance between 1 and 5),   -- 5 = never lose
    status        text        not null default 'active' check (status in ('active', 'done', 'superseded')),
    source        text        not null default 'compaction' check (source in ('compaction', 'agent', 'user', 'tool')),
    supersedes_id bigint      references memory_points(id) on delete set null,
    created_at    timestamptz not null default now(),
    updated_at    timestamptz not null default now(),
    search        tsvector generated always as (to_tsvector('simple', coalesce(key, '') || ' ' || coalesce(value, ''))) stored
);
-- one ACTIVE value per (project, kind, key): a newer value supersedes the older one
create unique index if not exists memory_points_active_key on memory_points(project_id, kind, key) where status = 'active';
create index if not exists memory_points_project_idx on memory_points(project_id, status, importance desc, updated_at desc);
create index if not exists memory_points_search_idx  on memory_points using gin (search);

-- ------------------------------------------------------------------------------------------------------ outside data
-- Data that came in from outside the project during a task (web page, search, MCP result, or saved by the agent).
create table if not exists data_records (
    id            bigserial   primary key,
    project_id    bigint      not null references projects(id) on delete cascade,
    session_id    text        references sessions(id) on delete set null,
    source        text        not null,               -- tool name: webfetch, websearch, mcp_<server>_<tool>, agent
    ref           text        not null,               -- url, query or path it came from
    content       text        not null,               -- shortened to 20 KB
    content_sha256 text       not null,
    bytes         integer     not null,
    tags          text[]      not null default '{}',
    created_at    timestamptz not null default now(),
    search        tsvector generated always as (to_tsvector('simple', coalesce(ref, '') || ' ' || coalesce(content, ''))) stored,
    unique (project_id, source, ref, content_sha256)
);
create index if not exists data_records_project_idx on data_records(project_id, created_at desc);
create index if not exists data_records_search_idx  on data_records using gin (search);

-- ------------------------------------------------------------------------------------------------------- functions
create or replace function ensure_project(p_directory text) returns bigint
language plpgsql set search_path = romacode, public as $$
declare v_id bigint;
begin
    insert into projects (directory, name)
    values (p_directory, coalesce(nullif(regexp_replace(p_directory, '^.*[/\\]', ''), ''), p_directory))
    on conflict (directory) do update set updated_at = now()
    returning id into v_id;
    return v_id;
end $$;

create or replace function ensure_session(p_session text, p_directory text,
                                          p_provider text default null, p_model text default null) returns bigint
language plpgsql set search_path = romacode, public as $$
declare v_project bigint := ensure_project(p_directory);
begin
    insert into sessions (id, project_id, provider_id, model_id)
    values (p_session, v_project, p_provider, p_model)
    on conflict (id) do update set
        last_seen = now(),
        provider_id = coalesce(excluded.provider_id, sessions.provider_id),
        model_id = coalesce(excluded.model_id, sessions.model_id);
    return v_project;
end $$;

-- Records one point. The same (project, kind, key) replaces the older active value: the old row becomes
-- 'superseded' and the new row points at it, so the history of a key is never lost.
create or replace function remember(p_directory text, p_session text, p_compaction text,
                                    p_kind text, p_key text, p_value text,
                                    p_importance int default 3, p_source text default 'compaction') returns bigint
language plpgsql set search_path = romacode, public as $$
declare
    v_project bigint := ensure_project(p_directory);
    v_heading smallint;
    v_old     bigint;
    v_old_value text;
    v_id      bigint;
begin
    select heading_no into v_heading from key_catalog where kind = p_kind;
    if v_heading is null then p_kind := 'fact'; v_heading := 7; end if;
    if p_session is not null then perform ensure_session(p_session, p_directory); end if;
    -- a point never fails because its compaction row is not written (yet)
    if p_compaction is not null and not exists (select 1 from compactions where id = p_compaction) then
        p_compaction := null;
    end if;

    select id, value into v_old, v_old_value from memory_points
     where project_id = v_project and kind = p_kind and key = p_key and status = 'active';
    if v_old is not null and v_old_value = p_value then
        update memory_points set updated_at = now(), importance = greatest(importance, p_importance) where id = v_old;
        return v_old;
    end if;
    if v_old is not null then update memory_points set status = 'superseded', updated_at = now() where id = v_old; end if;

    insert into memory_points (project_id, session_id, compaction_id, kind, heading_no, key, value, importance, source, supersedes_id)
    values (v_project, p_session, p_compaction, p_kind, v_heading, left(p_key, 200), p_value,
            least(greatest(p_importance, 1), 5), p_source, v_old)
    returning id into v_id;
    return v_id;
end $$;

-- Closes a point without a replacement (a task that is finished, a constraint that no longer holds).
create or replace function finish_point(p_directory text, p_kind text, p_key text, p_status text default 'done') returns int
language plpgsql set search_path = romacode, public as $$
declare v_count int;
begin
    update memory_points set status = p_status, updated_at = now()
     where project_id = (select id from projects where directory = p_directory)
       and kind = p_kind and key = p_key and status = 'active';
    get diagnostics v_count = row_count;
    return v_count;
end $$;

create or replace function record_compaction(p_directory text, p_session text, p_id text, p_reason text,
                                             p_summary text, p_export_file text default null) returns text
language plpgsql set search_path = romacode, public as $$
declare v_project bigint := ensure_session(p_session, p_directory);
begin
    insert into compactions (id, project_id, session_id, reason, summary, export_file)
    values (p_id, v_project, p_session, p_reason, p_summary, p_export_file)
    on conflict (id) do update set summary = excluded.summary, export_file = coalesce(excluded.export_file, compactions.export_file);
    return p_id;
end $$;

create or replace function record_section(p_compaction text, p_heading int, p_title text, p_body text) returns void
language sql set search_path = romacode, public as $$
    insert into compaction_sections (compaction_id, heading_no, title, body)
    values (p_compaction, p_heading, p_title, p_body)
    on conflict (compaction_id, heading_no) do update set title = excluded.title, body = excluded.body;
$$;

create or replace function record_data(p_directory text, p_session text, p_source text, p_ref text,
                                       p_content text, p_tags text[] default '{}') returns bigint
language plpgsql set search_path = romacode, public as $$
declare
    v_project bigint := ensure_project(p_directory);
    v_id bigint;
begin
    if p_session is not null then perform ensure_session(p_session, p_directory); end if;
    insert into data_records (project_id, session_id, source, ref, content, content_sha256, bytes, tags)
    values (v_project, p_session, p_source, left(p_ref, 2000), left(p_content, 20000),
            encode(sha256(convert_to(left(p_content, 20000), 'UTF8')), 'hex'), octet_length(p_content), p_tags)
    on conflict (project_id, source, ref, content_sha256) do update set tags = (select array(select distinct unnest(data_records.tags || excluded.tags)))
    returning id into v_id;
    return v_id;
end $$;
