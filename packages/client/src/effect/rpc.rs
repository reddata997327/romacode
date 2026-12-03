//! Rust counterpart of the TypeScript module `romacode/packages/client/src/effect/rpc.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Rpc } from "@romacode/schema/rpc"
//   import type { RpcError, RpcInternalError } from "@romacode/protocol/errors"
//   import type { RomacodeEvent } from "@romacode/protocol/groups/event"
//   import { Effect, Schema, Stream } from "effect"
//   import type { RpcArguments, RpcCallOptions } from "../promise/rpc.js"
//   import { RpcRuntime } from "../rpc-runtime.js"
//   import type { RpcCallInput, RpcCallOutput } from "./api/api.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type RpcClient = String /* never,
  Options = RpcCallOptions,
  EventError = E,
> = {
  readonly [Name in keyof D["methods"]]: (
    ...args: RpcArguments<Rpc.Input<D["methods"][Name]["input"]>, Options>
  ) => Effect.Effect<
    Rpc.Output<D["methods"][Name]["output"]>,
    Rpc.MethodError<D["methods"][Name]> | DecodeError<D["methods"][Name]["output"]> | E
  >
} & {
  readonly events: {
    readonly subscribe: <Name extends keyof D["events"] & string>(
      name: Name,
    ) => Stream.Stream<Rpc.EventPayload<D, Name>, DecodeError<D["events"][Name]["schema"]> | EventError>
  }
} */; // original: type RpcClient = never,
  Options = RpcCallOptions,
  EventError = E,
> = {
  readonly [Name in keyof D["methods"]]: (
    ...args: RpcArguments<Rpc.Input<D["methods"][Name]["input"]>, Options>
  ) => Effect.Effect<
    Rpc.Output<D["methods"][Name]["output"]>,
    Rpc.MethodError<D["methods"][Name]> | DecodeError<D["methods"][Name]["output"]> | E
  >
} & {
  readonly events: {
    readonly subscribe: <Name extends keyof D["events"] & string>(
      name: Name,
    ) => Stream.Stream<Rpc.EventPayload<D, Name>, DecodeError<D["events"][Name]["schema"]> | EventError>
  }
}
pub type RpcApi = String; // original interface had only unsupported members
// Original TypeScript signature (returns RpcApi<Exclude<CallError, RpcError | RpcInternalError> | Rpc.SystemError, RpcCallOptions, EventError>).
pub fn make(_call: String /* (input: RpcCallInput, options?: RpcCallOptions) => Effect.Effect<RpcCallOutput */, _CallError_: String, _subscribe: String /* () => Stream.Stream<RomacodeEvent */, _EventError_: String) {
    // return <D extends Rpc.Definition>(definition: D) => {
    //     const methods = Object.fromEntries(
    //       Object.entries(definition.methods).map(([name, method]) => [
    //         name,
    //         (input?: unknown, options?: RpcCallOptions) => {
    //           const result = Effect.gen(function* () {
    //             const response = yield* call(
    //               {
    //                 rpcID: definition.id,
    //                 method: name,
    //                 input,
    //                 location: options?.location,
    //               },
    //               options,
    //             )
    //             return yield* RpcRuntime.read(method.output, response.output)
    //           }).pipe(Effect.catch((error) => RpcRuntime.readError(method, error)))
    //           const signal = options?.signal
    //           if (!signal) return result
    //           return Effect.suspend(() =>
    //             signal.aborted
    //               ? Effect.interrupt
    //               : Effect.raceFirst(result, Effect.andThen(aborted(signal), Effect.interrupt)),
    //           )
    //         },
    //       ]),
    //     )
    //     // SAFETY: Every runtime key comes from this definition, and each value is decoded through its corresponding schema.
    //     // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion
    //     return Object.assign(methods, {
    //         events: {
    //           subscribe: (name: keyof D["events"] & string) => {
    //             const type = RpcRuntime.eventType(definition, name)
    //             if (!Object.hasOwn(definition.events, name)) return Stream.fail(new Error(`Unknown RPC event: ${type}`))
    //             const schema = definition.events[name]
    //             return subscribe().pipe(
    //               Stream.filter((event): event is RpcEvent => event.type === type),
    //               Stream.mapEffect((event) => RpcRuntime.event(definition, name, schema, event)),
    //             )
    //           },
    //       },
    //     }) as RpcClient<D, Exclude<CallError, RpcError | RpcInternalError> | Rpc.SystemError, RpcCallOptions, EventError>
    //   }
}
pub fn aborted(_signal: AbortSignal) {
    // return Effect.callback<void>((resume) => {
    //     if (signal.aborted) return resume(Effect.void)
    //     const abort = () => resume(Effect.void)
    //     signal.addEventListener("abort", abort, { once: true })
    //     return Effect.sync(() => signal.removeEventListener("abort", abort))
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type RpcEvent = Extract<RomacodeEvent, { type: `rpc.${string}` }>
type DecodeError<S> = S extends Schema.Top ? Schema.SchemaError : never"#;
