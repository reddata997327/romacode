//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/prompt/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { createEffect, createMemo, onMount, createSignal, onCleanup, on, Show, Switch, Match, For } from "solid-js"
//   import path from "path"
//   import { useLocal } from "../../context/local"
//   import { useTheme, useThemes } from "../../context/theme"
//   import { tint } from "../../theme/color"
//   import { createAnimatable, tween } from "../../ui/animation"
//   import { EmptyBorder, SplitBorder } from "../../ui/border"
//   import { useTuiPaths, useTuiTerminalEnvironment } from "../../context/runtime"
//   import { useClipboard } from "../../context/clipboard"
//   import { Spinner } from "../spinner"
//   import { useClient } from "../../context/client"
//   import { useRoute } from "../../context/route"
//   import { usePromptRef } from "../../context/prompt"
//   import { useSessionTabs } from "../../context/session-tabs"
//   import { useEvent } from "../../context/event"
//   import { editorSelectionKey, useEditorContext, type EditorSelection } from "../../context/editor"
//   import { normalizePromptContent, openEditor } from "../../editor"
//   import { useExit } from "../../context/exit"
//   import { expandPromptInputPastedText, realignPromptInputMentions } from "../../prompt/mention"
//   import { parseSlashHead } from "../../prompt/parse"
//   import { createStore, produce, unwrap } from "solid-js/store"
//   import { emptyPrompt, usePromptHistory, type ChipData, type PromptInfo, type PromptPartRef } from "../../prompt/history"
//   import { appendToSessionPrompt, registerComposer, saveDraft, takeDraft } from "./draft-stash"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptProps {
    pub sessionID: Option<String>,
    pub visible: Option<bool>,
    pub disabled: Option<bool>,
    pub muted: Option<bool>,
    pub onSubmit: Option<String /* () => void */>,
    pub onEmptySubmit: Option<String /* () => boolean | Promise<boolean> */>,
    pub ref: Option<String /* (ref: PromptRef | undefined) => void */>,
    pub placeholders: Option<String /* { */>,
    pub normal: Option<Vec<String>>,
    pub shell: Option<Vec<String>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptRef {
    pub focused: bool,
    pub current: PromptInfo,
    pub mode: String /* "normal" | "shell" */,
}
pub fn PromptInterruptStatus(_props______armed__boolean___animations___boolean___text__RGBA___subdued__RGBA___warning__RGBA___flash___RGBA__: String) {
    // const ignition = createAnimatable(
    //     { level: 0 },
    //     { enabled: () => props.animations ?? false, transition: tween({ duration: 0.22 }) },
    //   )
    //   createEffect(
    //     on(
    //       () => props.armed,
    //       (armed) => {
    //         if (!armed || !props.animations) return ignition.jump({ level: 0 })
    //         ignition.jump({ level: 0.75 })
    //         ignition.animate({ level: 0 })
    //       },
    //       { defer: true },
    //     ),
    //   )
    //   const armedColor = createMemo(() => {
    //     const level = ignition.value().level
    //     if (level === 0 || !props.flash) return props.warning
    //     return tint(props.warning, props.flash, level)
    //   })
    //
    //   return (
    //     <text fg={props.armed ? armedColor() : props.text} wrapMode="none" truncate flexShrink={1}>
    //       esc{" "}
    //       <span style={{ fg: props.armed ? armedColor() : props.subdued }}>
    //         {props.armed ? "again to interrupt" : "interrupt"}
    //       </span>
    //     </text>
    //   )
}
pub fn Prompt(_props: PromptProps) {
    // let input: TextareaRenderable
    //   let anchor: BoxRenderable
    //   const [inputTarget, setInputTarget] = createSignal<TextareaRenderable | undefined>()
    //
    //   const enabled = useInteractivity()
    //   const disabled = () => props.disabled || !enabled()
    //   const leader = Keymap.useLeaderActive()
    //   const muted = () => leader() || props.muted
    //   const local = useLocal()
    //   const paths = useTuiPaths()
    //   const terminalEnvironment = useTuiTerminalEnvironment()
    //   const clipboard = useClipboard()
    //   const client = useClient()
    //   const editor = useEditorContext()
    //   const route = useRoute()
    //   const promptRef = usePromptRef()
    //   const sessionTabs = useSessionTabs()
    //   const data = useData()
    //   const directoryRecents = useDirectoryRecents()
    //   const keymapCommands = Keymap.useCommands()
    //   const currentLocation = useLocation()
    //   const args = useArgs()
    //   const config = useConfig().data
    //   const cursorStyle = useCursorStyle()
    //   const dialog = useDialog()
    //   const toast = useToast()
    //   const status = createMemo(() => data.session.status(props.sessionID ?? ""))
    //   const stash = usePromptStash()
    //   const keymap = Keymap.use()
    //   const renderer = useRenderer()
    //   const measure = (text: string) => measureEditText(text, { widthMethod: renderer.widthMethod })
    //   const exit = useExit()
    //   const dimensions = useTerminalDimensions()
    //   const theme = useTheme()
    //   const newDesigns = useNewDesigns()
    //   const { currentSyntax: syntax } = useThemes()
    //   const animationsEnabled = createMemo(() => config.animations ?? true)
    //   const list = createMemo(() => props.placeholders?.normal ?? [])
    //   const shell = createMemo(() => props.placeholders?.shell ?? [])
    //   const fileContextEnabled = createMemo(() => config.prompt?.editor ?? true)
    //   const [dismissedEditorSelectionKey, setDismissedEditorSelectionKey] = createSignal<string>()
    //   const editorContext = createMemo(() => {
    //     const selection = fileContextEnabled() ? editor.selection() : undefined
    //     if (!selection) return
    //     return editorSelectionKey(selection) === dismissedEditorSelectionKey() ? undefined : selection
    //   })
    //   const editorPath = createMemo(() => editorContext()?.filePath)
    //   const editorSelectionLabel = createMemo(() => {
    //     const ranges = editorContext()?.ranges
    //     if (!ranges) return
    //     const first = ranges.find(hasEditorRangeSelection) ?? ranges[0]
    //     if (!first) return
    //     return [getEditorRangeLabel(first), ranges.length > 1 ? `+${ranges.length - 1}` : undefined]
    //       .filter(Boolean)
    //       .join(" ")
    //   })
    //   const editorFileLabel = createMemo(() => {
    //     const value = editorPath()
    //     if (!value) return
    //     const filename = path.basename(value)
    // // ... (truncated 266 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DRAFT_RETENTION_MIN_CHARS = 20
const revealedPromptMetadata = new WeakSet<object>()

function randomIndex(count: number) {
  if (count <= 0) return 0
  return Math.floor(Math.random() * count)
}



function hasEditorRangeSelection(selection: EditorSelection["ranges"][number]) {
  return (
    selection.selection.start.line !== selection.selection.end.line ||
    selection.selection.start.character !== selection.selection.end.character
  )
}

function getEditorRangeLabel(selection: EditorSelection["ranges"][number]) {
  if (!hasEditorRangeSelection(selection)) return
  if (selection.selection.start.line === selection.selection.end.line) return `#${selection.selection.start.line}`
  return `#${selection.selection.start.line}-${selection.selection.end.line}`
}

function formatEditorContext(selection: EditorSelection) {
  const selected = selection.ranges.filter(hasEditorRangeSelection)
  if (selected.length === 0)
    return `<system-update>Note: The user opened the file "${selection.filePath}". This may or may not be relevant to the current task.</system-update>\n`

  const ranges = selected.map((range, index) => {
    const prefix = selected.length > 1 ? `Selection ${index + 1}: ` : ""
    return `Note: The user selected ${prefix}${getEditorRangeLabel(range)} from "${selection.filePath}". \`\`\`${range.text}\`\`\`\n\n`
  })

  return `<system-update>${ranges.join("\n")} This may or may not be relevant to the current task.</system-update>\n`
}

function argumentSlash(input: string, commands: readonly KeymapCommand[]) {
  const head = parseSlashHead(input, /\s/)
  if (!head) return
  const command = commands.find(
    (command) =>
      command.slash?.arguments &&
      (command.slash.name === head.name || command.slash.aliases?.includes(head.name) === true),
  )
  if (!command) return
  return { command, input: head.arguments }
}

base64,${content.data}`,
              })
              return
            }
            if (content?.mime === "text/plain") {
              await pasteInputText(content.data, changed)
            }
          })
        },
      },
      {
        title: "View image attachments",
        name: "prompt.images.view",
        category: "Prompt",
        enabled: imageAttachments().length > 0,
        run: () => openImagePreview(0),
      },
      {
        title: "Interrupt session",
        name: "session.interrupt",
        category: "Session",
        palette: undefined,
        enabled: status() === "running",
        run: () => {
          if (auto()?.visible) return
          if (!input.focused) return
          // TODO: this should be its own command
          if (store.mode === "shell") {
            setStore("mode", "normal")
            return
          }
          if (!props.sessionID) return

          setStore("interrupt", store.interrupt + 1)

          setTimeout(() => {
            setStore("interrupt", 0)
          }, 5000)

          if (store.interrupt >= 2) {
            void interrupt(props.sessionID).catch((error) =>
              toast.show({ message: errorMessage(error), variant: "error", duration: 5000 }),
            )
            setStore("interrupt", 0)
          }
          dialog.clear()
        },
      },
      {
        title: "Background blocking tools",
        name: "session.background",
        category: "Session",
        palette: undefined,
        enabled: status() === "running",
        run: () => {
          if (auto()?.visible) return
          if (!input.focused) return
          if (!props.sessionID) return

          void client.api.session.background({
            sessionID: props.sessionID,
          })
          dialog.clear()
        },
      },
      {
        title: "Open editor",
        category: "Session",
        name: "prompt.editor",
        slash: { name: "editor" },
        run: async () => {
          dialog.clear()

          const editorPrompt = expandPromptInputPastedText(store.prompt, store.prompt.pasted, renderer.widthMethod)
          const value = editorPrompt.text
          const content = await openEditor({
            renderer,
            value,
            cwd:
              (data.location.info()?.project.directory === "/" ? undefined : data.location.info()?.project.directory) ||
              data.location.default().directory ||
              paths.cwd,
          }).catch((error) => {
            toast.show({ title: "Failed to open editor", message: errorMessage(error), variant: "error" })
          })
          if (!content) return
          const normalized = normalizePromptContent(content)

          input.setText(normalized)

          setStore("prompt", {
            ...realignPromptInputMentions(normalized, editorPrompt, renderer.widthMethod),
            pasted: [],
          })
          restoreExtmarksFromPrompt(store.prompt)
          input.cursorOffset = measure(normalized)
        },
      },
      {
        title: "Skills",
        name: "prompt.skills",
        category: "Prompt",
        slash: { name: "skills" },
        run: () => {
          dialog.replace(() => (
            <DialogSkill
              location={currentLocation.ref}
              onSelect={(skill) => {
                if (store.prompt.skills?.some((item) => item.id === skill)) return
                const text = `@${skill}`
                const start = input.cursorOffset
                const end = start + measure(text)
                input.insertText(text + " ")
                const part = { id: Skill.ID.make(skill), mention: { start, end, text } }
                const extmarkId = input.extmarks.create({
                  start,
                  end,
                  virtual: true,
                  styleId: skillStyleId,
                  typeId: promptPartTypeId,
                  data: { skill: part } satisfies ChipData,
                })
                setStore(
                  produce((draft) => {
                    draft.prompt.text = input.plainText
                    const skills = "#;
