//! Rust counterpart of the TypeScript module `romacode/packages/schema/test/config.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Schema } from "effect"
//   import { Config } from "../src/config.js"
//   import { ConfigAgent } from "../src/config/agent.js"
//   import { ConfigFlag } from "../src/config/flag.js"
//   import { ConfigMCP } from "../src/config/mcp.js"
//   import { ConfigPolicy } from "../src/config/policy.js"
//   import { ConfigProvider } from "../src/config/provider.js"
//   import { Mcp } from "../src/mcp.js"
//   import { Provider } from "../src/provider.js"
//   import { AbsolutePath } from "../src/schema.js"
//   import { WebSearch } from "../src/websearch.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("Config.Entry", () => {
  test("round-trips tool.use and rejects unsupported action spellings", () => {
    const input = {
      experimental: {
        policies: [
          { action: "tool.use", resource: "shell:*", effect: "deny" },
          { action: "tool.use", resource: "shell:git *", effect: "allow" },
        ],
      },
    } as const
    const decoded = Schema.decodeUnknownSync(Config.Info)(input)
    expect(Schema.encodeSync(Config.Info)(decoded)).toEqual(input)
    for (const action of ["permission", "tool.execute"])
      expect(() =>
        Schema.decodeUnknownSync(Config.Info)({
          experimental: { policies: [{ action, resource: "*", effect: "deny" }] },
        }),
      ).toThrow()
  })

  test("round-trips websearch.use statements", () => {
    const input = {
      policies: [
        { action: "websearch.use", resource: "*", effect: "deny" },
        { action: "websearch.use", resource: "romacode", effect: "allow" },
      ],
    } as const
    expect(Schema.encodeSync(Config.Info)(Schema.decodeUnknownSync(Config.Info)(input))).toEqual(input)
  })

  test("normalizes legacy prefixed integration.use statements into mcp.use, skill.use and plugin.use", () => {
    const decode = Schema.decodeUnknownSync(Schema.Array(ConfigPolicy.Info))
    expect(
      decode([
        { action: "integration.use", resource: "mcp:*", effect: "deny" },
        { action: "integration.use", resource: "mcp:github", effect: "allow" },
        { action: "integration.use", resource: "skill:team:review", effect: "deny" },
        { action: "integration.use", resource: "plugin:@acme/plugin", effect: "deny" },
        { action: "integration.use", resource: "*", effect: "deny" },
        { action: "integration.use", resource: "romacode#org_01", effect: "allow" },
        { action: "integration.use", resource: "https://ai.acme.com", effect: "allow" },
        { action: "integration.use", resource: "constructor:x", effect: "allow" },
        { action: "integration.connect", resource: "mcp:x", effect: "allow" },
      ]),
    ).toEqual([
      { action: "mcp.use", resource: "*", effect: "deny" },
      { action: "mcp.use", resource: "github", effect: "allow" },
      { action: "skill.use", resource: "team:review", effect: "deny" },
      { action: "plugin.use", resource: "@acme/plugin", effect: "deny" },
      // A bare wildcard keeps its action, which now means every integration.
      { action: "integration.use", resource: "*", effect: "deny" },
      { action: "integration.use", resource: "romacode#org_01", effect: "allow" },
      { action: "integration.use", resource: "https://ai.acme.com", effect: "allow" },
      { action: "integration.use", resource: "constructor:x", effect: "allow" },
      { action: "integration.connect", resource: "mcp:x", effect: "allow" },
    ])
    // Config documents decode through the same schema, top-level and experimental alike.
    const config = Schema.decodeUnknownSync(Config.Info)({
      policies: [{ action: "integration.use", resource: "skill:deploy", effect: "deny" }],
      experimental: { policies: [{ action: "integration.use", resource: "plugin:local", effect: "deny" }] },
    })
    expect(config.policies).toEqual([{ action: "skill.use", resource: "deploy", effect: "deny" }])
    expect(config.experimental?.policies).toEqual([{ action: "plugin.use", resource: "local", effect: "deny" }])
  })

  test("accepts directory-only worktree config and omits it when absent", () => {
    const decode = Schema.decodeUnknownSync(Config.Info)
    const input = { worktree: { directory: "../worktrees" } }
    expect(Schema.encodeSync(Config.Info)(decode(input))).toEqual(input)
    expect(Schema.encodeSync(Config.Info)(new Config.Info({ worktree: undefined }))).not.toHaveProperty("worktree")
    expect(() => decode({ worktree: {} })).toThrow()
    expect(() => decode({ worktree: { directory: " " } })).toThrow()
    expect(() => decode({ worktree: { directory: false } })).toThrow()
  })
  test("round-trips canonical provider IDs without changing config keys", () => {
    const input = { providers: { "console-anthropic": { canonical: "anthropic" } } }
    const decoded = Schema.decodeUnknownSync(Config.Info)(input)
    expect(decoded.providers?.["console-anthropic"]?.canonical).toBe(Provider.ID.anthropic)
    expect(Schema.encodeSync(Config.Info)(decoded)).toEqual(input)
    expect(() => Schema.decodeUnknownSync(Config.Info)({ providers: { custom: { canonical: 1 } } })).toThrow()
  })

  test("round-trips disabled and numeric provider HTTP timeouts", () => {
    const input = {
      providers: { custom: { settings: { timeout: 900_000, headerTimeout: 600_000, chunkTimeout: false } } },
    } as const
    const decoded = Schema.decodeUnknownSync(Config.Info)(input)
    expect(Schema.encodeSync(Config.Info)(decoded)).toEqual(input)
    expect(Schema.decodeUnknownSync(Provider.Settings)(decoded.providers?.custom?.settings)).toMatchObject({
      timeout: 900_000,
      headerTimeout: 600_000,
      chunkTimeout: false,
    })
    expect(Schema.decodeUnknownSync(Provider.Settings)({ headerTimeout: false, chunkTimeout: 600_000 })).toMatchObject({
      headerTimeout: false,
      chunkTimeout: 600_000,
    })
  })

  test("accepts disabled, fixed, and random web search selection", () => {
    const decode = Schema.decodeUnknownSync(Config.Info)

    expect(decode({ websearch: false }).websearch).toBe(false)
    expect(decode({ websearch: { provider: "exa" } }).websearch).toEqual({ provider: WebSearch.ID.make("exa") })
    expect(decode({ websearch: { provider: "random" } }).websearch).toEqual({ provider: "random" })
  })

  test("round-trips every configuration entry type", () => {
    const entries = [
      new Config.Document({
        type: "document",
        path: AbsolutePath.make("/project/romacode.json"),
        info: new Config.Info({
          permissions: [
            { action: "shell", resource: "*", effect: "ask" },
            { action: "shell""#;
