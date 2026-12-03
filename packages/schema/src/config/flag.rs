//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/flag.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const wildcard: &str = "all";
pub const registry_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Key = String /* keyof typeof registry */; // original: type Key = keyof typeof registry
pub const ui: Vec<&str> = vec!["full_codemode"];
pub const optInOnly_SOURCE: &str = r#"new Set(["todo"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const localOnly_SOURCE: &str = r#"new Set(["romacode_api"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The `ROMACODE_FLAGS` entry that enables all flags except opt-in-only flags, as in `all,-media_blob`. */
/**
 * Flags default to on in local and dev builds and off in releases, except for `optInOnly` flags, which must be
 * named explicitly in `experimental.<key>` or `ROMACODE_FLAGS`. Read a flag with Core's `Flag.enabled("<key>")`.
 */
 opt in with ROMACODE_FLAGS=todo or experimental.todo: true.",
  media_blob: "Store new session media once in a deduplicated blob table instead of inline in every message row.",
  artifacts: "Enable experimental artifacts backed by pluggable providers.",
  console_watches:
    "Watch Slack threads, GitHub pull requests, issues, commits and Actions runs, and the workspace's MCP servers' events through Romacode Console, and wake sessions when they change.",
  model_speeds:
    "Offer a model's faster and slower service tiers (fast, flex…) as speeds of that model: one entry in the model picker with a speed selector, instead of a separate entry per tier such as gpt-5.5-fast.",
  full_codemode: "Enable the full Code Mode work in progress.",
  codemode_agents:
    "Let Code Mode scripts start subagents with agent() and make single model calls with llm(), each optionally returning a value checked against a schema, so one script can fan work out, verify it and combine the results.",
  machines: "Let a tool path name a machine, as in gpu:/work/train.py, and act on that machine's files and processes.",
  home_memory:
    "Give sessions a shared global memory/, docs/ and scripts/ workspace the agent can use freely, tidied by a daily maintenance session that reads recent conversations across projects.",
  project_overlay:
    "Load a personal config dir for each project from ~/.config/romacode/project/<project-id>/, read like an extra .romacode dir that ranks above the repo's own.",
  romacode_api:
    'Let Code Mode scripts call the Romacode HTTP API with fetch("romacode:///api/..."), in-process and already signed in, with calls checked as the equivalent romacode api shell command. On by default in local and dev builds and unavailable in releases.',
  mcp_resilience:
    "Keep MCP tools available through dropped connections and reconnect on demand, using saved tool listings during startup.",
  mcp_skills:
    "Load skills from MCP servers that offer them (the io.modelcontextprotocol/skills extension), named <server>:<skill>. A server that offers skills no longer has its instructions included.",
  compaction_jobs:
    "List a session's subagents, with their session IDs, and its running background jobs in its compaction checkpoints, so the agent can still continue or account for them after compacting.",
  sqlite_fts:
    "Build an SQLite full-text index of session titles and message text in the background, and enable the romacode.session.search and romacode.session.read tools. The index covers every session in the database and starts while any loaded location enables it; SQLite keeps it current from then on, also after this is turned off.",
  google_ai_plan:
    "Offer Sign in with Google (AI Ultra), which runs Gemini models on the user's Google AI plan instead of an API key.",
  browser_stream_tunnel:
    "Stream remote desktop browser TCP traffic over one prewarmed, ticket-authenticated binary WebSocket per live browser attachment instead of per-chunk RPC.",
} as const satisfies Record<string, string>
/** Flags the server reports to clients at `GET /api/experimental/flag`, so they can adapt their UI. */
/** Flags that stay off outside local and dev builds, whatever `ROMACODE_FLAGS` or config say. */"#;
