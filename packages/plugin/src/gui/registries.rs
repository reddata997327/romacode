//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/registries.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { JSX } from "solid-js"
//   import type { AppIconName } from "./icon-name.js"
//   import { Registry, type PluginIconName } from "./core.js"
//   import type { SessionRef, MountedSession, SessionScreen } from "./host-apis.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type IconName = String /* AppIconName | PluginIconName */; // original: type IconName = AppIconName | PluginIconName
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Command {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub keywords: Option<String>,
    pub group: Option<String>,
    pub section: Option<String /* "general" | "session" | "navigation" | "model" | "terminal" | "prompt" */>,
    pub bind: Option<String>,
    pub slash: Option<String /* { */>,
    pub name: String,
    pub arguments: Option<String /* true */>,
    pub after: Option<String>,
    pub hidden: Option<String /* true */>,
    pub suggested: Option<bool>,
    pub featured: Option<String /* true */>,
    pub enabled: Option<bool>,
    pub editable: Option<String /* true */>,
    pub order: Option<f64>,
    pub menu: String /* "session.panel" */,
    pub icon: Option<IconName>,
    pub keybind: Option<String>,
    pub opened: Option<bool>,
    pub primary: Option<String /* true */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionPanelMenuItem {
    pub menu: String /* "session.panel" */,
    pub icon: Option<IconName>,
    pub keybind: Option<String>,
    pub description: Option<String>,
    pub opened: Option<bool>,
    pub primary: Option<String /* true */>,
    pub when: Option<String /* (server: string) => boolean */>,
    pub enabled: Option<String /* (server: string) => boolean */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerAddMenuItem {
    pub menu: String /* "server.add" */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerRowMenuItem {
    pub menu: String /* "server.row" */,
    pub when: Option<String /* (server: string) => boolean */>,
    pub enabled: Option<String /* (server: string) => boolean */>,
    pub id: String,
    pub title: String,
    pub label: Option<String /* (state: { */>,
    pub active: bool,
    pub preview: bool,
    pub session: MountedSession,
    pub pinned: Option<bool>,
    pub draggable: Option<bool>,
    pub closable: Option<String /* "compact" | "hover" | false */>,
    pub transient: Option<bool>,
    pub fallback: Option<bool>,
    pub group: Option<String>,
    pub missing: Option<bool>,
    pub hidden: Option<bool>,
    pub file: Option<String>,
    pub tabbable: Option<bool>,
    pub order: f64,
    pub kind: String /* "tab" | "menu" | "drawer" */,
    pub icon: Option<IconName>,
    pub cached: Option<bool>,
    pub tab: PanelTab,
    pub screen: SessionScreen,
    pub detail: Option<String>,
    pub data: Option<String>,
    pub region: String /* "side" */,
    pub wide: Option<bool>,
    pub width: Option<String /* number | "narrow" */>,
    pub mobile: Option<MobileView>,
    pub open: Vec<String /* readonly string */>,
    pub input: String /* PanelProps & { */,
    pub restored: bool,
    pub description: Option<String>,
    pub keywords: Option<String>,
    pub page: Option<String /* "general" | "servers" */>,
    pub section: Option<String /* "general" */>,
    pub entries: Option<Vec<String /* readonly SettingEntry */>>,
    pub target: Option<String>,
    pub healthy: bool,
    pub version: Option<String>,
    pub incompatible: Option<bool>,
    pub checking: Option<bool>,
    pub key: String,
    pub Indicator: String /* (props: { */,
    pub health: Option<ServerHealth>,
    pub connecting: Option<bool>,
    pub Items: String /* () => JSX.Element */,
    pub name: String,
    pub state: ServerState,
    pub listed: Option<bool>,
    pub http: Option<String /* { */>,
    pub url: String,
    pub password: Option<String>,
}
pub type MenuItem = String /* SessionPanelMenuItem | ServerAddMenuItem | ServerRowMenuItem */; // original: type MenuItem = SessionPanelMenuItem | ServerAddMenuItem | ServerRowMenuItem
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelTab {
    pub id: String,
    pub title: String,
    pub label: Option<String /* (state: { */>,
    pub active: bool,
    pub preview: bool,
    pub session: MountedSession,
    pub pinned: Option<bool>,
    pub draggable: Option<bool>,
    pub closable: Option<String /* "compact" | "hover" | false */>,
    pub transient: Option<bool>,
    pub fallback: Option<bool>,
    pub group: Option<String>,
    pub missing: Option<bool>,
    pub hidden: Option<bool>,
    pub file: Option<String>,
    pub tabbable: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MobileView {
    pub title: String,
    pub order: f64,
    pub kind: String /* "tab" | "menu" | "drawer" */,
    pub icon: Option<IconName>,
    pub cached: Option<bool>,
    pub tab: PanelTab,
    pub session: MountedSession,
    pub screen: SessionScreen,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelProps {
    pub tab: PanelTab,
    pub session: MountedSession,
    pub screen: SessionScreen,
    pub title: Option<String>,
    pub icon: Option<IconName>,
    pub detail: Option<String>,
    pub data: Option<String>,
}
pub type ClosedPanelTab = String /* {
  /** The row's title */; // original: type ClosedPanelTab = {
  /** The row's title
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Panel {
    pub id: String,
    pub region: String /* "side" */,
    pub wide: Option<bool>,
    pub width: Option<String /* number | "narrow" */>,
    pub transient: Option<bool>,
    pub session: MountedSession,
    pub screen: SessionScreen,
    pub mobile: Option<MobileView>,
    pub open: Vec<String /* readonly string */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettingEntry {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub keywords: Option<String>,
    pub page: Option<String /* "general" | "servers" */>,
    pub section: Option<String /* "general" */>,
    pub group: Option<String /* "about" */>,
    pub icon: Option<IconName>,
    pub entries: Option<Vec<String /* readonly SettingEntry */>>,
    pub target: Option<String>,
    pub healthy: bool,
    pub version: Option<String>,
    pub incompatible: Option<bool>,
    pub checking: Option<bool>,
    pub key: String,
    pub Indicator: String /* (props: { */,
    pub health: Option<ServerHealth>,
    pub connecting: Option<bool>,
    pub Items: String /* () => JSX.Element */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettingsPage {
    pub id: String,
    pub page: Option<String /* "general" | "servers" */>,
    pub section: Option<String /* "general" */>,
    pub group: Option<String /* "about" */>,
    pub title: String,
    pub icon: Option<IconName>,
    pub entries: Option<Vec<String /* readonly SettingEntry */>>,
    pub target: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ServerState {
    Stopped,
    Starting,
    Auth,
    Ready,
    Failed,
    Incompatible,
}
impl ServerState {
    pub fn as_str(&self) -> &'static str {
        match self {
            ServerState::Stopped => "stopped",
            ServerState::Starting => "starting",
            ServerState::Auth => "auth",
            ServerState::Ready => "ready",
            ServerState::Failed => "failed",
            ServerState::Incompatible => "incompatible",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerHealth {
    pub healthy: bool,
    pub version: Option<String>,
    pub incompatible: Option<bool>,
    pub checking: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerRow {
    pub key: String,
    pub Indicator: String /* (props: { */,
    pub health: Option<ServerHealth>,
    pub connecting: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerEntry {
    pub id: String,
    pub name: String,
    pub label: Option<String>,
    pub state: ServerState,
    pub listed: Option<bool>,
    pub http: Option<String /* { */>,
    pub url: String,
    pub password: Option<String>,
    pub tab: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Server {
    pub ready: bool,
    pub order: Option<f64>,
    pub entries: Vec<String /* readonly ServerEntry */>,
    pub href: String,
    pub origin: Option<String>,
    pub exact: Option<bool>,
    pub background: Option<bool>,
    pub base: Option<String>,
    pub session: Option<SessionRef>,
    pub priority: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link {
    pub href: String,
    pub origin: Option<String>,
    pub exact: Option<bool>,
    pub background: Option<bool>,
    pub base: Option<String>,
    pub session: Option<SessionRef>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LinkHandler {
    pub priority: Option<f64>,
    pub id: String,
    pub label: String,
    pub title: Option<String>,
    pub icon: Option<IconName>,
    pub busy: Option<bool>,
    pub pressed: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TitlebarItem {
    pub id: String,
    pub label: String,
    pub title: Option<String>,
    pub icon: Option<IconName>,
    pub busy: Option<bool>,
    pub pressed: Option<bool>,
    pub session: MountedSession,
    pub screen: SessionScreen,
    pub tone: Option<ComposerPillTone>,
    pub detail: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ComposerPillTone {
    Success,
    Warning,
    Danger,
}
impl ComposerPillTone {
    pub fn as_str(&self) -> &'static str {
        match self {
            ComposerPillTone::Success => "success",
            ComposerPillTone::Warning => "warning",
            ComposerPillTone::Danger => "danger",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerPillProps {
    pub session: MountedSession,
    pub screen: SessionScreen,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerPillRow {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub tone: Option<ComposerPillTone>,
    pub detail: Option<String>,
}
pub type ComposerPillMenuProps = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerPillView {
    pub label: String,
    pub icon: Option<IconName>,
    pub tone: Option<ComposerPillTone>,
    pub title: Option<String>,
    pub rows: Option<Vec<String /* readonly ComposerPillRow */>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerPill {
    pub id: String,
    pub order: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CodeBlockProps {
    pub code: String,
    pub language: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CodeBlock {
    pub languages: Vec<String /* readonly string */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CodeBlockAction {
    pub id: String,
    pub languages: Vec<String /* readonly string */>,
    pub icon: IconName,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ThemeSeedColors {
    pub neutral: String,
    pub primary: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
    pub interactive: String,
    pub diffAdd: String,
    pub diffDelete: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ThemePaletteColors {
    pub neutral: String,
    pub ink: String,
    pub primary: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
    pub accent: Option<String>,
    pub interactive: Option<String>,
    pub diffAdd: Option<String>,
    pub diffDelete: Option<String>,
}
pub type ThemeVariant = String /* | (ThemeVariantBase & {
      /** The seed colors to generate from. 
      readonly seeds: ThemeSeedColors
      /** Not allowed beside `seeds`. 
      readonly palette?: never
    })
  | (ThemeVariantBase & {
      /** The palette to derive from. 
      readonly palette: ThemePaletteColors
      /** Not allowed beside `palette`. 
      readonly seeds?: never
    }) */; // original: type ThemeVariant = | (ThemeVariantBase & {
      /** The seed colors to generate from. 
      readonly seeds: ThemeSeedColors
      /** Not allowed beside `seeds`. 
      readonly palette?: never
    })
  | (ThemeVariantBase & {
      /** The palette to derive from. 
      readonly palette: ThemePaletteColors
      /** Not allowed beside `palette`. 
      readonly seeds?: never
    })
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Theme {
    pub _schema: Option<String>,
    pub name: String,
    pub id: String,
    pub light: ThemeVariant,
    pub dark: ThemeVariant,
    pub screen: SessionScreen,
    pub session: MountedSession,
    pub active: bool,
    pub compact: bool,
    pub shown: bool,
    pub at: At,
    pub order: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SlotMap {
    pub screen: SessionScreen,
    pub session: MountedSession,
    pub active: bool,
    pub compact: bool,
    pub shown: bool,
}
pub type Slot = String /* {
  [At in keyof SlotMap]: {
    /** The slot */; // original: type Slot = {
  [At in keyof SlotMap]: {
    /** The slot
pub const Command_SOURCE: &str = r#"Registry.define<Command>("command")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MenuItem_SOURCE: &str = r#"Registry.define<MenuItem>("menu-item")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Panel_SOURCE: &str = r#"Registry.define<Panel>("panel")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SettingsPage_SOURCE: &str = r#"Registry.define<SettingsPage>("settings-page")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Server_SOURCE: &str = r#"Registry.define<Server>("server")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const LinkHandler_SOURCE: &str = r#"Registry.define<LinkHandler>("link-handler")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TitlebarItem_SOURCE: &str = r#"Registry.define<TitlebarItem>("titlebar-item")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ComposerPill_SOURCE: &str = r#"Registry.define<ComposerPill>("composer-pill")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CodeBlock_SOURCE: &str = r#"Registry.define<CodeBlock>("code-block")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CodeBlockAction_SOURCE: &str = r#"Registry.define<CodeBlockAction>("code-block-action")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Slot_SOURCE: &str = r#"Registry.define<Slot>("slot")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Style_SOURCE: &str = r#"Registry.define<string>("style")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Theme_SOURCE: &str = r#"Registry.define<Theme>("theme")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The name of one of the app's own icons; derived from the dependency-free UI artwork catalog, not a component's
 * props.
 */
export type { AppIconName }

/**
 * The icon an SDK field or `ctx.ui.Icon` shows, by name: one of the app's own icons, or one the plugin declared in
 * `Plugin.define({ icons })`, from its `ctx.icons`. Any other string fails to compile.
 * - `AppIconName`: the app's artwork, such as `"folder"`.
 * - `PluginIconName`: a plugin's artwork, such as `ctx.icons.logo`.
 *
 * @example
 * ```ts
 * const icon: IconName = connected() ? ctx.icons.logo : "circle-exclamation"
 * ```
 */
/**
 * A command in the palette, with an optional keybind and slash command. The host publishes it as
 * `${plugin}.${id}`. Read the title from a getter so it follows the locale.
 */"#;
