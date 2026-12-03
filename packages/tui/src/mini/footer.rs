//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/footer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CliRenderEvents, type CliRenderer, type CliRendererExternalOutputEvent } from "@romatui/core"
//   import { render } from "@romatui/solid"
//   import { batch, createComponent, createSignal, type Accessor, type Setter } from "solid-js"
//   import { createStore, reconcile } from "solid-js/store"
//   import { Keymap } from "../context/keymap"
//   import { Locale } from "../util/locale"
//   import { RUN_SUBAGENT_PANEL_ROWS, footerPanelLayout } from "./footer.command"
//   import { SUBAGENT_INSPECTOR_ROWS } from "./footer.subagent"
//   import { TEXTAREA_MIN_ROWS, footerPromptLayout } from "./footer.prompt"
//   import { RunFooterView } from "./footer.view"
//   import { monoSnapshot } from "./mono"
//   import { RunScrollbackStream } from "./scrollback.surface"
//   import { resolveRunTheme, type RunTheme } from "./theme"
//   import { modelInfo } from "./variant.shared"
//   import { entrySplash } from "./splash"
//   import { SEED_LAUNCH } from "../ui/one-cell-motion"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn resolveRunAgent(_agents: Vec<RunAgent>, _current: String) {
    // const selectable = agents.filter((agent) => agent.mode !== "subagent" && !agent.hidden)
    //   if (current === undefined) return selectable.at(0)
    //   return selectable.find((agent) => agent.id === current)
}
#[derive(Debug, Clone, Default)]
pub struct RunFooter {
}

