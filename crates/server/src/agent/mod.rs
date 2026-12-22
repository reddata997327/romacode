//! The `agent` folder of the roma server: the whole agent side of the crate.
//!
//! * `agent.rs`   — the turn loop (moved out of `lib.rs`): prompt → streamed
//!                  provider call → tool execution → assistant message.
//! * `session.rs` — the session state around the loop: claiming, the prompt
//!                  inbox, steers, the provider target, history building.
//! * `prompt.rs`  — the system prompt assembly.
//! * `permission.rs` — the agent-side permission gate over roma's own store.
//!
//! The remaining modules are the tool/support layer the roma agent shares with
//! the Roma engine port (`romacode-roma`): the planner / worker / main-agent
//! runners, the engine tool catalog, the finding / fact / goal registries, and
//! the small detectors and ledgers that keep long runs observable. Every
//! module is std-only and speaks `json::J`, like the rest of the server.

pub mod agent;
pub mod antipoll;
pub mod assembly;
pub mod bbot_ingest;
pub mod bbot_ingest_tool;
pub mod bedrock_gateway;
pub mod budget;
pub mod cancelcause;
pub mod capability;
pub mod capture;
pub mod chat;
pub mod coldgraph;
pub mod constraints;
pub mod coverage;
pub mod coverage_ledger;
pub mod data_envelope;
pub mod deferred;
pub mod discovery_gate;
pub mod fact_assets;
pub mod fact_input;
pub mod fact_input_legacy;
pub mod filetools;
pub mod filetools_identity;
pub mod filetools_identity_linux;
pub mod filetools_identity_other;
pub mod filetools_other;
pub mod filetools_unix;
pub mod finding_fingerprint;
pub mod finding_recorder;
pub mod finding_workflow;
pub mod gate_constant;
pub mod goals;
pub mod hypothesis;
pub mod intent_context;
pub mod knowledge_tool;
pub mod mainagent;
pub mod noise_profile;
pub mod permission;
pub mod planner;
pub mod planner_focus;
pub mod planner_progress;
pub mod prompt;
pub mod promptcatalog;
pub mod provider;
pub mod providerstop;
pub mod retester;
pub mod runinfo;
pub mod sandbox;
pub mod scan_ingest;
pub mod scan_ingest_tool;
pub mod session;
pub mod side_questions;
pub mod spill;
pub mod task_brief;
pub mod taskclock;
pub mod terminalreason;
pub mod toolcatalog;
pub mod toolrag;
pub mod tools;
pub mod tools_creds;
pub mod tools_digest;
pub mod tools_ghidra;
pub mod tools_insert;
pub mod triage;
pub mod untrusted_boundary;
pub mod untrusted_prompt;
pub mod webfetch;
pub mod worker;
pub mod wrapup;
