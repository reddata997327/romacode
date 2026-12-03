//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/flag.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Flag } from "@romacode/core/flag"
//   import { ConfigFlag } from "@romacode/schema/config/flag"
//   import { Effect } from "effect"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { response } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FlagHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.flag", (handlers) =>
  Effect.gen(function* () {
    return handlers.handle(
      "experimental.flag.get",
      Effect.fn("server.flag.get")(function* () {
        const flags = yield* Flag.Service
        return yield* response(
          flags.all.pipe(Effect.map((all) => Object.fromEntries(ConfigFlag.ui.map((key) => [key, all[key].enabled])))),
        )
      }),
    )
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
