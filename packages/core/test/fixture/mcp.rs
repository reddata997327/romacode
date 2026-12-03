//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/mcp.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Layer, Stream } from "effect"
//   import { Config } from "@romacode/core/config"
//   import { Location } from "@romacode/core/location"
//   import { Mcp } from "@romacode/core/mcp/index"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { location } from "./location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const emptyMcp_SOURCE: &str = r#"Mcp.Service.of({
  transform: () => Effect.succeed({ dispose: Effect.void }),
  reload: () => Effect.void,
  servers: () => Effect.succeed([]),
  add: () => Effect.die("unused mcp.add"),
  connect: () => Effect.die("unused mcp.connect"),
  disconnect: () => Effect.die("unused mcp.disconnect"),
  remove: () => Effect.die("unused mcp.remove"),
  attach: () => Effect.die("unused mcp.attach"),
  tools: () => Effect.succeed([]),
  awaitStartup: () => Effect.void,
  callTool: () => Effect.die("unused mcp.callTool"),
  instructions: () => Effect.succeed([]),
  prompts: () => Effect.succeed([]),
  prompt: () => Effect.undefined,
  resourceCatalog: () => Effect.succeed(Mcp.ResourceCatalog.make({ resources: [], templates: [] })),
  resources: () => Effect.succeed(Mcp.ResourceCatalog.make({ resources: [], templates: [] })),
  readResource: () => Effect.undefined,
  skills: () => Effect.succeed([]),
  readSkill: () => Effect.die("unused mcp.readSkill"),
  getSkill: () => Effect.die("unused mcp.getSkill"),
  events: () => Effect.undefined,
  follow: () => Stream.die("unused Mcp.follow"),
  subscribe: () => Effect.die("unused Mcp.subscribe"),
  unsubscribe: () => Effect.void,
  subscriptions: () => Effect.succeed([]),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const emptyMcpLayer_SOURCE: &str = r#"Layer.succeed(Mcp.Service, emptyMcp)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const emptyConfigLayer_SOURCE: &str = r#"Config.testLayer()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const testLocationLayer_SOURCE: &str = r#"Layer.succeed(
  Location.Service,
  Location.Service.of(location({ directory: AbsolutePath.make(process.cwd()) })),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Plugins may register MCP transforms at startup; with no servers there is nothing to rebuild."#;
