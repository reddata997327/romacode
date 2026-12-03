//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/oracle/F.8-session-target.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Romacode } from "@romacode/client/promise"
//   import { records } from "../lib/records"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-ORACLE for crates/store/src/target.rs: runs TypeScript's resolveSessionTarget, createWorktreeLocation, and
// parseSessionTargetModel over the cases of packages/cli/test/session-target.test.ts and a few more, against a
// scripted server. Each case records the requests the client sent, what `prepare` saw, and the result or error.
// Writes parity/fixtures/F.8/session-target.json; crates/store/tests/all/target_oracle.rs serves the same routes to the
// Rust port and compares.



type Reply = { status: number; body?: unknown }
// A route answers requests with its method and path, and with every listed query value. Replies are used in order;
// the last one repeats.
type Route = { method: string; path: string; query?: Record<string, string>; replies: Reply[] }
type Recorded = { method: string; path: string; query: [string, string][]; body: unknown }

function location(directory: string, project = directory) {
  return { directory, project: { id: "project", directory: project, canonical: project } }
}

function session(id: string, directory: string, extra: Record<string, unknown> = {}) {
  return {
    id,
    projectID: "project",
    title: id,
    location: { directory },
    cost: 0,
    tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
    time: { created: 1, updated: 1 },
    ...extra,
  }
}

const notFound = (id: string): Reply => ({
  status: 404,
  body: { _tag: "SessionNotFoundError", sessionID: id, message: `Session not found: ${id}` },
})
const ok = (body: unknown): Reply => ({ status: 200, body })
const getLocation = (directory: string, query?: Record<string, string>): Route => ({
  method: "GET",
  path: "/api/location",
  query,
  replies: [ok(location(directory))],
})

type TargetCase = {
  name: string
  input: {
    directory?: string
    continue?: boolean
    session?: string
    fork?: boolean
    model?: { providerID: string; id: string; variant?: string }
    agent?: string
    environment?: Record<string, string>
  }
  // `prepare` keeps the model and returns this agent, or the one it was given.
  prepare?: { agent?: string }
  routes: Route[]
}

const targets: TargetCase[] = [
  {
    name: "adopts an explicit Session location and model",
    input: { session: "ses_resume" },
    routes: [
      {
        method: "GET",
        path: "/api/session/ses_resume",
        replies: [ok({ data: session("ses_resume", "/session", { model: { providerID: "openai", id: "gpt-5" } }) })],
      },
      getLocation("/session"),
    ],
  },
  {
    name: "creates a missing explicit Session with its ID",
    input: { session: "ses_chosen" },
    routes: [
      { method: "GET", path: "/api/session/ses_chosen", replies: [notFound("ses_chosen")] },
      getLocation("/project"),
      { method: "POST", path: "/api/session", replies: [ok({ data: session("ses_chosen", "/project") })] },
    ],
  },
  {
    name: "does not create a missing explicit Session to fork",
    input: { session: "ses_chosen", fork: true },
    routes: [{ method: "GET", path: "/api/session/ses_chosen", replies: [notFound("ses_chosen")] }],
  },
  {
    name: "forks an explicit Session",
    input: { session: "ses_resume", fork: true, agent: "plan" },
    routes: [
      { method: "GET", path: "/api/session/ses_resume", replies: [ok({ data: session("ses_resume", "/session") })] },
      {
        method: "POST",
        path: "/api/session/ses_resume/fork",
        replies: [ok({ data: session("ses_fork", "/session", { agent: "build" }) })],
      },
      getLocation("/session"),
    ],
  },
  {
    name: "paginates to continue the exact directory",
    input: { directory: "/project", continue: true },
    routes: [
      getLocation("/project"),
      {
        method: "GET",
        path: "/api/session",
        replies: [
          ok({
            data: Array.from({ length: 50 }, (_, index) => session(`ses_${index}`, `/other/${index}`)),
            cursor: { next: "page_2" },
          }),
          ok({ data: [session("ses_implicit", "/project")], cursor: {} }),
        ],
      },
    ],
  },
  {
    name: "continues and forks the latest Session",
    input: { directory: "/project", continue: true, fork: true },
    routes: [
      getLocation("/project"),
      { method: "GET", path: "/api/session", replies: [ok({ data: [session("ses_latest", "/project")], cursor: {} })] },
      { method: "POST", path: "/api/session/ses_latest/fork", replies: [ok({ data: session("ses_fork", "/project") })] },
      getLocation("/project", { "location[directory]": "/project" }),
    ],
  },
  {
    name: "creates a Session when there is none to continue",
    input: { directory: "/empty", continue: true, model: { providerID: "openai", id: "gpt-5", variant: "high" } },
    routes: [
      getLocation("/empty"),
      { method: "GET", path: "/api/session", replies: [ok({ data: [], cursor: { next: "more" } })] },
      { method: "POST", path: "/api/session", replies: [ok({ data: session("ses_new", "/empty") })] },
    ],
  },
  {
    name: "attaches the terminal environment to the resolved local Session",
    input: { session: "ses_resume", environment: { PATH: "/terminal/bin" } },
    routes: [
      { method: "GET", path: "/api/session/ses_resume", replies: [ok({ data: session("ses_resume", "/session") })] },
      getLocation("/session"),
      { method: "PUT", path: "/api/session/ses_resume/environment", replies: [{ status: 204 }] },
    ],
  },
  {
    name: "prepares a fresh Session at the server Location before creation",
    input: { agent: "requested" },
    prepare: { agent: "prepared" },
    routes: [
      getLocation("/server"),
      { method: "POST", path: "/api/session", replies: [ok({ data: session("ses_fresh", "/server") })] },
    ],
  },
  {
    name: "uses the agent resolved by the server for a fresh Session",
    input: {},
    routes: [
      getLocation("/project"),
      {
        method: "POST",
        path: "/api/session",
        replies: [ok({ data: session("ses_"#;
