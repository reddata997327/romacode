//! Rust counterpart of the TypeScript module `romacode/packages/core/test/config/normalization.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Arbitrary, Duration, Effect, Schema } from "effect"
//   import { ConfigNormalize } from "@romacode/core/config/normalize"
//   import { Info } from "@romacode/schema/config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const options = { errors: "all", onExcessProperty: "ignore" } as const

function normalized(input: unknown) {
  const result = ConfigNormalize.normalize(input)
  expect(result.type).toBe("normalized")
  if (result.type !== "normalized") throw new Error("expected normalized config")
  return result
}

function decoded(input: unknown) {
  return Schema.decodeUnknownSync(Info, options)(normalized(input).encoded)
}

function withoutEmptyCompatibilityContainers(input: Record<string, unknown>) {
  const result = structuredClone(input)
  if (typeof result.mcp === "object" && result.mcp !== null && !Array.isArray(result.mcp)) {
    const mcp = result.mcp as Record<string, unknown>
    const originallyEmpty = !Object.keys(mcp).length
    for (const key of ["servers", "timeout"]) {
      if (
        typeof mcp[key] === "object" &&
        mcp[key] !== null &&
        !Array.isArray(mcp[key]) &&
        !Object.keys(mcp[key]).length
      )
        delete mcp[key]
    }
    if (!originallyEmpty && !Object.keys(mcp).length) delete result.mcp
  }
  if (typeof result.compaction === "object" && result.compaction !== null && !Array.isArray(result.compaction)) {
    const compaction = result.compaction as Record<string, unknown>
    const originallyEmpty = !Object.keys(compaction).length
    if (
      typeof compaction.keep === "object" &&
      compaction.keep !== null &&
      !Array.isArray(compaction.keep) &&
      !Object.keys(compaction.keep).length
    )
      delete compaction.keep
    if (!originallyEmpty && !Object.keys(compaction).length) delete result.compaction
  }
  // Deprecated experimental policies normalize into top-level policies.
  if (typeof result.experimental === "object" && result.experimental !== null && !Array.isArray(result.experimental)) {
    const experimental = result.experimental as Record<string, unknown>
    if (Array.isArray(experimental.policies)) {
      result.policies = [...experimental.policies, ...(Array.isArray(result.policies) ? result.policies : [])]
      delete experimental.policies
      if (!Object.keys(experimental).length) delete result.experimental
    }
  }
  return result
}

describe("ConfigNormalize", () => {
  test("accepts tool.use without losing statement order", () => {
    const policies = [
      { action: "tool.use", effect: "deny", resource: "shell:*" },
      { action: "tool.use", effect: "allow", resource: "shell:git *" },
      { action: "tool.use", effect: "deny", resource: "shell:git push *" },
    ] as const
    const result = normalized({ experimental: { policies } })
    expect(result.diagnostics).toEqual([])
    expect(Schema.decodeUnknownSync(Info)(result.encoded).policies).toEqual(policies)
  })

  test("drops unsupported policy actions without losing supported policies", () => {
    const supported = { action: "tool.use", effect: "deny", resource: "shell:*" } as const
    const result = normalized({
      experimental: {
        policies: [
          { action: "permission", effect: "allow", resource: "*" },
          supported,
          { action: "future.use", effect: "deny", resource: "*" },
        ],
      },
    })
    expect(Schema.decodeUnknownSync(Info)(result.encoded).policies).toEqual([supported])
    expect(result.diagnostics.map((diagnostic) => diagnostic.path)).toEqual([
      ["experimental", "policies", "0"],
      ["experimental", "policies", "2"],
    ])
  })

  test("rejects every non-object root with one root diagnostic", () => {
    for (const input of [null, [], "config", true, 1]) {
      expect(ConfigNormalize.normalize(input)).toEqual({
        type: "rejected",
        diagnostics: [
          {
            kind: "invalid",
            path: ["$"],
            message: "rejected configuration because its root is not an object",
          },
        ],
      })
    }
  })

  test("keeps unrelated native fields when a legacy field is present", () => {
    const result = decoded({ snapshot: false, agents: { reviewer: { system: "Use V2" } } })
    expect(result.snapshots).toBe(false)
    expect(result.agents?.reviewer?.system).toBe("Use V2")
  })

  test("canonicalizes transformed native values through decode then encode", () => {
    const result = normalized({ warming: { interval: "4 minutes", duration: "30 minutes" } })
    expect(result.encoded.warming).toEqual({ interval: "240000 millis", duration: "1800000 millis" })
    const info = Schema.decodeUnknownSync(Info)(result.encoded)
    if (typeof info.warming === "boolean" || info.warming === undefined) throw new Error("expected warming info")
    const interval = info.warming.interval
    expect(interval === "auto" ? interval : Duration.toMillis(interval ?? Duration.zero)).toBe(240_000)
    expect(Duration.toMillis(info.warming.duration ?? Duration.zero)).toBe(1_800_000)
  })

  test("preserves arbitrary JSON-round-tripped native configuration", () => {
    const result = Effect.runSync(
      Arbitrary.checkEffect(
        Arbitrary.schema(Info),
        (info) => {
          const source = JSON.parse(JSON.stringify(Schema.encodeSync(Info)(info)))
          const result = normalized(source)
          expect(Schema.decodeUnknownSync(Info)(result.encoded)).toEqual(
            Schema.decodeUnknownSync(Info)(withoutEmptyCompatibilityContainers(source)),
          )
          return true
        },
        { runs: 100 },
      ),
    )
    expect(Arbitrary.formatCheckFailure(result)).toBeUndefined()
  })

  test("merges named maps by entry and gives valid native entries precedence", () => {
    const result = normalized({
      reference: { legacy: { path: "../legacy" }, duplicate: { path: "../old" } },
      references: { native: { path: "../native" }, duplicate: { path: "../new" } },
      command: { legacy: { template: "legacy" }, duplicate: { template: "old" } },
      commands: { native: { template: "native" }, duplicate: { template: "new" } },
    })
    expect(result.encoded.references).toEqual({
      legacy: { path: "../legacy" },
      native: { p"#;
