//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/effect/workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Layer } from "effect"
//   import type { Config, Scope } from "effect"
//   import { EffectSdk } from "../internal/effect"
//   import { WorkerdProfile } from "../internal/workerd"
//   import { Romacode } from "./romacode"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateOptions {
    pub log: Option<String /* Romacode.CreateOptions["log"] */>,
    pub plugins: Option<String /* Romacode.CreateOptions["plugins"] */>,
    pub workspaceProviders: Option<String /* Romacode.CreateOptions["workspaceProviders"] */>,
    pub instances: Option<String /* Romacode.CreateOptions<R>["instances"] */>,
}
pub type Hibernation = String /* WorkerdProfile.Hibernation */; // original: type Hibernation = WorkerdProfile.Hibernation
pub type Interface = String /* Romacode.Interface &
  Hibernation & {
    /**
     * Serves a request from outside the Durable Object, as `ServerWorkerd.create`'s handler does: `/api/*` and the
     * `/api/event` stream behind `password` and the cross-site and CORS checks, and machine-link WebSocket upgrades.
     * A Promise, because the Durable Object's `fetch()` method returns one.
     
    readonly fetch: (request: Request) => Promise<Response>
    /** Suspends any workspaces past their idle threshold */; // original: type Interface = Romacode.Interface &
  Hibernation & {
    /**
     * Serves a request from outside the Durable Object, as `ServerWorkerd.create`'s handler does: `/api/*` and the
     * `/api/event` stream behind `password` and the cross-site and CORS checks, and machine-link WebSocket upgrades.
     * A Promise, because the Durable Object's `fetch()` method returns one.
     
    readonly fetch: (request: Request) => Promise<Response>
    /** Suspends any workspaces past their idle threshold
pub const create_SOURCE: &str = r#"<R = never>(
  options: CreateOptions<R>,
): Effect.Effect<Interface, Config.ConfigError | Error, Scope.Scope | R> =>
  EffectSdk.createWithHost(
    {
      log: options.log,
      plugins: options.plugins,
      workspaceProviders: options.workspaceProviders,
      instances: options.instances,
    },
    { profile: WorkerdProfile.make(options) },
  ).pipe(
    Effect.map((created) => ({
      ...created.sdk,
      webSocketMessage: created.host.served.webSocketMessage,
      webSocketClose: created.host.served.webSocketClose,
      webSocketError: created.host.served.webSocketError,
      fetch: created.host.handler,
      alarm: Effect.asVoid(created.sdk.workspace.suspendIdle()),
    })),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layer_SOURCE: &str = r#"<R = never>(
  options: CreateOptions<R>,
): Layer.Layer<Romacode.Service, Config.ConfigError | Error, Exclude<R, Scope.Scope>> =>
  Layer.effect(Romacode.Service, create(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Requirements = String /* Scope.Scope */; // original: type Requirements = Scope.Scope

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type {
  Configuration,
  ImageLimits,
  ImageResizer,
  ImageResizerInput,
  ImageResizerOutput,
} from "../internal/workerd"



/**
 * The Durable Object's WebSocket Hibernation methods, for an object created with `state`: plain functions, not
 * effects, because the object's methods call them directly, in order and without awaiting anything first.
 *
 * With `state`, create at most one live instance per `ctx`, for example once inside `ctx.blockConcurrencyWhile` in the
 * Durable Object's constructor: a second leaves the machine links the first holds alone.
 */
 run from the Durable Object's `alarm()` method. */
    readonly alarm: Effect.Effect<void>
  }

/** @deprecated Use `Scope.Scope` from `effect`. Removed in the next minor. */"#;
