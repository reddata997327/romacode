//! Rust counterpart of the TypeScript module `romacode/packages/sdk/test/workerd.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { makeMemoryDriver } from "@romacode/core/environment/index"
//   import { WorkspaceDriver } from "@romacode/core/workspace/driver"
//   import { Effect } from "effect"
//   import { makeDurableObjectStorage } from "../../core/test/fixture/durable-object-storage"
//   import { RomacodeWorkerd } from "../src/workerd"
//   import { RomacodeWorkerd as RomacodeWorkerdEffect } from "../src/effect/workerd"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const authorization = { authorization: `Basic ${btoa("romacode:secret")}` }
const info = (headers?: Record<string, string>) => new Request("http://romacode.local/api/info", { headers })
const crossSite = (origin: string) => ({ "sec-fetch-site": "cross-site", "sec-fetch-mode": "cors", origin })
const link = (headers?: Record<string, string>) =>
  new Request("http://romacode.local/api/experimental/machine/link", { headers: { upgrade: "websocket", ...headers } })

/**
 * Bun has no `WebSocketPair`; this stands in for workerd's while `f` runs, so an upgrade reaches `WorkerdMachineLink`.
 * `accepted` counts the sockets it accepted.
 */
async function withWebSocketPair<A>(f: () => Promise<A>) {
  const accepted: string[] = []
  const socket = {
    readyState: 1,
    binaryType: "blob",
    accept: () => void accepted.push("accept"),
    send: () => {},
    close: () => {},
    addEventListener: () => {},
    serializeAttachment: () => {},
    deserializeAttachment: () => null,
  }
  try {
    Object.assign(globalThis, {
      WebSocketPair: class {
        readonly 0 = socket
        readonly 1 = socket
      },
    })
    return { result: await f(), accepted }
  } finally {
    // SAFETY: only this helper adds the key, and Bun's global types do not declare it.
    delete (globalThis as { WebSocketPair?: unknown }).WebSocketPair
  }
}

function recordingDriver() {
  const memory = makeMemoryDriver()
  const calls: string[] = []
  const driver = WorkspaceDriver.make({
    create: (input) => Effect.sync(() => (calls.push(`create ${input.workspaceID}`), { binding: { ok: true } })),
    connect: () => Effect.succeed(memory),
    suspendForIdle: (input) => Effect.sync(() => void calls.push(`suspend ${input.workspaceID}`)),
    destroy: (input) => Effect.sync(() => void calls.push(`destroy ${input.workspaceID}`)),
  })
  return { driver, calls }
}

test("RomacodeWorkerd serves the API behind its password and site checks, and machine-link upgrades", async () => {
  await using romacode = await RomacodeWorkerd.create({
    storage: makeDurableObjectStorage(),
    password: "secret",
    app: { version: "sdk-workerd" },
    config: { experimental: { machines: true } },
    models: { fetch: false },
  })

  expect((await romacode.fetch(info())).status).toBe(401)
  const served = await romacode.fetch(info(authorization))
  expect(served.status).toBe(200)
  expect(await served.json()).toMatchObject({ version: "sdk-workerd" })
  expect((await romacode.fetch(info({ ...authorization, ...crossSite("https://evil.example") }))).status).toBe(403)
  // The in-process client carries the password itself.
  expect(await romacode.server.info()).toMatchObject({ version: "sdk-workerd" })

  // `WorkerdMachineLink` answers the upgrade before the password is checked, as on Node.
  const upgraded = await withWebSocketPair(() => romacode.fetch(link()))
  expect(upgraded.result.status).toBe(101)
  expect(upgraded.accepted).toEqual(["accept"])
  expect("WebSocketPair" in globalThis).toBe(false)

  await romacode.alarm()
})

test("Effect RomacodeWorkerd serves fetch behind its password, CORS origins, and workspaceProviders", async () => {
  const { driver, calls } = recordingDriver()
  await Effect.runPromise(
    Effect.gen(function* () {
      const romacode = yield* RomacodeWorkerdEffect.create({
        storage: makeDurableObjectStorage(),
        password: "secret",
        cors: ["https://app.example"],
        config: { experimental: { machines: true } },
        models: { fetch: false },
        workspaceProviders: { sandbox: driver },
      })
      const fetch = (request: Request) => Effect.promise(() => romacode.fetch(request))
      expect((yield* fetch(info())).status).toBe(401)
      const allowed = yield* fetch(info({ ...authorization, ...crossSite("https://app.example") }))
      expect(allowed.status).toBe(200)
      expect(allowed.headers.get("access-control-allow-origin")).toBe("https://app.example")
      expect((yield* fetch(info({ ...authorization, ...crossSite("https://evil.example") }))).status).toBe(403)
      // Cross-site machine-link upgrades pass from an allowed origin, as on Node, and get the routes' 403 otherwise.
      const upgrades = yield* Effect.promise(() =>
        withWebSocketPair(async () => {
          const site = (origin: string) => ({ ...crossSite(origin), "sec-fetch-mode": "websocket" })
          return [
            (await romacode.fetch(link(site("https://app.example")))).status,
            (await romacode.fetch(link(site("https://evil.example")))).status,
          ]
        }),
      )
      expect(upgrades.result).toEqual([101, 403])
      expect(upgrades.accepted).toEqual(["accept"])
      expect((yield* romacode.server.info()).version).toBeString()
      expect(typeof romacode.webSocketMessage).toBe("function")

      const created = yield* romacode.workspace.create({ provider: "sandbox" })
      expect((yield* romacode.workspace.provision({ workspaceID: created })).id).toBe(created)
      const attached = yield* romacode.workspace.attach({
        provider: "sandbox",
        binding: { url: "wss://sandbox.example" },
      })
      expect(yield* romacode.workspace.suspendIdle()).toEqual([])
      yield* romacode.alarm
      expect(yield* romacode.workspace.destroy({ workspaceID: attached })).toMatchObject({ destroyed: true })
      expect(calls).toEqual([`create ${created}`, `destroy ${attached}`])
    }).pipe(Effect.scoped),
  )
})

test("RomacodeWorkerd with state accepts machine links for hibernation and closes on wake what it cannot resume", async () => {
  const closed: string[] = []
  const socket = (name: string) => {
    const made = {
      readyState: 1,
      send: () => {},
      close: (code: number) => {
        made.readyState = 3
        closed.push(`${name} ${code}`)
      },
      serializeAttachment: () => {},
      deserializeAttachment: () => null,
    }
    return made
  }
  const tags: string[][] = []
  // Cut during its handshake before the ob"#;
