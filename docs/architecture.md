# Architecture

The one-server rewrite: what runs where, and how the pieces are linked. The
crate graph below is the whole workspace (`crates/*`, edition-2024 workspace
with `resolver = 3`); the engine crates' per-file port status lives in
[AUDIT-RUST-PORT.md](../AUDIT-RUST-PORT.md).

## The one server

`romacode-server` is std-only: its own HTTP + SSE listener (`httpd.rs`), its
own JSON document model (`json.rs`, the `J` value), its own fetch layer
(`fetch.rs` — plain HTTP over the std streams, HTTPS delegated to `curl` with
URL, key and body handed over on stdin as a `-K -` config so no secret appears
in the process list). The full `/api` surface of the original TypeScript
server lives here: the 39 handler groups under `handlers/`, the route table
(`routes.rs`), the middleware modules, the persistent PTY daemon (`api/ptyd`),
the browser tunnel, machine-link pairing, and voice signaling.

The same listener serves the Roma engine layer (`srv/`): tasks, the
goal-driven scheduler, findings, conversations, triggers, the log ring and the
workspace readers. `src/agent/` is the engine's agent layer (planner, worker
loop, chat bridge ingestion, and the shared tool catalog). `src/provider.rs`
is the single-file catalog for all 97 built-in providers (plus persistent
OpenAI- or Anthropic-compatible custom providers and aliases such as `kimi`,
`qwen`, and `z.ai`). `src/models.rs` is the single-file context catalog.
`src/pentest/` is the agent-facing pentesting boundary: task/workflow
classification, scope matching helpers, and authorized-engagement prompt context.
Its engine tools are merged into the interactive tool schemas and dispatcher.

## The engine crates

The Roma engine (the Go tree `Roma-pure`, ported file-by-file) is split into
standalone crates, each keeping its original module path depth so the moved
files compile with their original `crate::…` links:

`roma` (the shared engine types: `RomaError`, `Ctx`, `Result`, plus the
triage severity gate) → `config`, `db` (SQLite store carrying the PostgreSQL
schema port), `llmpool` (the provider failover chain and health registry),
`guard` (the preToolUse/postToolUse tool gate), `egress`, `intercept`,
`traffic`, `evidence`, `enrich`, `knowledge`, `mcphttp`, `notify`,
`sandbox`, `sidequestion`, `chatbridge`, `archivestore`, `ghidra`, `report`
(the task report renderer), `llmrec` (per-call trail) — with the agent layer
inside `romacode-server/src/agent` and the HTTP surface in
`romacode-server/src/srv`.

Server-side reply classification lives in `refusal.rs`. Its default policy is
non-blocking (`detect` + `allow`), so the server neither pre-refuses prompts nor
discards model answers unless the operator explicitly enables `enforce`. When
retry is explicitly enabled, retries receive additional authorized-scope context
instead of replaying an identical prompt. The policy and verdict ledger remain
available at `GET/POST /api/llm/refusal`.

Skills (`skills.rs`) combine project, home, and built-in security skills. Up to two
task-matched skills are loaded directly into the system prompt per turn, and the
`skill` tool remains available for explicit or supporting-file loads. Memory uses
PostgreSQL for long-term cross-session storage, per-session working memory for
short-term continuity, and persistent local working points for prompt briefs and
recall fallback when PostgreSQL is offline. When no model is pinned, the first
provider/model choice is ranked against the task (fast extraction, coding, or
security reasoning); explicit session/config model selections are never replaced.

## The TUI stack

`romatui` (the self-hosted Rust port of OpenTUI, pinned by rev) brings the
native renderer; its linux-x64 native library is vendored inside the pinned
checkout, and `script/romatui-native.ts` — the hook `bun run cargo` fronts
every cargo invocation with — installs a release's library when a checkout is
pruned or another platform is built. `romacode-ui` holds the widgets, themes
and tree-sitter grammars (`assets/queries/`), `romacode-tui` the full-screen
application (its attention sounds embed the audio files under the workspace's
`ui/src/assets/audio/`), and `romacode-plugin` runs TypeScript plugins on a
shared Bun process (`plugin/src/pipe/`) against the contract `romacode-plugin-abi`
defines — see [plugin-abi.md](plugin-abi.md).

## The service lifecycle

`romacode-service` finds, probes and starts the server as a background
service (`crates/service`): `discover` locates a running instance, `probe`
checks readiness and version, `ensure` starts or replaces it, `spawn` and
`standalone` cover the daemonized and foreground paths, `stop` and
`server_command` the teardown, `handoff` the restart in place.

A version-gated `ensure` replaces a running service only when its caller
required a version: the replacement negotiates a handoff that keeps the
persistent terminals (the PTY daemon survives the restart) and gives up when
the running server's version does not meet the requirement. `probe` reports
the same readiness facts the replace decision consumes. A plain `ensure`
without a version requirement never replaces a healthy service.

## rtools

`rtools-core` is the graph engine (nodes, edges, the JSONL op envelope); the
21 `rtools-*` category crates are each a library callable in-process and a
binary. All 777 roster tools dispatch to real working logic — the testing
gates and the build live in `docs/rtools-README.md`.

## Tooling

`bun run cargo` fronts cargo with the native-library hook;
`bun run generate` / `check:drift` / `check:plugin-types` keep the derived
artifacts (the plugin ABI schema and the plugin d.ts) in step with their
sources; `bun run live` is the server development loop; `bun run perf`
profiles the server under `perf stat`. `cargo deny` runs the license, ban,
source and advisory checks (`check:deny`, `check:advisories`).
