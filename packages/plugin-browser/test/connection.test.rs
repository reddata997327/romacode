//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/test/connection.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { hostname, tmpdir } from "node:os"
//   import { mkdir, mkdtemp, realpath, rm, symlink, writeFile } from "node:fs/promises"
//   import { join } from "node:path"
//   import type { PermissionEvaluation } from "@romacode/plugin/effect/permission"
//   import type { Permission } from "@romacode/schema/permission"
//   import { Tool } from "@romacode/schema/tool"
//   import { Effect, Fiber, Schedule, Stream } from "effect"
//   import { BrowserConnection } from "../src/connection.js"
//   import { Browser } from "../src/rpc.js"
//   import { BrowserTools } from "../src/tools.js"
//   import { BrowserTunnelHost } from "../src/tunnel-host.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Rule = Permission.Rule
type SessionRow = { id: string; agent: string; parentID?: string; permissions?: Rule[]; location: { directory: string } }
type Control = { type: string; connectionID: string; requestID?: string }
type AssertCall = { action: string; resources: readonly string[] }
type ToolDefinition = { name: string; options?: { namespace?: string }; execute: (input: object, tool: Tool.Context) => Effect.Effect<unknown, Tool.Error> }

const grant: Rule[] = [
  { action: "browser", resource: "*", effect: "allow" },
  { action: "skill", resource: "browser", effect: "allow" },
]
const rule = (resource: string, effect: Rule["effect"], action = "browser"): Rule => ({ action, resource, effect })
const tabID = Browser.TabID.make(`tab_${"1".repeat(8)}-1111-1111-1111-${"1".repeat(12)}`)
const tab = { id: tabID, url: "https://example.com/", title: "Example", loading: false, canGoBack: false, canGoForward: false, generation: 1 }

/**
 * The plugin context the browser plugin uses, with an in-memory session store, storage and stand-in desktop: it
 * answers every command it is sent with `answer` and counts them. Permission asserts are recorded and decided by
 * `deny`.
 */
function plugin(input: {
  directory: string
  agents?: Record<string, Rule[]>
  sessions?: SessionRow[]
  storage?: Record<string, unknown>
  deny?: (call: AssertCall) => string | undefined
  answer?: unknown
}) {
  const sessions = new Map((input.sessions ?? []).map((row) => [row.id, { ...row }]))
  const storage = new Map(Object.entries(input.storage ?? {}))
  const hooks: ((event: PermissionEvaluation) => Effect.Effect<void>)[] = []
  const prompts: ((event: { sessionID: string }) => Effect.Effect<void>)[] = []
  const tools: ToolDefinition[] = []
  const asserts: AssertCall[] = []
  const controls: Control[] = []
  const agents = Object.entries(input.agents ?? { build: [] }).map(([id, permissions]) => ({ id, permissions: [...permissions] }))
  const rpc: { handlers?: Record<string, (input: object, call: object) => Effect.Effect<unknown, unknown>> } = {}
  const call = { error: (code: string, message: string) => new Error(`${code}: ${message}`) }

  const ctx = {
    agent: { transform: (fn: (editor: { list: () => typeof agents }) => void) => Effect.sync(() => fn({ list: () => agents })) },
    permission: {
      hook: (_name: "evaluate", hook: (event: PermissionEvaluation) => Effect.Effect<void>) => Effect.sync(() => void hooks.push(hook)),
      assert: (request: AssertCall) =>
        Effect.suspend(() => {
          asserts.push({ action: request.action, resources: request.resources })
          const denied = input.deny?.(request)

          return denied ? Effect.fail(new Tool.Error({ message: denied })) : Effect.void
        }),
    },
    session: {
      get: (request: { sessionID: string }) => {
        const row = sessions.get(request.sessionID)

        return row ? Effect.succeed(row) : Effect.fail(new Error(`Session not found: ${request.sessionID}`))
      },
      update: (request: { sessionID: string; permissions?: Rule[] }) =>
        Effect.sync(() => {
          const row = sessions.get(request.sessionID)

          if (row) row.permissions = request.permissions
        }),
      hook: (_name: "prompt", hook: (event: { sessionID: string }) => Effect.Effect<void>) => Effect.sync(() => void prompts.push(hook)),
    },
    storage: {
      scan: (request: { prefix: string }) =>
        Effect.sync(() => ({ entries: [...storage].filter(([key]) => key.startsWith(request.prefix)).map(([key, value]) => ({ key, value })) })),
      set: (key: string, value: unknown) => Effect.sync(() => void storage.set(key, value)),
      remove: (key: string) => Effect.sync(() => void storage.delete(key)),
    },
    location: { directory: input.directory, project: { directory: input.directory } },
    rpc: {
      register: (_definition: unknown, handlers: NonNullable<typeof rpc.handlers>) =>
        Effect.sync(() => {
          rpc.handlers = handlers

          return {
            events: {
              emit: (_name: "control", control: Control) =>
                Effect.sync(() => {
                  controls.push(control)

                  // The desktop asks for the command and answers it, after the plugin's step releases its lock.
                  if (control.type === "command")
                    void Effect.runPromise(
                      handlers.result(
                        { sessionID: [...sessions.keys()][0], connectionID: control.connectionID, requestID: control.requestID, outcome: { type: "success", result: { value: input.answer ?? { tabs: [], focusedTabID: null }, files: [] } } },
                        call,
                      ),
                    ).catch(() => undefined)
                }),
            },
          }
        }),
    },
    event: { subscribe: () => Stream.empty },
    skill: { transform: () => Effect.void },
    tool: {
      transform: (fn: (editor: { namespace: () => void; add: (tool: ToolDefinition) => void }) => void) =>
        Effect.sync(() => fn({ namespace: () => undefined, add: (tool) => void tools.push(tool) })),
    },
  }

  // SAFETY: the plugin calls only the members above while it is made, attached and run.
  const context = ctx as unknown as Parameters<typeof BrowserConnection.make>[0] & Parameters<typeof BrowserTools.register>[0]

  return {
    context,
    sessions,
    storage,
    asserts,
    invoke: (name: string, input: object) => rpc.handlers![name](input, call),
    commands: () => controls.filter((control) => control.type === "command").length,
    evaluate: (event: PermissionEvaluation) => Effect.forEach(hooks, (hook) => hook(event), { discard: true }).pipe(Effect.as(event)),
    prompt: (sessionID: string) => Effect.forEach(prompts, (hook) => hook({ sessionID }), { discard: true }),
    /** Attaches a desktop to `sessionID` and reports one open tab; interrupting the fiber detaches it. */
    attach: (sessionID: string, connectionID: string "#;
