//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/policy.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema, SchemaGetter } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Effect_SOURCE: &str = r#"Schema.Literals(["allow", "deny"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Effect = String /* typeof Effect.Type */; // original: type Effect = typeof Effect.Type
pub const Action_SOURCE: &str = r#"Schema.Literals([
  "provider.use",
  "tool.use",
  "integration.connect",
  "integration.use",
  "mcp.use",
  "skill.use",
  "plugin.use",
  "websearch.use",
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Action = String /* typeof Action.Type */; // original: type Action = typeof Action.Type
pub const Info_SOURCE: &str = r#"Statement.pipe(
  Schema.decodeTo(Schema.toType(Statement), {
    decode: SchemaGetter.transform((policy) => {
      if (policy.action !== "integration.use") return policy
      const separator = policy.resource.indexOf(":")
      const action = separator === -1 ? undefined : legacy.get(policy.resource.slice(0, separator))
      if (!action) return policy
      return { ...policy, action, resource: policy.resource.slice(separator + 1) }
    }),
    encode: SchemaGetter.passthrough(),
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* typeof Info.Type */; // original: type Info = typeof Info.Type

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * - `provider.use`: resource is a provider ID.
 * - `tool.use`: resource is `<tool>:<input>`, such as `shell:git *`.
 * - `integration.connect`: resource is an integration ID; controls which integrations can be listed and connected.
 * - `integration.use`: resource is `<integration>#<account>`, or the bare integration ID when the providers, models,
 *   web search, MCP servers, or config an integration supplies come from no account (env keys, local config, the
 *   signed-out free tier).
 * - `mcp.use`, `skill.use`, `plugin.use`: resource is an MCP server name, skill ID, or plugin target.
 * - `websearch.use`: resource is a web search provider ID, such as `romacode` or `exa`.
 */
const Statement = Schema.Struct({
  action: Action,
  resource: Schema.String,
  effect: Effect,
})

// Before `mcp.use`, `skill.use` and `plugin.use` existed, `integration.use` covered them with a resource prefix.
// Every policy source decodes through this schema, so this is the only place that knows the legacy form. Only prefixed
// resources convert: a bare `integration.use` `*` keeps its action and now covers providers and accounts.
const legacy = new Map<string, Action>([
  ["mcp", "mcp.use"],
  ["skill", "skill.use"],
  ["plugin", "plugin.use"],
])"#;
