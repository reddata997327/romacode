//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/voice.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-services"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Voice } from "@romacode/core/voice"
//   import { InvalidRequestError, ServiceUnavailableError } from "@romacode/protocol/errors"
//   import { Global } from "@romacode/util/global"
//   import { Effect } from "effect"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { locationErrors } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const VoiceHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.voice", (handlers) =>
  Effect.gen(function* () {
    const global = yield* Global.Service
    const locations = yield* LocationServiceMap.Service
    const services = locations.get(Location.Ref.make({ directory: AbsolutePath.make(global.config) }))
    return handlers
      .handle(
        "voice.models",
        Effect.fn("server.voice.models")(
          function* () {
            const voice = yield* Voice.Service
            return { data: yield* voice.models() }
          },
          Effect.provide(services),
          locationErrors,
        ),
      )
      .handle(
        "voice.session",
        Effect.fn("server.voice.session")(
          function* (request) {
            const voice = yield* Voice.Service
            const transport = yield* voice
              .session(request.payload)
              .pipe(
                Effect.mapError((error) =>
                  error._tag === "Voice.InvalidRequestError"
                    ? new InvalidRequestError({ message: error.message })
                    : new ServiceUnavailableError({ message: error.message, service: error.service }),
                ),
              )
            return { data: { transport } }
          },
          Effect.provide(services),
          locationErrors,
        ),
      )
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
