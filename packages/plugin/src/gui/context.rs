//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/context.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Accessor } from "solid-js"
//   import type {
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Context {
    pub layout: Layout,
    pub sessions: Sessions,
    pub screen: Screen,
    pub storage: Storage,
    pub system: System,
    pub desktop: Desktop,
    pub dialogs: Dialogs,
    pub toast: Toasts,
    pub tabs: Tabs,
    pub attention: Attention,
    pub commands: Commands,
    pub links: Links,
    pub embeds: Embeds,
    pub ui: Ui,
    pub app: App,
    pub locale: Locale,
    pub appearance: Appearance,
    pub router: Router,
    pub keybinds: Keybinds,
    pub servers: Servers,
    pub workspaces: Workspaces,
}
pub type SetupContext = String; // original interface had only unsupported members

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * What every window entry gets. Contracts are provided and read at runtime: `ctx.provide` for your own, `ctx.use` for
 * other plugins', `ctx.main` for your main process. The APIs the host always provides are properties, each created
 * on first read.
 * Setup runs under the plugin's root owner: Solid's `onCleanup` in setup runs when the plugin goes away.
 * `usePlugin()` returns the same object inside contributions.
 */


type Handle<S> =
  S extends StoreDeclaration<infer Schema, infer Scope>
    ? Scope extends "global"
      ? Persisted<Schema["Type"], Schema["Type"]>
      : (session: SessionRef) => Persisted<Schema["Type"]>
    : never

/**
 * The context `Plugin.Setup<typeof definition>` receives: the host's members, and the definition's declared stores and
 * icons.
 */
n).value?.open ?? []
   * ```
   */
  readonly stores: { readonly [K in keyof DeclaredStores<D>]: Handle<DeclaredStores<D>[K]> }
  /**
   * The name of each declared icon, by its name in `icons`, for every SDK icon field and for `ctx.ui.Icon`. A name the
   * definition does not declare fails to compile. See `PluginIconName`.
   *
   * @example
   * ```tsx
   * ctx.add(TitlebarItem, () => ({ id: "sync", label: ctx.t("sync"), icon: ctx.icons.logo, run: sync }))
   * const mark = <ctx.ui.Icon name={ctx.icons.logo} size="small" />
   * ```
   */
  readonly icons: { readonly [K in keyof DeclaredIcons<D>]: PluginIconName }
}"#;