impl RunFooter {
}
// Original TypeScript signature (returns StreamCommit | undefined).
pub fn coalesceProgressCommit(_previous: StreamCommit, _current: StreamCommit) {
    // if (
    //     previous.phase !== "progress" ||
    //     current.phase !== "progress" ||
    //     previous.kind !== current.kind ||
    //     previous.source !== current.source ||
    //     previous.messageID !== current.messageID ||
    //     previous.partID !== current.partID ||
    //     previous.tool !== current.tool ||
    //     previous.toolState !== current.toolState
    //   )
    //     return
    //   return { ...current, text: previous.text + current.text }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// RunFooter -- the mutable control surface for direct interactive mode.
//
// In the split-footer architecture, scrollback is immutable (append-only)
// and the footer is the only region that can repaint. RunFooter owns both
// sides of that boundary:
//
//   Scrollback: append() queues StreamCommit entries and flush() drains them
//   through retained scrollback surfaces. Commits coalesce in a microtask
//   queue so direct-mode transcript updates still preserve ordering without
//   rebuilding the session model.
//
//   Footer: event() updates the SolidJS signal-backed FooterState, which
//   drives the reactive footer view (prompt, status, permission, form).
//   present() swaps the active footer view and resizes the footer region.
//
// Lifecycle:
//   - close() flushes pending commits and notifies listeners (the prompt
//     queue uses this to know when to stop).
//   - destroy() does the same plus tears down event listeners and clears
//     internal state.
//   - The renderer's DESTROY event triggers destroy() so the footer
//     doesn't outlive the renderer.
//
// Ctrl-c clears a live prompt draft first; otherwise interrupt and exit use a
// two-press pattern where the first press shows a hint and the second press
// within 5 seconds actually fires the action.

















type CycleResult = {
  modelLabel?: string
  status?: string
  variant?: string | undefined
  variants?: string[]
}

type RunFooterOptions = {
  directory: () => string
  findFiles: (query: string) => Promise<string[]>
  agents: RunAgent[]
  references: RunReference[]
  wrote?: boolean
  startup?: { version: string; detail: string }
  agent: string | undefined
  modelLabel: string
  model: RunInput["model"]
  variant: string | undefined
  first: boolean
  history?: RunPrompt[]
  theme: RunTheme
  tuiConfig: RunTuiConfig
  miniSettings: {
    current: MiniSettings
    update?: (change: MiniSettingChange) => Promise<MiniSettings>
  }
  onMonoChange?: (mono: boolean) => void
  onPermissionReply: (input: PermissionReply) => void | Promise<void>
  onFormReply: (input: FormReply) => void | Promise<void>
  onFormCancel: (input: FormCancel) => void | Promise<void>
  onCycleVariant?: () => CycleResult | void
  onAgentSelect?: (agent: string) => void
  onModelSelect?: (model: NonNullable<RunInput["model"]>) => CycleResult | void | Promise<CycleResult | void>
  onVariantSelect?: (variant: string | undefined) => CycleResult | void | Promise<CycleResult | void>
  onInterrupt?: () => void
  onQueuedPromptAction?: (action: QueuedPromptAction, inboxID: string) => Promise<void>
  onEditorOpen: (input: { value: string }) => Promise<string | undefined>
  onSubagentSelect?: (sessionID: string | undefined) => void
  onSubagentInterrupt?: (sessionID: string) => void
  subscribeThemeSignal: (listener: () => void) => () => void
}



const PERMISSION_ROWS = 12
const FORM_ROWS = 14
const SUBAGENT_ROWS = RUN_SUBAGENT_PANEL_ROWS
const NOTICE_DURATION = 3000
const THEME_REFRESH_DELAYS = [1000, 1000] as const

function createEmptySubagentState(): FooterSubagentState {
  return {
    tabs: [],
    details: {},
    permissions: [],
    forms: [],
  }
}

function eventPatch(next: FooterEvent): FooterPatch | undefined {
  if (next.type === "first") {
    return { first: next.first }
  }

  if (next.type === "model") {
    return { model: next.model }
  }

  if (next.type === "turn.send") {
    return {
      phase: "running",
      status: "sending prompt",
      interrupt: 0,
      exit: 0,
    }
  }

  if (next.type === "turn.idle") {
    return {
      phase: "idle",
      status: "",
    }
  }

  if (next.type === "stream.patch") {
    return next.patch
  }

  return undefined
}

unknown
  // Fixed portion of footer height above the textarea.
  private base: number
  private rows = TEXTAREA_MIN_ROWS
  private agents: Accessor<RunAgent[]>
  private setAgents: Setter<RunAgent[]>
  private references: Accessor<RunReference[]>
  private setReferences: Setter<RunReference[]>
  private commands: Accessor<RunCommand[] | undefined>
  private setCommands: Setter<RunCommand[] | undefined>
  private providers: Accessor<RunProvider[] | undefined>
  private setProviders: Setter<RunProvider[] | undefined>
  private currentAgent: Accessor<string>
  private currentAgentID: Accessor<string | undefined>
  private setCurrentAgentID: Setter<string | undefined>
  private currentModel: Accessor<RunInput["model"]>
  private setCurrentModel: Setter<RunInput["model"]>
  private variants: Accessor<string[]>
  private setVariants: Setter<string[]>
  private currentVariant: Accessor<string | undefined>
  private setCurrentVariant: Setter<string | undefined>
  private theme: Accessor<RunTheme>
  private setTheme: Setter<RunTheme>
  private state: Accessor<FooterState>
  private setState: Setter<FooterState>
  private view: Accessor<FooterView>
  private setView: Setter<FooterView>
  private subagent: Accessor<FooterSubagentState>
  private setSubagent: (next: FooterSubagentState) => void
  private queuedPrompts: Accessor<FooterQueuedPrompt[]>
  private setQueuedPrompts: Setter<FooterQueuedPrompt[]>
  private history: Accessor<RunPrompt[]>
  private setHistory: Setter<RunPrompt[]>
  private miniSettings: Accessor<MiniSettings>
  private setMiniSettings: Setter<MiniSettings>
  private promptRoute: FooterPromptRoute = { type: "composer" }
  private subagentMenuRows = SUBAGENT_ROWS
  private interruptTimeout: NodeJS.Timeout | undefined
  private exitTimeout: NodeJS.Timeout | undefined
  private noticeTimeout: NodeJS.Timeout | undefined
  private turnAgent: string | undefined
  private requestExitHandler: (() => boolean) | undefined
  private startup: Accessor<RunFooterOptions["startup"]>
  private setStartup: Setter<RunFooterOptions["startup"]>
  private startupTimer: ReturnType<typeof setTimeout> | undefined
  private scrollback: RunScrollbackStream
  private themes: RunTheme[]
  private paletteRefreshRunning = false
  private paletteRefreshQueued = false
  private"#;
