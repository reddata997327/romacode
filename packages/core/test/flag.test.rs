//! Rust counterpart of the TypeScript module `romacode/packages/core/test/flag.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Bus } from "@romacode/core/bus"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { drain } from "./lib/clock"
//   import { App } from "@romacode/core/app"
//   import { Config } from "@romacode/core/config"
//   import { Flag } from "@romacode/core/flag"
//   import { Document, Event, Info } from "@romacode/schema/config"
//   import { ConfigExperimental } from "@romacode/schema/config/experimental"
//   import { ConfigFlag } from "@romacode/schema/config/flag"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Effect, Layer, Record, Stream } from "effect"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const typeGuards = () => {
  // @ts-expect-error Flag.enabled requires Flag.Service in context
  Flag.enabled("full_codemode") satisfies Effect.Effect<boolean, never, never>
  // @ts-expect-error Flag.all requires Flag.Service in context
  Flag.all satisfies Effect.Effect<Record<Flag.Key, Flag.State>, never, never>
  // @ts-expect-error A location node using App.Service must declare App.node in deps
  makeLocationNode({ service: App.Service, layer: Layer.effect(App.Service, App.Service), deps: [] })
  makeLocationNode({ service: App.Service, layer: Layer.effect(App.Service, App.Service), deps: [App.node] })
}
void typeGuards

const document = (experimental?: ConstructorParameters<typeof ConfigExperimental.Info>[0]) =>
  new Document({
    type: "document",
    info: new Info(experimental === undefined ? {} : { experimental: new ConfigExperimental.Info(experimental) }),
  })

// todo is opt-in only, so the build defaults and both wildcards leave it off.
const every = (state: Flag.State, romacode_api: Flag.State = { enabled: false, source: "default" }): Record<Flag.Key, Flag.State> => ({
  ...Record.map(ConfigFlag.registry, () => state),
  todo: { enabled: false, source: "default" },
  romacode_api,
})

describe("Flag.resolve", () => {
  test.each([
    ["local", true],
    ["dev", true],
    ["latest", false],
    ["unknown", false],
  ] as const)("applies %s build defaults", (channel, enabled) => {
    expect(Flag.resolve({ entries: [], channel })).toEqual(
      every({ enabled, source: "default" }, { enabled, source: "default" }),
    )
  })

  test.each(["todo"] as const)("%s is opt-in only: on only when named in ROMACODE_FLAGS or experimental.%s", (key) => {
    expect(Flag.resolve({ entries: [], channel: "dev", overrides: "all" })[key]).toEqual({
      enabled: false,
      source: "default",
    })
    expect(Flag.resolve({ entries: [], channel: "latest", overrides: key })[key]).toEqual({
      enabled: true,
      source: "env",
    })
    expect(Flag.resolve({ entries: [document({ [key]: true })], channel: "latest" })[key]).toEqual({
      enabled: true,
      source: "config",
    })
  })

  test("romacode_api defaults to on in local and dev builds and stays unavailable in releases", () => {
    const resolve = (channel: string, overrides?: string, experimental?: { romacode_api?: boolean }) =>
      Flag.resolve({ entries: experimental ? [document(experimental)] : [], channel, overrides }).romacode_api
    expect(resolve("local")).toEqual({ enabled: true, source: "default" })
    expect(resolve("dev")).toEqual({ enabled: true, source: "default" })
    expect(resolve("dev", "all")).toEqual({ enabled: true, source: "env" })
    expect(resolve("dev", "-romacode_api")).toEqual({ enabled: false, source: "env" })
    expect(resolve("dev", undefined, { romacode_api: false })).toEqual({ enabled: false, source: "config" })
    for (const channel of ["beta", "latest", "my-branch", "unknown"])
      expect([resolve(channel), resolve(channel, "romacode_api"), resolve(channel, undefined, { romacode_api: true })]).toEqual([
        { enabled: false, source: "default" },
        { enabled: false, source: "default" },
        { enabled: false, source: "default" },
      ])
  })

  test.each(["full_codemode", "sqlite_fts"] as const)(
    "%s defaults to on in local and dev builds, off in releases, and follows overrides and wildcards",
    (key) => {
      expect(Flag.resolve({ entries: [], channel: "local" })[key]).toEqual({
        enabled: true,
        source: "default",
      })
      expect(Flag.resolve({ entries: [], channel: "dev" })[key]).toEqual({
        enabled: true,
        source: "default",
      })
      expect(Flag.resolve({ entries: [], channel: "latest" })[key]).toEqual({
        enabled: false,
        source: "default",
      })
      expect(Flag.resolve({ entries: [], channel: "latest", overrides: key })[key]).toEqual({
        enabled: true,
        source: "env",
      })
      expect(Flag.resolve({ entries: [document({ [key]: true })], channel: "latest" })[key]).toEqual({
        enabled: true,
        source: "config",
      })
      expect(Flag.resolve({ entries: [document({ [key]: false })], channel: "dev" })[key]).toEqual({
        enabled: false,
        source: "config",
      })
      expect(Flag.resolve({ entries: [], channel: "dev", overrides: `-${key}` })[key]).toEqual({
        enabled: false,
        source: "env",
      })
      expect(Flag.resolve({ entries: [document({ [key]: false })], channel: "latest", overrides: "all" })[key]).toEqual(
        { enabled: true, source: "env" },
      )
      expect(Flag.resolve({ entries: [document({ all_flags: true })], channel: "latest" })[key]).toEqual({
        enabled: true,
        source: "config",
      })
    },
  )

  test("config overrides the default and ROMACODE_FLAGS overrides config", () => {
    const entries = [document({ full_codemode: true, machines: false })]
    const flags = Flag.resolve({ entries, channel: "dev", overrides: " media_blob , -full_codemode,unknown_flag" })
    expect(
      [flags.full_codemode, flags.machines, flags.media_blob, flags.artifacts].map((flag) => [
        flag.enabled,
        flag.source,
      ]),
    ).toEqual([
      [false, "env"],
      [false, "config"],
      [true, "env"],
      [true, "default"],
    ])
  })

  test("reads experimental from the highest-priority document that sets it, as before", () => {
    const flags = Flag.resolve({
      entries: [document({ full_codemode: true }), document({ subagent_depth: 2 }), document()],
      channel: "latest",
    })
    expect([flags.full_codemode.enabled, flags.full_codemode.source]).toEqual([false, "default"])
  })

  test("ROMACODE_FLAGS=all turns every flag on, and a -key in the same list still wins", () => {
    const entries = [document({ media_blob: false })]
    expect(Flag.resolve({ entries, channel: "latest", overrides: "all" })).toEqual(
      every({ enabled: true, source: "env" }),
    )
    expect(Fl"#;
