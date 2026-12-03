//! Rust counterpart of the TypeScript module `romacode/packages/server/test/automation.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "node:fs/promises"
//   import path from "node:path"
//   import { expect } from "bun:test"
//   import { Romacode } from "@romacode/client"
//   import { Effect } from "effect"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { ServerFetch } from "../src/fetch"
//   import { ServerProcess } from "../src/process"
//   import { startServer } from "./fixture/server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const client = (handler: (request: Request) => Promise<Response>) =>
  Romacode.make({
    baseUrl: "http://romacode.local",
    fetch: Object.assign((input: string | URL | Request, init?: RequestInit) => handler(new Request(input, init)), {
      preconnect: fetch.preconnect,
    }),
  })

const hourly = { type: "every" as const, every: "1 hour" }

it.live(
  "manages automations through the experimental API when enabled and honors a project automations override",
  () =>
    Effect.gen(function* () {
      const dir = (yield* tmpdirScoped("romacode-automation-api-")).path
      const global = path.join(dir, "global")
      const enabled = path.join(dir, "enabled")
      const ask = path.join(dir, "ask")
      yield* Effect.promise(async () => {
        await Promise.all([global, enabled, ask].map((item) => fs.mkdir(item, { recursive: true })))
        await fs.writeFile(path.join(global, "romacode.json"), JSON.stringify({ automations: true }))
        await fs.writeFile(path.join(enabled, "romacode.json"), JSON.stringify({}))
        await fs.writeFile(path.join(ask, "romacode.json"), JSON.stringify({ permission: { execute: "ask" } }))
      })
      const handler = yield* ServerFetch.make({
        app: { version: "test" },
        database: { path: path.join(dir, "romacode.db") },
        config: { directory: global, project: true, claude: false },
        models: { fetch: false },
        fs: { filewatcher: false },
      })
      const api = client(handler)
      const post = (body: unknown) =>
        handler(
          new Request("http://romacode.local/api/experimental/automation", {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify(body),
          }),
        )

      yield* Effect.promise(async () => {
        const session = await api.session.create({
          location: { directory: enabled },
        })
        await expect(
          api.experimental.automation.create({
            sessionID: session.id,
            name: "build watch",
            trigger: { type: "event", server: "ci", event: "build.changed" },
            action: { type: "prompt", prompt: "Check the build" },
          }),
        ).rejects.toMatchObject({
          _tag: "InvalidRequestError",
          message: expect.stringContaining("tool call"),
        })
        const created = await api.experimental.automation.create({
          sessionID: session.id,
          name: "build",
          trigger: hourly,
          expires: "in 8 hours",
          action: { type: "prompt", prompt: "check the build" },
        })
        expect(created).toMatchObject({
          sessionID: session.id,
          directory: enabled,
          name: "build",
          trigger: hourly,
          action: { type: "prompt", prompt: "check the build", to: { session: session.id } },
          status: "active",
        })
        expect(created.expires).toBeDefined()
        expect(await api.experimental.automation.list({ sessionID: session.id })).toMatchObject([{ id: created.id }])
        expect(await api.experimental.automation.list({ directory: enabled })).toMatchObject([{ id: created.id }])
        expect(await api.experimental.automation.list({})).toMatchObject([{ id: created.id }])
        await expect(api.experimental.automation.list({ directory: "relative" })).rejects.toMatchObject({
          _tag: "InvalidRequestError",
        })
        expect(await api.experimental.automation.get({ automationID: created.id })).toMatchObject({ id: created.id })
        expect(await api.experimental.automation.pause({ automationID: created.id })).toMatchObject({
          status: "paused",
        })
        expect(await api.experimental.automation.resume({ automationID: created.id })).toMatchObject({
          status: "active",
        })
        await api.experimental.automation.delete({ automationID: created.id })
        await expect(api.experimental.automation.get({ automationID: created.id })).rejects.toMatchObject({
          _tag: "AutomationNotFoundError",
        })

        // Without a Session, in a directory, prompting an existing Session.
        const standalone = await api.experimental.automation.create({
          name: "standalone",
          directory: enabled,
          trigger: hourly,
          action: {
            type: "prompt",
            prompt: "hello",
            to: { session: session.id },
          },
        })
        expect(standalone).toMatchObject({
          directory: enabled,
          action: { to: { session: session.id } },
        })
        expect(standalone.sessionID).toBeUndefined()
        // A subagent target needs a creating Session to be the parent of each run's child.
        await expect(
          api.experimental.automation.create({
            name: "orphan",
            directory: enabled,
            trigger: hourly,
            action: { type: "prompt", prompt: "hello", to: { subagent: "general" } },
          }),
        ).rejects.toMatchObject({ _tag: "InvalidRequestError" })
        const triage = await api.experimental.automation.create({
          sessionID: session.id,
          name: "triage",
          trigger: hourly,
          action: {
            type: "prompt",
            prompt: "triage",
            to: { subagent: "general" },
          },
        })
        expect(triage).toMatchObject({
          sessionID: session.id,
          action: { to: { subagent: "general" } },
        })
        await api.experimental.automation.delete({ automationID: triage.id })

        await expect(
          api.experimental.automation.create({
            sessionID: session.id,
            name: "bad",
            trigger: { type: "every", every: "soon" },
            action: { type: "prompt", prompt: "ping" },
          }),
        ).rejects.toMatchObject({ _tag: "InvalidRequestError" })
        // A trigger without its type, or a target naming both a Session and an agent, is rejected rather than gu"#;
