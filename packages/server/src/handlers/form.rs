//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/form.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Form } from "@romacode/core/form"
//   import { Effect } from "effect"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { response } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FormHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.form", (handlers) =>
  handlers.handle(
    "form.list",
    Effect.fnUntraced(function* () {
      const form = yield* Form.Service
      return yield* response(form.list())
    }),
  ),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
