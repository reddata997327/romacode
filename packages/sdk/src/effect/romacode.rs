//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/effect/romacode.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RomacodeClient } from "@romacode/client/effect"
//   import type { Session } from "@romacode/core/session"
//   import type { Workspace } from "@romacode/core/workspace"
//   import { Context, Layer } from "effect"
//   import type { Config, Effect, Scope } from "effect"
//   import { EffectSdk } from "../internal/effect"
//   import type { EmbeddedHost } from "../internal/host"
//   import type { SdkInstances } from "../internal/instances"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type CreateOptions = String /* never> = EmbeddedHost.CreateOptions<R> */; // original: type CreateOptions = never> = EmbeddedHost.CreateOptions<R>
pub type EmbedOptions = String /* EmbeddedHost.EmbedOptions */; // original: type EmbedOptions = EmbeddedHost.EmbedOptions
pub type InstanceOptions = String /* never> = SdkInstances.Options<R> */; // original: type InstanceOptions = never> = SdkInstances.Options<R>
pub type InstanceConfiguration = String /* SdkInstances.Configuration */; // original: type InstanceConfiguration = SdkInstances.Configuration
pub type Interface = String /* Omit<RomacodeClient, "plugin" | "session" | "event"> & {
  /** @deprecated Use `sessions`, whose `create`, `get` and `move` run in-process. Removed in the next minor. 
  readonly session: RomacodeClient["session"]
  /** @deprecated Use `events`. Removed in the next minor. 
  readonly event: RomacodeClient["event"]
  readonly sessions: Omit<RomacodeClient["session"], "create" | "get" | "move"> & {
    readonly create: Session.Interface["create"]
    readonly get: (input: { readonly sessionID: Session.ID }) => ReturnType<Session.Interface["get"]>
    readonly move: Session.Interface["move"]
  }
  readonly events: RomacodeClient["event"]
  readonly workspace: {
    readonly create: Workspace.Interface["create"]
    readonly attach: Workspace.Interface["attach"]
    readonly provision: (options: {
      readonly workspaceID: Workspace.ID
    }) => ReturnType<Workspace.Interface["provision"]>
    readonly destroy: (options: { readonly workspaceID: Workspace.ID }) => ReturnType<Workspace.Interface["destroy"]>
    readonly suspendIdle: Workspace.Interface["suspendIdle"]
  }
  readonly plugin: EmbeddedHost.Interface["plugins"]["register"] & RomacodeClient["plugin"]
} */; // original: type Interface = Omit<RomacodeClient, "plugin" | "session" | "event"> & {
  /** @deprecated Use `sessions`, whose `create`, `get` and `move` run in-process. Removed in the next minor. 
  readonly session: RomacodeClient["session"]
  /** @deprecated Use `events`. Removed in the next minor. 
  readonly event: RomacodeClient["event"]
  readonly sessions: Omit<RomacodeClient["session"], "create" | "get" | "move"> & {
    readonly create: Session.Interface["create"]
    readonly get: (input: { readonly sessionID: Session.ID }) => ReturnType<Session.Interface["get"]>
    readonly move: Session.Interface["move"]
  }
  readonly events: RomacodeClient["event"]
  readonly workspace: {
    readonly create: Workspace.Interface["create"]
    readonly attach: Workspace.Interface["attach"]
    readonly provision: (options: {
      readonly workspaceID: Workspace.ID
    }) => ReturnType<Workspace.Interface["provision"]>
    readonly destroy: (options: { readonly workspaceID: Workspace.ID }) => ReturnType<Workspace.Interface["destroy"]>
    readonly suspendIdle: Workspace.Interface["suspendIdle"]
  }
  readonly plugin: EmbeddedHost.Interface["plugins"]["register"] & RomacodeClient["plugin"]
}
pub const create_SOURCE: &str = r#"never>(options?: CreateOptions<R>): Effect.Effect<Interface, Config.ConfigError | Error, Scope.Scope | R>
  /**
   * @deprecated `embed` is an internal hook"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const layer_SOURCE: &str = r#"<R = never>(
  options: CreateOptions<R> = {},
): Layer.Layer<Service, Config.ConfigError | Error, Exclude<R, Scope.Scope>> => Layer.effect(Service, create(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { LogEntry, LogLevel, LogOptions, LogWriter } from "../logging"

/**
 * @deprecated Runtime-profile overrides are an internal hook; use `RomacodeWorkerd.create` from
 * `@romacode/sdk/workerd/effect` for the workerd profile. Removed in the next minor.
 */
 use `RomacodeWorkerd.create` from `@romacode/sdk/workerd/effect` for
   * the workerd profile. Removed in the next minor.
   */
  <R = never>(
    options: CreateOptions<R> | undefined,
    embed: EmbedOptions | undefined,
  ): Effect.Effect<Interface, Config.ConfigError | Error, Scope.Scope | R>
} = EffectSdk.create"#;
