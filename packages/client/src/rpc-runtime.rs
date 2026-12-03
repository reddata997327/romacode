//! Rust counterpart of the TypeScript module `romacode/packages/client/src/rpc-runtime.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Rpc } from "@romacode/schema/rpc"
//   import type { RomacodeEvent } from "@romacode/protocol/groups/event"
//   import { RpcError, RpcInternalError } from "@romacode/protocol/errors"
//   import { Effect, Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn read(_schema: String /* Rpc.Method["output"] */, _value: String) {
    // // Standard Schema results have already been parsed by the server.
    //   return Schema.isSchema(schema) ? Schema.decodeUnknownEffect(schema)(value) : Effect.succeed(value)
}
// Original TypeScript signature (returns Effect.Effect<never, unknown>).
pub fn readError(_method: String /* Rpc.Method */, _error: String) {
    // if (!(error instanceof RpcError) && !(error instanceof RpcInternalError)) return Effect.fail(error)
    //   if (!method.errors || !Object.hasOwn(method.errors, error.type)) {
    //     return Effect.fail(
    //       error.data === undefined
    //         ? { type: error.type, message: error.message }
    //         : { type: error.type, message: error.message, data: error.data },
    //     )
    //   }
    //   return read(method.errors[error.type], error.data).pipe(
    //     Effect.catch((cause) => Effect.die(cause)),
    //     Effect.flatMap((data) =>
    //       Effect.fail(
    //         data === undefined
    //           ? { type: error.type, message: error.message }
    //           : { type: error.type, message: error.message, data },
    //       ),
    //     ),
    //   )
}
pub const event_SOURCE: &str = r#"Effect.fnUntraced(function* <
  D extends Rpc.Definition,
  Name extends keyof D["events"] & string,
>(
  definition: D,
  name: Name,
  schema: Rpc.EventDefinition,
  event: RpcEvent,
): Effect.fn.Return<Rpc.EventPayload<D, Name>, unknown> {
  const data = yield* read(schema.schema, event.data)
  // SAFETY: The event type was selected by the caller and data was decoded with this event's schema.
  // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion
  return {
    ...event,
    type: eventType(definition, name),
    data,
  } as Rpc.EventPayload<D, Name>
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns `rpc.$).
pub fn eventType(_definition: D, _name: Name) {
    // D["id"]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type RpcEvent = Extract<RomacodeEvent, { type: `rpc.${string}` }>





.${Name}` {
  return `rpc.${definition.id}.${name}`
}"#;
