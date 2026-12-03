//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/host-apis.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Data } from "@romacode/client/solid"
//   import type { LocationRef, RomacodeClient, ProjectListOutput, WorktreeDirectory } from "@romacode/client/promise"
//   import type { Schema } from "effect"
//   import type { JSX } from "solid-js"
//   import type { Store } from "solid-js/store"
//   import type { Cleanup, OS, Persisted, StoreFrom } from "./core.js"
//   import type { IconName, Link, SessionPanelMenuItem } from "./registries.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerRef {
    pub id: String,
    pub name: String,
    pub url: String,
    pub password: Option<String>,
    pub client: RomacodeClient,
    pub data: Data,
    pub local: bool,
    pub builtin: bool,
    pub compatible: bool,
    pub connected: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionRef {
    pub key: String,
    pub id: String,
    pub tab: String,
    pub server: ServerRef,
    pub pending: bool,
    pub location: LocationRef,
}
pub type Project = String /* Omit<ProjectListOutput[number], "canonical"> & {
  /** The project's root directory. 
  worktree: string
  /** The project's worktrees. 
  worktrees: WorktreeDirectory[]
} */; // original: type Project = Omit<ProjectListOutput[number], "canonical"> & {
  /** The project's root directory. 
  worktree: string
  /** The project's worktrees. 
  worktrees: WorktreeDirectory[]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileContent {
    pub type: String /* "text" | "binary" */,
    pub content: String,
    pub bytes: Option<Vec<u8>>,
    pub diff: Option<String>,
    pub patch: Option<String /* { */>,
    pub oldFileName: String,
    pub newFileName: String,
    pub oldHeader: Option<String>,
    pub newHeader: Option<String>,
    pub hunks: String /* Array<{ */,
    pub oldStart: f64,
    pub oldLines: f64,
    pub newStart: f64,
    pub newLines: f64,
    pub lines: Vec<String>,
    pub index: Option<String>,
    pub encoding: Option<String /* "base64" */>,
    pub mimeType: Option<String>,
    pub size: Option<f64>,
    pub url: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LineRange {
    pub start: f64,
    pub end: f64,
    pub side: Option<String /* "additions" | "deletions" */>,
    pub endSide: Option<String /* "additions" | "deletions" */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileState {
    pub path: String,
    pub name: String,
    pub loaded: Option<bool>,
    pub loading: Option<bool>,
    pub notFound: Option<bool>,
    pub error: Option<String>,
    pub content: Option<FileContent>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileNode {
    pub name: String,
    pub path: String,
    pub absolute: String,
    pub type: String /* "file" | "directory" */,
    pub ignored: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Files {
    pub root: String,
    pub path: String /* string, */,
    pub options: Option<String /* { */>,
    pub force: Option<bool>,
    pub silent: Option<bool>,
    pub query: String /* string, */,
    pub kind: Option<String /* "file" | "any" */>,
    pub signal: Option<AbortSignal>,
    pub selection: String /* { */,
    pub scroll: String /* { */,
    pub top: Option<f64>,
    pub left: Option<f64>,
    pub value: String /* { */,
    pub tree: String /* { */,
    pub expanded: bool,
    pub loaded: Option<bool>,
    pub loading: Option<bool>,
    pub error: Option<String>,
    pub list: Option<bool>,
    pub id: String,
    pub time: f64,
    pub file: String,
    pub comment: String,
    pub focus: String /* { */,
    pub active: String /* { */,
    pub type: String /* "file" */,
    pub startLine: f64,
    pub endLine: f64,
    pub startChar: f64,
    pub endChar: f64,
    pub preview: Option<String>,
    pub commentID: Option<String>,
    pub commentOrigin: Option<String /* "review" | "file" */>,
    pub origin: String,
    pub label: String,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub icon: IconName,
    pub subject: String,
    pub href: Option<String>,
    pub live: Option<String /* { */>,
    pub text: String,
    pub source: String /* { */,
    pub width: f64,
    pub height: f64,
    pub anchor: Option<ComposerQuoteAnchor>,
    pub providerID: String,
    pub modelID: String,
    pub variant: Option<String>,
    pub patch: String /* { */,
    pub agent: Option<String>,
    pub visit: String,
    pub project: Project,
    pub worktree: String,
    pub name: Option<String>,
    pub directory: String,
    pub local: bool,
    pub background: Vec<String /* readonly BackgroundTask */>,
    pub composer: Composer,
    pub tab: Option<String /* "open" | "preview" | "append" | "select" */>,
    pub side: String /* { */,
    pub sidebar: String /* { */,
    pub session: String /* SessionRef, */,
    pub key: String /* string, */,
    pub x: f64,
    pub y: f64,
    pub server: String,
    pub prompt: String,
    pub schema: S,
    pub initial: String /* S["Type"] */,
    pub from: Option<Vec<String /* StoreFrom | readonly StoreFrom */>>,
    pub content: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Comment {
    pub id: String,
    pub time: f64,
    pub file: String,
    pub selection: LineRange,
    pub comment: String,
    pub focus: String /* { */,
    pub value: String /* { */,
    pub active: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Comments {
    pub focus: String /* { */,
    pub file: String,
    pub id: String,
    pub value: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerFile {
    pub type: String /* "file" */,
    pub path: String,
    pub selection: Option<String /* { */>,
    pub startLine: f64,
    pub endLine: f64,
    pub startChar: f64,
    pub endChar: f64,
    pub preview: Option<String>,
    pub comment: Option<String>,
    pub commentID: Option<String>,
    pub commentOrigin: Option<String /* "review" | "file" */>,
    pub origin: String,
    pub label: String,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub icon: IconName,
    pub subject: String,
    pub href: Option<String>,
    pub live: Option<String /* { */>,
    pub text: String,
    pub source: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerNote {
    pub type: String /* "note" */,
    pub origin: String,
    pub commentID: String,
    pub label: String,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub icon: IconName,
    pub subject: String,
    pub comment: String,
    pub href: Option<String>,
    pub live: Option<String /* { */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerQuote {
    pub type: String /* "quote" */,
    pub commentID: String,
    pub text: String,
    pub comment: Option<String>,
    pub source: String /* { */,
    pub label: String,
    pub icon: IconName,
    pub subject: String,
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub left: f64,
    pub anchor: Option<ComposerQuoteAnchor>,
    pub providerID: String,
    pub modelID: String,
    pub variant: Option<String>,
    pub id: String /* string, */,
    pub patch: String /* { */,
    pub preview: Option<String>,
    pub agent: Option<String>,
    pub visit: String,
    pub project: Project,
    pub worktree: String,
    pub name: Option<String>,
    pub directory: String,
    pub local: bool,
    pub background: Vec<String /* readonly BackgroundTask */>,
    pub file: Files,
    pub composer: Composer,
}
pub type ComposerQuoteAnchor = String /* (size: {
  /** Current editor width in pixels. 
  width: number
  /** Measured opening height in pixels, unchanged as the input grows. 
  height: number
}) =>
  | {
      /** Physical distance from the viewport's top edge, in pixels. Clamped to the viewport. 
      top: number
      /** Physical distance from the viewport's left edge, in pixels. Clamped to the viewport. 
      left: number
    } */; // original: type ComposerQuoteAnchor = (size: {
  /** Current editor width in pixels. 
  width: number
  /** Measured opening height in pixels, unchanged as the input grows. 
  height: number
}) =>
  | {
      /** Physical distance from the viewport's top edge, in pixels. Clamped to the viewport. 
      top: number
      /** Physical distance from the viewport's left edge, in pixels. Clamped to the viewport. 
      left: number
    }
  | undefined
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerFocusOptions {
    pub anchor: Option<ComposerQuoteAnchor>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerModel {
    pub providerID: String,
    pub modelID: String,
    pub variant: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ComposerDelivery {
    Send,
    Steer,
    Queue,
}
impl ComposerDelivery {
    pub fn as_str(&self) -> &'static str {
        match self {
            ComposerDelivery::Send => "send",
            ComposerDelivery::Steer => "steer",
            ComposerDelivery::Queue => "queue",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Composer {
    pub id: String /* string, */,
    pub patch: String /* { */,
    pub comment: Option<String>,
    pub preview: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BackgroundTask {
    pub id: String,
    pub type: String /* "shell" | "subagent" */,
    pub label: String,
    pub agent: Option<String>,
    pub visit: String,
    pub project: Project,
    pub worktree: String,
    pub name: Option<String>,
    pub icon: Option<String /* Project["icon"] */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MountedSession {
    pub visit: String,
    pub project: Project,
    pub worktree: String,
    pub name: Option<String>,
    pub icon: Option<String /* Project["icon"] */>,
    pub directory: String,
    pub local: bool,
    pub background: Vec<String /* readonly BackgroundTask */>,
    pub file: Files,
    pub comment: Comments,
    pub composer: Composer,
    pub tab: Option<String /* "open" | "preview" | "append" | "select" */>,
    pub side: String /* { */,
    pub sidebar: String /* { */,
    pub scroll: String /* { */,
    pub session: String /* SessionRef, */,
    pub key: String /* string, */,
    pub x: f64,
    pub y: f64,
    pub value: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionScreen {
    pub file: Files,
    pub comment: Comments,
    pub composer: Composer,
}
pub type Screen = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sessions {
    pub tab: Option<String /* "open" | "preview" | "append" | "select" */>,
    pub background: Option<bool>,
    pub side: String /* { */,
}
#[derive(Debug, Clone, PartialEq)]
pub enum PanelState {
    Closed,
    Open,
    Active,
    Visible,
}
impl PanelState {
    pub fn as_str(&self) -> &'static str {
        match self {
            PanelState::Closed => "closed",
            PanelState::Open => "open",
            PanelState::Active => "active",
            PanelState::Visible => "visible",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenOptions {
    pub tab: Option<String /* "open" | "preview" | "append" | "select" */>,
    pub background: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layout {
    pub side: String /* { */,
    pub sidebar: String /* { */,
    pub scroll: String /* { */,
    pub session: String /* SessionRef, */,
    pub key: String /* string, */,
    pub x: f64,
    pub y: f64,
    pub value: String /* { */,
    pub server: String,
    pub directory: String,
    pub prompt: String,
}
pub type StorageScope = String /* | "global"
  | {
      /** The server's `ServerRef.id`. 
      readonly server: string
      /** A workspace directory on that server */; // original: type StorageScope = | "global"
  | {
      /** The server's `ServerRef.id`. 
      readonly server: string
      /** A workspace directory on that server
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreOptions {
    pub schema: S,
    pub initial: String /* S["Type"] */,
    pub from: Option<Vec<String /* StoreFrom | readonly StoreFrom */>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Storage {
    pub key: String /* string, */,
    pub options: String /* { */,
    pub initial: T,
    pub from: Option<Vec<String /* StoreFrom | readonly StoreFrom */>>,
}
pub type System = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Desktop {
    pub os: OS,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PickOptions {
    pub directory: Option<bool>,
    pub multiple: Option<bool>,
    pub title: Option<String>,
    pub extensions: Option<Vec<String /* readonly string */>>,
}
pub type Locale = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Appearance {
    pub event: String /* "remove", */,
    pub handler: String /* (value: { */,
    pub server: String,
    pub directory: String,
}
pub type Router = String; // original interface had only unsupported members
pub type Keybinds = String; // original interface had only unsupported members
pub type Servers = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Workspaces {
    pub event: String /* "remove", */,
    pub handler: String /* (value: { */,
    pub server: String,
    pub directory: String,
}
pub type Links = String; // original interface had only unsupported members
pub type DialogHandle = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dialogs {
    pub render: String /* (dialog: DialogHandle) => JSX.Element, */,
    pub options: Option<String /* { */>,
    pub replace: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfirmOptions {
    pub title: String,
    pub description: Option<String>,
    pub confirm: Option<String>,
    pub cancel: Option<String>,
    pub danger: Option<bool>,
    pub ok: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AlertOptions {
    pub title: String,
    pub description: Option<String>,
    pub ok: Option<String>,
    pub placeholder: Option<String>,
    pub value: Option<String>,
    pub secret: Option<bool>,
    pub submit: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptOptions {
    pub title: String,
    pub description: Option<String>,
    pub placeholder: Option<String>,
    pub value: Option<String>,
    pub secret: Option<bool>,
    pub submit: Option<String>,
    pub group: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectOption {
    pub title: String,
    pub value: T,
    pub description: Option<String>,
    pub group: Option<String>,
    pub placeholder: Option<String>,
    pub options: Vec<String /* readonly SelectOption<T> */>,
    pub current: Option<T>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectOptions {
    pub title: String,
    pub placeholder: Option<String>,
    pub options: Vec<String /* readonly SelectOption<T> */>,
    pub current: Option<T>,
    pub label: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToastAction {
    pub label: String,
    pub title: String,
    pub description: Option<String>,
    pub variant: Option<String /* "default" | "success" | "error" | "loading" */>,
    pub icon: Option<IconName>,
    pub duration: Option<f64>,
    pub persistent: Option<bool>,
    pub actions: Option<Vec<String /* readonly ToastAction */>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToastOptions {
    pub title: String,
    pub description: Option<String>,
}
pub type ToastHandle = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Toasts {
    pub title: String,
    pub message: Option<String>,
    pub variant: Option<String /* "default" | "error" */>,
    pub session: Option<String /* { */>,
    pub server: String,
    pub id: String,
    pub sound: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotifyOptions {
    pub title: String,
    pub message: Option<String>,
    pub variant: Option<String /* "default" | "error" */>,
    pub session: Option<String /* { */>,
    pub server: String,
    pub id: String,
    pub sound: Option<bool>,
    pub notification: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotifyResult {
    pub notification: bool,
    pub sound: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Attention {
    pub key: String,
    pub session: SessionRef,
    pub active: bool,
    pub server: String,
    pub id: String,
    pub options: Option<String /* { */>,
    pub focus: Option<bool>,
}
pub type Commands = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellTab {
    pub key: String,
    pub session: SessionRef,
    pub active: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tabs {
    pub session: String /* { */,
    pub server: String,
    pub id: String,
    pub options: Option<String /* { */>,
    pub focus: Option<bool>,
    pub visible: bool,
    pub frozen: Option<bool>,
    pub page: Option<String>,
    pub radius: Option<f64>,
    pub background: Option<String>,
    pub class: Option<String>,
    pub children: Option<String /* JSX.Element */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmbedProps {
    pub id: String,
    pub visible: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Embeds {
    pub name: IconName,
    pub size: Option<String /* "small" | "normal" | "large" */>,
    pub class: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiIconProps {
    pub name: IconName,
    pub size: Option<String /* "small" | "normal" | "large" */>,
    pub class: Option<String>,
    pub children: String /* JSX.Element */,
    pub onClick: Option<String /* (event: MouseEvent) => void */>,
    pub variant: Option<String /* "neutral" | "contrast" | "submit" | "ghost" | "ghost-muted" | "danger" */>,
    pub icon: Option<IconName>,
    pub disabled: Option<bool>,
    pub busy: Option<bool>,
    pub type: Option<String /* "button" | "submit" */>,
    pub autofocus: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiButtonProps {
    pub children: String /* JSX.Element */,
    pub onClick: Option<String /* (event: MouseEvent) => void */>,
    pub variant: Option<String /* "neutral" | "contrast" | "submit" | "ghost" | "ghost-muted" | "danger" */>,
    pub size: Option<String /* "small" | "normal" | "large" */>,
    pub icon: Option<IconName>,
    pub disabled: Option<bool>,
    pub busy: Option<bool>,
    pub type: Option<String /* "button" | "submit" */>,
    pub autofocus: Option<bool>,
    pub class: Option<String>,
    pub label: String,
    pub pressed: Option<bool>,
    pub value: String /* JSX.Element */,
    pub keys: Option<Vec<String /* readonly string */>>,
    pub placement: Option<String /* "top" | "bottom" | "left" | "right" */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiIconButtonProps {
    pub icon: IconName,
    pub label: String,
    pub onClick: Option<String /* (event: MouseEvent) => void */>,
    pub variant: Option<String /* "neutral" | "ghost" | "ghost-muted" */>,
    pub size: Option<String /* "small" | "normal" | "large" */>,
    pub disabled: Option<bool>,
    pub pressed: Option<bool>,
    pub busy: Option<bool>,
    pub class: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiTooltipProps {
    pub value: String /* JSX.Element */,
    pub keys: Option<Vec<String /* readonly string */>>,
    pub placement: Option<String /* "top" | "bottom" | "left" | "right" */>,
    pub children: String /* JSX.Element */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiMenuItem {
    pub type: Option<String /* "item" */>,
    pub label: String,
    pub icon: Option<IconName>,
    pub keys: Option<Vec<String /* readonly string */>>,
    pub disabled: Option<bool>,
    pub items: Vec<String /* readonly UiMenuItem */>,
    pub trigger: Option<String /* "icon" | "button" */>,
    pub placement: Option<String /* "bottom-start" | "bottom-end" | "top-start" | "top-end" */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiMenuSeparator {
    pub type: String /* "separator" */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiMenuGroup {
    pub type: String /* "group" */,
    pub label: String,
    pub items: Vec<String /* readonly UiMenuItem */>,
}
pub type UiMenuEntry = String /* UiMenuItem | UiMenuSeparator | UiMenuGroup */; // original: type UiMenuEntry = UiMenuItem | UiMenuSeparator | UiMenuGroup
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiMenuProps {
    pub label: String,
    pub items: Vec<String /* readonly UiMenuEntry */>,
    pub trigger: Option<String /* "icon" | "button" */>,
    pub icon: Option<IconName>,
    pub placement: Option<String /* "bottom-start" | "bottom-end" | "top-start" | "top-end" */>,
    pub disabled: Option<bool>,
    pub children: String /* JSX.Element */,
    pub onOpenChange: Option<String /* (open: boolean) => void */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiMenuGroupProps {
    pub label: String,
    pub children: String /* JSX.Element */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiMenuSubProps {
    pub label: String,
    pub icon: Option<IconName>,
    pub disabled: Option<bool>,
    pub onOpenChange: Option<String /* (open: boolean) => void */>,
    pub children: String /* JSX.Element */,
    pub size: Option<String /* "small" | "normal" | "large" */>,
    pub class: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiLoaderProps {
    pub size: Option<String /* "small" | "normal" | "large" */>,
    pub class: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub children: Option<String /* JSX.Element */>,
    pub footer: Option<String /* JSX.Element */>,
    pub closable: Option<bool>,
    pub checked: bool,
    pub onChange: String /* (checked: boolean) => void */,
    pub label: String,
    pub hideLabel: Option<bool>,
    pub disabled: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiDialogProps {
    pub title: String,
    pub description: Option<String>,
    pub children: Option<String /* JSX.Element */>,
    pub footer: Option<String /* JSX.Element */>,
    pub size: Option<String /* "fit" | "normal" | "large" | "x-large" */>,
    pub closable: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiSwitchProps {
    pub checked: bool,
    pub onChange: String /* (checked: boolean) => void */,
    pub label: String,
    pub hideLabel: Option<bool>,
    pub description: Option<String>,
    pub disabled: Option<bool>,
    pub value: String,
    pub onInput: String /* (value: string) => void */,
    pub placeholder: Option<String>,
    pub onSubmit: Option<String /* (value: string) => void */>,
    pub type: Option<String /* "text" | "password" | "search" | "url" */>,
    pub size: Option<String /* "normal" | "large" */>,
    pub invalid: Option<bool>,
    pub autofocus: Option<bool>,
    pub class: Option<String>,
    pub keys: Vec<String /* readonly string */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiTextInputProps {
    pub value: String,
    pub onInput: String /* (value: string) => void */,
    pub label: String,
    pub placeholder: Option<String>,
    pub onSubmit: Option<String /* (value: string) => void */>,
    pub type: Option<String /* "text" | "password" | "search" | "url" */>,
    pub size: Option<String /* "normal" | "large" */>,
    pub disabled: Option<bool>,
    pub invalid: Option<bool>,
    pub autofocus: Option<bool>,
    pub class: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiKeybindProps {
    pub keys: Vec<String /* readonly string */>,
    pub class: Option<String>,
    pub text: String,
    pub content: String,
    pub language: Option<String>,
    pub value: T,
    pub label: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiMarkdownProps {
    pub text: String,
    pub class: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiCodeProps {
    pub content: String,
    pub language: Option<String>,
    pub class: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiSelectOption {
    pub value: T,
    pub label: String,
    pub options: Vec<String /* readonly UiSelectOption<T> */>,
    pub onChange: String /* (value: T) => void */,
    pub placeholder: Option<String>,
    pub disabled: Option<bool>,
    pub invalid: Option<bool>,
    pub placement: Option<String /* "bottom-start" | "bottom-end" | "top-start" | "top-end" */>,
    pub class: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub actions: Option<String /* JSX.Element */>,
    pub children: String /* JSX.Element */,
    pub footer: Option<String /* JSX.Element */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiSelectProps {
    pub options: Vec<String /* readonly UiSelectOption<T> */>,
    pub value: T,
    pub onChange: String /* (value: T) => void */,
    pub label: String,
    pub placeholder: Option<String>,
    pub disabled: Option<bool>,
    pub invalid: Option<bool>,
    pub placement: Option<String /* "bottom-start" | "bottom-end" | "top-start" | "top-end" */>,
    pub class: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiSettingsLayoutProps {
    pub title: String,
    pub description: Option<String>,
    pub actions: Option<String /* JSX.Element */>,
    pub children: String /* JSX.Element */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiSettingsSectionProps {
    pub title: Option<String>,
    pub children: String /* JSX.Element */,
    pub footer: Option<String /* JSX.Element */>,
    pub description: Option<String /* JSX.Element */>,
    pub id: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiSettingsRowProps {
    pub title: String /* JSX.Element */,
    pub description: Option<String /* JSX.Element */>,
    pub id: Option<String>,
    pub children: Option<String /* JSX.Element */>,
}
pub type Ui = String; // original interface had only unsupported members

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A server the app lists. One ref per id that follows the live connection: read `client`, `data` and `url` from it
 * each time, as a restarted or re-authenticated server gets a new controller under the same id.
 */


/** A session owned by an open shell tab, mounted or not. */


/** A project as the sidebar lists it, with the worktrees found on disk and the user's local name and icon. */
/** A file's content as the server read it. */
/** A range of lines in a file, or in one side of its diff. */


/** One file of the session's workspace as the file model holds it. */


/** An entry of the workspace file tree. */


/** The session screen's workspace files: content, view state and the file tree, of the routed session. */"#;
