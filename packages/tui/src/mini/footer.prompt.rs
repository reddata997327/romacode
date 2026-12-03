//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/footer.prompt.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { useRenderer, useTerminalDimensions } from "@opentui/solid"
//   import { deleteCells, normalizePromptContent } from "../prompt/content"
//   import { deduplicatePromptImages, promptAttachmentLabel } from "../prompt/attachment"
//   import { resolvePastedAttachments } from "../component/prompt/local-attachment"
//   import { createTuiClipboard, type OwnedClipboardService } from "../clipboard"
//   import type { ClipboardService } from "../context/clipboard"
//   import fuzzysort from "fuzzysort"
//   import path from "path"
//   import { pathToFileURL } from "node:url"
//   import {
//   import { stringWidth } from "../util/string-width"
//   import { errorMessage } from "../util/error"
//   import {
//   import { parseFileLineRange, parseSlashHead, stripFileLineRange } from "../prompt/parse"
//   import { Keymap } from "../context/keymap"
//   import { realignEditorPromptParts, resolveEditorSlashValue } from "./prompt.editor"
//   import { FOOTER_COMPACT_WIDTH, FOOTER_MENU_ROWS, createFooterMenuState, type RunFooterMenuItem } from "./footer.menu"
//   import type { RunFooterTheme } from "./theme"
//   import type {
//   import { EmptyBorder } from "../ui/border"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const TEXTAREA_MIN_ROWS: i64 = 1;
pub const PROMPT_MAX_ROWS_SOURCE: &str = r#"TEXTAREA_MAX_ROWS + AUTOCOMPLETE_ROWS"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn footerPromptLayout(_height: f64, _lines___TEXTAREA_MIN_ROWS: String, _options___0: String, _statusRows___1: String, _images___false: String) {
    // const padding = height >= PROMPT_MAX_ROWS + 4 ? 1 : 0
    //   // Reserve status and, where possible, one transcript row.
    //   const available = Math.max(1, height - 1 - statusRows - padding * 2)
    //   const preview = images && options === 0 ? Math.min(4, available - Math.min(TEXTAREA_MAX_ROWS, Math.max(1, lines))) : 0
    //   const imageRows = preview >= 3 ? preview : 0
    //   const textarea = Math.max(1, Math.min(TEXTAREA_MAX_ROWS, available - imageRows - (options > 0 ? 1 : 0)))
    //   const rows = Math.min(textarea, Math.max(1, lines))
    //   const menu = options > 0 ? Math.max(1, Math.min(AUTOCOMPLETE_ROWS, options, available - rows)) : 0
    //   return { padding, textarea, menu, images: imageRows, rows: rows + menu + imageRows }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptState {
    pub placeholder: String /* Accessor<StyledText | string> */,
    pub shell: String /* Accessor<boolean> */,
    pub visible: String /* Accessor<boolean> */,
    pub options: String /* Accessor<PromptOption[]> */,
    pub selected: String /* Accessor<number> */,
    pub offset: String /* Accessor<number> */,
    pub rows: String /* Accessor<number> */,
    pub images: String /* Accessor<ReadonlyArray<{ uri: string }>> */,
    pub layout: String /* Accessor<ReturnType<typeof footerPromptLayout>> */,
    pub requestExit: String /* () => boolean */,
    pub onSubmit: String /* () => void */,
    pub submitText: String /* (text: string) => void */,
    pub openEditor: String /* (input?: { value?: string }) => Promise<void> */,
    pub onKeyDown: String /* (event: KeyEvent) => void */,
    pub onPaste: String /* (event: PasteEvent) => Promise<void> */,
    pub onContentChange: String /* () => void */,
    pub onSizeChange: String /* () => void */,
    pub current: String /* () => RunPrompt */,
    pub replacePrompt: String /* (prompt: RunPrompt, cursor?: number) => void */,
    pub bind: String /* (area?: TextareaRenderable) => void */,
}
pub fn selectedCommand(_text: String, _command: String /* RunPrompt["command"] */) {
    // if (!command) {
    //     return
    //   }
    //
    //   const head = parseSlashHead(text)
    //   if (!head || head.name !== command.name) {
    //     return
    //   }
    //
    //   return {
    //     name: command.name,
    //     arguments: head.arguments,
    //     ...(command.source ? { source: command.source } : {}),
    //   }
}
pub fn RunPromptBody(_props______theme________RunFooterTheme___background________ColorInput___rail________ColorInput___mono__boolean___cursorStyle__RunTuiConfig__cursor_____placeholder________StyledText___string___onSubmit________void___onKeyDown___event__KeyEvent_____void___onPaste___event__PasteEvent_____Promise_void____images__Accessor_ReadonlyArray___uri__string_______layout__Accessor_ReturnType_typeof_footerPromptLayout_____onContentChange________void___onSizeChange________void___bind___area___TextareaRenderable_____void__: String) {
    // const renderer = useRenderer()
    //   let area: TextareaRenderable | undefined
    //   let pasteTick: ReturnType<typeof setTimeout> | undefined
    //
    //   const refreshPasteLayout = () => {
    //     if (pasteTick) {
    //       clearTimeout(pasteTick)
    //     }
    //
    //     pasteTick = setTimeout(() => {
    //       pasteTick = undefined
    //       if (!area || area.isDestroyed) {
    //         return
    //       }
    //
    //       // Paste can leave the textarea layout stale until the next edit.
    //       area.invalidateIntrinsicSize()
    //       renderer.requestRender()
    //       void renderer
    //         .idle()
    //         .then(() => {
    //           if (!area || area.isDestroyed) {
    //             return
    //           }
    //
    //           props.onContentChange()
    //         })
    //         .catch(() => {})
    //     }, 0)
    //   }
    //
    //   onMount(() => {
    //     props.bind(area)
    //   })
    //
    //   onCleanup(() => {
    //     if (pasteTick) {
    //       clearTimeout(pasteTick)
    //     }
    //     props.bind(undefined)
    //   })
    //
    //   return (
    //     <box width="100%" paddingTop={props.layout().padding} paddingBottom={props.layout().padding}>
    //       <box
    //         border={["left"]}
    //         borderColor={props.rail()}
    //         customBorderChars={{ ...EmptyBorder, vertical: props.mono ? "|" : "┃" }}
    //         paddingLeft={1}
    //         paddingRight={2}
    //         onSizeChange={props.onSizeChange}
    //       >
    //         <Show when={props.layout().images > 0}>
    //           <box width="100%" height={props.layout().images} flexDirection="row" gap={1}>
    //             <For
    //               each={props
    //                 .images()
    //                 .slice(0, 3)
    //                 .map((image) => image.uri)}
    //             >
    // // ... (truncated 52 lines)
}
// Original TypeScript signature (returns PromptState).
pub fn createPromptState(_input: PromptInput) {
    // const renderer = useRenderer()
    //   const term = useTerminalDimensions()
    //   const [lines, setLines] = createSignal(TEXTAREA_MIN_ROWS)
    //   const [statusRows, setStatusRows] = createSignal(1)
    //   const [shell, setShell] = createSignal(false)
    //   const placeholder = createMemo(() => {
    //     if (shell()) {
    //       return new StyledText([fg(input.theme().muted)('Run a command… "git status"')])
    //     }
    //
    //     if (!input.state().first) {
    //       return ""
    //     }
    //
    //     return new StyledText([
    //       fg(input.theme().muted)(`Ask anything, / for commands, @ for context${input.mono() ? "..." : "…"}`),
    //     ])
    //   })
    //
    //   let history = createPromptHistory(input.history?.())
    //   createEffect(() => {
    //     history = createPromptHistory(input.history?.())
    //   })
    //   let draft: RunPrompt = { text: "", parts: [] }
    //   let draftCursor = 0
    //   let stash: RunPrompt = { text: "", parts: [] }
    //   let area: TextareaRenderable | undefined
    //   const measure = (text: string) => measureEditText(text, { widthMethod: renderer.widthMethod })
    //   let tick = false
    //   let prev = input.view()
    //   let type = 0
    //   let parts: Mention[] = []
    //   let marks = new Map<number, number>()
    //   const [draftParts, setDraftParts] = createSignal<RunPromptPart[]>([])
    //   const attachments = createMemo(() =>
    //     draftParts().flatMap((part) =>
    //       part.type === "file"
    //         ? [
    //             {
    //               uri: part.url,
    //               name: part.filename,
    //               description: part.description,
    //               mention: part.source?.text
    //                 ? { start: part.source.text.start, end: part.source.text.end, text: part.source.text.value }
    //                 : undefined,
    //             },
    //           ]
    //         : [],
    //     ),
    //   )
    //   const images = createMemo(() =>
    //     (deduplicatePromptImages(attachments()) ?? []).filter((file) => file.uri.startsWith("data:image/")),
    //   )
    //   let clipboard: OwnedClipboardService | undefined
    //   let pasteQueue: Promise<void> | undefined
    //   let applyingPaste = false
    //   let disposed = false
    //   let revision = 0
    //
    //   const [mode, setMode] = createSignal<MenuMode>(false)
    // // ... (truncated 1133 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Prompt composer and its state machine for direct interactive mode.
//
// createPromptState() wires keymap command layers, history navigation, and
// `@` autocomplete for files, subagents, and project references.
// It produces a PromptState that RunPromptBody renders as a slim single-line
// composer while the footer view renders any active menus below it.
/** @jsxImportSource @opentui/solid */





















const AUTOCOMPLETE_ROWS = FOOTER_MENU_ROWS

const TEXTAREA_MAX_ROWS = 6


type Mention = Extract<RunPromptPart, { type: "file" | "agent" | "skill" }>

type Auto = RunFooterMenuItem & {
  kind: "mention"
  value: string
  part: Mention
  directory?: boolean
}

type SlashOption = RunFooterMenuItem & {
  kind: "slash"
  name: string
  action?: "editor" | "settings"
}

type PromptOption = Auto | SlashOption

type MenuMode = false | "mention" | "slash"

type PromptInput = {
  directory: Accessor<string>
  findFiles: (query: string) => Promise<string[]>
  agents: Accessor<RunAgent[]>
  references: Accessor<RunReference[]>
  commands: Accessor<RunCommand[] | undefined>
  state: Accessor<FooterState>
  view: Accessor<string>
  prompt: Accessor<boolean>
  width: Accessor<number>
  statusRows: Accessor<number>
  theme: Accessor<RunFooterTheme>
  mono: Accessor<boolean>
  imagePreview?: boolean
  clipboard?: Pick<ClipboardService, "read">
  history?: Accessor<RunPrompt[]>
  queuedPrompts: Accessor<FooterQueuedPrompt[]>
  onQueuedPromptSteer: (inboxID: string) => Promise<boolean>
  onSubmit: (input: RunPrompt) => boolean | Promise<boolean>
  onCycle: () => void
  onInterrupt: () => boolean
  onEditorOpen: (input: { value: string }) => Promise<string | undefined>
  onInputClear: () => void
  onExitRequest?: () => boolean
  onExit: () => void
  onSettings: () => void
  onRows: (rows: number) => void
  onStatus: (text: string) => void
}

function emptyPrompt(shell: boolean): RunPrompt {
  return shell ? { text: "", parts: [], mode: "shell" } : { text: "", parts: [] }
}

function parseSlashCommand(text: string, commands: RunCommand[] | undefined) {
  const head = parseSlashHead(text)
  if (!head || head.name.length === 0) {
    return { type: "none" as const }
  }

  if (!commands) {
    return { type: "pending" as const }
  }

  const item = commands.find((entry) => entry.name === head.name)
  if (!item) {
    return { type: "none" as const }
  }

  return {
    type: "command" as const,
    command: { name: head.name, arguments: head.arguments, ...(item.source ? { source: item.source } : {}) },
  }
}"#;
