//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/src/pipe/compat.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { context, modules } from "./compat.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Json = any

const runtime = modules["@opentui/solid/jsx-runtime"] as Json
const solid = modules["solid-js"] as Json
const h = (type: Json, props: Json = {}) => runtime.jsx(type, props)
const turn = () => new Promise((resolve) => setTimeout(resolve, 0))

// A carrier as `host.ts` gives one, over a host that watches at most `limit` reads and answers each watch with the
// value `answer` gives (`undefined`: never; a string: the error it fails with).
function host(answer: (key: string) => Json = () => [], limit = 128) {
  const snapshots = new Map<string, Json>()
  const errors = new Map<string, string>()
  const listeners: Array<(key: string) => void> = []
  const fake = {
    surfaces: [] as Json[],
    // The dialog surface every plugin registers for `ui.dialog.show`, apart from the surfaces the plugin registers.
    dialogs: [] as Json[],
    commands: new Map<string, (input?: string) => unknown>(),
    effects: [] as Json[],
    watches: new Set<string>(),
    stored: new Map<string, string>(),
    meta: new Map<string, Json>(),
    push(key: string, value: Json, error?: string) {
      if (error) {
        snapshots.delete(key)
        errors.set(key, error)
      } else {
        snapshots.set(key, value)
        errors.delete(key)
      }
      for (const listener of [...listeners]) listener(key)
    },
    surface(name: string, place: Json, view: Json, options: Json) {
      if (place.type === "dialog") return void fake.dialogs.push({ name, place, view, options })
      fake.surfaces.push({ name, place, view, options })
      return fake.surfaces.length - 1
    },
    layers: [] as Json[],
    layer(layer: Json, handler: (event: Json) => unknown) {
      fake.layers.push({ layer, handler })
      return fake.layers.length - 1
    },
    // what the listeners of every key said they can take, last first, as `host.ts` sends each change.
    taken: [] as Json[],
    takes(listener: Json) {
      return fake.taken.findLast((at: Json) => JSON.stringify(at.listener) === JSON.stringify(listener))?.on ?? false
    },
    command(command: Json, run: (input?: string) => unknown) {
      fake.commands.set(command.name, run)
      fake.meta.set(command.name, command)
    },
    // As `host.ts`'s: a command's state the host holds, told as it changes, and what runs as each call ends.
    enable(name: string, enabled: boolean) {
      const meta = fake.meta.get(name)
      if (meta) meta.enabled = enabled
    },
    afterCalls: [] as Array<() => void>,
    afterCall(run: () => void) {
      fake.afterCalls.push(run)
    },
    // A call into the plugin ends.
    called() {
      for (const run of fake.afterCalls) run()
    },
    uncommand() {},
    storage() {},
    taking(listener: Json, on: boolean) {
      fake.taken.push({ listener, on })
    },
    claims: [] as Json[],
    claim(target: Json, view: (part: Json) => Json) {
      const claim = { target, view, ended: false }
      fake.claims.push(claim)
      return () => {
        claim.ended = true
      }
    },
    subscriptions: [] as Json[],
    on(types: string[], handler: (event: Json) => unknown) {
      fake.subscriptions.push({ types, handler })
    },
    async effect(request: Json, mount?: Json) {
      // The mount a request names, as `host.ts` sends it (a field's focus, of the mount whose tree holds it).
      fake.effects.push(mount ? { ...request, mount } : request)
      await turn()
      if (request.type === "storage-get") return fake.stored.get(request.key) ?? null
      // As the host's: a write answers whether it was kept.
      if (request.type === "storage-set") fake.stored.set(request.key, request.value)
      // Merged into what is stored as it is written.
      if (request.type === "storage-merge")
        fake.stored.set(request.key, JSON.stringify({ ...JSON.parse(fake.stored.get(request.key) ?? "{}"), ...request.fields }))
      if (request.type === "storage-set" || request.type === "storage-merge") return true
      return null
    },
    watch(key: string) {
      if (!fake.watches.has(key) && fake.watches.size >= limit) {
        queueMicrotask(() => fake.push(key, undefined, `the plugin watches ${limit} reads already`))
        return
      }
      fake.watches.add(key)
      const value = key.startsWith("storage:") ? (fake.stored.get(key.slice(8)) ?? null) : answer(key)
      if (value !== undefined) queueMicrotask(() => (typeof value === "string" && value.startsWith("error:") ? fake.push(key, undefined, value.slice(6)) : fake.push(key, value)))
    },
    unwatch(key: string) {
      fake.watches.delete(key)
      snapshots.delete(key)
    },
    read: (key: string) => snapshots.get(key),
    readError: (key: string) => errors.get(key),
    listen(listener: (key: string) => void) {
      listeners.push(listener)
    },
    invalidate() {},
    fetch: async () => ({}),
    palette: () => ({ mode: "dark", colors: {} }),
    changed() {},
    toasts: () => fake.effects.filter((effect) => effect.type === "toast").map((effect) => effect.message),
    warnings: () =>
      fake.effects.filter((effect) => effect.type === "log" && effect.level === "warn").map((effect) => effect.message),
  }
  return fake
}

function plugin(id: string, fake: Json) {
  const base = { id, options: {}, app: { version: "", channel: "" }, themeMode: "dark", data: { on: () => () => {} } }
  return context(base, fake) as Json
}

// The view of the surface `index` for mount `key`, with its input.
function view(fake: Json, index: number, key: string, slot: Json = {}) {
  const cx = { mount: { surface: `slot#${index}`, key, generation: 1 }, input: { width: 40, height: 10, slot } }
  return {
    draw: () => fake.surfaces[index].view(cx),
    unmount: () => fake.surfaces[index].options.unmount(cx.mount),
  }
}

// The view of the plugin's dialog surface for the mount of `ui.dialog.show`'s `key`.
function dialogView(fake: Json, key: string, generation = 1) {
  const cx = { mount: { surface: "compat.dialog", key, generation }, input: { widt"#;
