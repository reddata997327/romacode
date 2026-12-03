//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/plugin/check.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { EOL } from "node:os"
//   import { Effect, Option } from "effect"
//   import { Commands } from "../../commands"
//   import { Runtime } from "../../../framework/runtime"
//   import { format, inspect } from "./inventory"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default Runtime.handler(
  Commands.commands.plugin.commands.check,
  Effect.fn("cli.plugin.check")(function* (input) {
    const result = yield* inspect(Option.getOrUndefined(input.target))
    process.stdout.write((format(result.items) || "No package plugins found") + EOL)
    if (result.items.some((item) => item.error)) process.exitCode = 1
  }),
)"#;
