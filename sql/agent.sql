-- =====================================================================================================================
-- romacode AGENT SQL: the only SQL the coding agent itself uses. Read-mostly, text in / text out.
--
-- Apply after postgresql.sql:   psql "$ROMACODE_DATABASE_URL" -f agent.sql     (the server does it by itself)
--
-- The agent never writes tables directly. Through the tools `memory_recall` and `memory_save` it calls:
--   recall(dir, query, kind, heading, key, limit)   active points of the project, best first
--   recall_history(dir, kind, key)                  every value a key ever had (superseded ones included)
--   recall_data(dir, query, limit)                  data that came in from outside earlier
--   recall_summaries(dir, limit)                    the latest compaction summaries (7 headings)
--   brief(dir, limit)                               the short block put into the system prompt
--   agent_remember(dir, session, kind, key, value, importance)   save a point from the agent
--
-- Optional hardening: set ROMACODE_AGENT_DATABASE_URL to a login of the role `romacode_agent` (created below when the
-- applying user may create roles); recall tools then run with read-only rights.
-- =====================================================================================================================

set search_path = romacode, public;

-- ------------------------------------------------------------------------------------------------------------ views
create or replace view agent_points as
select p.directory, m.id, m.kind, m.heading_no, m.key, m.value, m.importance, m.status, m.source,
       m.session_id, m.compaction_id, m.created_at, m.updated_at, m.search
  from memory_points m join projects p on p.id = m.project_id;

create or replace view agent_data as
select p.directory, d.id, d.source, d.ref, d.content, d.bytes, d.tags, d.session_id, d.created_at, d.search
  from data_records d join projects p on p.id = d.project_id;

create or replace view agent_summaries as
select p.directory, c.id, c.reason, c.session_id, c.created_at, c.summary
  from compactions c join projects p on p.id = c.project_id;

-- ---------------------------------------------------------------------------------------------------------- recall
create or replace function recall(p_directory text, p_query text default null, p_kind text default null,
                                  p_heading int default null, p_key text default null, p_limit int default null) returns text
language plpgsql stable set search_path = romacode, public as $$
declare
    v_out text;
    v_limit int := case when p_limit is null then null else greatest(p_limit, 1) end;  -- null = no limit
    v_q tsquery := case when nullif(trim(p_query), '') is null then null else websearch_to_tsquery('simple', p_query) end;
begin
    select string_agg(format('[%s] %s = %s  (importance %s, heading %s, %s%s)',
                             kind, key, value, importance, heading_no, to_char(updated_at, 'YYYY-MM-DD'),
                             case when status <> 'active' then ', ' || status else '' end), E'\n'
                      order by importance desc, updated_at desc)
      into v_out
      from (select * from agent_points
             where directory = p_directory
               and status = 'active'
               and (p_kind is null or kind = p_kind)
               and (p_heading is null or heading_no = p_heading)
               and (p_key is null or key = p_key or key ilike '%' || p_key || '%')
               and (v_q is null or search @@ v_q or key ilike '%' || p_query || '%' or value ilike '%' || p_query || '%')
             order by importance desc, updated_at desc
             limit v_limit) t;
    return coalesce(v_out, 'No stored points match.');
end $$;

create or replace function recall_history(p_directory text, p_kind text, p_key text) returns text
language sql stable set search_path = romacode, public as $$
    select coalesce(string_agg(format('%s  [%s] %s = %s', to_char(created_at, 'YYYY-MM-DD HH24:MI'), status, key, value),
                               E'\n' order by created_at desc), 'No history for that key.')
      from agent_points
     where directory = p_directory and kind = p_kind and key = p_key;
$$;

create or replace function recall_data(p_directory text, p_query text default null, p_limit int default null) returns text
language plpgsql stable set search_path = romacode, public as $$
declare
    v_out text;
    v_q tsquery := case when nullif(trim(p_query), '') is null then null else websearch_to_tsquery('simple', p_query) end;
begin
    select string_agg(format(E'#%s %s %s (%s bytes, %s)\n%s', id, source, ref, bytes, to_char(created_at, 'YYYY-MM-DD'),
                             left(content, 1500)), E'\n\n' order by created_at desc)
      into v_out
      from (select * from agent_data
             where directory = p_directory
               and (v_q is null or search @@ v_q or ref ilike '%' || p_query || '%')
             order by created_at desc
             limit (case when p_limit is null then null else greatest(p_limit, 1) end)) t;
    return coalesce(v_out, 'No stored data matches.');
end $$;

create or replace function recall_summaries(p_directory text, p_limit int default 1) returns text
language sql stable set search_path = romacode, public as $$
    select coalesce(string_agg(format(E'--- %s compaction %s (%s)\n%s', reason, id, to_char(created_at, 'YYYY-MM-DD HH24:MI'), summary),
                               E'\n\n' order by created_at desc), 'No earlier compactions.')
      from (select * from agent_summaries where directory = p_directory
             order by created_at desc limit (case when p_limit is null then 1 else greatest(p_limit, 1) end)) t;
$$;

-- The block the server puts into the system prompt at the start of a turn: the most important active points.
create or replace function brief(p_directory text, p_limit int default null) returns text
language sql stable set search_path = romacode, public as $$
    select string_agg(format('- [%s] %s = %s', kind, key, left(value, 300)), E'\n' order by importance desc, updated_at desc)
      from (select * from agent_points where directory = p_directory and status = 'active'
             order by importance desc, updated_at desc limit (case when p_limit is null then null else greatest(p_limit, 1) end)) t;
$$;

-- ---------------------------------------------------------------------------------------------------------- save
create or replace function agent_remember(p_directory text, p_session text, p_kind text, p_key text, p_value text,
                                          p_importance int default 3) returns text
language plpgsql set search_path = romacode, public as $$
declare v_id bigint;
begin
    v_id := remember(p_directory, p_session, null, p_kind, p_key, p_value, p_importance, 'agent');
    return format('Saved point #%s: [%s] %s', v_id, p_kind, p_key);
end $$;

-- Closes the compaction-recorded tasks that a newer compaction summary no longer lists as open:
-- the summary is the merged state of the work, so a task missing from it is finished or dropped.
-- Tasks the agent saved itself (source 'agent') and the user's are never touched.
create or replace function close_tasks_except(p_directory text, p_keys text[]) returns int
language plpgsql set search_path = romacode, public as $$
declare v_count int;
begin
    update memory_points set status = 'done', updated_at = now()
     where project_id = (select id from projects where directory = p_directory)
       and kind in ('task', 'next_step') and status = 'active' and source = 'compaction'
       and not (key = any(p_keys));
    get diagnostics v_count = row_count;
    return v_count;
end $$;

-- ------------------------------------------------------------------------------------------------- read-only login
do $$
begin
    if not exists (select 1 from pg_roles where rolname = 'romacode_agent') then
        create role romacode_agent nologin;
    end if;
    grant usage on schema romacode to romacode_agent;
    grant select on agent_points, agent_data, agent_summaries, key_catalog to romacode_agent;
    grant execute on function recall(text, text, text, int, text, int), recall_history(text, text, text),
                              recall_data(text, text, int), recall_summaries(text, int), brief(text, int) to romacode_agent;
exception when insufficient_privilege then
    raise notice 'romacode_agent role not created (no CREATEROLE); the agent uses the main connection';
end $$;
