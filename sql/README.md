# romacode memory (PostgreSQL)

| file | what it is |
|---|---|
| `postgresql.sql` | **the database**: tables, the key catalog, and the write functions the compaction agent uses |
| `agent.sql` | **the SQL file for the AI agent**: read views and `recall*` / `brief` / `agent_remember` functions, optional read-only role `romacode_agent` |
| `<store>/memory/<project>-<hash>/points.sql` | every compaction summary + key point, written by the compaction agent (replayable) |
| `<store>/memory/<project>-<hash>/data.sql` | data that came in from outside during tasks (web, search, MCP) |

## Connect

    export ROMACODE_DATABASE_URL='postgresql://user:password@host:5432/romacode?sslmode=require'

or put that link on the first line of `<store>/postgres.url`. `psql` (the PostgreSQL client) must be installed.
The server applies `postgresql.sql` and `agent.sql` itself on start (idempotent). Optional: `ROMACODE_AGENT_DATABASE_URL`
(a login of role `romacode_agent`, read-only recall), `ROMACODE_PSQL` (path of psql), `ROMACODE_MEMORY=off`.
Without a database the `.sql` files are still written; replay them later with `psql "$ROMACODE_DATABASE_URL" -f points.sql`.

## Where each key goes

| heading | kinds (key pattern) |
|---|---|
| 1 Project & Goal | `goal.<name>`, `stack.<part>`, `project.<aspect>` |
| 2 Decisions & Constraints | `decision.<topic>`, `constraint.<topic>`, `preference.<topic>` |
| 3 Files & Code Touched | `file.<relative/path>` |
| 4 Commands, Errors & Fixes | `command.<name>`, `error.<id>`, `fix.<id>` |
| 5 Current State | `state.<aspect>` |
| 6 Open Tasks & Next Steps | `task.<name>`, `next.<n>` |
| 7 Key Facts to Remember | `fact.<topic>`, `data.<source>.<name>` |

One active value per `(project, kind, key)`: a newer value marks the older row `superseded` (history is kept).
Tables: `projects`, `sessions`, `compactions` (+ `compaction_sections`, the 7 headings split), `memory_points`,
`data_records`, `key_catalog`.

## Flow

task runs -> 95% agent ready -> 97% summary written -> compaction agent (background) extracts points ->
`points.sql` + database -> next turn: system prompt gets the top 15 points, the agent calls `memory_recall`
(scope `points`, `history`, `data`, `summaries`) and `memory_save` whenever it needs the past.
