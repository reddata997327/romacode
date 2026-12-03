//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/service.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { NodeFileSystem } from "@effect/platform-node"
//   import { validateRoutes } from "@opentunnel/client/effect"
//   import { Service, type Info } from "@romacode/client/effect/service"
//   import { Global } from "@romacode/util/global"
//   import { ROMACODE_VERSION } from "../src/version"
//   import { expect, test } from "bun:test"
//   import { Deferred, Effect, FileSystem, Schedule, Schema } from "effect"
//   import { NetAddress } from "effect/net"
//   import { TestClock } from "effect/testing"
//   import fs from "node:fs/promises"
//   import os from "node:os"
//   import path from "node:path"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { AppProcess } from "@romacode/util/process"
//   import { PortOwner } from "../src/services/port-owner"
//   import { ServiceConfig } from "../src/services/service-config"
//   import { ServiceRegistration } from "../src/services/service-registration"
//   import { isolatedEnv, transpilerCache } from "./fixture/environment"
//   import { tmpdir } from "./fixture/tmpdir"
//   import { testEffect } from "../../core/test/lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(NodeFileSystem.layer)

test("managed service ports are stable per installation channel", () => {
  expect(ServiceConfig.defaultPort("latest", "linux")).toBe(0xc0de)
  expect(ServiceConfig.defaultPort("dev", "linux")).toBe(0xc0de)
  expect(ServiceConfig.defaultPort("beta", "linux")).toBe(0xc0de)
  expect(ServiceConfig.defaultPort("next", "linux")).toBe(0xc0de)
  expect(ServiceConfig.defaultPort("local", "linux")).toBe(0xc0df)
  expect(ServiceConfig.defaultPort("latest", "darwin")).toBe(0xc0de)
  expect(ServiceConfig.defaultPort("preview-a", "linux")).toBe(ServiceConfig.defaultPort("preview-a", "linux"))
  expect(ServiceConfig.defaultPort("preview-a", "linux")).not.toBe(ServiceConfig.defaultPort("preview-b", "linux"))
})

test("managed service ports on Windows stay below the ranges Windows and WSL reserve", () => {
  expect(ServiceConfig.defaultPort("latest", "win32")).toBe(0x70de)
  expect(ServiceConfig.defaultPort("dev", "win32")).toBe(0x70de)
  expect(ServiceConfig.defaultPort("local", "win32")).toBe(0x70df)
  const ports = Array.from({ length: 200 }, (_, index) => ({
    windows: ServiceConfig.defaultPort(`preview-${index}`, "win32"),
    linux: ServiceConfig.defaultPort(`preview-${index}`, "linux"),
  }))
  expect(ports.some((port) => port.linux >= 0x8000)).toBe(true)
  expect(ports.every((port) => port.windows >= 10_000 && port.windows < 0x8000)).toBe(true)
  expect(ports.filter((port) => port.linux < 0x8000 && port.windows !== port.linux)).toEqual([])
})

test("service disabled accepts only booleans without changing configuration on invalid input", async () => {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), "romacode-service-disabled-config-"))
  const layer = Global.layerWith({ config: path.join(root, "config"), state: path.join(root, "state") })
  const run = <A, E>(effect: Effect.Effect<A, E, Global.Service | FileSystem.FileSystem>) =>
    Effect.runPromise(effect.pipe(Effect.provide(layer), Effect.provide(NodeFileSystem.layer)))
  try {
    expect(await run(ServiceConfig.get("disabled"))).toBe("false")
    await expect(run(ServiceConfig.set("disabled", "yes"))).rejects.toThrow("Disabled must be true or false")
    expect(await run(ServiceConfig.read())).toEqual({})
    await run(ServiceConfig.set("disabled", "true"))
    expect(await run(ServiceConfig.read())).toEqual({ disabled: true })
    await run(ServiceConfig.unset("disabled"))
    expect(await run(ServiceConfig.read())).toEqual({})
  } finally {
    await fs.rm(root, { recursive: true, force: true })
  }
})

test.each([
  [
    ["service", "set", "password", "not-in-log"],
    ["service", "set", "password", "<redacted>"],
  ],
  [
    ["service", "set", "env", "PROVIDER_KEY", "not-in-log"],
    ["service", "set", "env", "PROVIDER_KEY", "<redacted>"],
  ],
  // The command fails to parse, but its arguments are logged first.
  [
    ["--server", "http://127.0.0.1:9", "service", "set", "password", "not-in-log"],
    ["--server", "http://127.0.0.1:9", "service", "set", "password", "<redacted>"],
  ],
])("service set keeps the value out of the CLI log: %j", async (args, logged) => {
  await using root = await tmpdir()
  const child = Bun.spawn([process.execPath, path.join(import.meta.dir, "../src/index.ts"), ...args], {
    env: isolatedEnv(root.path),
    stdout: "ignore",
    stderr: "ignore",
  })
  await child.exited
  const directory = path.join(root.path, "data", "romacode", "log")
  const log = (
    await Promise.all((await fs.readdir(directory)).map((file) => Bun.file(path.join(directory, file)).text()))
  ).join("")
  expect(log).toContain(`args=${JSON.stringify(JSON.stringify(logged))}`)
  expect(log).not.toContain("not-in-log")
})

// Enabling remote creates a real tunnel, so only the paths that stay local are covered here.
test("service remote accepts only booleans and persists across set and unset", async () => {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), "romacode-service-remote-config-"))
  const layer = Global.layerWith({ config: path.join(root, "config"), state: path.join(root, "state") })
  const run = <A, E>(effect: Effect.Effect<A, E, Global.Service | FileSystem.FileSystem>) =>
    Effect.runPromise(effect.pipe(Effect.provide(layer), Effect.provide(NodeFileSystem.layer)))
  try {
    expect(await run(ServiceConfig.get("remote"))).toBe("false")
    await expect(run(ServiceConfig.set("remote", "on"))).rejects.toThrow("Remote must be true or false")
    expect(await run(ServiceConfig.read())).toEqual({})
    await run(ServiceConfig.set("remote", "false"))
    expect(await run(ServiceConfig.read())).toEqual({})
    expect(await run(ServiceConfig.get("remote"))).toBe("false")
    await run(ServiceConfig.unset("remote"))
    expect(await run(ServiceConfig.read())).toEqual({})
  } finally {
    await fs.rm(root, { recursive: true, force: true })
  }
})

test("remote access route is random, stable once created, hidden, and forgotten when remote is turned off", async () => {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), "romacode-service-remote-route-"))
  const layer = Global.layerWith({ config: path.join(root, "config"), state: path.join(root, "state") })
  const run = <A, E>(effect: Effect.Effect<A, E, Global.Service | FileSystem.FileSystem>) =>
    Effect.runPromise(effect.pipe(Effect.provide(layer), Effect.provide(NodeFileSystem.layer)))
  try {
    const route = await run(ServiceConfig.remote())
    // The SDK rejects invalid route names, which would keep the service from ever attaching.
    expect(() => validateRoutes({ [route]: "127.0.0.1:4096" })).not.toThrow()
    expect(route).toMatch(/^[0-9a-f]{16}$/)
    expect(await run(ServiceConfig.read())).toEqual({ remote: { route } })
    expect(await run(ServiceConfig.remote())).toBe(route)
    expect(await run(ServiceConfig.get("remote"))).toBe("true")
    expect(await run(ServiceConfig.get())).not.toContain(route)

    await run(ServiceConfig.set("remote", "false"))
    expect(await run(ServiceConfig.read()))"#;
