//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/footer.view.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterAll, expect, test } from "bun:test"
//   import {
//   import { createTestRenderer } from "@opentui/core/testing"
//   import { testRender } from "@opentui/solid"
//   import { createSignal } from "solid-js"
//   import type { FormInfo } from "@romacode/client/promise"
//   import { Keymap } from "../../src/context/keymap"
//   import type { ClipboardContent, ClipboardService } from "../../src/context/clipboard"
//   import {
//   import { RunFooterView } from "../../src/mini/footer.view"
//   import { RunFooter } from "../../src/mini/footer"
//   import { RunEntryContent } from "../../src/mini/scrollback.writer"
//   import { RUN_THEME_FALLBACK, RUN_THEME_FALLBACK_LIGHT, resolveRunTheme, type RunTheme } from "../../src/mini/theme"
//   import { BLOCK_SOFT_SLIDE, SEED_MONO, WORK_SPINNERS } from "../../src/ui/one-cell-motion"
//   import { resolveMiniSettings } from "../../src/mini/runtime.boot"
//   import { applyMiniSettingChange } from "../../src/mini/verbosity"
//   import type {
//   import { selectedCommand } from "../../src/mini/footer.prompt"
//   import { RejectField } from "../../src/mini/footer.permission"
//   import { createTuiResolvedConfig } from "../fixture/tui-runtime"
//   import { tmpdir } from "../fixture/fixture"
//   import { diffImageFixture } from "../fixture/diff-image"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */






















const tuiConfig = createTuiResolvedConfig()
const themeRenderer = await createTestRenderer({})
afterAll(async () => {
  themeRenderer.renderer.destroy()
  await themeRenderer.renderer.closed
})

async function nativeLightTheme() {
  await using tmp = await tmpdir()
  await Bun.write(`${tmp.path}/themes/mini-native-light.json`, JSON.stringify({ light: {} }))
  const previous = process.env.ROMACODE_CONFIG_DIR
  process.env.ROMACODE_CONFIG_DIR = tmp.path
  try {
    return await resolveRunTheme(
      {
        nativeScene: themeRenderer.renderer.nativeScene,
        themeMode: "light",
        getPalette: async (): ReturnType<CliRenderer["getPalette"]> => {
          throw new Error("Palette unavailable")
        },
      } as CliRenderer,
      { name: "mini-native-light" },
    )
  } finally {
    if (previous === undefined) delete process.env.ROMACODE_CONFIG_DIR
    else process.env.ROMACODE_CONFIG_DIR = previous
  }
}

function command(input: { name: string; description: string; source?: "command" | "mcp" | "skill" }) {
  return {
    name: input.name,
    description: input.description,
    source: input.source,
  } satisfies RunCommand
}

function model(input: {
  id: string
  name: string
  status?: "active" | "deprecated"
  cost?: number
  variants?: Record<string, Record<string, never>>
}) {
  return {
    name: input.name,
    cost: {
      input: input.cost ?? 1,
    },
    status: input.status ?? "active",
    variants: input.variants,
  } satisfies RunProvider["models"][string]
}

function provider() {
  return {
    id: "romacode",
    name: "romacode",
    models: {
      "gpt-5": model({ id: "gpt-5", name: "GPT-5", variants: { high: {}, minimal: {} } }),
      "gpt-free": model({ id: "gpt-free", name: "GPT Free", cost: 0 }),
      old: model({ id: "old", name: "Old Model", status: "deprecated" }),
    },
  } satisfies RunProvider
}

function subagent(input: {
  sessionID: string
  label: string
  description: string
  status?: FooterSubagentTab["status"]
}) {
  return {
    sessionID: input.sessionID,
    label: input.label,
    description: input.description,
    status: input.status ?? "running",
  } satisfies FooterSubagentTab
}

function footerState(input: Partial<FooterState> = {}) {
  return createSignal<FooterState>({
    phase: "idle",
    status: "",
    notice: "",
    model: "gpt-5",
    usage: undefined,
    first: false,
    interrupt: 0,
    exit: 0,
    ...input,
  })
}

async function renderFooter(
  input: {
    tuiConfig?: RunTuiConfig
    commands?: RunCommand[]
    theme?: () => RunTheme
    providers?: RunProvider[]
    agents?: RunAgent[]
    currentAgent?: string
    currentModel?: RunInput["model"]
    currentVariant?: string
    subagents?: FooterSubagentState
    width?: number
    height?: number
    state?: Partial<FooterState>
    onCycle?: () => void
    onSubmit?: (prompt: RunPrompt) => boolean | Promise<boolean>
    clipboard?: Pick<ClipboardService, "read">
    history?: RunPrompt[]
    view?: FooterView
    onFormReply?: (input: unknown) => void
    miniSettings?: MiniSettings
    mono?: boolean
    onStatus?: (status: string) => void
    onMiniSettingChange?: (change: MiniSettingChange) => void
    queuedPrompts?: FooterQueuedPrompt[]
    onQueuedPromptAction?: (action: QueuedPromptAction, inboxID: string) => Promise<void>
  } = {},
) {
  const [view, setView] = createSignal<FooterView>(input.view ?? { type: "prompt" })
  const [subagents] = createSignal<FooterSubagentState>(
    input.subagents ?? { tabs: [], details: {}, permissions: [], forms: [] },
  )
  const [state, setState] = footerState(input.state)
  const [queuedPrompts, setQueuedPrompts] = createSignal(input.queuedPrompts ?? [])
  const config = { ...(input.tuiConfig ?? tuiConfig), animations: input.tuiConfig?.animations ?? false }
  const [miniSettings, setMiniSettings] = createSignal<MiniSettings>(input.miniSettings ?? resolveMiniSettings())
  function Harness() {
    return (
      <Keymap.Provider config={config}>
        <RunFooterView
          directory={() => "/tmp"}
          findFiles={async () => []}
          agents={() => input.agents ?? []}
          references={() => []}
          commands={() => input.commands ?? []}
          providers={() => input.providers}
          currentAgent={() => input.currentAgent ?? "Build"}
          currentAgentID={() => input.currentAgent?.toLowerCase() ?? "build"}
          currentModel={() => input.currentModel}
          variants={() => []}
          currentVariant={() => input.currentVariant}
          state={state}
          view={view}
          subagent={subagents}
          queuedPrompts={queuedPrompts}
          theme={input.theme ?? (() => RUN_THEME_FALLBACK)}
          tuiConfig={config}
          mono={input.mono ?? false}
          miniSettings={miniSettings}
          onSubmit={input.onSubmit ?? (() => true)}
          clipboard={input.clipboard}
          history={() => input.history ?? []}
          onPermissionReply={() => {}}
          onFormReply={(value) => input.onFormReply?.(value)}
          onFormCancel={() => {}}
          onCycle={input.onCycle ?? (() => {})}
          onInterrupt={() => false}
          onQueuedPromptAction={input.onQueuedPromptAction}
          onEditorOpen={async () => undefined}
          onInputClear={() => {}}
          onExit={() => {}}
          onAgentSelect={() => {}}
          onModelSelect={() => {}}
          onVariantSelect={() => {}}
          onRows={() => {}}
          onLayout={() => {}}
          onStatus={(status) => input.onStatus?.(status)}
          onMiniSettingChange={(change) => input.onMiniSettingChange?.(change)}
        />
      </Keymap.Provider>
    )
  }

  const app = await testRender(
    () => (
      <box width={input.width ?? 100} height={input.height ?? 8}>
        <Harness />
      </box>
    ),
    { width: input.width ?? 100, height: input.height ?? 8, kittyKeyboard: true, exitOnCtrlC: fa"#;
