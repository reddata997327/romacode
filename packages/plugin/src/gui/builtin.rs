//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/builtin.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Schema } from "effect"
//   import type { Context } from "./context.js"
//   import { Registry, type Catalog, type Cleanup, type Contract, type Messages, type Persisted, type StoreDeclaration, type StoreFrom } from "./core.js"
//   import type { Desktop, Layout, Locale, OpenOptions, SessionRef, StorageScope, StoreOptions } from "./host-apis.js"
//   import type { MainContext } from "./main.js"
//   import type { Command, IconName, Panel, PanelTab, SlotMap } from "./registries.js"
//   import { type JSX } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const BuiltinAppLink_SOURCE: &str = r#"Registry.define<{
  /** Reviews the target"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn onIdle(_fn: String /* () => void */) {
    // if (typeof requestIdleCallback !== "undefined") {
    //     const id = requestIdleCallback(fn)
    //
    //     return () => cancelIdleCallback(id)
    //   }
    //
    //   const id = setTimeout(fn, 200)
    //
    //   return () => clearTimeout(id)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinPromptGate {
    pub session: SessionRef,
    pub signal: AbortSignal,
}
pub const BuiltinPromptGate_SOURCE: &str = r#"Registry.define<BuiltinPromptGate>("prompt-gate")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinCommand {
    pub follows: Option<String>,
    pub first: Option<bool>,
    pub dom: Option<String /* { */>,
    pub tab: Option<String>,
    pub panel: Option<String>,
    pub legacy: Option<String /* Readonly<Record<string, string>> */>,
    pub label: String,
    pub icon: IconName,
}
pub const BuiltinCommand_SOURCE: &str = r#"Registry.define<BuiltinCommand>("command")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinPanelTab {
    pub first: Option<bool>,
    pub dom: Option<String /* { */>,
    pub tab: Option<String>,
    pub panel: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinPanel {
    pub legacy: Option<String /* Readonly<Record<string, string>> */>,
}
pub const BuiltinPanel_SOURCE: &str = r#"Registry.define<BuiltinPanel>("panel")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinSlotMap {
    pub label: String,
    pub icon: IconName,
    pub at: At,
    pub order: Option<f64>,
}
pub type NewTabSlotInput = String /* SlotMap["session.panel.end"] & {
  /**
   * Makes the plugin's next tab open in this New tab's pane. Call it just before opening the tab.
   *
   * @param plugin - The plugin's id, `ctx.id`.
   
  target(plugin: string): void
  /**
   * Hands the view the control that takes the keyboard when the person opens this New tab, such as an address field.
   * Call it once the control is in the document */; // original: type NewTabSlotInput = SlotMap["session.panel.end"] & {
  /**
   * Makes the plugin's next tab open in this New tab's pane. Call it just before opening the tab.
   *
   * @param plugin - The plugin's id, `ctx.id`.
   
  target(plugin: string): void
  /**
   * Hands the view the control that takes the keyboard when the person opens this New tab, such as an address field.
   * Call it once the control is in the document
pub type BuiltinSlot = String /* {
  [At in keyof BuiltinSlotMap]: {
    /** The slot */; // original: type BuiltinSlot = {
  [At in keyof BuiltinSlotMap]: {
    /** The slot
pub const BuiltinSlot_SOURCE: &str = r#"Registry.define<BuiltinSlot>("slot")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type BuiltinStoreFrom = String /* | StoreFrom
  | {
      /** The raw stored key that holds the older value. 
      readonly key: string
      /**
       * For session scope: `key` is a global key (e.g. "layout") whose field `sessions` holds every session's
       * state by the host's session key. pick receives only this session's entry, or undefined.
       
      readonly sessions?: string
      /**
       * Returns the part of the older JSON this store keeps, or undefined for none. The store decodes it as it decodes
       * a stored value (see `StoreDeclaration.schema`). With `pick`, the older key stays for its other owners.
       *
       * @param value - The older key's parsed JSON, or null when it is missing */; // original: type BuiltinStoreFrom = | StoreFrom
  | {
      /** The raw stored key that holds the older value. 
      readonly key: string
      /**
       * For session scope: `key` is a global key (e.g. "layout") whose field `sessions` holds every session's
       * state by the host's session key. pick receives only this session's entry, or undefined.
       
      readonly sessions?: string
      /**
       * Returns the part of the older JSON this store keeps, or undefined for none. The store decodes it as it decodes
       * a stored value (see `StoreDeclaration.schema`). With `pick`, the older key stays for its other owners.
       *
       * @param value - The older key's parsed JSON, or null when it is missing
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinStoreDeclaration {
    pub builtinFrom: Option<Vec<String /* BuiltinStoreFrom | readonly BuiltinStoreFrom */>>,
}
pub const BuiltinStore_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinStoreOptions {
    pub from: Option<Vec<String /* BuiltinStoreFrom | readonly BuiltinStoreFrom */>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinStorage {
    pub key: String /* string, */,
    pub options: String /* BuiltinStoreOptions<S>, */,
    pub from: Option<Vec<String /* BuiltinStoreFrom | readonly BuiltinStoreFrom */>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinDesktop {
    pub after: Option<String>,
    pub desktop: BuiltinDesktop,
    pub locale: BuiltinLocale,
    pub layout: BuiltinLayout,
    pub storage: BuiltinStorage,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinOpenOptions {
    pub after: Option<String>,
}
pub type BuiltinLayout = String; // original interface had only unsupported members
pub type BuiltinLocale = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinContext {
    pub desktop: BuiltinDesktop,
    pub locale: BuiltinLocale,
    pub layout: BuiltinLayout,
    pub storage: BuiltinStorage,
}
// Original TypeScript signature (returns BuiltinContext).
pub fn builtinContext(_ctx: Context) {
    // // SAFETY: the app's window host builds every context as a `BuiltinContext` (its HostApi factories are typed by it),
    //   // and built-ins run only in that host.
    //   return ctx as BuiltinContext
    // }
    //
    // /**
    //  * An older home of a built-in's main store value, imported once while the store holds nothing. Where `from` takes a
    //  * list, it names several, newest first, and the first that holds a value is imported. The older home keeps its copy
    //  * until the store is removed.
    //  * - `{ settings, file? }`: a key of a desktop settings file, the app's own unless `file` names another.
    //  * - `{ state }`: a key of another main storage namespace.
    //  *
    //  * @example
    //  * ```ts
    //  * builtinMainContext(ctx).storage.store("keepScreenActive", {
    //  *   schema: Schema.Boolean,
    //  *   initial: false,
    //  *   from: { state: ["romacode.settings", "keepScreenActive"] },
    //  * })
    //  * ```
    //  * /
    // export type MainStoreFrom =
    //   | {
    //       /** The key in the settings file, e.g. `ssh.servers`. * /
    //       readonly settings: string
    //       /** Another settings file of the desktop app, e.g. `romacode.updater`. Defaults to the app's settings file. * /
    //       readonly file?: string
}
pub type MainStoreFrom = String /* | {
      /** The key in the settings file, e.g. `ssh.servers`. 
      readonly settings: string
      /** Another settings file of the desktop app, e.g. `romacode.updater`. Defaults to the app's settings file. 
      readonly file?: string
    }
  | {
      /** The storage namespace and the key in it, e.g. `["romacode.settings", "keepScreenActive"]`. 
      readonly state: readonly [namespace: string, key: string]
    } */; // original: type MainStoreFrom = | {
      /** The key in the settings file, e.g. `ssh.servers`. 
      readonly settings: string
      /** Another settings file of the desktop app, e.g. `romacode.updater`. Defaults to the app's settings file. 
      readonly file?: string
    }
  | {
      /** The storage namespace and the key in it, e.g. `["romacode.settings", "keepScreenActive"]`. 
      readonly state: readonly [namespace: string, key: string]
    }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinMainStorage {
    pub key: String /* string, */,
    pub options: String /* { */,
    pub schema: S,
    pub initial: String /* S["Type"] */,
    pub from: Option<Vec<String /* MainStoreFrom | readonly MainStoreFrom */>>,
}
pub type Lifecycle = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinMainContext {
    pub storage: BuiltinMainStorage,
    pub lifecycle: Lifecycle,
}
// Original TypeScript signature (returns BuiltinMainContext).
pub fn builtinMainContext(_ctx: MainContext) {
    // // SAFETY: the desktop host builds every main context as a `BuiltinMainContext` (it types the context it builds by
    //   // it), and built-ins run only in that host.
    //   return ctx as BuiltinMainContext
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuiltinCatalog {
    pub en: Messages,
    pub default: Messages,
}
// Original TypeScript signature (returns Catalog).
pub fn builtinCatalog(_catalog: BuiltinCatalog) {
    // // SAFETY: both hosts read a catalog as `BuiltinCatalog` and call a locale's loader
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The parts of the SDK only the app's built-in plugins use, for workspace imports only: `tsconfig.build.json` leaves it
// out of `dist`, and `script/pack.ts` exports it as `null`. Public SDK modules never import it.








/** Receives a person's activation of an application link on the desktop session screen. Unlike Links.open, this
 * registry is not a programmatic way to open a URL.
 * @example
 * ```ts
 * ctx.add(BuiltinAppLink, { review: (href) => review(href) })
 * ```
 */
 never launches the address directly.
   * @param href - The written target, not the link's label.
   */
  review(href: string): void
}>("app-link")

/**
 * Runs fn when the main thread is idle (a short timeout where requestIdleCallback is missing, e.g. Safari). Load lazy
 * chunks this way from setup, so they are compiled before a session first opens.
 *
 * @param fn - The work to run.
 * @returns Cancels it if it has not run.
 *
 * @example
 * ```ts
 * const Page = lazy(() => import("./page"))
 * onCleanup(onIdle(() => void Page.preload()))
 * ```
 */


/** Work a built-in finishes before the host sends a prompt or a command to a session. */


/**
 * Gates the host waits for before it sends a prompt or a command to a session. Use it for what the session's first
 * step must already find, such as a desktop attachment that adds tools; never for work that can finish later.
 *
 * @example
 * ```ts
 * ctx.add(BuiltinPromptGate, { ready: ({ session, signal }) => attach(session, signal) })
 * ```
 */
/** A `Command` with the fields only built-ins set. */"#;
