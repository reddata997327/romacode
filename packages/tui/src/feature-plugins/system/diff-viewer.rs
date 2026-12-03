//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/system/diff-viewer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FileDiffInfo, LocationRef } from "@romacode/client"
//   import type { Vcs } from "@romacode/schema/vcs"
//   import { Plugin } from "@romacode/plugin/tui"
//   import type { KeymapCommand, PanelInput, Route } from "@romacode/plugin/tui/context"
//   import {
//   import { filetype } from "../../util/filetype"
//   import { useRenderer, useTerminalDimensions } from "@opentui/solid"
//   import { createEffect, createMemo, createResource, createSignal, For, Match, onCleanup, Show, Switch } from "solid-js"
//   import { DiffViewerFileTree } from "./diff-viewer-file-tree"
//   import { DiffFileMenu } from "./diff-viewer-file-menu"
//   import { DiffViewerImage, isDiffImageFile } from "./diff-viewer-image"
//   import { DIALOG_LIST_INSET, DialogHeader, DialogLayout } from "../../ui/dialog"
//   import { DialogSelect } from "../../ui/dialog-select"
//   import { EmptyBorder } from "../../ui/border"
//   import { SESSION_PANEL_SPLIT_MIN_WIDTH } from "../../ui/layout"
//   import { FilePath } from "../../ui/file-path"
//   import { getScrollAcceleration } from "../../util/scroll"
//   import { createDebouncedSignal } from "../../util/signal"
//   import { type DiffSource, useConfig } from "../../config"
//   import { locationKey } from "../../context/data"
//   import { useTheme, useThemes } from "../../context/theme"
//   import { PatchDiff, type PatchDiffRef } from "../../component/patch-diff"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiffFile {
    pub file: String,
    pub patch: Option<String>,
    pub additions: f64,
    pub deletions: f64,
    pub status: String /* "added" | "deleted" | "modified" */,
}
pub fn DiffViewerContent(_props______context__Plugin_Context___files__readonly_DiffFile_____loading___boolean___error___unknown___mode__DiffMode___sources__readonly_DiffMode_____sourceDetail___string___sourceBase___Pick_Vcs_Base___name_____ref_____null___unavailable___boolean___loadImage____file__string__signal__AbortSignal_____Promise_Uint8Array____preferences___DiffPreferences___panel___PanelInput___onPreferencesChange____value__DiffPreferences_____void___onClose________void___onSwitchSource___mode__DiffMode_____void___onChooseBase_________void__: String) {
    // const renderer = useRenderer()
    //   const dimensions = useTerminalDimensions()
    //   const config = useConfig()
    //   const dialog = props.context.ui.dialog
    //   const theme = useTheme()
    //   const currentSyntax = useThemes().currentSyntax
    //   const files = () => props.files
    //   const docked = () => props.panel?.presentation === "panel"
    //   const width = () => props.panel?.width ?? dimensions().width
    //   // Docked panels and narrow full screens share the compact layout: no file tree, flush cards, and a footer.
    //   const compact = () => docked() || width() < FULL_LAYOUT_MIN_WIDTH
    //   // Full screen has no pane beside it to focus, and is always the active input scope.
    //   const focused = () => !docked() || props.panel?.focused === true
    //   // The side panel sits on the slot's raised surface; full screen keeps the base background.
    //   const surface = () => (docked() ? theme.background.raised.base : theme.background.base)
    //   // Cards are inset from the pane edges; the gaps between them run edge to edge.
    //   const inset = () => (compact() ? 0 : FULL_INSET)
    //   const mode = () => props.mode
    //   const [fileTreeEnabled, setFileTreeEnabled] = createSignal(props.preferences?.tree ?? true)
    //   const showFileTree = createMemo(() => !compact() && showDiffViewerFileTree(fileTreeEnabled(), files().length))
    //   const [singlePatch, setSinglePatch] = createSignal(props.preferences?.single ?? false)
    //   const fileTreeWidth = createMemo(() =>
    //     Math.max(FILE_TREE_MIN_WIDTH, Math.min(FILE_TREE_MAX_WIDTH, Math.floor(width() / 4))),
    //   )
    //   const patchPaneWidth = createMemo(() => width() - (showFileTree() ? fileTreeWidth() : 0) - inset() * 2)
    //   const splitAvailable = createMemo(() => patchPaneWidth() >= MIN_SPLIT_WIDTH)
    //   const [viewOverride, setViewOverride] = createSignal<DiffView | undefined>(storedView(props.preferences?.view))
    //   const view = createMemo(() =>
    //     splitAvailable() ? (viewOverride() ?? storedView(props.preferences?.view) ?? "split") : "unified",
    //   )
    //   const fileTree = createMemo(() => buildFileTree(files()))
    //   const [expandedFileNodes, setExpandedFileNodes] = createSignal<ReadonlySet<number>>(new Set())
    //   const [selectedFileIndex, setSelectedFileIndex] = createSignal<number | undefined>()
    //   const [reviewedFileNames, setReviewedFileNames] = createSignal<ReadonlySet<string>>(new Set())
    //   const [exhaustedFileIndex, setExhaustedFileIndex] = createSignal<number | undefined>()
    //   const [fileMenu, setFileMenu] = createSignal<FileMenuState>()
    //   const patchScrollAcceleration = createMemo(() => getScrollAcceleration(config.data))
    //   const patchFileIndexes = createMemo(() => orderedPatchFileIndexes(flattenFileTree(fileTree())))
    //   const helpShortcut = () => props.context.keymap.shortcuts("diff.help")[0]
    //   let scroll: ScrollBoxRenderable | undefined
    //   const patchNodeByFileIndex = new Map<number, BoxRenderable>()
    //   const patchDiffByFileIndex = new Map<number, PatchDiffRef>()
    //   const [selectedHunk, setSelectedHunk] = createSignal<SelectedHunk | undefined>()
    //   const [pendingPatchScrollFileIndex, setPendingPatchScrollFileIndex] = createSignal<number | undefined>()
    //
    //   createEffect(() => {
    //     setExpandedFileNodes(allExpandedFileTreeDirectories(fileTree()))
    //     setSelectedFileIndex(undefined)
    //     setSelectedHunk(undefined)
    //     setReviewedFileNames(new Set<string>())
    //     setExhaustedFileIndex(undefined)
    //     setFileMenu(undefined)
    //   })
    //
    //   const clearPatchSelection = () => {
    //     setPendingPatchScrollFileIndex(undefined)
    //     setSelectedHunk(undefined)
    //     if (!singlePatch()) setSelectedFileIndex(undefined)
    //   }
    //
    // // ... (truncated 806 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */























const ROUTE = "diff"
const MIN_SPLIT_WIDTH = 100
const FILE_TREE_MIN_WIDTH = 30
const FILE_TREE_MAX_WIDTH = 40
const FULL_INSET = 2
// The full layout keeps its file tree and inset cards only while its patches stay as wide as the narrowest docked
// panel, an equal split at the host's split threshold. Narrower full screens use the compact panel layout.
const FULL_LAYOUT_MIN_WIDTH = FILE_TREE_MIN_WIDTH + FULL_INSET * 2 + Math.floor(SESSION_PANEL_SPLIT_MIN_WIDTH / 2)
const FILE_HEADER_HEIGHT = 2
const VCS_DIFF_CONTEXT_LINES = 12
type DiffMode = DiffSource
type DiffView = "split" | "unified"
type SelectedHunk = { readonly fileIndex: number; readonly hunkIndex: number; readonly scrollTop: number }
type FileMenuState = { readonly fileIndex: number; readonly x: number; readonly y: number }

const normalizeDiffs = (diffs: readonly FileDiffInfo[]): DiffFile[] =>
  diffs.map((item) => ({
    file: item.file,
    patch: item.patch,
    additions: item.additions,
    deletions: item.deletions,
    status: item.status,
  }))

function storedView(value: unknown): DiffView | undefined {
  if (value === "split" || value === "unified") return value
}

const DIFF_SOURCES = {
  branch: { label: "All", description: "Branch + local changes" },
  committed: { label: "Committed", description: "Branch commits only" },
  working: { label: "Uncommitted", description: "Local changes only" },
  turn: { label: "Last turn", description: "Latest session turn" },
} satisfies Record<DiffMode, { label: string; description: string }>

const VCS_SOURCES = ["branch", "committed", "working"] as const

const needsBase = (mode: DiffMode) => mode === "branch" || mode === "committed"

function DiffViewer(props: {
  context: Plugin.Context
  sessionID?: string
  initialMode?: DiffMode
  panel?: PanelInput
  onClose: () => void
}) {
  const config = useConfig()
  const [memory, updateMemory] = props.context.storage.memory<{
    source?: DiffMode
    bases: Record<string, string>
  }>("review", { initial: { bases: {} } })
  const sessionID = () => props.sessionID
  const sources = (): readonly DiffMode[] => (sessionID() ? [...VCS_SOURCES, "turn"] : VCS_SOURCES)
  const initialMode = props.initialMode ?? memory.source ?? config.data.diffs?.source ?? "branch"
  const [mode, setMode] = createSignal(sources().includes(initialMode) ? initialMode : "branch")
  const location = createMemo(
    () => {
      const id = sessionID()
      return id
        ? (props.context.data.session.get(id)?.location ?? props.context.data.location.default())
        : props.context.data.location.default()
    },
    undefined,
    { equals: (a, b) => a.directory === b.directory },
  )
  const baseKey = createMemo(() =>
    JSON.stringify([locationKey(location()), props.context.data.location.vcs.info(location())?.branch.current]),
  )
  const selectedBase = () => memory.bases[baseKey()]
  // Mode changes share the same lazy base lookup until this viewer is closed.
  const bases = new Map<string, ReturnType<Plugin.Context["client"]["vcs"]["base"]>>()
  const [reportedBases, setReportedBases] = createSignal<ReadonlyMap<string, Vcs.Base | null>>(new Map())
  const loadBase = (location: LocationRef, key: string) => {
    const cached = bases.get(key)
    if (cached) return cached
    const pending = props.context.client.vcs.base({ location }).then((result) => {
      setReportedBases((known) => new Map(known).set(key, result.data))
      return result
    })
    bases.set(key, pending)
    return pending
  }
  const diffInput = createMemo(() => {
    const current = mode()
    const id = sessionID()
    if (current === "turn" && id) return { mode: current, sessionID: id }
    const vcs = current === "turn" ? "branch" : current
    return {
      mode: vcs,
      location: location(),
      key: baseKey(),
      selected: needsBase(vcs) ? selectedBase() : undefined,
    }
  })
  const [diff, { refetch }] = createResource(diffInput, async (input) => {
    if (input.mode === "turn") {
      return {
        base: null,
        files: normalizeDiffs(
          await props.context.client.session.diff({ sessionID: input.sessionID, context: VCS_DIFF_CONTEXT_LINES }),
        ),
      }
    }
    const base = !needsBase(input.mode)
      ? undefined
      : input.selected
        ? { name: input.selected, ref: input.selected }
        : (await loadBase(input.location, input.key)).data
    if (input !== diffInput() || (input.mode === "committed" && !base)) {
      return { base: null, files: [] }
    }
    const result = await props.context.client.vcs.diff({
      location: input.location,
      mode: input.mode,
      ...(base ? { base: base.ref } : {}),
      context: VCS_DIFF_CONTEXT_LINES,
    })
    return { base, files: normalizeDiffs(result.data ?? []) }
  })
  // Each completed turn replaces the last one.
  createEffect((previous) => {
    if (mode() !== "turn") return undefined
    const id = sessionID()
    const status = id ? props.context.data.session.status(id) : undefined
    if (previous === "running" && status === "idle") void refetch()
    return status
  })
  const sourceBase = () => {
    const ref = selectedBase()
    return ref ? { name: ref, ref } : reportedBases().get(baseKey())
  }
  const result = () => (diff.error || diff.loading ? undefined : diff())
  const sourceDetail = () => {
    if (mode() === "turn") return diff.error ? "Diff unavailable" : undefined
    if (mode() === "working") return "vs HEAD"
    if (diff.error) return "Base or diff unavailable"
    if (!result()) return "Resolving diff…"
    const base = result()?.base
    if (!base) return "Base not reported"
    return `vs ${base.name}`
  }
  return (
    <DiffViewerContent
      context={props.context}
      files={result()?.files ?? []}
      loading={diff.loading}
      error={diff.error}
      mode={mode()}
      sources={sources()}
      sourceDetail={sourceDetail()}
      sourceBase={sourceBase()}
      unavail"#;
