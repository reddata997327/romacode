//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/connection.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { Context, Deferred, Effect } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Responded_SOURCE: &str = r#"Context.Reference<Effect.Effect<void>>("@romacode/cli/acp/Connection/Responded", {
  defaultValue: () => Effect.void,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub sessionUpdate: String /* (params: SessionNotification) => Effect.Effect<void, RequestError> */,
    pub params: String /* RequestPermissionRequest, */,
    pub extNotification: String /* (method: string, params: Record<string, unknown>) => Effect.Effect<void, RequestError> */,
    pub createElicitation: String /* ( */,
    pub responded: String /* (requestId: JsonRpcId) => Effect.Effect<void> */,
}
pub fn make(_app: AgentApp, _stream: Stream) {
    // const responses = new Map<JsonRpcId, Deferred.Deferred<void>>()
    //   const writer = stream.writable.getWriter()
    //   const agent = app.connect({
    //     readable: stream.readable,
    //     writable: new WritableStream<AnyMessage>({
    //       write: async (message) => {
    //         await writer.write(message)
    //         if ("method" in message) return
    //         const responded = responses.get(message.id)
    //         if (!responded) return
    //         responses.delete(message.id)
    //         Deferred.doneUnsafe(responded, "result" in message ? Effect.void : Effect.interrupt)
    //       },
    //       close: () => writer.close(),
    //       abort: (reason) => writer.abort(reason),
    //     }),
    //   })
    //   return {
    //     agent,
    //     connection: {
    //       sessionUpdate: (params) => promise(() => agent.client.notify(methods.client.session.update, params)),
    //       requestPermission: (params) =>
    //         promise((signal) =>
    //           agent.client.request(methods.client.session.requestPermission, params, { cancellationSignal: signal }),
    //         ),
    //       extNotification: (method, params) => promise(() => agent.client.notify(method, params)),
    //       createElicitation: (params) =>
    //         promise((signal) =>
    //           agent.client.request(methods.client.elicitation.create, params, { cancellationSignal: signal }),
    //         ),
    //       responded: (requestId) => {
    //         const responded = Deferred.makeUnsafe<void>()
    //         responses.set(requestId, responded)
    //         return Deferred.await(responded)
    //       },
    //     } satisfies Interface,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function promise<A>(evaluate: (signal: AbortSignal) => Promise<A>) {
  return Effect.tryPromise({ try: evaluate, catch: (cause) => cause }).pipe(
    Effect.catch((cause) => (cause instanceof RequestError ? Effect.fail(cause) : Effect.die(cause))),
  )
}"#;
