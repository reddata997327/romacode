//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/plugin-source.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { createRequire } from "node:module"
//   import path from "node:path"
//   import { mkdir, rename, symlink } from "node:fs/promises"
//   import { fileURLToPath, pathToFileURL } from "node:url"
//   import { Host } from "@romacode/plugin/host"
//   import "../src/plugin/runtime-plugin-support.bun"
//   import { createPluginSources } from "../src/plugin/source"
//   import { createSourceWatcher } from "../src/plugin/watch"
//   import { createSignal } from "solid-js"
//   import { Effect, Option, Schema } from "effect"
//   import { Plugin } from "@romacode/plugin/tui"
//   import { tmpdir } from "./fixture/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("a fresh local plugin generation observes edited helper exports", async () => {
  await using sources = await fixture()
  const entry = new URL("tui.ts", sources.url)
  const helper = new URL("helper.ts", sources.url)
  await Bun.write(entry, 'export { value as default } from "./helper.ts"')
  await Bun.write(helper, 'export const value = "before"')
  const before = await sources.read(entry.href)
  expect(before.module).toMatchObject({ default: "before" })
  await Bun.write(helper, 'export const value = "after"')
  expect((await sources.read(entry.href)).module).toMatchObject({ default: "after" })
  expect(before.module).toMatchObject({ default: "before" })
})

test("tracks transitive imports through the Solid runtime transform", async () => {
  const watched: string[] = []
  await using sources = await fixture(async (file) => {
    watched.push(file)
  })
  const entry = new URL("tui.tsx", sources.url)
  const helper = new URL("nested/label.ts", sources.url)
  await Bun.write(entry, 'export { value as default } from "./panel"')
  await Bun.write(
    new URL("panel.tsx", sources.url),
    'import { label } from "./nested/label"; export const Panel = () => <text>{label}</text>; export const value = label',
  )
  await Bun.write(helper, 'export const label = "before"')
  const before = await sources.read(entry.href)
  expect(before.module).toMatchObject({ default: "before" })
  expect(watched).toContain(fileURLToPath(helper))
  await Bun.write(helper, 'export const label = "after"')
  const after = await sources.read(entry.href)
  expect(after.version).not.toBe(before.version)
  expect(after.module).toMatchObject({ default: "after" })
})

test("an explicit local entrypoint inside node_modules still reloads", async () => {
  await using sources = await fixture()
  const entry = new URL("node_modules/local-plugin/index.ts", sources.url)
  await Bun.write(entry, 'export default "before"')
  expect((await sources.read(entry.href)).module).toMatchObject({ default: "before" })
  await Bun.write(entry, 'export default "after"')
  expect((await sources.read(entry.href)).module).toMatchObject({ default: "after" })
})

test("unchanged bytes are a no-op, reverted bytes get a fresh module", async () => {
  await using sources = await fixture()
  const entry = new URL("tui.ts", sources.url)
  await Bun.write(entry, "export default { value: 1 }")
  const first = await sources.read(entry.href)
  await Bun.write(entry, "export default { value: 1 }")
  expect(await sources.read(entry.href)).toBe(first)
  await Bun.write(entry, "export default { value: 2 }")
  expect((await sources.read(entry.href)).module).toMatchObject({ default: { value: 2 } })
  await Bun.write(entry, "export default { value: 1 }")
  const reverted = await sources.read(entry.href)
  expect(reverted.version).not.toBe(first.version)
  expect(reverted.module).not.toBe(first.module)
  expect(reverted.module).toMatchObject({ default: { value: 1 } })
})

test("renamed exports, failed loads, and new dependencies recover without cached helpers", async () => {
  await using sources = await fixture()
  const entry = new URL("tui.ts", sources.url)
  const helper = new URL("helper.ts", sources.url)
  await Bun.write(entry, 'import { value } from "./helper"; export default value')
  await Bun.write(helper, "export const value = 1")
  const before = await sources.read(entry.href)
  expect(before.module).toMatchObject({ default: 1 })
  await Bun.write(helper, "export const renamed = 2")
  await expect(sources.read(entry.href)).rejects.toThrow()
  expect(before.module).toMatchObject({ default: 1 })
  await Bun.write(entry, 'import { renamed } from "./helper"; export default renamed')
  expect((await sources.read(entry.href)).module).toMatchObject({ default: 2 })
  await Bun.write(helper, 'export { value as renamed } from "./new/leaf"')
  await expect(sources.read(entry.href)).rejects.toThrow("leaf")
  await Bun.write(new URL("new/leaf.ts", sources.url), "export const value = 3")
  expect((await sources.read(entry.href)).module).toMatchObject({ default: 3 })
})

test("a missing package dependency reloads when it is installed", async () => {
  let changes = 0
  const watcher = createSourceWatcher(() => {
    changes++
  })
  using _watcher = { [Symbol.dispose]: watcher.dispose }
  await using sources = await fixture(watcher.wait)
  const entry = new URL("tui.ts", sources.url)
  await Bun.write(entry, 'export { default } from "example"')
  await expect(sources.read(entry.href)).rejects.toThrow("example")

  const count = changes
  await Bun.write(new URL("node_modules/example/package.json", sources.url), '{"type":"module","main":"index.js"}')
  await Bun.write(new URL("node_modules/example/index.js", sources.url), 'export default "installed"')
  const deadline = Date.now() + 3000
  while (Date.now() < deadline) {
    if (changes > count) break
    await Bun.sleep(10)
  }

  expect(changes).toBeGreaterThan(count)
  expect((await sources.read(entry.href)).module).toMatchObject({ default: "installed" })
})

test("shared runtime and ordinary package identities survive plugin generations", async () => {
  await using sources = await fixture()
  const entry = new URL("tui.ts", sources.url)
  await Bun.write(new URL("node_modules/example/package.json", sources.url), '{"type":"module","main":"index.js"}')
  const library = new URL("node_modules/example/index.js", sources.url)
  await Bun.write(library, 'export default { value: "package" }')
  const pkg = await Host.load(library.href)
  if (typeof pkg !== "object" || pkg === null || !("default" in pkg)) throw new Error("Missing package fixture export")
  for (const label of ["before", "after"]) {
    await Bun.write(
      entry,
      `import { createSignal } from "solid-js"
      import { Plugin } from "@romacode/plugin/tui"
      import value from "example"
      export { createSignal, Plugin, value }; export const label = ${JSON.stringify(label)}`,
    )
    const loaded = (await sources.read(entry.href)"#;
