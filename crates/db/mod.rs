// Package root for `db` - replaces Go's `package db` clause.

// ---- linking (structure split) ------------------------------------------
// The engine-wide types every module file links against (`crate::Ctx`,
// `crate::RomaError`, `crate::Result`) are defined once in the slim roma
// crate and re-exported here, so the moved files compile with their
// original `crate::…` paths.

// The engine-wide types (`crate::Ctx`, `crate::RomaError`, `crate::Result`).
#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(unused_imports)]
#![allow(clippy::all)]
#![allow(unused_attributes)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_parens)]
#![allow(path_statements)]
#![allow(unreachable_patterns)]
#![allow(unused_braces)]
#![allow(unused_labels)]
#![allow(unused_must_use)]
pub use romacode_roma::{Ctx, Result, RomaError};

// The package root, kept at its original path depth (`crate::db::…`) so the
// moved files compile with their original links.
pub mod db {
    #[path = "activity_outbox.rs"] pub mod activity_outbox;
    #[path = "asset_dsl.rs"] pub mod asset_dsl;
    #[path = "asset_intercept.rs"] pub mod asset_intercept;
    #[path = "asset_intercept_match.rs"] pub mod asset_intercept_match;
    #[path = "assets.rs"] pub mod assets;
    #[path = "browser_mcp.rs"] pub mod browser_mcp;
    #[path = "chat_bridge_approvals.rs"] pub mod chat_bridge_approvals;
    #[path = "chat_bridges.rs"] pub mod chat_bridges;
    #[path = "chat_mentions.rs"] pub mod chat_mentions;
    #[path = "commands.rs"] pub mod commands;
    #[path = "companies.rs"] pub mod companies;
    #[path = "company_scope.rs"] pub mod company_scope;
    #[path = "config.rs"] pub mod config;
    #[path = "constants.rs"] pub mod constants;
    #[path = "constraints.rs"] pub mod constraints;
    #[path = "conversation.rs"] pub mod conversation;
    #[path = "cors_verification.rs"] pub mod cors_verification;
    #[path = "coverage_ledger.rs"] pub mod coverage_ledger;
    #[path = "db.rs"] pub mod db;
    #[path = "digest.rs"] pub mod digest;
    #[path = "exploration.rs"] pub mod exploration;
    #[path = "exploration_sources.rs"] pub mod exploration_sources;
    #[path = "global.rs"] pub mod global;
    #[path = "finding_assets.rs"] pub mod finding_assets;
    #[path = "finding_dedup_pool.rs"] pub mod finding_dedup_pool;
    #[path = "finding_retests.rs"] pub mod finding_retests;
    #[path = "finding_traffic.rs"] pub mod finding_traffic;
    #[path = "finding_traffic_archive.rs"] pub mod finding_traffic_archive;
    #[path = "finding_verification.rs"] pub mod finding_verification;
    #[path = "findings.rs"] pub mod findings;
    #[path = "intent_admission.rs"] pub mod intent_admission;
    #[path = "intent_context.rs"] pub mod intent_context;
    #[path = "intent_schedule.rs"] pub mod intent_schedule;
    #[path = "intercept.rs"] pub mod intercept;
    #[path = "intercept_detail.rs"] pub mod intercept_detail;
    #[path = "intercept_execution.rs"] pub mod intercept_execution;
    #[path = "intercept_pending_summary.rs"] pub mod intercept_pending_summary;
    #[path = "intercept_persistence_seed.rs"] pub mod intercept_persistence_seed;
    #[path = "lessons.rs"] pub mod lessons;
    #[path = "llm_context.rs"] pub mod llm_context;
    #[path = "llm_usage.rs"] pub mod llm_usage;
    #[path = "llmhealth.rs"] pub mod llmhealth;
    #[path = "llmretry.rs"] pub mod llmretry;
    #[path = "logs.rs"] pub mod logs;
    #[path = "migrate.rs"] pub mod migrate;
    #[path = "migrations_list.rs"] pub mod migrations_list;
    #[path = "nkey.rs"] pub mod nkey;
    #[path = "notification.rs"] pub mod notification;
    #[path = "notification_delivery.rs"] pub mod notification_delivery;
    #[path = "planner_focus.rs"] pub mod planner_focus;
    #[path = "planner_progress.rs"] pub mod planner_progress;
    #[path = "proxy_pool.rs"] pub mod proxy_pool;
    #[path = "retarget.rs"] pub mod retarget;
    #[path = "secrets.rs"] pub mod secrets;
    #[path = "settings.rs"] pub mod settings;
    #[path = "side_questions.rs"] pub mod side_questions;
    #[path = "skill_gaps.rs"] pub mod skill_gaps;
    #[path = "skill_usage.rs"] pub mod skill_usage;
    #[path = "store.rs"] pub mod store;
    #[path = "target_gate_posture.rs"] pub mod target_gate_posture;
    #[path = "target_pins.rs"] pub mod target_pins;
    #[path = "task_archive_aggregate_stats.rs"] pub mod task_archive_aggregate_stats;
    #[path = "task_archives.rs"] pub mod task_archives;
    #[path = "task_archives_restore.rs"] pub mod task_archives_restore;
    #[path = "task_assets.rs"] pub mod task_assets;
    #[path = "task_assets_context.rs"] pub mod task_assets_context;
    #[path = "task_categories.rs"] pub mod task_categories;
    #[path = "task_context.rs"] pub mod task_context;
    #[path = "task_credentials.rs"] pub mod task_credentials;
    #[path = "task_intercept.rs"] pub mod task_intercept;
    #[path = "task_outcome.rs"] pub mod task_outcome;
    #[path = "task_scope.rs"] pub mod task_scope;
    #[path = "task_scope_egress.rs"] pub mod task_scope_egress;
    #[path = "task_templates.rs"] pub mod task_templates;
    #[path = "tasks.rs"] pub mod tasks;
    #[path = "testpg.rs"] pub mod testpg;
    #[path = "tool_usage.rs"] pub mod tool_usage;
    #[path = "tools.rs"] pub mod tools;
    #[path = "traffic_rewrite.rs"] pub mod traffic_rewrite;
    #[path = "traffic_tamper_hooks.rs"] pub mod traffic_tamper_hooks;
    #[path = "triggers.rs"] pub mod triggers;
    #[path = "users.rs"] pub mod users;
    #[path = "util.rs"] pub mod util;
}
