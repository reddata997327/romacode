//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/hooks.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { AISDKHooks } from "@romacode/plugin/effect/aisdk"
//   import type { SessionHooks } from "@romacode/plugin/effect/session"
//   import type { ShellHooks } from "@romacode/plugin/effect/shell"
//   import type { ToolFailures, ToolHooks } from "@romacode/plugin/effect/tool"
//   import type { ModelHookOptions } from "@romacode/plugin/effect/registration"
//   import type { PermissionHooks } from "@romacode/plugin/effect/permission"
//   import type { PushHooks } from "@romacode/plugin/effect/push"
//   import { Context, Effect, Layer, Scope } from "effect"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { State } from "../state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Domains {
    pub aisdk: AISDKHooks,
    pub session: SessionHooks,
    pub push: PushHooks,
    pub shell: ShellHooks,
    pub tool: ToolHooks,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub has: String /* <Domain extends keyof Domains>( */,
    pub domain: String /* Domain, */,
    pub name: String /* keyof Domains[Domain] & keyof Failures[Domain], */,
    pub providerID: Option<String /* string, */>,
    pub register: String /* <Domain extends keyof Domains, Name extends keyof Domains[Domain] & keyof Failures[Domain]>( */,
    pub callback: String /* Callback<Domains[Domain][Name], Failures[Domain][Name]>, */,
    pub options: Option<String /* ModelHookOptions, */>,
    pub trigger: String /* <Domain extends keyof Domains, Name extends keyof Domains[Domain] & keyof Failures[Domain]>( */,
    pub event: String /* Domains[Domain][Name], */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({ service: Service, layer, deps: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type NoFailures<Spec> = { readonly [Name in keyof Spec]: never }

// Failure channel for each hook event. Only tool execute.before may fail: a Tool.Error rejects the call before it runs.
interface Failures extends Record<keyof Domains, unknown> {
  readonly aisdk: NoFailures<AISDKHooks>
  readonly session: NoFailures<SessionHooks>
  readonly permission: NoFailures<PermissionHooks>
  readonly push: NoFailures<PushHooks>
  readonly shell: NoFailures<ShellHooks>
  readonly tool: ToolFailures
}

type Callback<Event, Error> = (event: Event) => Effect.Effect<void, Error>
type Entry = { readonly callback: Function; readonly options?: ModelHookOptions }

const eventProviderID = (event: unknown) => {
  if (typeof event !== "object" || event === null || !("model" in event)) return undefined
  const model = event.model
  if (typeof model !== "object" || model === null || !("providerID" in model)) return undefined
  return typeof model.providerID === "string" ? model.providerID : undefined
}





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const callbacks = new Map<string, Entry[]>()
    const key = (domain: keyof Domains, name: PropertyKey) => `${domain}.${String(name)}`

    const register: Interface["register"] = Effect.fn("PluginHooks.register")(
      function* (domain, name, callback, options) {
        const scope = yield* Scope.Scope
        const id = key(domain, name)
        let active = true
        const entry = { callback, options }
        callbacks.set(id, [...(callbacks.get(id) ?? []), entry])
        const dispose = Effect.sync(() => {
          if (!active) return
          active = false
          const next = (callbacks.get(id) ?? []).filter((item) => item !== entry)
          if (next.length === 0) callbacks.delete(id)
          else callbacks.set(id, next)
        })
        yield* Scope.addFinalizer(scope, dispose)
        return { dispose }
      },
    )

    const trigger: Interface["trigger"] = Effect.fnUntraced(function* (domain, name, event) {
      for (const entry of callbacks.get(key(domain, name)) ?? []) {
        if (entry.options?.providerID !== undefined && entry.options.providerID !== eventProviderID(event)) continue
        const result: Effect.Effect<void, Failures[typeof domain][typeof name]> = entry.callback(event)
        yield* result
      }
      return event
    })

    const has: Interface["has"] = (domain, name, providerID) =>
      Effect.sync(() =>
        (callbacks.get(key(domain, name)) ?? []).some(
          (entry) => entry.options?.providerID === undefined || entry.options.providerID === providerID,
        ),
      )

    return Service.of({ has, register, trigger })
  }),
)"#;
