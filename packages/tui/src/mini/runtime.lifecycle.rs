//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/runtime.lifecycle.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import {
//   import { isFallbackTitle } from "@romacode/util/session-title-fallback"
//   import { setTerminalTitle } from "../util/renderer"
//   import { monoSnapshot } from "./mono"
//   import { entrySplash, exitSplash } from "./splash"
//   import { resolveRunTheme } from "./theme"
//   import type {
//   import { resolveMiniSettings } from "./runtime.boot"
//   import { formatModelLabel } from "./variant.shared"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LifecycleInput {
    pub host: MiniHost,
    pub getDirectory: String /* () => string */,
    pub findFiles: String /* (query: string) => Promise<string[]> */,
    pub agents: Vec<RunAgent>,
    pub references: Vec<RunReference>,
    pub sessionID: String,
    pub sessionTitle: Option<String>,
    pub getSessionID: Option<String /* () => string */>,
    pub first: bool,
    pub history: Vec<RunPrompt>,
    pub agent: String,
    pub model: String /* RunInput["model"] */,
    pub variant: String,
    pub tuiConfig: String /* RunTuiConfig | Promise<RunTuiConfig> */,
    pub onMiniSettingChange: Option<String /* (change: MiniSettingChange) => Promise<MiniSettings> */>,
    pub onFormReply: String /* (input: FormReply) => void | Promise<void> */,
    pub onFormCancel: String /* (input: FormCancel) => void | Promise<void> */,
    pub onCycleVariant: Option<String /* () => CycleResult | void */>,
    pub onAgentSelect: Option<String /* (agent: string) => void */>,
    pub onModelSelect: Option<String /* (model: NonNullable<RunInput["model"]>) => CycleResult | void | Promise<CycleResult | void> */>,
    pub onVariantSelect: Option<String /* (variant: string | undefined) => CycleResult | void | Promise<CycleResult | void> */>,
    pub onInterrupt: Option<String /* () => void */>,
    pub onQueuedPromptAction: Option<String /* (action: QueuedPromptAction, inboxID: string) => Promise<void> */>,
    pub onSubagentSelect: Option<String /* (sessionID: string | undefined) => void */>,
    pub onSubagentInterrupt: Option<String /* (sessionID: string) => void */>,
}
pub type Lifecycle = String /* {
  footer: FooterApi
  onResize(fn: () => void): () => void
  refreshTheme(): void
  setTitle(title?: string): void
  resetForReplay(): Promise<void>
  close(input: { showExit: boolean */; // original: type Lifecycle = {
  footer: FooterApi
  onResize(fn: () => void): () => void
  refreshTheme(): void
  setTitle(title?: string): void
  resetForReplay(): Promise<void>
  close(input: { showExit: boolean
// Original TypeScript signature (async in the original, returns Promise<Lifecycle>).
pub fn createRuntimeLifecycle(_input: LifecycleInput) {
    // const footerTask = import("./footer")
    //   const tuiConfig = await input.tuiConfig
    //   const miniSettings = resolveMiniSettings(tuiConfig)
    //   const mono = miniSettings.mono
    //   const renderer = await createCliRenderer({
    //     stdin: input.host.terminal.stdin,
    //     targetFps: 30,
    //     maxFps: 60,
    //     useMouse: false,
    //     autoFocus: false,
    //     openConsoleOnError:
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Lifecycle management for the split-footer renderer.
//
// Creates the RomaTui CliRenderer in split-footer mode, resolves the theme
// from the terminal palette, writes the entry splash to scrollback, and
// constructs the RunFooter. Returns a Lifecycle handle whose close() writes
// the exit splash and tears everything down in the right order:
// footer.close → footer.destroy → renderer shutdown.
//
// Also wires SIGINT so Ctrl-c clears a live prompt draft first, then falls
// back to the usual two-press exit sequence through RunFooter.requestExit().










const FOOTER_HEIGHT = 4

type SplashState = {
  entry: boolean
  exit: boolean
}

type CycleResult = {
  modelLabel?: string
  status?: string
  variant?: string | undefined
  variants?: string[]
}

 sessionTitle?: string; sessionID?: string; history?: RunPrompt[] }): Promise<void>
}

// Gracefully tears down the renderer. Order matters: switch external output
// back to passthrough before leaving split-footer mode, so pending stdout
// doesn't get captured into the now-dead scrollback pipeline. closed rejects
// when the terminal is gone or the final flush times out; nothing is left to
// restore.
async function shutdown(renderer: CliRenderer): Promise<void> {
  if (renderer.isDestroyed) {
    return renderer.closed.catch(() => {})
  }

  if (renderer.externalOutputMode === "capture-stdout") {
    renderer.externalOutputMode = "passthrough"
  }

  if (renderer.screenMode === "split-footer") {
    renderer.screenMode = "main-screen"
  }

  if (!renderer.isDestroyed) {
    renderer.destroy()
  }
  await renderer.closed.catch(() => {})
}

