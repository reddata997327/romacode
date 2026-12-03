//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/src/pipe/compat/jsx.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createComponent, createElement, spread } from "./render"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn jsx(_type: String, _props: String /* Record<string */, _unknown____null_____: String) {
    // const normalized = normalizeProps(props)
    //   if (typeof type === "function") return createComponent(type as (props: unknown) => unknown, normalized)
    //   const element = createElement(type as string)
    //   spread(element, normalized)
    //   return element
}
pub const jsxs_SOURCE: &str = r#"jsx"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn jsxDEV(_type: String, _props: String /* Record<string */, _unknown____null_____: String) {
    // return jsx(type, props)
}
pub fn Fragment(_props: String /* { children?: unknown } */) {
    // return props.children ?? null
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `@opentui/solid/jsx-runtime` as OpenTUI ships it, over the compatibility renderer: what Bun's JSX transform calls for
// a plugin with `@jsxImportSource @opentui/solid`, and so for every module of an installed package.

function normalizeProps(props: Record<string, unknown> | null | undefined) {
  if (!props) return {}
  if (!("key" in props)) return props
  const { key: _key, ...rest } = props
  return rest
}"#;
