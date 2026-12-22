# AUDIT-RUST-PORT.md — the Rust port's per-file status map

Every module file of the Roma engine crates carries a `// STATUS:` header —
`real implementation`, `partial implementation` (its body names what is
simplified, next to `see Go source` notes), or `typed port` (types and
signatures mirror the Go file; the runtime behavior lives in the crate's
shared helpers). This map is generated from those headers; regenerate it
with `scripts/gen_audit_doc.py` and commit the result.

**Totals: 204 status-bearing files — 71 real implementation, 72 partial implementation, 60 typed port, 1 other.**

## Per crate

| crate | files | real | partial | typed port |
|---|---|---|---|---|
| `roma` | 1 | 1 | 0 | 0 |
| `archivestore` | 2 | 2 | 0 | 0 |
| `chatbridge` | 6 | 3 | 3 | 0 |
| `config` | 2 | 2 | 0 | 0 |
| `db` | 82 | 15 | 31 | 36 |
| `egress` | 3 | 2 | 0 | 1 |
| `enrich` | 2 | 1 | 1 | 0 |
| `evidence` | 2 | 1 | 1 | 0 |
| `ghidra` | 2 | 1 | 1 | 0 |
| `guard` | 2 | 2 | 0 | 0 |
| `intercept` | 23 | 23 | 0 | 0 |
| `knowledge` | 2 | 1 | 0 | 1 |
| `llmpool` | 2 | 2 | 0 | 0 |
| `llmrec` | 4 | 3 | 1 | 0 |
| `mcphttp` | 3 | 1 | 2 | 0 |
| `notify` | 17 | 1 | 8 | 8 |
| `report` | 3 | 3 | 0 | 0 |
| `sandbox` | 10 | 2 | 7 | 1 |
| `sidequestion` | 5 | 1 | 0 | 4 |
| `traffic` | 31 | 4 | 17 | 9 |

## Real implementation (71)

