//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/registration.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Effect, Scope } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Registration {
    pub dispose: String /* Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelHookOptions {
    pub providerID: Option<String>,
}
pub type Hooks = String /* Record<keyof Spec, never>> = <
  Name extends keyof Spec,
>(
  name: Name,
  callback: (input: Spec[Name]) => Effect.Effect<void, Failures[Name]>,
) => Effect.Effect<Registration, never, Scope.Scope> */; // original: type Hooks = Record<keyof Spec, never>> = <
  Name extends keyof Spec,
>(
  name: Name,
  callback: (input: Spec[Name]) => Effect.Effect<void, Failures[Name]>,
) => Effect.Effect<Registration, never, Scope.Scope>
pub type ModelHooks = String /* Record<keyof Spec, never>> = <
  Name extends keyof Spec,
>(
  name: Name,
  callback: (input: Spec[Name]) => Effect.Effect<void, Failures[Name]>,
  options?: Spec[Name] extends { readonly model: unknown } ? ModelHookOptions : never,
) => Effect.Effect<Registration, never, Scope.Scope> */; // original: type ModelHooks = Record<keyof Spec, never>> = <
  Name extends keyof Spec,
>(
  name: Name,
  callback: (input: Spec[Name]) => Effect.Effect<void, Failures[Name]>,
  options?: Spec[Name] extends { readonly model: unknown } ? ModelHookOptions : never,
) => Effect.Effect<Registration, never, Scope.Scope>
pub type Transform = String /* (callback: (input: Input) => void) => Effect.Effect<Registration, never, Scope.Scope> */; // original: type Transform = (callback: (input: Input) => void) => Effect.Effect<Registration, never, Scope.Scope>
