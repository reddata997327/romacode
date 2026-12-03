//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.2/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Logged, Options, Route } from "../../lib/fake-server"
//   import { location, server as base } from "../M.1/fixture"
//   import { event } from "../M.1/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AgentsItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub mode: String,
    pub hidden: String,
}

pub fn agents() -> Vec<AgentsItem> {
    vec![
        AgentsItem { id: "build", name: "build", description: "Default agent", mode: "primary", hidden: "false" },
        AgentsItem { id: "plan", name: "plan", description: "Planning agent", mode: "primary", hidden: "false" },
        AgentsItem { id: "general", name: "general", description: "General purpose subagent", mode: "subagent", hidden: "false" },
        AgentsItem { id: "explore", name: "explore", description: "Explores the code", mode: "subagent", hidden: "false" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandsItem {
    pub name: String,
    pub description: String,
    pub source: String,
}

pub fn commands() -> Vec<CommandsItem> {
    vec![
        CommandsItem { name: "review", description: "Review the working tree", source: "command" },
        CommandsItem { name: "init", description: "Create AGENTS.md", source: "command" },
    ]
}
pub const files: Vec<&str> = vec!["src/main.ts", "src/general.ts", "src/", "README.md"];
pub const statusMask_SOURCE: &str = r#"{
  pattern: /^(ctrl\+x q \d+ pending · )?build · model · demo( · ctrl\+p menu)?$/,
  reason: "the ctrl+p menu and pending-prompt hints open M.3's views",
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Options).
pub fn server(_script: String /* Script = {} */) {
    // const options = base({ ...script, events: undefined })
    //   const routes: Route[] = [
    //     { path: "/api/agent", json: listed(agents) },
    //     { path: "/api/command", json: listed(commands) },
    //     { path: "/api/reference", json: listed([]) },
    //     {
    //       path: "/api/fs/find",
    //       json: (entry: Logged) => {
    //         const query = entry.query.query?.[0] ?? ""
    //         return listed(files.filter((file) => file.includes(query)).map((path) => ({ path })))
    //       },
    //     },
    //     { method: "POST", path: "/api/session/ses_mini/command", status: 204 },
    //     { method: "POST", path: "/api/session/ses_mini/shell", status: 204 },
    //     { method: "PATCH", path: "/api/session/ses_mini/inbox/:id", status: 204 },
    //     { method: "DELETE", path: "/api/session/ses_mini/inbox/:id", status: 204 },
    //     ...(script.wait === undefined
    //       ? []
    //       : [{ method: "POST", path: "/api/experimental/session/ses_mini/wait", status: 204, delay: script.wait }]),
    //     // Admitted prompts echo their delivery, so a queued prompt reads back as queued. As the server does, the
    //     // stream announces the admission before the events that follow it: the answer and the stream race, and a
    //     // client that reads the delivery first knows the prompt only from this event.
    //     {
    //       method: "POST",
    //       path: "/api/session/ses_mini/prompt",
    //       json: (entry: Logged) => ({ data: inboxItem(entry) }),
    //       then: (entry: Logged, requests: Logged[]) => {
    //         const item = inboxItem(entry)
    //         const events = script.events?.(item.id, requests) ?? []
    //         if (!events.length) return []
    //         const admitted = { type: "user", payload: item.payload, delivery: item.delivery }
    //         return [event("session.inbox.enqueued", { inboxID: item.id, item: admitted }), ...events]
    //       },
    //     },
    //   ]
    //   return { ...options, routes: [...routes, ...(options.routes ?? [])] }
}
pub const answer_SOURCE: &str = r#"(id: string, reply: string, message = "msg_a4") => [
  event("session.inbox.delivered", { inboxID: id }),
  event("session.execution.started", {}),
  event("session.step.started", {
    assistantMessageID: message,
    agent: "build",
    model: { id: "model", providerID: "demo" },
    snapshot: "snap_1",
    started: 101,
  }),
  event("session.text.delta", { assistantMessageID: message, ordinal: 0, delta: reply }),
  event("session.text.ended", { assistantMessageID: message, ordinal: 0, text: reply }),
  event("session.execution.succeeded", {}),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const leave_SOURCE: &str = r#"[
  { keys: "\x03", settle: 200 },
  { keys: "\x03", settle: 400 },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const opened_SOURCE: &str = r#"{ until: { screen: "Third answer" }, settle: 600, timeout: 30_000 }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// M.1's `ses_mini` server with what the footer prompt needs: the catalogs it completes from (agents, commands,
// references, a file search) and the writes it makes (commands, shells, compaction, inbox changes).





const listed = (data: unknown[]) => ({ location, data })

// The status row's hints open M.3's views: the command menu (`ctrl+p menu`) and the pending prompts
// (`ctrl+x q 1 pending`).
type Script = Omit<NonNullable<Parameters<typeof base>[0]>, "events"> & {
  // How long `session.wait` holds a turn open, in ms.
  wait?: number
  // Events pushed after a prompt, given its ID and the request log (the prompt is its last entry).
  events?: (id: string, requests: Logged[]) => unknown[]
}

const inboxItem = (entry: Logged) => {
  const body = entry.body as { id: string; text: string; delivery?: string }
  return {
    id: body.id,
    sessionID: "ses_mini",
    time: { created: 3 },
    type: "user",
    payload: { text: body.text },
    delivery: body.delivery ?? "steer",
  }
}



// The events of a prompt the server delivers and answers at once.
// Every scenario: `mini -s ses_mini` at 60x20, Ctrl+C twice to leave.
// Waits for the replayed transcript."#;