* `roma/triage.rs`
* `archivestore/s3.rs` — S3 PUT/GET/DELETE with real AWS SigV4
* `archivestore/small_shared.rs`
* `chatbridge/config.rs` — secret masking (MaskConfig), masked-value
* `chatbridge/router.rs` — real command parsing, a registry of command
* `chatbridge/small_shared.rs`
* `config/config.rs` — (live boot path).
* `config/task_user_agents.rs`
* `db/db/activity_outbox.rs`
* `db/db/constants.rs`
* `db/db/conversation.rs`
* `db/db/db.rs` — (SQLite runtime store; PostgreSQL DDL preserved
* `db/db/exploration.rs`
* `db/db/findings.rs`
* `db/db/global.rs`
* `db/db/llm_usage.rs`
* `db/db/llmhealth.rs`
* `db/db/migrate.rs` — . Migration SQL embedded via the generated
* `db/db/nkey.rs` — (ported subset - signatures mirror the Go file).
* `db/db/store.rs`
* `db/db/testpg.rs` — (psql subprocess probe). The SQLite runtime
* `db/db/users.rs` — . Storage-only read/write layer for the tables
* `db/db/util.rs`
* `egress/egress/pace.rs`
* `egress/small_shared.rs`
* `enrich/small_shared.rs`
* `evidence/small_shared.rs`
* `ghidra/ghidra_shared.rs`
* `guard/guard.rs` — the preToolUse gate compiles a static
* `guard/guard_shared.rs`
* `intercept/alwaysallow_denylist.rs` — the argv always-allow denylist (interpreter/exec programs never auto-allowed).
* `intercept/argv.rs` — argv tokenisation, prefix extraction and rule-argv matching.
* `intercept/argv_compound.rs` — (simplified from the 1863-Go-LOC origin) - compound-aware bash splitting and per-command rule matching.
* `intercept/assessment_identification.rs` — the assessment User-Agent stamping.
* `intercept/closed_judge.rs` — deterministic closed judge (prompt assembly, keyword verdicts, verdict parsing); the LLM call stays with the caller.
* `intercept/direct_hop.rs` — the direct-hop descriptor (pinned targets bypass proxies).
* `intercept/engine_state.rs`
* `intercept/persistence.rs` — persistence-tool recognition and the ask-by-default persistence decision.
* `intercept/prompt.rs` — judge-prompt fallback, code-fence stripping and verdict parsing.
* `intercept/review_context.rs` — the review context bag (working dir + background) over the ctx registry.
* `intercept/risk.rs` — ScoreRisk scores destructive commands,
* `intercept/runtime_egress.rs` — the runtime-egress ownership heuristic over the tool input.
* `intercept/stateful_guard.rs` — the stateful target guard: mutation leases, heartbeats, baselines and HTTP classification (baselined by tests).
* `intercept/target.rs` — target normalisation plus hostname/IPv4-form validation.
* `intercept/target_dial.rs` — `dialTarget`/`dialAddrs` perform a bounded
* `intercept/target_exempt.rs` — exemption validation, non-public address checks and the SSRF exemption voiding.
* `intercept/target_extract.rs` — target extraction (URL/ip/host scans) with validation helpers.
* `intercept/target_gate.rs` — the target gate (pin > grant > exemption > block) over the engine_state registries; `targetStore` stays a documented interface placeholder.
* `intercept/target_redirect.rs` — redirect-hop checks against the scope grants.
* `intercept/target_rendered.rs` — rendered-input gating over the scope grants.
* `intercept/target_request.rs` — target-request records and naming/reason helpers over the registry-backed ask pipeline.
* `intercept/target_resolve.rs` — std DNS lookup against the resolve-cache registry; the `Resolver` interface stays a documented placeholder.
* `intercept/trace.rs` — the trace ring appends/binds/completes
* `knowledge/small_shared.rs`
* `llmpool/llmpool/health.rs`
* `llmpool/llmpool/pool.rs` — (live engine path).
* `llmrec/capture.rs` — per-context capture slots (request + capped
* `llmrec/llmrec.rs` — record()/recordUsage()/reportStop() keep the
* `llmrec/small_shared.rs`
* `mcphttp/mcp_shared.rs`
* `notify/notify_shared.rs`
* `report/findings.rs`
* `report/quality.rs`
* `report/report.rs`
* `sandbox/kube_client.rs` — (ported subset - signatures mirror the Go file).
* `sandbox/sandbox_shared.rs`
* `sidequestion/small_shared.rs`
* `traffic/ca.rs` — a live X.509 CA on ECDSA P-256 (ring)
* `traffic/hookvm/eval.rs`
* `traffic/socks5.rs`
* `traffic/traffic_shared.rs`

## Partial implementation (what is simplified is named in the body) (72)

* `chatbridge/bridge.rs` — real behavior: Kinds() derives from the
* `chatbridge/outbound.rs` — real behavior: fenced-code drop, explicit
* `chatbridge/telegram.rs` — real Bot API client (call/Send/
* `db/db/assets.rs` — core bodies ported; 33 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/browser_mcp.rs` — core bodies ported; 5 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/companies.rs` — core bodies ported; 12 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/config.rs` — core bodies ported; 47 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/cors_verification.rs` — core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/coverage_ledger.rs` — core bodies ported; 10 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/exploration_sources.rs` — core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/finding_assets.rs` — core bodies ported; 10 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/finding_retests.rs` — core bodies ported; 6 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/finding_traffic.rs` — core bodies ported; 22 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/finding_traffic_archive.rs` — core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/intercept.rs` — core bodies ported; 26 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/lessons.rs` — core bodies ported; 14 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/notification.rs` — core bodies ported; 15 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/notification_delivery.rs` — core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/proxy_pool.rs` — core bodies ported; 15 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/retarget.rs` — core bodies ported; 11 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/secrets.rs` — core bodies ported; 19 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/settings.rs` — core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/side_questions.rs` — core bodies ported; 13 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/target_pins.rs` — core bodies ported; 20 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/task_archive_aggregate_stats.rs` — core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/task_archives.rs` — core bodies ported; 27 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/task_archives_restore.rs` — core bodies ported; 18 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/task_intercept.rs` — core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/task_scope_egress.rs` — core bodies ported; 6 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/task_templates.rs` — core bodies ported; 5 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/tasks.rs` — core bodies ported; 17 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/tools.rs` — core bodies ported; 5 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/traffic_rewrite.rs` — core bodies ported; 5 item(s) simplified or omitted (see `see Go source` notes in body).
* `db/db/traffic_tamper_hooks.rs` — core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).
* `enrich/enrich.rs` — core bodies ported; 4 item(s) simplified or omitted (see `see Go source` notes in body).
* `evidence/store.rs` — core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).
* `ghidra/client.rs` — core bodies ported; 4 item(s) simplified or omitted (see `see Go source` notes in body).
* `llmrec/context_telemetry.rs` — MeasureContext (per-segment byte counts)
* `mcphttp/client.rs` — core bodies ported; 15 item(s) simplified or omitted (see `see Go source` notes in body).
* `mcphttp/ssrf.rs` — core bodies ported; 0 item(s) simplified or omitted (see `see Go source` notes in body).
* `notify/dingtalk.rs` — core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).
* `notify/email.rs` — core bodies ported; 5 item(s) simplified or omitted (see `see Go source` notes in body).
* `notify/feishu.rs` — core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).
* `notify/http.rs` — core bodies ported; 6 item(s) simplified or omitted (see `see Go source` notes in body).
* `notify/slack.rs` — core bodies ported; 4 item(s) simplified or omitted (see `see Go source` notes in body).
* `notify/telegram.rs` — core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).
* `notify/webhook.rs` — core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).
* `notify/wecom.rs` — core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).
* `sandbox/client.rs` — core bodies ported; 5 item(s) simplified or omitted (see `see Go source` notes in body).
* `sandbox/docker.rs` — core bodies ported; 16 item(s) simplified or omitted (see `see Go source` notes in body).
* `sandbox/kube.rs` — core bodies ported; 19 item(s) simplified or omitted (see `see Go source` notes in body).
* `sandbox/policy.rs` — core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).
* `sandbox/proxy.rs` — core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).
* `sandbox/runner.rs` — core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).
* `sandbox/validate.rs` — core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/cakey_unix.rs` — core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/evidence.rs` — core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/har.rs` — core bodies ported; 13 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/hookvm/stdlib.rs` — core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/hookvm/validate.rs` — core bodies ported; 6 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/pace.rs` — core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/raw_tcp.rs` — core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/rewrite/compile.rs` — core bodies ported; 0 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/rewrite/engine.rs` — core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/rewrite/matchers_export.rs` — core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/rewrite/rule.rs` — core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/rewrite/trace.rs` — core bodies ported; 0 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/rewrite_hooks.rs` — core bodies ported; 7 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/socks5_udp.rs` — core bodies ported; 7 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/stream.rs` — the stream-store helpers below are real;
* `traffic/traffic.rs` — core bodies ported; 63 item(s) simplified or omitted (see `see Go source` notes in body).
* `traffic/transparent.rs` — core bodies ported; 4 item(s) simplified or omitted (see `see Go source` notes in body).

## Typed port (60)

* `db/db/asset_dsl.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/asset_intercept.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/asset_intercept_match.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/chat_bridge_approvals.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/chat_bridges.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/chat_mentions.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/commands.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/company_scope.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/constraints.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/digest.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/finding_dedup_pool.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/finding_verification.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/intent_admission.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/intent_context.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/intent_schedule.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/intercept_detail.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/intercept_execution.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/intercept_pending_summary.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/intercept_persistence_seed.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/llm_context.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/llmretry.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/logs.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/planner_focus.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/planner_progress.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/skill_gaps.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/skill_usage.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/target_gate_posture.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/task_assets.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/task_assets_context.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/task_categories.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/task_context.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/task_credentials.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/task_outcome.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/task_scope.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/tool_usage.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `db/db/triggers.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `egress/egress/checkpoint.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `knowledge/knowledge.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `notify/channel.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `notify/event.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `notify/filter.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `notify/html.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `notify/markdown.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `notify/mask.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `notify/notify.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `notify/render.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `sandbox/types.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `sidequestion/capture.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `sidequestion/context.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `sidequestion/request.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `sidequestion/service.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/archive.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/cakey_other.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/external.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/fts_queue.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/raw_udp.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/replay.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/rewrite_flow.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/transparent_linux.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
* `traffic/transparent_other.rs` — types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
