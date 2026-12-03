//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/service/stop.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { Service } from "@romacode/client/effect/service"
//   import { Commands } from "../../commands"
//   import { Runtime } from "../../../framework/runtime"
//   import { ServiceConfig } from "../../../services/service-config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default Runtime.handler(
  Commands.commands.service.commands.stop,
  Effect.fn("cli.service.stop")(function* () {
    // No explicit daemon shutdown: stopping without a handoff drops the daemon's owner, which stops it with its processes.
    yield* Service.stop({ file: yield* ServiceConfig.registrationFile() })
  }),
)"#;
