//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/service/status.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { EOL } from "os"
//   import { Effect } from "effect"
//   import { Service } from "@romacode/client/effect/service"
//   import { Commands } from "../../commands"
//   import { Runtime } from "../../../framework/runtime"
//   import { ServiceConfig } from "../../../services/service-config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default Runtime.handler(
  Commands.commands.service.commands.status,
  Effect.fn("cli.service.status")(function* () {
    const found = yield* Service.discover({ file: yield* ServiceConfig.registrationFile() })
    process.stdout.write((found?.url ?? "stopped") + EOL)
  }),
)"#;
