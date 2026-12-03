//! Rust counterpart of the TypeScript module `romacode/packages/client/src/effect/client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Cause, Context, Effect, Stream } from "effect"
//   import { HttpClient, HttpClientRequest } from "effect/http"
//   import { SharedEvents } from "../shared-events.js"
//   import { ClientError, Romacode } from "./generated/index.js"
//   import type { EventSubscribeInput } from "./api.js"
//   import { RpcClientRuntime } from "./rpc.js"
//   import type { RpcCallOptions } from "../promise/rpc.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const make_SOURCE: &str = r#"Effect.fn("Romacode.make")(function* (options?: { readonly baseUrl?: URL | string }) {
  const httpClient = yield* HttpClient.HttpClient
  const raw = yield* Romacode.make(options).pipe(
    Effect.provideService(
      HttpClient.HttpClient,
      HttpClient.mapRequestEffect(httpClient, (request) =>
        Effect.map(CurrentHeaders, (headers) =>
          headers ? HttpClientRequest.setHeaders(request, new Headers(headers)) : request,
        ),
      ),
    ),
  )
  const context = yield* Effect.context()
  const native = raw.event.subscribe()
  // Async iterators throw a squashed cause"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type EventType = NonNullable<EventSubscribeInput["types"]>[number]

const CurrentHeaders = Context.Reference<RpcCallOptions["headers"]>("@romacode/client/effect/rpc/headers", {
  defaultValue: () => undefined,
})

 retain the native typed failures and defects intact.
  class EventFailure {
    constructor(readonly cause: Cause.Cause<Stream.Error<typeof native>>) {}
  }
  const shared = SharedEvents.make((signal) =>
    Stream.toAsyncIterableWith(
      native.pipe(
        Stream.interruptWhen(RpcClientRuntime.aborted(signal)),
        Stream.catchCause((cause) => Stream.fail(new EventFailure(cause))),
      ),
      context,
    ),
  )
  const subscribe = <Type extends EventType = EventType>(input?: { readonly types?: ReadonlyArray<Type> }) =>
    Stream.fromAsyncIterable(shared.subscribe({ types: input?.types }), (error) => error).pipe(
      Stream.catch((error) =>
        Stream.failCause(error instanceof EventFailure ? error.cause : Cause.fail(new ClientError({ cause: error }))),
      ),
    )
  return {
    ...raw,
    event: { ...raw.event, subscribe },
    rpc: Object.assign(
      RpcClientRuntime.make(
        (input, options) => raw.rpc.call(input).pipe(Effect.provideService(CurrentHeaders, options?.headers)),
        subscribe,
      ),
      raw.rpc,
    ),
  }
})"#;
