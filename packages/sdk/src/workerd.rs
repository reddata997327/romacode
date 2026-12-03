//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { PromiseSdk } from "./internal/promise"
//   import { WorkerdProfile } from "./internal/workerd"
//   import type { LogOptions } from "./logging"
//   import { Romacode } from "./romacode"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateOptions {
    pub log: Option<LogOptions>,
    pub plugins: Option<String /* Romacode.CreateOptions["plugins"] */>,
    pub instances: Option<String /* Romacode.CreateOptions["instances"] */>,
}
pub type Hibernation = String /* WorkerdProfile.Hibernation */; // original: type Hibernation = WorkerdProfile.Hibernation
pub type Interface = String /* Romacode.Interface &
  Hibernation & {
    /**
     * Serves a request from outside the Durable Object, as `ServerWorkerd.create`'s handler does: `/api/*` and the
     * `/api/event` stream behind `password` and the cross-site and CORS checks, and machine-link WebSocket upgrades.
     * Return it from the Durable Object's `fetch()` method.
     
    readonly fetch: (request: Request) => Promise<Response>
    /** Suspends any workspaces past their idle threshold */; // original: type Interface = Romacode.Interface &
  Hibernation & {
    /**
     * Serves a request from outside the Durable Object, as `ServerWorkerd.create`'s handler does: `/api/*` and the
     * `/api/event` stream behind `password` and the cross-site and CORS checks, and machine-link WebSocket upgrades.
     * Return it from the Durable Object's `fetch()` method.
     
    readonly fetch: (request: Request) => Promise<Response>
    /** Suspends any workspaces past their idle threshold
pub const create_SOURCE: &str = r#"async (options: CreateOptions): Promise<Interface> => {
  const created = await PromiseSdk.createWithHost(
    {
      log: options.log,
      plugins: options.plugins,
      instances: options.instances,
    },
    { profile: WorkerdProfile.make(options) },
  )
  return {
    ...created.sdk,
    webSocketMessage: created.host.served.webSocketMessage,
    webSocketClose: created.host.served.webSocketClose,
    webSocketError: created.host.served.webSocketError,
    fetch: created.host.handler,
    alarm: async () => {
      await created.host.runtime.runPromise(created.host.workspace.suspendIdle())
    },
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type {
  Configuration,
  ImageLimits,
  ImageResizer,
  ImageResizerInput,
  ImageResizerOutput,
} from "./internal/workerd"



/**
 * The Durable Object's WebSocket Hibernation methods, for an object created with `state`: forward its
 * `webSocketMessage`, `webSocketClose` and `webSocketError` to these, in order and without awaiting anything first.
 *
 * With `state`, create at most one live instance per `ctx`, for example once inside `ctx.blockConcurrencyWhile` in the
 * Durable Object's constructor: a second leaves the machine links the first holds alone.
 */
 call from the Durable Object's `alarm()` method. */
    readonly alarm: () => Promise<void>
  }

/**
 * Boots the embedded romacode SDK on the workerd runtime profile: the full
 * application graph inside a Cloudflare Durable Object, with the database on
 * the injected `DurableObjectStorage` SQLite and every intentionally-local
 * service replaced or disabled (see `ServerWorkerd.replacements`).
 *
 * Suspended Sessions resume on boot (as on every runtime) because a Durable
 * Object can be evicted mid-turn with no teardown; the write-ahead execution
 * claim marks the turn and the boot-time sweep replays it.
 *
 * Forward the Durable Object's `fetch()` to `romacode.fetch(request)` to serve
 * the HTTP API and machine links, and its `alarm()` to `romacode.alarm()` so
 * idle remote workspaces suspend while the Durable Object hibernates at zero
 * idle cost. Pass `state: ctx` and forward `webSocketMessage`,
 * `webSocketClose` and `webSocketError` too, so idle machine links let it
 * hibernate and carry on unchanged when it wakes.
 *
 * Returns the same typed `Romacode.Interface` as `Romacode.create` plus
 * `fetch()` and `alarm()` — typed session operations plus the live
 * `events.subscribe()` stream — served over an in-process fetch transport, so
 * no request leaves the isolate.
 */"#;
