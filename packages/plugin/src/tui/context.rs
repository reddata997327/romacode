//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/tui/context.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import type { ResolvedTheme } from "@romacode/theme/tui"
//   import type { CliRenderer, KeyEvent, MarkdownCodeBlockRenderer, Renderable } from "@romatui/core"
//   import type { JSX } from "@romatui/solid"
//   import type { Store } from "solid-js/store"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Storage {
    pub key: String /* string, */,
    pub options: String /* { */,
    pub initial: Value,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Data {
    pub on: String /* <Type extends RomacodeEvent["type"]>( */,
    pub type: String /* Type, */,
    pub handler: String /* (event: RomacodeEventMap[Type]) => void, */,
    pub listen: String /* (handler: (event: { details: RomacodeEvent }) => void) => () => void */,
    pub session: String /* { */,
    pub pending: String /* { */,
    pub message: String /* { */,
    pub form: String /* { */,
    pub project: String /* { */,
    pub job: String /* { */,
    pub shell: String /* { */,
    pub location: String /* { */,
    pub vcs: String /* { */,
    pub agent: String /* LocationCollection<AgentInfo> */,
    pub command: String /* LocationCollection<CommandInfo> */,
    pub integration: String /* LocationCollection<IntegrationInfo> */,
    pub mcp: String /* { */,
    pub server: String /* LocationCollection<McpServer> */,
    pub resource: String /* LocationCollection<McpResource> */,
    pub model: String /* LocationCollection<ModelInfo> */,
    pub provider: String /* LocationCollection<ProviderInfo> */,
    pub reference: String /* LocationCollection<ReferenceInfo> */,
    pub skill: String /* LocationCollection<SkillInfo> */,
}
pub type Route = String /* | { readonly type: "home" }
  | { readonly type: "session" */; // original: type Route = | { readonly type: "home" }
  | { readonly type: "session"
pub type Destination = String /* Route | Omit<Extract<Route, { readonly type: "plugin" }>, "id"> */; // original: type Destination = Route | Omit<Extract<Route, { readonly type: "plugin" }>, "id">
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    pub name: String,
    pub render: String /* (input: { readonly data?: Record<string, any> }) => JSX.Element */,
}
#[derive(Debug, Clone, PartialEq)]
pub enum PanelPresentation {
    Panel,
    Fullscreen,
}
impl PanelPresentation {
    pub fn as_str(&self) -> &'static str {
        match self {
            PanelPresentation::Panel => "panel",
            PanelPresentation::Fullscreen => "fullscreen",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelInput {
    pub name: String,
    pub sessionID: String,
    pub width: f64,
    pub presentation: PanelPresentation,
    pub focused: bool,
    pub focus: String /* () => void */,
    pub close: String /* () => void */,
    pub toggleFullscreen: String /* () => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SlotMap {
    pub app: String /* Readonly<Record<string, never>> */,
}
pub type SlotPath = String /* keyof SlotMap */; // original: type SlotPath = keyof SlotMap
pub type SlotClaim = String /* SlotPath> = Path extends SlotPath
  ? { readonly render: (input: SlotMap[Path]) => JSX.Element } & (
      | {
          readonly prepend: Path
          readonly append?: never
          readonly before?: never
          readonly after?: never
          readonly replace?: never
        }
      | {
          readonly append: Path
          readonly prepend?: never
          readonly before?: never
          readonly after?: never
          readonly replace?: never
        }
      | {
          readonly before: Path
          readonly prepend?: never
          readonly append?: never
          readonly after?: never
          readonly replace?: never
        }
      | {
          readonly after: Path
          readonly prepend?: never
          readonly append?: never
          readonly before?: never
          readonly replace?: never
        }
      | {
          readonly replace: Path
          readonly prepend?: never
          readonly append?: never
          readonly before?: never
          readonly after?: never
        }
    )
  : never */; // original: type SlotClaim = SlotPath> = Path extends SlotPath
  ? { readonly render: (input: SlotMap[Path]) => JSX.Element } & (
      | {
          readonly prepend: Path
          readonly append?: never
          readonly before?: never
          readonly after?: never
          readonly replace?: never
        }
      | {
          readonly append: Path
          readonly prepend?: never
          readonly before?: never
          readonly after?: never
          readonly replace?: never
        }
      | {
          readonly before: Path
          readonly prepend?: never
          readonly append?: never
          readonly after?: never
          readonly replace?: never
        }
      | {
          readonly after: Path
          readonly prepend?: never
          readonly append?: never
          readonly before?: never
          readonly replace?: never
        }
      | {
          readonly replace: Path
          readonly prepend?: never
          readonly append?: never
          readonly before?: never
          readonly after?: never
        }
    )
  : never
#[derive(Debug, Clone, Default, PartialEq)]
pub struct App {
    pub version: String,
    pub channel: String,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ToastVariant {
    Info,
    Success,
    Warning,
    Error,
}
impl ToastVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            ToastVariant::Info => "info",
            ToastVariant::Success => "success",
            ToastVariant::Warning => "warning",
            ToastVariant::Error => "error",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToastOptions {
    pub title: Option<String>,
    pub message: String,
    pub variant: Option<ToastVariant>,
    pub duration: Option<f64>,
    pub sessionID: Option<String>,
    pub when: Option<AttentionWhen>,
    pub name: Option<AttentionSoundName>,
    pub volume: Option<f64>,
    pub notification: Option<AttentionNotification>,
    pub sound: Option<AttentionSound>,
    pub ok: bool,
    pub skipped: Option<AttentionNotifySkipReason>,
    pub size: Option<DialogSize>,
    pub centered: Option<bool>,
    pub label: Option<String /* { */>,
    pub confirm: Option<String>,
    pub cancel: Option<String>,
    pub description: Option<String>,
    pub placeholder: Option<String>,
    pub value: Option<String>,
    pub footer: Option<String>,
    pub category: Option<String>,
    pub disabled: Option<bool>,
    pub bind: String,
    pub side: Option<String /* "left" | "right" */>,
    pub selection: Option<String /* "required" */>,
    pub onTrigger: String /* (value: Value) => void */,
    pub options: Vec<String /* readonly DialogSelectOption<Value> */>,
    pub current: Option<Value>,
    pub search: Option<String /* ( */>,
    pub query: String /* string, */,
    pub actions: Option<Vec<String /* readonly DialogSelectAction<Value> */>>,
}
pub type Toast = String; // original interface had only unsupported members
#[derive(Debug, Clone, PartialEq)]
pub enum AttentionWhen {
    Always,
    Focused,
    Blurred,
}
impl AttentionWhen {
    pub fn as_str(&self) -> &'static str {
        match self {
            AttentionWhen::Always => "always",
            AttentionWhen::Focused => "focused",
            AttentionWhen::Blurred => "blurred",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum AttentionSoundName {
    Default,
    Question,
    Permission,
    Error,
    Done,
    SubagentDone,
}
impl AttentionSoundName {
    pub fn as_str(&self) -> &'static str {
        match self {
            AttentionSoundName::Default => "default",
            AttentionSoundName::Question => "question",
            AttentionSoundName::Permission => "permission",
            AttentionSoundName::Error => "error",
            AttentionSoundName::Done => "done",
            AttentionSoundName::SubagentDone => "subagent_done",
        }
    }
}
pub type AttentionNotification = String /* | boolean
  | {
      readonly when?: AttentionWhen
    } */; // original: type AttentionNotification = | boolean
  | {
      readonly when?: AttentionWhen
    }
pub type AttentionSound = String /* | boolean
  | {
      readonly name?: AttentionSoundName
      readonly volume?: number
      readonly when?: AttentionWhen
    } */; // original: type AttentionSound = | boolean
  | {
      readonly name?: AttentionSoundName
      readonly volume?: number
      readonly when?: AttentionWhen
    }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AttentionNotifyOptions {
    pub title: Option<String>,
    pub message: String,
    pub notification: Option<AttentionNotification>,
    pub sound: Option<AttentionSound>,
}
pub type AttentionNotifySkipReason = String /* | "attention_disabled"
  | "empty_message"
  | "blurred"
  | "focused"
  | "focus_unknown"
  | "renderer_destroyed" */; // original: type AttentionNotifySkipReason = | "attention_disabled"
  | "empty_message"
  | "blurred"
  | "focused"
  | "focus_unknown"
  | "renderer_destroyed"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AttentionNotifyResult {
    pub ok: bool,
    pub notification: bool,
    pub sound: bool,
    pub skipped: Option<AttentionNotifySkipReason>,
}
pub type Attention = String; // original interface had only unsupported members
#[derive(Debug, Clone, PartialEq)]
pub enum DialogSize {
    Medium,
    Large,
    Xlarge,
}
impl DialogSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            DialogSize::Medium => "medium",
            DialogSize::Large => "large",
            DialogSize::Xlarge => "xlarge",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogOptions {
    pub size: Option<DialogSize>,
    pub centered: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogAlertOptions {
    pub title: String,
    pub message: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogConfirmOptions {
    pub title: String,
    pub message: String,
    pub label: Option<String /* { */>,
    pub confirm: Option<String>,
    pub cancel: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogPromptOptions {
    pub title: String,
    pub description: Option<String>,
    pub placeholder: Option<String>,
    pub value: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogSelectOption {
    pub title: String,
    pub value: Value,
    pub description: Option<String>,
    pub footer: Option<String>,
    pub category: Option<String>,
    pub disabled: Option<bool>,
}
pub type DialogSelectAction = String /* {
  readonly bind: string
  readonly title: string
  readonly side?: "left" | "right"
} & (
  | {
      /** Unavailable while no option is selected. 
      readonly selection?: "required"
      readonly onTrigger: (value: Value) => void
    }
  | {
      readonly selection: "none"
      readonly onTrigger: () => void
    }
) */; // original: type DialogSelectAction = {
  readonly bind: string
  readonly title: string
  readonly side?: "left" | "right"
} & (
  | {
      /** Unavailable while no option is selected. 
      readonly selection?: "required"
      readonly onTrigger: (value: Value) => void
    }
  | {
      readonly selection: "none"
      readonly onTrigger: () => void
    }
)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogSelectOptions {
    pub title: String,
    pub placeholder: Option<String>,
    pub options: Vec<String /* readonly DialogSelectOption<Value> */>,
    pub current: Option<Value>,
    pub search: Option<String /* ( */>,
    pub query: String /* string, */,
    pub actions: Option<Vec<String /* readonly DialogSelectAction<Value> */>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dialog {
    pub id: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub group: Option<String>,
    pub enabled: Option<String /* boolean | (() => boolean) */>,
    pub bind: Option<String /* false | string */>,
    pub palette: Option<String /* true */>,
    pub slash: Option<String /* { */>,
    pub name: String,
    pub aliases: Option<Vec<String>>,
    pub arguments: Option<String /* true */>,
    pub suggested: Option<String /* boolean | (() => boolean) */>,
    pub run: String /* (input?: string, event?: KeyEvent) => void | false | Promise<void> */,
    pub mode: Option<String>,
    pub target: Option<String /* () => Renderable | null */>,
    pub priority: Option<f64>,
    pub commands: Option<Vec<String /* readonly KeymapCommand */>>,
    pub bindings: Option<Vec<String /* readonly string */>>,
    pub key: String,
    pub token: Option<String>,
    pub continues: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeymapCommand {
    pub id: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub group: Option<String>,
    pub enabled: Option<String /* boolean | (() => boolean) */>,
    pub bind: Option<String /* false | string */>,
    pub palette: Option<String /* true */>,
    pub slash: Option<String /* { */>,
    pub name: String,
    pub aliases: Option<Vec<String>>,
    pub arguments: Option<String /* true */>,
    pub suggested: Option<String /* boolean | (() => boolean) */>,
    pub run: String /* (input?: string, event?: KeyEvent) => void | false | Promise<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeymapLayer {
    pub mode: Option<String>,
    pub enabled: Option<String /* boolean | (() => boolean) */>,
    pub target: Option<String /* () => Renderable | null */>,
    pub priority: Option<f64>,
    pub commands: Option<Vec<String /* readonly KeymapCommand */>>,
    pub bindings: Option<Vec<String /* readonly string */>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeymapPending {
    pub key: String,
    pub token: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeymapActive {
    pub key: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub group: Option<String>,
    pub continues: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Keymap {
    pub mode: String /* { */,
    pub dialog: Dialog,
    pub toast: Toast,
    pub format: String /* { */,
    pub router: String /* { */,
    pub panel: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UI {
    pub dialog: Dialog,
    pub toast: Toast,
    pub format: String /* { */,
    pub router: String /* { */,
    pub panel: String /* { */,
    pub tabs: String /* { */,
    pub sessionID: String,
    pub title: Option<String>,
    pub active: bool,
    pub busy: bool,
    pub attention: bool,
    pub unread: Option<String /* "activity" | "error" */>,
    pub model: String /* { */,
    pub variant: String /* { */,
    pub slot: String /* (claim: SlotClaim) => () => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Context {
    pub options: String /* Readonly<Record<string, any>> */,
    pub location: LocationRef,
    pub app: App,
    pub renderer: CliRenderer,
    pub client: RomacodeClient,
    pub data: Data,
    pub attention: Attention,
    pub theme: ResolvedTheme,
    pub themeMode: String /* "dark" | "light" */,
    pub markdown: String /* { */,
    pub keymap: Keymap,
    pub storage: Storage,
    pub ui: UI,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface LocationCollection<Value> {
  list(location?: LocationRef): Value[] | undefined
  sync(location?: LocationRef): Promise<void>
  invalidate(location?: LocationRef): void
}

type RomacodeEventMap = { [Type in RomacodeEvent["type"]]: Extract<RomacodeEvent, { type: Type }> }



 readonly sessionID: string }
  | {
      readonly type: "plugin"
      readonly id: string
      readonly name: string
      readonly data?: Record<string, any>
    }



type PromptFooterInput = {
  readonly sessionID?: string
  readonly mode: "normal" | "shell"
  readonly showDetails: boolean
}

/** Client-local state of the selected session panel. The host owns its layout and input scope. */


/**
 * The host UI's slot tree. Every path is one slot: a named boundary a plugin
 * may render around, inside, or take over. Paths are absolute and
 * dot-separated, and a path contains every path it prefixes — replacing
 * `prompt.footer` owns everything under `prompt.footer.*`.
 *
 * Each slot publishes an input: reactive props passed to every claim render
 * targeting it. Inputs carry only what the SDK cannot answer — instance
 * identity and client-local state. Paths and their inputs are documented
 * API: coarse, few, and kept stable across host refactors.
 */

/**
 * One contribution to the slot tree. Exactly one placement key names an
 * absolute target path:
 * - `prepend` / `append`: first/last inside the target's boundary
 * - `before` / `after`: siblings adjacent to the target, outside its boundary
 * - `replace`: take over the target. The boundary itself survives — siblings
 *   anchored `before`/`after` it still compose — but the original content and
 *   every claim inside the boundary are suppressed and recorded, never
 *   silently dropped. At the same target the last-enabled claim wins; an
 *   ancestor replacement beats a descendant one regardless of enable order.
 *
 * A claim aimed at a path the host no longer publishes degrades: additive
 * claims append to the nearest surviving ancestor, replacements are
 * suppressed. Several claims at one anchor coexist in plugin enable order.
 *
 * `render` receives the target slot's input, reactively. The `?: never`
 * fields make the variants mutually exclusive: a claim with two placement
 * keys is a type error, not a silent priority pick.
 */"#;
