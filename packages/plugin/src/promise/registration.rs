//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/registration.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Registration {
    pub dispose: String /* () => Promise<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelHookOptions {
    pub providerID: Option<String>,
}
pub type Hooks = String /* <Name extends keyof Spec>(
  name: Name,
  callback: (input: Spec[Name]) => Promise<void> | void,
) => Promise<Registration> */; // original: type Hooks = <Name extends keyof Spec>(
  name: Name,
  callback: (input: Spec[Name]) => Promise<void> | void,
) => Promise<Registration>
pub type ModelHooks = String /* <Name extends keyof Spec>(
  name: Name,
  callback: (input: Spec[Name]) => Promise<void> | void,
  options?: Spec[Name] extends { readonly model: unknown } ? ModelHookOptions : never,
) => Promise<Registration> */; // original: type ModelHooks = <Name extends keyof Spec>(
  name: Name,
  callback: (input: Spec[Name]) => Promise<void> | void,
  options?: Spec[Name] extends { readonly model: unknown } ? ModelHookOptions : never,
) => Promise<Registration>
pub type Transform = String /* (callback: (input: Input) => void) => Promise<Registration> */; // original: type Transform = (callback: (input: Input) => void) => Promise<Registration>
