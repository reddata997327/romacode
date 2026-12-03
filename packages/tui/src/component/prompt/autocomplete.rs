//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/prompt/autocomplete.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { pathToFileURL } from "node:url"
//   import fuzzysort from "fuzzysort"
//   import path from "path"
//   import { firstBy } from "remeda"
//   import {
//   import { createStore } from "solid-js/store"
//   import { useEditorContext } from "../../context/editor"
//   import { useClient } from "../../context/client"
//   import { useData } from "../../context/data"
//   import { getScrollAcceleration } from "../../util/scroll"
//   import { useTuiPaths } from "../../context/runtime"
//   import { useConfig, useNewDesigns } from "../../config"
//   import { useLocation } from "../../context/location"
//   import { useTheme } from "../../context/theme"
//   import { SplitBorder } from "../../ui/border"
//   import { useRenderer, useTerminalDimensions } from "@romatui/solid"
//   import { Locale } from "../../util/locale"
//   import type { ChipData, PromptInfo, PromptPartRef } from "../../prompt/history"
//   import { useFrecency } from "../../prompt/frecency"
//   import { deleteCells } from "../../prompt/content"
//   import { Keymap, type KeymapCommand } from "../../context/keymap"
//   import { mentionTriggerIndex, slashTriggerIndex } from "../../prompt/display"
//   import type { FileSystemEntry } from "@romacode/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AutocompleteRef {
    pub onInput: String /* (value: string) => void */,
    pub visible: String /* false | "reference" | "command" | "directory" */,
    pub completeQueueableCommand: String /* () => boolean */,
}
pub type AutocompleteOption = String /* {
  display: string
  value?: string
  aliases?: string[]
  disabled?: boolean
  description?: string
  isDirectory?: boolean
  onSelect?: () => void
  path?: string
  absolute?: string
  destructive?: { id: string */; // original: type AutocompleteOption = {
  display: string
  value?: string
  aliases?: string[]
  disabled?: boolean
  description?: string
  isDirectory?: boolean
  onSelect?: () => void
  path?: string
  absolute?: string
  destructive?: { id: string
pub fn Autocomplete(_props______value__string___sessionID___string___argumentAutocomplete____command__KeymapCommand______directory____undefined___directoryOptions____query__string_____AutocompleteOption_____setPrompt___input___prompt__PromptInfo_____void_____void___setExtmark___part__PromptPartRef__extmarkId__number_____void___anchor________BoxRenderable___input________TextareaRenderable___ref___ref__AutocompleteRef_____void___fileStyleId__number___agentStyleId__number___skillStyleId__number___hasSkill___id__string_____boolean___promptPartTypeId________number__: String) {
    // const editor = useEditorContext()
    //   const renderer = useRenderer()
    //   const client = useClient()
    //   const data = useData()
    //   const keymap = Keymap.use()
    //   const keymapCommands = Keymap.useCommands()
    //   const theme = useTheme()
    //   const dimensions = useTerminalDimensions()
    //   const frecency = useFrecency()
    //   const config = useConfig().data
    //   const newDesigns = useNewDesigns()
    //   const paths = useTuiPaths()
    //   const location = useLocation()
    //   const [store, setStore] = createStore({
    //     index: 0,
    //     selected: 0,
    //     visible: false as AutocompleteRef["visible"],
    //   })
    //
    //   const [positionTick, setPositionTick] = createSignal(0)
    //   const [dismissedValue, setDismissedValue] = createSignal<string>()
    //   const [confirming, setConfirming] = createSignal<string>()
    //
    //   createEffect(() => {
    //     if (!store.visible) return
    //     const popMode = keymap.mode.push("autocomplete")
    //     onCleanup(popMode)
    //   })
    //
    //   createEffect(() => {
    //     if (store.visible) {
    //       let lastPos = { x: 0, y: 0, width: 0 }
    //       const interval = setInterval(() => {
    //         const anchor = props.anchor()
    //         if (anchor.x !== lastPos.x || anchor.y !== lastPos.y || anchor.width !== lastPos.width) {
    //           lastPos = { x: anchor.x, y: anchor.y, width: anchor.width }
    //           setPositionTick((t) => t + 1)
    //         }
    //       }, 50)
    //
    //       onCleanup(() => clearInterval(interval))
    //     }
    //   })
    //
    //   const position = createMemo(() => {
    //     if (!store.visible) return { x: 0, y: 0, width: 0 }
    //     dimensions()
    //     positionTick()
    //     const anchor = props.anchor()
    //     const parent = anchor.parent
    //     const parentX = parent?.x ?? 0
    //     const parentY = parent?.y ?? 0
    //
    //     return {
    //       x: anchor.x - parentX,
    //       y: anchor.y - parentY,
    //       width: anchor.width,
    //     }
    //   })
    //
    // // ... (truncated 24 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"confirm: string; run: () => void }
  kind?: "skill" | "agent" | "reference"
  queueable?: boolean
}

type AutocompleteResults = {
  options: AutocompleteOption[]
  failed: boolean
  mode: AutocompleteRef["visible"]
  query: string
  resolved: boolean
}

 value: NonNullable<PromptInfo["files"]>[number]; path?: string }
      | { type: "agent"; value: NonNullable<PromptInfo["agents"]>[number] }
      | { type: "skill"; value: NonNullable<PromptInfo["skills"]>[number] },
  ) {
    if (part.type === "skill" && props.hasSkill(part.value.id)) return
    const input = props.input()
    const currentCursorOffset = input.cursorOffset

    const needsSpace = input.getTextRange(currentCursorOffset, currentCursorOffset + 1) !== " "
    const prefix = "@"
    const append = prefix + text + (needsSpace ? " " : "")

    deleteCells(input, store.index, currentCursorOffset)
    input.insertText(append)

    const virtualText = prefix + text
    const extmarkStart = store.index
    const extmarkEnd = extmarkStart + measureEditText(virtualText, { widthMethod: renderer.widthMethod })

    const styleId =
      part.type === "file" ? props.fileStyleId : part.type === "skill" ? props.skillStyleId : props.agentStyleId

    const extmarkId = input.extmarks.create({
      start: extmarkStart,
      end: extmarkEnd,
      virtual: true,
      styleId,
      typeId: props.promptPartTypeId(),
      data: { [part.type]: part.value } satisfies ChipData,
    })

    props.setPrompt((draft) => {
      if (part.type === "file") {
        const files = (draft.files ??= [])
        const existingIndex = files.findIndex((file) => file.uri === part.value.uri)
        if (existingIndex !== -1) {
          const existing = files[existingIndex]
          if (existing?.mention) {
            existing.mention.start = extmarkStart
            existing.mention.end = extmarkEnd
            existing.mention.text = virtualText
          }
          return
        }
        if (part.value.mention) {
          part.value.mention.start = extmarkStart
          part.value.mention.end = extmarkEnd
          part.value.mention.text = virtualText
        }
        const index = files.length
        files.push(part.value)
        props.setExtmark({ type: "file", index }, extmarkId)
        return
      }

      if (part.type === "skill") {
        const skills = (draft.skills ??= [])
        if (skills.some((skill) => skill.id === part.value.id)) return
        if (part.value.mention) {
          part.value.mention.start = extmarkStart
          part.value.mention.end = extmarkEnd
          part.value.mention.text = virtualText
        }
        const index = skills.length
        skills.push(part.value)
        props.setExtmark({ type: "skill", index }, extmarkId)
        return
      }

      const agents = (draft.agents ??= [])
      if (part.value.mention) {
        part.value.mention.start = extmarkStart
        part.value.mention.end = extmarkEnd
        part.value.mention.text = virtualText
      }
      const index = agents.length
      agents.push(part.value)
      props.setExtmark({ type: "agent", index }, extmarkId)
    })

    if (part.type === "file" && part.path) frecency.updateFrecency(part.path)
  }

  function createFilePart(
    item: FileSystemEntry,
    filePath: string,
    lineRange?: { startLine: number; endLine?: number },
  ) {
    const urlObj = pathToFileURL(filePath)
    const filename =
      lineRange && item.type !== "directory"
        ? `${item.path}#${lineRange.startLine}${lineRange.endLine ? `-${lineRange.endLine}` : ""}`
        : item.path

    if (lineRange && item.type !== "directory") {
      urlObj.searchParams.set("start", String(lineRange.startLine))
      if (lineRange.endLine !== undefined) {
        urlObj.searchParams.set("end", String(lineRange.endLine))
      }
    }

    return {
      filename,
      part: {
        type: "file" as const,
        path: item.path,
        value: {
          uri: urlObj.href,
          name: filename,
          mention: { start: 0, end: 0, text: "" },
        },
      },
    }
  }

  const references = createMemo(() => data.location.reference.list() ?? [])

  const referenceMatch = createMemo(() => {
    if (store.visible !== "reference") return
    const base = parseFileLineRange(search()).base
    const slash = base.indexOf("/")
    const alias = slash === -1 ? base : base.slice(0, slash)
    return references().find((item) => !item.hidden && item.name === alias)
  })

  function normalizeMentionPath(filePath: string) {
    const baseDir = location.current?.directory || data.location.info()?.directory || paths.cwd
    const absolute = path.resolve(filePath)
    const relative = path.relative(baseDir, absolute)

    if (relative && !relative.startsWith("..") && !path.isAbsolute(relative)) {
      return relative.split(path.sep).join("/")
    }

    return absolute.split(path.sep).join("/")
  }

  function insertFileMention(input: { filePath: string; lineStart: number; lineEnd: number }) {
    const item = normalizeMentionPath(input.filePath)
    const lineRange = {
      startLine: input.lineStart,
      endLine: input.lineEnd > input.lineStart ? input.lineEnd : undefined,
    }
    const { filename, part } = createFilePart({ path: item, type: "file" }, input.filePath, lineRange)
    const index = store.visible === "reference" ? store.index : props.input().cursorOffset

    setStore("visible", false)
    setStore("index", index)
    insertPart(filename, part)
  }

  function insertDirectory(directory: string) {
    const input = props.input()
    deleteCells(input, store.index, input.cursorOffset)
    input.insertText(directory)
  }

  const [files] = createResource(
    () => ({ query: search(), location: location.current, visible: store.visible }),
    async (input, info): Promise<AutocompleteResults> => {
      if (!input.visible || input.visible === "command")
        return { options: [], failed: false, mode: input.visible, query: input.query, resolved: "#;
