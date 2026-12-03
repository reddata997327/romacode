//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Logged, Options, Route } from "../../lib/fake-server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const directory: &str = "/tmp/run";
pub const location_SOURCE: &str = r#"{ directory, project: { id: "proj_test", directory, canonical: directory } }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const session_SOURCE: &str = r#"(id = "ses_run", extra: Record<string, unknown> = {}) => ({
  id,
  title: "",
  projectID: "proj_test",
  cost: 0,
  tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
  time: { created: 1, updated: 1 },
  location: { directory },
  ...extra,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const event_SOURCE: &str = r#"(type: string, data: Record<string, unknown>, created = 10) => ({
  id: `evt_${type.replace(/\W/g, "")}${String(++counter).padStart(8, "0")}`,
  created,
  type,
  durable: { aggregateID: "ses_run", seq: counter },
  data: { sessionID: "ses_run", ...data },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn promptID(_requests: Vec<Logged>) {
    // const prompt = requests.findLast((entry) => entry.method === "POST" && entry.path.endsWith("/prompt"))
    //   return (prompt?.body as { id?: string } | undefined)?.id ?? "msg_missing"
}
pub const delivered_SOURCE: &str = r#"(id: string) => event("session.inbox.delivered", { inboxID: id }, 5)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const succeeded_SOURCE: &str = r#"() => event("session.execution.succeeded", {}, 90)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn textStep(_text: String, _extra: Vec<String /* unknown[] = */>) {
    // return [
    //     event(
    //       "session.step.started",
    //       {
    //         assistantMessageID: "msg_a",
    //         agent: "build",
    //         model: { id: "model", providerID: "demo" },
    //         snapshot: "snap_1",
    //         started: 11,
    //       },
    //       11,
    //     ),
    //     event("session.text.started", { assistantMessageID: "msg_a", ordinal: 0 }, 12),
    //     event("session.text.ended", { assistantMessageID: "msg_a", ordinal: 0, text }, 13),
    //     ...extra,
    //     event(
    //       "session.step.ended",
    //       {
    //         assistantMessageID: "msg_a",
    //         finish: "stop",
    //         cost: 0.0012,
    //         tokens: { input: 5, output: 7, reasoning: 0, cache: { read: 0, write: 0 } },
    //         snapshot: "snap_2",
    //       },
    //       20,
    //     ),
    //   ]
}
pub fn assistant(_content: Vec<String>, _extra: String /* Record<string */, _unknown______: String) {
    // return {
    //     id: "msg_a",
    //     type: "assistant",
    //     sessionID: "ses_run",
    //     agent: "build",
    //     model: { providerID: "demo", id: "model" },
    //     content,
    //     finish: "stop",
    //     cost: 0.0012,
    //     tokens: { input: 5, output: 7, reasoning: 0, cache: { read: 0, write: 0 } },
    //     time: { created: 11, completed: 20 },
    //     ...extra,
    //   }
}
// Original TypeScript signature (returns Options).
pub fn server(_script: String /* Script = {} */) {
    // const id = script.sessionID ?? "ses_run"
    //   return {
    //     routes: [
    //       ...(script.routes ?? []),
    //       { path: "/api/location", json: location },
    //       { method: "POST", path: "/api/session", json: { data: session(id) } },
    //       { path: "/api/event", events: [{ id: "evt_connected0000", type: "server.connected", data: {} }] },
    //       {
    //         method: "POST",
    //         path: `/api/session/${id}/prompt`,
    //         json: (entry: Logged) => ({
    //           data: {
    //             id: (entry.body as { id: string }).id,
    //             sessionID: id,
    //             time: { created: 3 },
    //             type: "user",
    //             payload: { text: "x" },
    //             delivery: "steer",
    //           },
    //         }),
    //         then: (entry: Logged) => {
    //           const prompt = (entry.body as { id: string }).id
    //           return retarget(
    //             [
    //               ...(script.delivered === false ? [] : [delivered(prompt)]),
    //               ...(script.events?.(prompt) ?? []),
    //               ...(script.end === null ? [] : [script.end ?? succeeded()]),
    //             ],
    //             id,
    //           )
    //         },
    //       },
    //       // Late enough that a reply to a live ask is sent before the wait, on both sides.
    //       { path: `/api/session/${id}/permission`, json: { data: [] }, delay: 150 },
    //       { path: `/api/session/${id}/form`, json: { data: [] }, delay: 150 },
    //       {
    //         method: "POST",
    //         path: `/api/experimental/session/${id}/wait`,
    //         status: 204,
    //         delay: 400,
    //       },
    //       { path: "/api/experimental/job", json: { data: [] } },
    //       { path: "/api/session/active", json: { data: {} } },
    //       { path: `/api/session/${id}/inbox`, json: { data: [] } },
    //       {
    //         path: `/api/session/${id}/message`,
    //         json: (_entry: Logged, requests: Logged[]) => ({
    //           data: [
    //             ...(script.messages ?? []).toReversed(),
    //             ...(script.listed === false
    //               ? []
    //               : [{ id: promptID(requests), type: "user", sessionID: id, text: "x", time: { created: 3 } }]),
    //           ],
    //           cursor: {},
    //         }),
    //       },
    //     ],
    //   }
}
pub const nowMask_SOURCE: &str = r#"{ pattern: /"timestamp":\d{13}/g, replacement: '"timestamp":<now>' }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A fake server for `run`: one session `ses_run`, an event stream, and a prompt route that pushes the events a
// scenario scripts. The prompt ID is random on both sides, so events and the message list read it from the
// logged prompt request.

let counter = 0


// A text step of assistant message `msg_a`.




type Script = {
  // Events after the prompt, given its ID.
  events?: (id: string) => unknown[]
  // Messages after the prompt, oldest first.
  messages?: unknown[]
  routes?: Route[]
  sessionID?: string
  // The prompt is promoted (`session.inbox.delivered`) unless false.
  delivered?: boolean
  // The prompt is in the message list unless false.
  listed?: boolean
  // The last event, `session.execution.succeeded` by default; `null` for none.
  end?: unknown
}

// The scripted events carry `ses_run`; a script for another session gets its ID.
function retarget(events: unknown[], id: string) {
  return events.map((item) => {
    const value = item as { data?: { sessionID?: string } }
    if (value.data?.sessionID !== "ses_run") return item
    return { ...value, data: { ...value.data, sessionID: id } }
  })
}

// The routes of a run that creates `ses_run` and prompts it. The wait answers late, so the live events are
// read before the run reconciles with the message list.


// `reportRunError` and the "not promoted" error stamp `Date.now()`."#;
