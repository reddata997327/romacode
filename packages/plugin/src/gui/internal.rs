//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/internal.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createContext, type Accessor, type JSX } from "solid-js"
//   import type { Context } from "./context.js"
//   import type { Live } from "./core.js"
//   import type { PanelFrame } from "./solid.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PluginContext_SOURCE: &str = r#"createContext<Context>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const LifetimeContext_SOURCE: &str = r#"createContext<{
  /** The scope has ended. */
  readonly ended: boolean
}>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const PanelContext_SOURCE: &str = r#"createContext<PanelFrame>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DrawerContext_SOURCE: &str = r#"createContext<{
  /** Closes the drawer. */
  readonly close: () => void
  /** Shows content in place of the drawer's view, with a back control. */
  readonly open: (view: {
    /** The drawer's title while the content shows. */
    readonly title: string
    /** The content to show. */
    readonly content: JSX.Element
    /** The element that receives focus when the back control returns to the drawer's view. */
    readonly trigger: HTMLElement
  }) => void
}>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Accessor<Live<T>>).
pub fn liveAccessor(_read: String /* () => Live<T> */) {
    // return Object.assign(read, { [live]: true })
}
// Original TypeScript signature (returns source is Accessor<Live<unknown>>).
pub fn isLiveAccessor(_source: String /* Accessor<unknown> */) {
    // return live in source
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The window host's internals that the public SDK's helpers read. `gui/host` re-exports them for the hosts; the
// public `@romacode/plugin/gui` does not.





/** The host provides this around every contribution it renders and in the plugin's setup. `usePlugin` reads it. */
/**
 * Marks a scope that ends before the plugin does, such as a `createKeyed` run. The host disposes at once a
 * registration made in a scope that already ended.
 */
/** The host provides this around panel renders. `usePanel` reads it. */
/** The host provides this around a panel it shows in a narrow-screen drawer (`MobileView.kind` `"drawer"`). */
const live = Symbol.for("romacode.plugin.live")

/**
 * Marks an accessor `ctx.use` returns, so `createKeyed` follows its generations.
 *
 * @param read - Returns the provider's current `Live` value, one object per transition.
 * @returns The same function, marked.
 */


/**
 * Whether the host marked the accessor with `liveAccessor`.
 *
 * @param source - Any accessor.
 * @returns True for the accessors `ctx.use` returns.
 */"#;
