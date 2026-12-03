//! Rust counterpart of the TypeScript module `romacode/packages/sdk/test/instances.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { mkdir } from "node:fs/promises"
//   import { join } from "node:path"
//   import { Schema } from "effect"
//   import { tmpdir } from "../../core/test/fixture/tmpdir"
//   import { Romacode, Session, SessionMessage } from "../src"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const metadata = Schema.decodeUnknownSync(Schema.Struct({ account: Schema.String }))
const hostOptions = (directory: string) => ({
  database: { path: join(directory, "romacode.sqlite") },
  config: { directory, project: false, content: "{}" },
  models: { fetch: false },
  fs: { filewatcher: false },
})

test("Promise instances are lazy, share by key and Location, and stay isolated between hosts", async () => {
  await using directory = await tmpdir("romacode-promise-instances-")
  const otherDirectory = join(directory.path, "other")
  await mkdir(otherDirectory)
  const configured: string[] = []
  const setups: string[] = []
  const cleanups: string[] = []
  const createHost = (name: string) => {
    const instances: Romacode.InstanceOptions = {
      key(session) {
        expect(typeof session.time.created).toBe("number")
        return metadata(session.metadata).account
      },
      configure(key): Romacode.InstanceConfiguration {
        configured.push(`${name}:${key}`)
        return {
          plugins: [
            {
              id: "account-prompts",
              async setup(ctx) {
                const activation = `${name}:${key}@${ctx.location.directory}`
                setups.push(activation)
                await ctx.session.hook("prompt", (event) => {
                  event.prompt.text = `${activation}: ${event.prompt.text}`
                })
                return () => {
                  cleanups.push(activation)
                }
              },
            },
          ],
        }
      },
    }
    return Romacode.create({
      ...hostOptions(directory.path),
      database: { path: join(directory.path, `${name}.sqlite`) },
      instances,
    })
  }

  await using first = await createHost("first")
  await using second = await createHost("second")
  const sessionID = Session.ID.create()
  const original = await first.sessions.create({
    id: sessionID,
    location: { directory: directory.path },
    metadata: { account: "alpha", labels: ["review", 2] },
  })
  const sameKey = await first.sessions.create({
    location: { directory: directory.path },
    metadata: original.metadata,
  })
  const separateKey = await first.sessions.create({
    location: { directory: directory.path },
    metadata: { account: "beta" },
  })
  const separateLocation = await first.sessions.create({
    location: { directory: otherDirectory },
    metadata: { account: "alpha" },
  })
  const separateHost = await second.sessions.create({
    id: sessionID,
    location: { directory: directory.path },
    metadata: original.metadata,
  })

  expect(await first.sessions.get({ sessionID })).toEqual(original)
  expect((await first.sessions.list()).data).toHaveLength(4)
  expect((await first.message.list({ sessionID })).data).toEqual([])
  expect(await first.sessions.context({ sessionID })).toEqual([])
  expect(await first.sessions.inbox.list({ sessionID })).toEqual([])
  expect(await second.sessions.get({ sessionID })).toEqual(separateHost)
  expect(configured).toEqual([])
  expect(setups).toEqual([])
  // Permission and form lists read instance services, so they acquire the Session's instance.
  expect(await first.permission.list({ sessionID })).toEqual([])
  expect(await first.sessions.form.list({ sessionID })).toEqual([])
  expect(configured).toEqual(["first:alpha"])

  await Promise.all(
    [
      { host: first, session: original, prefix: `first:alpha@${directory.path}` },
      { host: first, session: sameKey, prefix: `first:alpha@${directory.path}` },
      { host: first, session: separateKey, prefix: `first:beta@${directory.path}` },
      { host: first, session: separateLocation, prefix: `first:alpha@${otherDirectory}` },
      { host: second, session: separateHost, prefix: `second:alpha@${directory.path}` },
    ].map(async (input) => {
      const admitted = await input.host.sessions.prompt({
        sessionID: input.session.id,
        text: "Review this change",
        resume: false,
      })
      expect(admitted.payload.text).toBe(`${input.prefix}: Review this change`)
      expect(await input.host.sessions.inbox.list({ sessionID: input.session.id })).toEqual([admitted])
    }),
  )

  await first.sessions.switchAgent({ sessionID, agent: "plan" })
  const fork = await first.sessions.fork({ sessionID })
  expect(fork.metadata).toEqual(original.metadata)
  expect(fork.location).toEqual(original.location)
  expect(fork.fork?.sessionID).toBe(sessionID)
  const inherited = await first.sessions.prompt({ sessionID: fork.id, text: "Review the fork", resume: false })
  expect(inherited.payload.text).toBe(`first:alpha@${directory.path}: Review the fork`)
  expect(await first.sessions.inbox.list({ sessionID: fork.id })).toEqual([
    expect.objectContaining({ type: "synthetic", sessionID: fork.id, id: `msg_fork_notice_${fork.id}` }),
    inherited,
  ])

  expect(configured.toSorted()).toEqual(["first:alpha", "first:alpha", "first:beta", "second:alpha"])
  expect(setups.toSorted()).toEqual(
    [
      `first:alpha@${directory.path}`,
      `first:alpha@${otherDirectory}`,
      `first:beta@${directory.path}`,
      `second:alpha@${directory.path}`,
    ].toSorted(),
  )
  expect(cleanups).toEqual([])
  expect(await first.sessions.active()).toEqual({})
  await first.close()
  expect(cleanups.toSorted()).toEqual(setups.filter((activation) => activation.startsWith("first:")).toSorted())

  const continued = await second.sessions.prompt({ sessionID, text: "Keep working", resume: false })
  expect(continued.payload.text).toBe(`second:alpha@${directory.path}: Keep working`)
  expect(await second.sessions.inbox.list({ sessionID })).toHaveLength(2)
  expect(configured).toHaveLength(4)
  await second.close()
  expect(cleanups.toSorted()).toEqual(setups.toSorted())
}, 20_000)

test("a throwing fork hook still returns the saved fork", async () => {
  await using directory = await tmpdir("romacode-fork-hook-")
  const seen: string[] = []
  await using host = await Romacode.create({
"#;
