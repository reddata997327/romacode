//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import path from "node:path"
//   import { EOL, tmpdir } from "node:os"
//   import { mkdir, writeFile } from "node:fs/promises"
//   import { useRoute, useRouteData } from "../../context/route"
//   import { createStore, reconcile } from "solid-js/store"
//   import { useData } from "../../context/data"
//   import { SplitBorder } from "../../ui/border"
//   import { useSessionLinks } from "../../ui/session-link"
//   import { useTuiPaths, useTuiTerminalEnvironment } from "../../context/runtime"
//   import { Spinner, SPINNER_FRAMES } from "../../component/spinner"
//   import { PatchDiff } from "../../component/patch-diff"
//   import { useTheme, useThemes } from "../../context/theme"
//   import { BoxRenderable, ScrollBoxRenderable, addDefaultParsers, TextAttributes, RGBA, MouseEvent } from "@romatui/core"
//   import { Prompt, type PromptRef } from "../../component/prompt"
//   import {
//   import { useLocal } from "../../context/local"
//   import { Locale } from "../../util/locale"
//   import { FilePath } from "../../ui/file-path"
//   import {
//   import { DialogExecute } from "./dialog-execute"
//   import { RetryProvider } from "../../component/retry-provider"
//   import { useRenderer, useTerminalDimensions, type JSX } from "@romatui/solid"
//   import { useClient } from "../../context/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Session(_props______scrollRef____scroll__ScrollBoxRenderable___undefined_____void___verticalTabsWidth__number___promptMuted___boolean___sidebarVisible__boolean___onToggleSidebar________void___terminals___boolean___visibleTerminalID___string___onTerminalPicker____show_________void____undefined_____void___width___number__: String) {
    // const epilogue = useEpilogue()
    //   const clipboard = useClipboard()
    //   const paths = useTuiPaths()
    //   const writeExport = async (file: string, content: string) => {
    //     await mkdir(path.dirname(file), { recursive: true })
    //     await writeFile(file, content)
    //   }
    //   const route = useRouteData("session")
    //   const sessionID = route.sessionID
    //   const { navigate } = useRoute()
    //   const data = useData()
    //   const local = useLocal()
    //   const args = useArgs()
    //   const configState = useConfig()
    //   const config = configState.data
    //   const theme = useTheme()
    //   const promptRef = usePromptRef()
    //   const session = createMemo(() => data.session.get(route.sessionID))
    //   const messages = () => data.session.message.list(route.sessionID)
    //   const messageIndexes = createMemo(() => new Map(messages().map((message, index) => [message.id, index])))
    //   const legacy = createMemo(() => SessionTurn.legacy(messages()))
    //   const messagesBeforeRevert = () => {
    //     const messageID = session()?.revert?.messageID
    //     if (!messageID) return messages()
    //     const index = messages().findIndex((message) => message.id === messageID)
    //     return index === -1 ? messages() : messages().slice(0, index)
    //   }
    //   const messagesFromRevert = () => {
    //     const messageID = session()?.revert?.messageID
    //     if (!messageID) return []
    //     const index = messages().findIndex((message) => message.id === messageID)
    //     return index === -1 ? [] : messages().slice(index)
    //   }
    //   const currentLocation = useLocation()
    //   const location = createMemo(() => session()?.location ?? currentLocation.ref)
    //
    //   createEffect(() => currentLocation.set(location()))
    //
    //   createEffect(() => {
    //     const title = Locale.truncate(session()?.title ?? "", 50)
    //     epilogue.session({ title, sessionID: session()?.id })
    //   })
    //   onCleanup(() => epilogue.session())
    //   const descendantSessionIDs = createMemo(() => {
    //     if (session()?.parentID) return []
    //     return data.session.family(route.sessionID).filter((id) => id !== route.sessionID)
    //   })
    //   const permissions = createMemo(() => {
    //     return [route.sessionID, ...descendantSessionIDs()].flatMap(
    //       (sessionID) => data.session.permission.list(sessionID) ?? [],
    //     )
    //   })
    //   const promptedPermissions = createMemo(() => (local.permission.mode === "autoaccept" ? [] : permissions()))
    //   // The shown request stays until it is answered, so a newer one can't take its place under the cursor.
    //   const promptedPermission = createMemo((previous?: PermissionRequest) => {
    //     const requests = promptedPermissions()
    //     return requests.find((request) => request.id === previous?.id) ?? requests[0]
    //   })
    //   const forms = createMemo(() => {
    //     const global = data.session.form.list("global", location()) ?? []
    // // ... (truncated 38 lines)
}
pub fn genericToolSummary(_tool: String, _input: String /* Record<string */, _unknown_: String) {
    // const args = primitiveInputSummary(input).replace(/\s+/g, " ")
    //   return `${tool}${args ? ` ${args}` : ""}`
}
pub fn subagentModelLabel(_value: String, _models: String /* readonly Pick<ModelInfo */, __providerID_____id_____name_______undefined: String) {
    // if (!value) return
    //   const [reference, variant] = value.split("#")
    //   const separator = reference.indexOf("/")
    //   const providerID = separator === -1 ? "" : reference.slice(0, separator)
    //   const modelID = separator === -1 ? reference : reference.slice(separator + 1)
    //   const name = models?.find((item) => item.providerID === providerID && item.id === modelID)?.name
    //   return `${name ?? reference}${variant ? ` (${variant})` : ""}`
}
pub fn changeCounts(_file: String /* { additions?: number; deletions?: number } */) {
    // const additions = file.additions ?? 0
    //   const deletions = file.deletions ?? 0
    //   if (additions === 0 && deletions === 0) return undefined
    //   return {
    //     additions: additions > 0 ? `+${additions}` : "",
    //     deletions: deletions > 0 ? `-${deletions}` : "",
    //     unit: additions + deletions === 1 ? " line" : " lines",
    //   }
}
pub fn parseScriptChanges(_value: String) {
    // if (!Array.isArray(value)) return []
    //   return value.flatMap((item) => {
    //     const file = recordValue(item)
    //     const status = stringValue(file?.status)
    //     const type =
    //       status === "added" ? "add" : status === "deleted" ? "delete" : status === "modified" ? "update" : undefined
    //     const relativePath = stringValue(file?.file)
    //     if (!file || !type || !relativePath) return []
    //     return [
    //       {
    //         type,
    //         relativePath,
    //         filePath: relativePath,
    //         patch: stringValue(file.patch) ?? "",
    //         additions: finiteNumber(file.additions),
    //         deletions: finiteNumber(file.deletions),
    //         movePath: undefined as string | undefined,
    //       },
    //     ]
    //   })
}
pub fn parseApplyPatchFiles(_value: String) {
    // if (!Array.isArray(value)) return []
    //   return value.flatMap((item) => {
    //     const file = recordValue(item)
    //     if (!file) return []
    //     const status = stringValue(file.status)
    //     const type =
    //       stringValue(file.type) ??
    //       (status === "added" ? "add" : status === "deleted" ? "delete" : status === "modified" ? "update" : undefined)
    //     const relativePath = stringValue(file.file) ?? stringValue(file.relativePath)
    //     const filePath = stringValue(file.filePath) ?? relativePath
    //     const patch = stringValue(file.patch)
    //     const additions = finiteNumber(file.additions)
    //     const deletions = finiteNumber(file.deletions)
    //     if (
    //       !type ||
    //       !relativePath ||
    //       !filePath ||
    //       patch === undefined ||
    //       additions === undefined ||
    //       deletions === undefined
    //     )
    //       return []
    //     return [{ type, relativePath, filePath, patch, additions, deletions, movePath: stringValue(file.movePath) }]
    //   })
}
pub fn parseQuestions(_value: String) {
    // if (!Array.isArray(value)) return []
    //   return value.flatMap((item) => {
    //     const question = stringValue(recordValue(item)?.question)
    //     return question ? [{ question }] : []
    //   })
}
pub fn parseQuestionAnswers(_value: String) {
    // if (!Array.isArray(value)) return
    //   return value.map((answer) =>
    //     Array.isArray(answer) ? answer.filter((item): item is string => typeof item === "string") : [],
    //   )
}
pub fn parseDiagnostics(_value: String, _filePath: String) {
    // const diagnostics = recordValue(value)?.[filePath]
    //   if (!Array.isArray(diagnostics)) return []
    //   return diagnostics
    //     .flatMap((item) => {
    //       const diagnostic = recordValue(item)
    //       const start = recordValue(recordValue(diagnostic?.range)?.start)
    //       const line = finiteNumber(start?.line)
    //       const character = finiteNumber(start?.character)
    //       const message = stringValue(diagnostic?.message)
    //       if (diagnostic?.severity !== 1 || line === undefined || character === undefined || !message) return []
    //       return [{ range: { start: { line, character } }, message }]
    //     })
    //     .slice(0, 3)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"addDefaultParsers(parsers.parsers)

// Exclude temporary bottom space when measuring the real transcript height.
const NAVIGATION_SLACK_ID = "session-navigation-slack"
const BACKGROUND_TOOL_HINT_DELAY = 3_000

// Budgets count rendered entries (see mount-budget.ts); a collapsed group costs one.
// The tail comfortably overfills a tall viewport; older rows mount as the reader approaches them.
const TRANSCRIPT_TAIL_ROWS = 40
const TRANSCRIPT_BACKFILL_CHUNK = 60

 everything else starts collapsed.
  const groupExpanded = (groupID: string, kind: GroupKind) =>
    sessionTabs.groupExpanded(sessionID, groupID) ??
    (verbosity() === "high" && (kind === "exploration" || kind === "instructions"))
  const groupedKind = (kind: GroupKind) =>
    kind === "reasoning" ? thinkingMode() === "hide" : kind === "exploration" ? groupExploration() : true

  Keymap.createLayer(() => ({
    priority: 10,
    enabled: () => props.sidebarVisible && dimensions().width - props.verticalTabsWidth <= 120 && !disabled(),
    commands: [{ bind: "escape,ctrl+c", title: "Close sidebar", group: "Session", run: props.onToggleSidebar }],
  }))
  const contentWidth = createMemo(() => (props.width ?? dimensions().width - props.verticalTabsWidth) - 4)
  const models = createMemo(() => data.location.model.list(location()) ?? [])

  const scrollAcceleration = createMemo(() => getScrollAcceleration(config))
  const toast = useToast()
  const restorePrompt = usePromptRestore()
  const client = useClient()
  const autoApproved = new Set<string>()
  createEffect(() => {
    if (local.permission.mode !== "autoaccept") return
    permissions().forEach((request) => {
      if (autoApproved.has(request.id)) return
      autoApproved.add(request.id)
      void data.session.permission
        .reply({
          sessionID: request.sessionID,
          decision: "once",
          requestID: request.id,
        })
        .catch((error) => {
          autoApproved.delete(request.id)
          toast.error(error)
        })
    })
  })
  const editor = useEditorContext()
  const [rowsSynced, setRowsSynced] = createSignal(false)
  const rows = createSessionRows(
    () => route.sessionID,
    (id) => {
      if (id === sessionID) setRowsSynced(true)
    },
    // A scroll-triggered history load joins this boundary load instead of publishing its own page.
    () => pinAbove(),
  )
  const boundaries = createMemo(() => messageBoundaryIDs(rows, messages()))
  const anchors = createTimelineAnchors()
  const [navigationMessage, setNavigationMessage] = createSignal<string>()
  const [navigationSlack, setNavigationSlack] = createSignal(0)
  const [firstJump, setFirstJump] = createSignal<() => void>()
  const [synced, setSynced] = createSignal(false)
  const sessionTabs = useSessionTabs()
  const [awayFromBottom, setAwayFromBottom] = createSignal(false)
  const [latestHovered, setLatestHovered] = createSignal(false)
  let ensureAllRowsPending: (() => void)[] | undefined
  createEffect(() => {
    if (!awayFromBottom()) setLatestHovered(false)
  })

  const clearMessageNavigation = () => {
    ensureAllRowsPending?.splice(0)
    prependHistory.cancel()
    firstJump()?.()
    setFirstJump(undefined)
    setNavigationSlack(0)
    setNavigationMessage(undefined)
  }

  createEffect(
    on(
      () => [dimensions().width, dimensions().height, props.verticalTabsWidth] as const,
      (_, previous) => {
        if (!previous) return
        clearMessageNavigation()
        if (scroll && !scroll.isDestroyed) updateAwayFromBottom()
      },
    ),
  )

  createEffect(
    on([descendantSessionIDs, () => client.connection.status()], ([sessionIDs, status]) => {
      if (status !== "connected") return
      void Promise.allSettled(
        sessionIDs.flatMap((sessionID) => [data.session.permission.sync(sessionID), data.session.form.sync(sessionID)]),
      )
    }),
  )

  createEffect(() => {
    if (client.connection.status() !== "connected") return
    setSynced(false)
    const sessionID = route.sessionID
    void (async () => {
      await Promise.all([
        data.session.sync(sessionID, { children: true }),
        data.session.permission.sync(sessionID).catch(() => undefined),
        data.session.form.sync(sessionID).catch(() => undefined),
      ])
      const info = data.session.get(sessionID)
      if (!info) {
        toast.show({
          message: `Session not found: ${sessionID}`,
          variant: "error",
          duration: 5000,
        })
        sessionTabs.enabled() ? sessionTabs.close(sessionID) : navigate({ type: "home" })
        return
      }
      editor.reconnect(info.location.directory)
      void data.job.sync(data.session.root(sessionID)).catch(() => undefined)
      setSynced(true)
    })().catch((error) => {
      if (route.sessionID !== sessionID) return
      toast.show({
        message: errorMessage(error),
        variant: "error",
        duration: 5000,
      })
      sessionTabs.enabled() ? sessionTabs.close(sessionID) : navigate({ type: "home" })
    })
  })

  let seeded = false
  let sent = false
  let restored = false
  let scroll: ScrollBoxRenderable
  createEffect(() => {
    if (restored || !synced() || !rowsSynced() || !scroll || scroll.isDestroyed) return
    restored = true
    // Initial synchronization can finish after the reader has already navigated.
    if (!isAwayFromBottom()) restoreScrollPosition()
  })
  let awayTimer: ReturnType<typeof setTimeout> | undefined
  onCleanup(() => {
    if (awayTimer) clearTimeout(awayTimer)
    props.scrollRef?.(undefined)
    prependHistory.cancel()
    firstJump()?.()
    if (!scroll || scroll.isDestroyed) return
    scroll.verticalScrollBar.off("change", updateAwayFromBottom)
    scroll.content.off("resize", contentResized)
    saveScrollAnchor(true)
  })
  const [prompt, setPrompt] = createSignal<PromptRef>()
  const bind = (r: PromptRef | undefined) => {
    setPrompt(r)
    promptRef.set(r)
    if (seeded || !route.prompt || !r) return
    seeded = true
    "#;
