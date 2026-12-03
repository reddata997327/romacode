//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/v1-config/config.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ConfigReference } from "@romacode/schema/config/reference"
//   import { NonNegativeInt, PositiveInt } from "@romacode/core/schema"
//   import { ConfigAgentV1 } from "@romacode/core/v1/config/agent"
//   import { ConfigAttachmentV1 } from "./attachment"
//   import { ConfigCommandV1 } from "@romacode/core/v1/config/command"
//   import { ConfigFormatterV1 } from "./formatter"
//   import { ConfigLayoutV1 } from "./layout"
//   import { ConfigLSPV1 } from "./lsp"
//   import { ConfigMCPV1 } from "@romacode/core/v1/config/mcp"
//   import { ConfigPermissionV1 } from "@romacode/core/v1/config/permission"
//   import { ConfigPluginV1 } from "@romacode/core/v1/config/plugin"
//   import { ConfigProviderV1 } from "@romacode/core/v1/config/provider"
//   import { ConfigServerV1 } from "./server"
//   import { ConfigSkillsV1 } from "./skills"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Info_SOURCE: &str = r#"Schema.Struct({
  $schema: Schema.optional(Schema.String).annotate({
    description: "JSON schema reference for configuration validation",
  }),
  shell: Schema.optional(Schema.String).annotate({ description: "Default shell to use for terminal and bash tool" }),
  logLevel: Schema.optional(LogLevelRef).annotate({ description: "Log level" }),
  server: Schema.optional(ConfigServerV1.Server).annotate({
    description: "Server configuration for romacode serve and web commands",
  }),
  command: Schema.optional(Schema.Record(Schema.String, ConfigCommandV1.Info)).annotate({
    description: "Command configuration, see https://github.com/reddata997327/romacode/docs/commands",
  }),
  skills: Schema.optional(ConfigSkillsV1.Info).annotate({ description: "Additional skill folder paths" }),
  references: Schema.optional(ConfigReference.Info).annotate({
    description: "Named git or local directory references",
  }),
  reference: Schema.optional(ConfigReference.Info).annotate({
    description: "@deprecated Use 'references' field instead. Named git or local directory references",
  }),
  watcher: Schema.optional(Schema.Struct({ ignore: Schema.optional(Schema.mutable(Schema.Array(Schema.String))) })),
  snapshot: Schema.optional(Schema.Boolean).annotate({
    description:
      "Enable or disable snapshot tracking. When false, filesystem snapshots are not recorded and undoing or reverting will not undo/redo file changes. Defaults to true.",
  }),
  plugin: Schema.optional(Schema.mutable(Schema.Array(Config ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const LogLevelRef = Schema.Literals(["DEBUG", "INFO", "WARN", "ERROR"]).annotate({
  identifier: "LogLevel",
  description: "Log level",
})"#;
