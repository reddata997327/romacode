//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/core.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RomacodeClient } from "@romacode/client/promise"
//   import type { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Cleanup = String /* () => void | Promise<void> */; // original: type Cleanup = () => void | Promise<void>
#[derive(Debug, Clone, PartialEq)]
pub enum OS {
    Macos,
    Windows,
    Linux,
}
impl OS {
    pub fn as_str(&self) -> &'static str {
        match self {
            OS::Macos => "macos",
            OS::Windows => "windows",
            OS::Linux => "linux",
        }
    }
}
pub type Params = String /* Record<string, string | number | boolean> */; // original: type Params = Record<string, string | number | boolean>
pub type Messages = String /* Readonly<Record<string, string>> */; // original: type Messages = Readonly<Record<string, string>>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Catalog {
    pub en: Messages,
}
pub type Json = String /* string | number | boolean | null | readonly Json[] | { readonly [key: string]: Json } */; // original: type Json = string | number | boolean | null | readonly Json[] | { readonly [key: string]: Json }
pub type PluginOptions = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct App {
    pub name: String,
    pub version: String,
    pub channel: String /* "local" | "dev" | "beta" | "prod" */,
    pub platform: String /* "web" | "desktop" */,
    pub packaged: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Registry {
    pub kind: String /* "registry" */,
    pub id: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Contract {
    pub kind: String /* "contract" */,
    pub id: Id,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IpcMethod {
    pub input: Option<Codec>,
    pub output: Option<Codec>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IpcSpec {
    pub id: String,
    pub state: Option<Codec>,
    pub methods: String /* Readonly<Record<string, IpcMethod>> */,
    pub events: Option<String /* Readonly<Record<string, Codec>> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ipc {
    pub kind: String /* "ipc" */,
    pub id: String,
    pub spec: S,
}
pub type Token = String /* Contract<unknown> | Ipc */; // original: type Token = Contract<unknown> | Ipc
pub type IpcClient = String /* {
  readonly [Name in keyof S["methods"]]: S["methods"][Name] extends { readonly input: Codec }
    ? (
        /** The argument decoded by this method's input schema. 
        input: TypeOf<S["methods"][Name]["input"]>,
        /** Optional per-call cancellation. 
        options?: IpcCallOptions,
      ) => Promise<TypeOf<S["methods"][Name]["output"]>>
    : (
        /** Optional per-call cancellation */; // original: type IpcClient = {
  readonly [Name in keyof S["methods"]]: S["methods"][Name] extends { readonly input: Codec }
    ? (
        /** The argument decoded by this method's input schema. 
        input: TypeOf<S["methods"][Name]["input"]>,
        /** Optional per-call cancellation. 
        options?: IpcCallOptions,
      ) => Promise<TypeOf<S["methods"][Name]["output"]>>
    : (
        /** Optional per-call cancellation
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IpcCallOptions {
    pub signal: Option<AbortSignal>,
    pub status: String /* "pending" */,
    pub value: T,
    pub generation: f64,
    pub reason: String /* "disabled" | "failed" */,
    pub window: f64,
}
pub type TokenValue = String /* T extends Ipc<infer S> ? IpcClient<S> : T extends Contract<infer V> ? V : never */; // original: type TokenValue = T extends Ipc<infer S> ? IpcClient<S> : T extends Contract<infer V> ? V : never
pub type Live = String /* | {
      /** The provider has not started yet. 
      readonly status: "pending"
    }
  | {
      /** The provider is running. 
      readonly status: "active"
      /** The contract, or the Ipc client. 
      readonly value: T
      /** Counts activations, starting at 1 */; // original: type Live = | {
      /** The provider has not started yet. 
      readonly status: "pending"
    }
  | {
      /** The provider is running. 
      readonly status: "active"
      /** The contract, or the Ipc client. 
      readonly value: T
      /** Counts activations, starting at 1
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Caller {
    pub window: f64,
    pub signal: AbortSignal,
    pub input: String /* TypeOf<S["methods"][Name]["input"]>, */,
    pub caller: String /* Caller, */,
}
pub type IpcImpl = String /* {
  readonly [Name in keyof S["methods"]]: (
    input: TypeOf<S["methods"][Name]["input"]>,
    caller: Caller,
  ) => TypeOf<S["methods"][Name]["output"]> | Promise<TypeOf<S["methods"][Name]["output"]>>
} & (S["state"] extends Codec
  ? {
      /**
       * The state one window sees. Main reads it when the window subscribes and on every `changed`.
       *
       * @param window - The window's id.
       
      state(window: number): TypeOf<S["state"]>
    }
  : unknown) */; // original: type IpcImpl = {
  readonly [Name in keyof S["methods"]]: (
    input: TypeOf<S["methods"][Name]["input"]>,
    caller: Caller,
  ) => TypeOf<S["methods"][Name]["output"]> | Promise<TypeOf<S["methods"][Name]["output"]>>
} & (S["state"] extends Codec
  ? {
      /**
       * The state one window sees. Main reads it when the window subscribes and on every `changed`.
       *
       * @param window - The window's id.
       
      state(window: number): TypeOf<S["state"]>
    }
  : unknown)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IpcProvider {
    pub name: String /* Name, */,
    pub data: String /* TypeOf<NonNullable<S["events"]>[Name]>, */,
    pub window: Option<String /* number, */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BaseContext {
    pub options: PluginOptions,
    pub client: RomacodeClient,
    pub id: String,
    pub signal: AbortSignal,
}
pub type StoreFrom = String; // original: type StoreFrom = string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreDeclaration {
    pub schema: S,
    pub initial: String /* S["Type"] */,
    pub from: Option<Vec<String /* StoreFrom | readonly StoreFrom */>>,
}
pub const Store_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Persisted {
    pub value: V,
    pub mutate: String /* ( */,
    pub draft: String /* Mutable<T>, */,
}
pub type Mutable = String /* T extends object ? { -readonly [K in keyof T]: Mutable<T[K]> } : T */; // original: type Mutable = T extends object ? { -readonly [K in keyof T]: Mutable<T[K]> } : T
pub type DeclaredStores = String /* D extends { readonly stores?: infer M }
  ? M extends Readonly<Record<string, StoreDeclaration>>
    ? M
    : {}
  : {}

declare const pluginIcon: unique symbol */; // original: type DeclaredStores = D extends { readonly stores?: infer M }
  ? M extends Readonly<Record<string, StoreDeclaration>>
    ? M
    : {}
  : {}

declare const pluginIcon: unique symbol
pub type PluginIconName = String /* string & {
  /** Marks a name that came from `ctx.icons` at compile time only */; // original: type PluginIconName = string & {
  /** Marks a name that came from `ctx.icons` at compile time only
pub type DeclaredIcons = String /* D extends { readonly icons?: infer M }
  ? M extends Readonly<Record<string, string>>
    ? M
    : {}
  : {} */; // original: type DeclaredIcons = D extends { readonly icons?: infer M }
  ? M extends Readonly<Record<string, string>>
    ? M
    : {}
  : {}
pub const Registry_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Contract_SOURCE: &str = r#"{
  /**
   * Creates a contract token.
   *
   * @param id - The contract's id: your plugin's id, or `<id>.<name>`. Only that plugin may provide it.
   */
  define: <T, const Id extends string>(id: Id): Contract<T, Id> => ({ kind: "contract", id }),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Ipc_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Undoes a registration, or tears something down. Every `add` and `on` returns one, and so does a window's
 * `provide`; `onCleanup` and a setup's return value take one.
 * Calling it early withdraws at once; a second call does nothing. When the host runs it, a throw or a rejection is
 * logged and the other cleanups still run; main's `Scope` waits for a returned promise until its deadline.
 */
/**
 * An operating system, as `Plugin.Declarations.os` and `Desktop.os` name it.
 * - `macos`: macOS.
 * - `windows`: Windows.
 * - `linux`: Linux and every other desktop platform.
 */
/** Values a message interpolates: `{{name}}` in a template reads `params.name`. */
/** One locale's copy: message key to template. Plural keys end in a CLDR category, e.g. `files.one`, `files.other`. */
/**
 * A plugin's copy by locale, every locale inline. English fills every key a locale lacks.
 *
 * @example
 * ```ts
 * i18n: { en: { title: "Acme" }, de: { title: "Acme" } }
 * ```
 */
/** A JSON value, as plugin options in `romacode.json` hold. */
/** A plugin's options from its `romacode.json` entry, as server and TUI plugins receive them. */
/** The running app. One shape in the window and in main, with the fields server and TUI plugins get in `ctx.app`. */


declare const brand: unique symbol

/**
 * A token kind: a typed list that accepts contributions. The plugin or host that owns the registry decides how to
 * use its items; others `ctx.add` to it. Define one with `Registry.define`.
 *
 * @example
 * ```ts
 * export const Badge = Registry.define<{ readonly label: string }>("details.badge")
 * ctx.add(Badge, { label: "New" })
 * ```
 */
PC. Define one with `Contract.define` in the provider's `contract.ts`.
 *
 * @example
 * ```ts
 * export const FileTree = Contract.define<FileTree, "file.tree">("file.tree")
 * ctx.provide(FileTree, { open: (path) => reveal(path) })
 * ```
 */
emas. */


/** The schemas of an Ipc: its state, methods and events. Pass it to `Ipc.define`. */


/**
 * A token kind: a contract the main entry provides and window entries use over the IPC bridge, typed by its schemas.
 * Define one with `Ipc.define` in `contract.ts`; provide it from main with `ctx.provide`, and call it from the plugin's
 * windows with `ctx.main`. On the web, where no main process runs, it is inactive and every call rejects.
 *
 * @example
 * ```ts
 * export const Pairing = Ipc.define({
 *   id: "pairing",
 *   methods: { screenActive: { output: Schema.Boolean }, setScreenActive: { input: Schema.Boolean } },
 * })
 * ```
 */
/
type TypeOf<C> = C extends Codec ? C["Type"] : void

/**
 * How a window calls an Ipc, from `ctx.main` or an active `ctx.use`: one async function per method, plus `state`
 * and `on`. A method encodes its input with the method's schema and decodes the reply; it rejects when encoding fails,
 * when the Ipc is gone, or when main throws.
 *
 * @example
 * ```ts
 * const active = await pairing.screenActive({ signal: ctx.signal })
 * ```
 */
 no input placeholder is accepted. */
        options?: IpcCallOptions,
      ) => Promise<TypeOf<S["methods"][Name]["output"]>>
} & {
  /**
   * This window's state, as main's `IpcImpl.state` last pushed it. Undefined until the first snapshot arrives and
   * after the Ipc goes away. An event always wins over an older snapshot. Reactive.
   */
  state(): TypeOf<S["state"]> | undefined
  /**
   * Listens to one event. The listener is removed with the current owner (for example a `createKeyed` run), else
   * with the plugin.
   *
   * @param name - The event's name in `spec.events`.
   * @param listener - Receives the decoded event data.
   * @returns Removes the listener.
   */
  on<Name extends keyof NonNullable<S["events"]> & string>(
    name: Name,
    listener: (data: TypeOf<NonNullable<S["events"]>[Name]>) => void,
  ): Cleanup
}

/** Options for any Ipc method. A method without an input schema takes these as its only argument. */
s window state. The store's name in `stores` is its key, stored as `plugin.<id>.<name>`. Desktop windows
 * load storage over IPC, so the host loads declared stores for you before they are read. The main process opens its
 * state with `ctx.storage.store`, which reads synchronously.
 *
 * @example
 * ```ts
 * stores: {
 *   prefs: Store.global(Prefs, { shown: true }, "plugin.acme.settings"),
 *   view: Store.session(View, { open: [] }),
 * }
 * ```
 */
 an object schema.
   * @param initial - The value before anything is stored.
   * @param from - Older homes to import the value from once.
   */
  global: <S extends StoreSchema>(
    schema: S,
    initial: NoInfer<S["Type"]>,
    from?: StoreFrom | readonly StoreFrom[],
  ): StoreDeclaration<S, "global"> => ({
    scope: "global",
    schema,
    initial,
    from,
  }),
  /**
   * One value per session. The host starts loading it when the session mounts, before its regions render;
   * `ctx.stores.name(session).value` is undefined until then and while the session's location is unknown.
   *
   * @param schema - Decodes the stored JSON; an object schema.
   * @param initial - The value before anything is stored.
   * @param from - Older homes to import the value from once.
   */
  session: <S extends StoreSchema>(
    schema: S,
    initial: NoInfer<S["Type"]>,
    from?: StoreFrom | readonly StoreFrom[],
  ): StoreDeclaration<S, "session"> => ({ scope: "session", schema, initial, from }),
}

/**
 * Stored state, the same shape in both processes. `V` is the value's type while it may still be loading: a global
 * declared store and every main store use `T`, so `value` is never undefined.
 *
 * @example
 * ```ts
 * const prefs = ctx.stores.prefs
 * prefs.update((draft) => { draft.shown = !draft.shown })
 * prefs.set({ shown: true })
 * ```
 */


/** A stored value's writable draft, recursively removing readonly fields and collection entries. */
/** The stores a definition declares; `{}` when it declares none. */
/**
 * The name of an icon a plugin declared in `Plugin.defin"#;
