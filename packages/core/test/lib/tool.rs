//! Rust counterpart of the TypeScript module `romacode/packages/core/test/lib/tool.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Agent } from "@romacode/core/agent"
//   import { CodeModeCatalog } from "@romacode/core/codemode/catalog"
//   import { Config } from "@romacode/core/config"
//   import { Image } from "@romacode/core/image"
//   import { Permission } from "@romacode/core/permission"
//   import { PermissionPolicy } from "@romacode/core/permission/policy"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { toSessionError } from "@romacode/core/session/to-session-error"
//   import type { SessionError } from "@romacode/schema/session-error"
//   import { Tool } from "@romacode/core/tool"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import type { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Effect, type Layer, type Scope } from "effect"
//   import { host } from "../plugin/host"
//   import { imagePassthrough } from "./image"
//   import { permissionLayer } from "./permission"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const noToolCalls_SOURCE: &str = r#"{ call: (name) => Effect.die(new Error(`unexpected tool.call("${name}")`)) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolIdentity_SOURCE: &str = r#"{
  agent: Agent.ID.make("build"),
  messageID: SessionMessage.ID.make("msg_tool_test"),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolNodeReplacements_SOURCE: &str = r#"(
  permission: Layer.Layer<Permission.Service> = permissionLayer(),
): LayerNode.Replacements => [
  Config.node.replace(Config.testLayer()),
  Image.node.replace(imagePassthrough),
  Permission.node.replace(permission),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolDefinitions_SOURCE: &str = r#"(registry: Tool.Interface, permissions?: Permission.Ruleset) =>
  registry
    .snapshot(permissions ? PermissionPolicy.fromRules(permissions) : undefined)
    .pipe(Effect.map((toolSet) => toolSet.definitions))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const codeModeListings_SOURCE: &str = r#"(catalog: CodeModeCatalog.Inventory) =>
  CodeModeCatalog.summarize(catalog, { budget: Infinity }).namespaces.flatMap((namespace) => namespace.entries)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Effect.Effect<void, Error>).
pub fn waitForTool(_registry: String /* Tool.Interface */, _name: String, _remaining___1000: String) {
    // return Effect.gen(function* () {
    //     if ((yield* toolDefinitions(registry)).some((tool) => tool.name === name)) return
    //     if (remaining === 0) {
    //       yield* Effect.fail(new Error(`Timed out waiting for tool: ${name}`))
    //       return
    //     }
    //     yield* Effect.promise(() => Bun.sleep(1))
    //     yield* waitForTool(registry, name, remaining - 1)
    //   })
}
pub const registerToolPlugin_SOURCE: &str = r#"<R>(
  plugin: {
    readonly id: string
    readonly effect: (context: Context) => Effect.Effect<void, never, R>
  },
  overrides: Parameters<typeof host>[0] = {},
  hook?: Context["tool"]["hook"],
): Effect.Effect<void, never, R | Tool.Service | Scope.Scope> =>
  Effect.gen(function* () {
    const tools = yield* Tool.Service
    const context = host({
      ...overrides,
      session: {
        ...overrides.session,
        hook: overrides.session?.hook ?? (() => Effect.succeed({ dispose: Effect.void })),
      },
      tool: {
        transform: tools.transform,
        reload: tools.reload,
        list: tools.list,
        hook: hook ?? (() => Effect.die("registerToolPlugin does not support tool hooks")),
      },
    })
    yield* plugin.effect(context)
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolExecution {
    pub status: String /* "completed" | "error" */,
    pub output: Option<String>,
    pub content: Option<String /* ReadonlyArray<Tool.Content> */>,
    pub metadata: Option<String /* Tool.Metadata */>,
    pub error: Option<String /* SessionError.Error */>,
}
pub const executeTool_SOURCE: &str = r#"(
  registry: Tool.Interface,
  input: Parameters<Tool.Snapshot["execute"]>[0],
  options?: Tool.SnapshotOptions,
): Effect.Effect<ToolExecution> =>
  registry.snapshot(undefined, options).pipe(
    Effect.flatMap((tools) => tools.execute(input)),
    Effect.map((result) => ({ status: "completed" as const, ...result }) satisfies ToolExecution),
    Effect.catchTag("Tool.Error", (error) =>
      Effect.succeed({ status: "error" as const, error: toSessionError(error) } satisfies ToolExecution),
    ),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** `tool.call` for a context a test builds outside the registry, where nothing should call another tool. */
/** Replacements for tests that build `Tool.node` without a Location. */


/**
 * Registers a core tool plugin's tools against the real registry without booting the
 * full plugin host. Only the tool domain is live; focused tool tests exercise
 * registration, snapshots, and execution through the same path production uses.
 */"#;
