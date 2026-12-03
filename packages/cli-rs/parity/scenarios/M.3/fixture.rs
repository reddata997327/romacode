//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.3/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Logged, Options, Route } from "../../lib/fake-server"
//   import { event, server as base } from "../M.2/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellPermissionItem {
    pub id: String,
    pub sessionID: String,
    pub action: String,
    pub resources: String,
    pub save: String,
    pub source: String,
}

pub fn shellPermission() -> Vec<ShellPermissionItem> {
    vec![
        ShellPermissionItem { id: "per_shell", sessionID: "ses_mini", action: "shell", resources: "[\"ls -la\"]", save: "[\"ls *\"]", source: "{\"type\": \"tool\", \"messageID\": \"msg_tool\", \"id\": \"tool_1\"}" },
    ]
}
pub const fetchPermission_SOURCE: &str = r#"{
  id: "per_fetch",
  sessionID: "ses_mini",
  action: "webfetch",
  resources: ["https://example.com"],
  metadata: { url: "https://example.com" },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeployFormItem {
    pub id: String,
    pub sessionID: String,
    pub title: String,
    pub metadata: String,
    pub fields: String,
}

pub fn deployForm() -> Vec<DeployFormItem> {
    vec![
        DeployFormItem { id: "frm_deploy", sessionID: "ses_mini", title: "Deploy the build", metadata: "{\"message\": \"Pick where the build goes.\"}", fields: "[{\"type\": \"boolean\", \"key\": \"confirm\", \"title\": \"Run the deploy?\", \"required\": true}, {\"type\": \"string\", \"key\": \"target\", \"title\": \"Target\", \"options\": [{\"value\": \"staging\", \"label\": \"Staging\", \"description\": \"the test cluster\"}, {\"value\": \"prod\", \"label\": \"Production\"}]}]" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NameFormItem {
    pub id: String,
    pub sessionID: String,
    pub title: String,
    pub fields: String,
}

pub fn nameForm() -> Vec<NameFormItem> {
    vec![
        NameFormItem { id: "frm_name", sessionID: "ses_mini", title: "Name the release", fields: "[{\"type\": \"string\", \"key\": \"name\", \"title\": \"Release name\", \"required\": true}]" },
    ]
}
// Original TypeScript signature (returns Options).
pub fn server(_script: String /* Script = {} */) {
    // const options = base(script)
    //   const routes: Route[] = [
    //     { path: "/api/session/ses_mini/permission", json: { data: script.permissions ?? [] } },
    //     { path: "/api/session/ses_mini/form", json: { data: script.forms ?? [] } },
    //     { path: "/api/session/ses_mini/message/msg_tool", json: { data: toolMessage } },
    //     {
    //       method: "POST",
    //       path: "/api/session/ses_mini/permission/:id/reply",
    //       status: 204,
    //       then: (entry: Logged) => [
    //         event("permission.replied", {
    //           requestID: entry.path.split("/").at(-2),
    //           reply: (entry.body as { decision: string }).decision,
    //         }),
    //       ],
    //     },
    //     {
    //       method: "POST",
    //       path: "/api/session/ses_mini/form/:id/reply",
    //       status: 204,
    //       then: (entry: Logged) => [
    //         event("form.replied", { id: entry.path.split("/").at(-2), answer: (entry.body as { answer: unknown }).answer }),
    //       ],
    //     },
    //     {
    //       method: "DELETE",
    //       path: "/api/session/ses_mini/form/:id",
    //       status: 204,
    //       then: (entry: Logged) => [event("form.cancelled", { id: last(entry) })],
    //     },
    //     {
    //       method: "PATCH",
    //       path: "/api/session/ses_mini/inbox/:id",
    //       status: 204,
    //       then: (entry: Logged) => [
    //         event("session.inbox.delivery.changed", {
    //           inboxID: last(entry),
    //           delivery: (entry.body as { delivery: string }).delivery,
    //         }),
    //       ],
    //     },
    //     {
    //       method: "DELETE",
    //       path: "/api/session/ses_mini/inbox/:id",
    //       status: 204,
    //       then: (entry: Logged) => [event("session.inbox.cancelled", { inboxID: last(entry) })],
    //     },
    //   ]
    //   return { ...options, routes: [...routes, ...(options.routes ?? [])] }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// M.2's `ses_mini` server with the requests M.3's footer views answer: pending permissions and forms listed when
// mini opens the session, the replies they send, and the inbox changes the pending-prompt panel makes. Each write
// pushes the event the real server sends once it took effect.




// A shell call waiting for permission; its tool input lives in message `msg_tool`.
// A request that saves nothing, so it offers no "Always allow".
const toolMessage = {
  id: "msg_tool",
  type: "assistant",
  sessionID: "ses_mini",
  agent: "build",
  model: { providerID: "demo", id: "model" },
  content: [
    {
      type: "tool",
      id: "tool_1",
      name: "shell",
      state: { status: "running", input: { command: "ls -la", description: "List files" }, metadata: {} },
      time: { created: 40 },
    },
  ],
  cost: 0,
  tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
  time: { created: 40 },
}

type Script = Parameters<typeof base>[0] & {
  permissions?: unknown[]
  forms?: unknown[]
}

const last = (entry: Logged) => entry.path.split("/").at(-1) ?? """#;