function splashTitle(title: string | undefined, history: RunPrompt[]) {
  if (title && !isFallbackTitle(title)) return title
  return history.find((item) => item.text.trim().length > 0)?.text ?? title
}

function directoryLabel(directory: string, home: string) {
  const resolved = path.resolve(directory)
  const display =
    resolved === home ? "~" : resolved.startsWith(`${home}${path.sep}`) ? resolved.replace(home, "~") : resolved
  return display.replaceAll("\\", "/")
}

function queueSplash(
  renderer: Pick<CliRenderer, "writeToScrollback" | "requestRender">,
  state: SplashState,
  phase: keyof SplashState,
  write: ScrollbackWriter | undefined,
): boolean {
  if (state[phase]) {
    return false
  }

  if (!write) {
    return false
  }

  state[phase] = true
  renderer.writeToScrollback(write)
  renderer.requestRender()
  return true
}

// Boots the split-footer renderer and constructs the RunFooter.
//
// The renderer starts in split-footer mode with captured stdout so that
// scrollback commits and footer repaints happen in the same frame. After
// the entry splash, RunFooter takes over the footer region.
alse,
    exitOnCtrlC: false,
    useKittyKeyboard: mono
      ? { disambiguate: false, alternateKeys: false, events: false, allKeysAsEscapes: false, reportText: false }
      : { events: input.host.platform === "win32" },
    screenMode: "split-footer",
    footerHeight: FOOTER_HEIGHT,
    externalOutputMode: "capture-stdout",
    consoleMode: "disabled",
    clearOnShutdown: false,
  })
  if (mono) renderer.on(CliRenderEvents.EXTERNAL_OUTPUT, monoSnapshot)
  const setTitle = (title?: string) => {
    if (input.host.platform !== "linux") return
    if (!title || isFallbackTitle(title)) return setTerminalTitle(renderer, "Romacode")
    setTerminalTitle(renderer, `OC | ${title.length > 40 ? title.slice(0, 37) + "…" : title}`)
  }
  setTitle(input.sessionTitle)
  const theme = await resolveRunTheme(renderer, tuiConfig.theme, mono)
  renderer.setBackgroundColor(theme.background)
  const state: SplashState = {
    entry: false,
    exit: false,
  }
  const startup =
    miniSettings.splash === "show" && !mono && tuiConfig.animations !== false
      ? { version: input.host.version, detail: directoryLabel(input.getDirectory(), input.host.paths.home) }
      : undefined
  queueSplash(
    renderer,
    state,
    "entry",
    miniSettings.splash === "show" && !startup
      ? entrySplash({
          version: input.host.version,
          theme: theme.splash,
          detail: directoryLabel(input.getDirectory(), input.host.paths.home),
          mono,
        })
      : undefined,
  )
  await renderer.idle().catch(() => {})
  if (mono) renderer.off(CliRenderEvents.EXTERNAL_OUTPUT, monoSnapshot)

  const { RunFooter } = await footerTask
  let closed = false
  let sigintRegistered = false
  let detachSigintListener: (() => void) | undefined

  const footer = new RunFooter(renderer, {
    directory: input.getDirectory,
    findFiles: input.findFiles,
    agents: input.agents,
    references: input.references,
    agent: input.agent,
    modelLabel: input.model ? formatModelLabel(input.model, input.variant) : "Default model",
    model: input.model,
    variant: input.variant,
    first: input.first,
    history: input.history,
    theme,
    // The transcript always starts one row below the terminal's prior output,
    // even when the entry splash itself is hidden.
    wrote: true,
    startup,
    tuiConfig,
    miniSettings: {
      current: miniSettings,
      update: input.onMiniSettingChange,
    },
    onMonoChange: (mono) => {
      if (mono) {
        renderer.disableKittyKeyboard()
        return
      }
      renderer.enableKittyKeyboard(buildKittyKeyboardFlags({ events: input.host.platform === "win32" }))
    },
    onPermissionReply: input.onPermissionReply,
    onFormReply: input.onFormReply,
    onFormCancel: input.onFormCancel,
    onCycleVariant: input.onCycleVariant,
    onAgentSelect: input.onAgentSelect,
    onModelSelect: input.onModelSelect,
    onVariantSelect: input.onVariantSelect,
    onInterrupt: input.onInterrupt,
    onQueuedPromptAction: input.onQueuedPromptAction,
    onEditorOpen: async ({ value }) => {
      if (closed || renderer.isDestroyed) {
        return
      }

      await renderer.idle().catch(() => {})
      detachSigint()
      const detachIgnore = inp"#;
