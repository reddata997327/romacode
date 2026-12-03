//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/footer.command.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { TextAttributes, type InputRenderable, type KeyEvent } from "@romatui/core"
//   import { useKeyboard, useRenderer, useTerminalDimensions, type JSX } from "@romatui/solid"
//   import fuzzysort from "fuzzysort"
//   import { createEffect, createMemo, createSignal, type Accessor } from "solid-js"
//   import { Keymap } from "../context/keymap"
//   import { Config } from "../config"
//   import { OneCellSpinner } from "../component/one-cell-spinner"
//   import { SEED_MONO, WORK_SPINNERS } from "../ui/one-cell-motion"
//   import {
//   import { stringWidth } from "../util/string-width"
//   import { monoShortcut } from "./mono"
//   import type { RunFooterTheme } from "./theme"
//   import type {
//   import { matchMiniVerbosity, verbosityChange, verbosityLabel } from "./verbosity"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const RUN_COMMAND_PANEL_ROWS_SOURCE: &str = r#"PANEL_LIST_ROWS + PANEL_FRAME_ROWS"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const RUN_SUBAGENT_PANEL_ROWS_SOURCE: &str = r#"SUBAGENT_LIST_ROWS + PANEL_FRAME_ROWS"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn footerPanelLayout(_height: f64, _limit___PANEL_LIST_ROWS: String) {
    // const available = Math.max(3, height - 1)
    //   const compact = available < limit + PANEL_FRAME_ROWS
    //   const frame = compact ? 2 : PANEL_FRAME_ROWS
    //   return { compact, frame, limit: Math.max(1, Math.min(limit, available - frame)) }
}
pub fn RunCommandMenuBody(_props______theme__Accessor_RunFooterTheme____commands__Accessor_RunCommand_____undefined____subagents__Accessor_FooterSubagentTab______queued__Accessor_FooterQueuedPrompt______variants__Accessor_string______variantCycle__string___onClose________void___onAgent________void___onModel________void___onEditor________void___onSubagent________void___onQueued________void___onVariant________void___onVariantCycle________void___onStatus________void___onSettings________void___onCommand___name__string_____void___onNew________void___onClear_________void___onExit________void___clearShortcut___string___mono___boolean__: String) {
    // const activeSubagentCount = createMemo(() => props.subagents().filter((item) => item.status === "running").length)
    //   const entries = createMemo<CommandEntry[]>(() => {
    //     const session: CommandEntry[] = [
    //       {
    //         action: "editor",
    //         category: "Session",
    //         display: "Open editor",
    //         footer: "/editor",
    //         keywords: "editor compose draft external editor",
    //       },
    //       {
    //         action: "status",
    //         category: "Session",
    //         display: "Show status",
    //         keywords: "status activity model context usage footer",
    //       },
    //       ...(props.subagents().length > 0
    //         ? [
    //             {
    //               action: "subagent" as const,
    //               category: "Session",
    //               display: "View subagents",
    //               footer:
    //                 activeSubagentCount() > 0 ? `${activeSubagentCount()} active` : `${props.subagents().length} recent`,
    //               keywords: props
    //                 .subagents()
    //                 .map((item) => `${item.label} ${item.description} ${item.title ?? ""}`)
    //                 .join(" "),
    //             },
    //           ]
    //         : []),
    //       {
    //         action: "slash",
    //         category: "Session",
    //         name: "compact",
    //         display: "Compact session",
    //         footer: "/compact",
    //         keywords: "compact session context",
    //       },
    //       {
    //         action: "slash",
    //         category: "Session",
    //         name: "new",
    //         display: "New session",
    //         footer: "/new",
    //         keywords: "new session clear",
    //       },
    //     ]
    //     const agent: CommandEntry[] = [
    //       {
    //         action: "agent",
    //         category: "Agent",
    //         display: "Switch agent",
    //       },
    //       {
    //         action: "model",
    //         category: "Agent",
    //         display: "Switch model",
    //       },
    //       ...(props.queued().length > 0
    // // ... (truncated 154 lines)
}
pub fn RunAgentSelectBody(_props______theme__Accessor_RunFooterTheme____agents__Accessor_RunAgent______current__Accessor_string___undefined____onClose________void___onSelect___agent__string_____void___mono___boolean__: String) {
    // const entries = createMemo<AgentEntry[]>(() =>
    //     props
    //       .agents()
    //       .filter((agent) => agent.mode !== "subagent" && !agent.hidden)
    //       .map((agent) => ({
    //         category: "",
    //         display: agent.id,
    //         description: agent.description,
    //         footer: props.current() === agent.id ? "current" : undefined,
    //         footerTone: "selection" as const,
    //         keywords: `${agent.id} ${agent.name} ${agent.description ?? ""}`,
    //         id: agent.id,
    //         current: props.current() === agent.id,
    //       })),
    //   )
    //   const controller = createSearchablePanelController({
    //     entries,
    //     limit: PANEL_LIST_ROWS,
    //     onClose: props.onClose,
    //     onSelect: (item) => props.onSelect(item.id),
    //     isCurrent: (item) => item.current,
    //   })
    //
    //   return (
    //     <PanelShell
    //       title="Select agent"
    //       layout={controller.layout()}
    //       query={controller.query()}
    //       count={controller.items().length}
    //       total={entries().length}
    //       placeholder="Search"
    //       theme={props.theme}
    //       inputRef={controller.inputRef}
    //       onQuery={controller.setQuery}
    //       mono={props.mono}
    //     >
    //       <RunFooterMenu
    //         theme={props.theme}
    //         items={controller.items}
    //         selected={controller.menu.selected}
    //         offset={controller.menu.offset}
    //         rows={controller.menu.limit}
    //         limit={controller.menu.limit()}
    //         compact={controller.layout().compact}
    //         empty="No agents found"
    //         border={false}
    //         paddingLeft={panelPad(props.mono)}
    //         paddingRight={panelPad(props.mono)}
    //         grouped={false}
    //         background
    //         mono={props.mono}
    //       />
    //     </PanelShell>
    //   )
}
pub fn RunSettingsBody(_props______theme__Accessor_RunFooterTheme____settings__Accessor_MiniSettings____onClose________void___onChange___change__MiniSettingChange_____void___Promise_void____mono___boolean___animations___boolean__: String) {
    // const [saving, setSaving] = createSignal<SettingEntry["key"]>()
    //   const entries = createMemo<SettingEntry[]>(() => [
    //     {
    //       category: "Transcript",
    //       display: "Verbosity",
    //       footer: saving() === "verbosity" ? "saving" : verbosityLabel(matchMiniVerbosity(props.settings())),
    //       footerTone: saving() === "verbosity" ? "running" : "selection",
    //       keywords: `verbosity quiet default everything custom noise ${verbosityLabel(matchMiniVerbosity(props.settings()))}`,
    //       key: "verbosity",
    //     },
    //     {
    //       category: "Transcript",
    //       display: "Thinking",
    //       footer: saving() === "thinking" ? "saving" : props.settings().thinking,
    //       footerTone: saving() === "thinking" ? "running" : "selection",
    //       keywords: `thinking reasoning ${props.settings().thinking}`,
    //       key: "thinking",
    //     },
    //     {
    //       category: "Transcript",
    //       display: "Tools",
    //       footer: saving() === "tools" ? "saving" : props.settings().tools,
    //       footerTone: saving() === "tools" ? "running" : "selection",
    //       keywords: `tools files skills activity work steps intermediate ${props.settings().tools}`,
    //       key: "tools",
    //     },
    //     {
    //       category: "Transcript",
    //       display: "Shell",
    //       footer: saving() === "shell_output" ? "saving" : props.settings().shell_output,
    //       footerTone: saving() === "shell_output" ? "running" : "selection",
    //       keywords: `shell tool command output ${props.settings().shell_output}`,
    //       key: "shell_output",
    //     },
    //     {
    //       category: "Transcript",
    //       display: "Turn summary",
    //       footer: saving() === "turn_summary" ? "saving" : props.settings().turn_summary,
    //       footerTone: saving() === "turn_summary" ? "running" : "selection",
    //       keywords: `turn summary agent model duration ${props.settings().turn_summary}`,
    //       key: "turn_summary",
    //     },
    //     {
    //       category: "Terminal",
    //       display: "Footer details",
    //       footer: saving() === "footer" ? "saving" : props.settings().footer,
    //       footerTone: saving() === "footer" ? "running" : "selection",
    //       keywords: `footer status activity model context usage ${props.settings().footer}`,
    //       key: "footer",
    //     },
    //     {
    //       category: "Terminal",
    //       display: "Splash",
    //       footer: saving() === "splash" ? "saving" : props.settings().splash,
    //       footerTone: saving() === "splash" ? "running" : "selection",
    //       keywords: `splash entry exit banner ${props.settings().splash}`,
    //       key: "splash",
    //     },
    //     {
    //       category: "Terminal",
    // // ... (truncated 98 lines)
}
pub fn RunSubagentSelectBody(_props______theme__Accessor_RunFooterTheme____tabs__Accessor_FooterSubagentTab______current__Accessor_string___undefined____onClose________void___onSelect___sessionID__string_____void___onRows____rows__number_____void___mono___boolean__: String) {
    // const [active, setActive] = createSignal(true)
    //   const entries = createMemo<SubagentEntry[]>(() =>
    //     props
    //       .tabs()
    //       .filter((item) => (active() ? item.status === "running" : item.status !== "running"))
    //       .map((item) => {
    //         const title = item.description || item.title || item.label
    //         return {
    //           category: "",
    //           display: title,
    //           description: title === item.label ? undefined : item.label,
    //           footer: subagentStatusLabel(item.status),
    //           footerTone:
    //             item.status === "running" || item.status === "error"
    //               ? item.status
    //               : item.status === "completed"
    //                 ? ("success" as const)
    //                 : undefined,
    //           keywords: `${item.label} ${item.description} ${item.title ?? ""} ${item.status}`,
    //           sessionID: item.sessionID,
    //           current: props.current() === item.sessionID,
    //         }
    //       }),
    //   )
    //   const controller = createSearchablePanelController({
    //     entries,
    //     limit: SUBAGENT_LIST_ROWS,
    //     onClose: props.onClose,
    //     onSelect: (item) => props.onSelect(item.sessionID),
    //     isCurrent: (item) => item.current,
    //     closeOnFirstUp: true,
    //     onKey(event) {
    //       if (event.name.toLowerCase() !== "tab") return false
    //       event.preventDefault()
    //       setActive((value) => !value)
    //       return true
    //     },
    //     onRows: props.onRows,
    //   })
    //
    //   return (
    //     <PanelShell
    //       title="Select subagent"
    //       layout={controller.layout()}
    //       query={controller.query()}
    //       count={controller.items().length}
    //       total={entries().length}
    //       placeholder="Search"
    //       theme={props.theme}
    //       inputRef={controller.inputRef}
    //       onQuery={controller.setQuery}
    //       hint={`tab show ${active() ? "inactive" : "active"}`}
    //       mono={props.mono}
    //     >
    //       <RunFooterMenu
    //         theme={props.theme}
    //         items={controller.items}
    //         selected={controller.menu.selected}
    //         offset={controller.menu.offset}
    //         rows={controller.menu.rows}
    // // ... (truncated 12 lines)
}
pub fn RunQueuedPromptSelectBody(_props______theme__Accessor_RunFooterTheme____prompts__Accessor_FooterQueuedPrompt______onClose________void___onSelect___prompt__FooterQueuedPrompt_____void___onUndo___prompt__FooterQueuedPrompt_____void___onDelete___prompt__FooterQueuedPrompt_____void___onRows____rows__number_____void___mono___boolean__: String) {
    // const entries = createMemo<QueuedPromptEntry[]>(() =>
    //     props.prompts().map((prompt) => ({
    //       category: "",
    //       display: prompt.prompt.text.replaceAll("\n", " "),
    //       footer: prompt.delivery === "queue" ? "queued" : "steering",
    //       keywords: prompt.prompt.text,
    //       prompt,
    //     })),
    //   )
    //   const controller = createSearchablePanelController({
    //     entries,
    //     limit: SUBAGENT_LIST_ROWS,
    //     onClose: props.onClose,
    //     onSelect: (item) => props.onSelect(item.prompt),
    //     onRows: props.onRows,
    //   })
    //   const shortcuts = Keymap.useShortcuts()
    //   const undoShortcut = () => monoShortcut(shortcuts.get("queued_prompt.undo") ?? "", props.mono ?? false)
    //   const deleteShortcut = () => monoShortcut(shortcuts.get("queued_prompt.delete") ?? "", props.mono ?? false)
    //   Keymap.createLayer(() => ({
    //     priority: 1,
    //     commands: [
    //       {
    //         id: "queued_prompt.undo",
    //         title: "Undo",
    //         group: "Prompt",
    //         run() {
    //           const item = controller.items()[controller.menu.selected()]
    //           if (!item) return false
    //           props.onUndo(item.prompt)
    //         },
    //       },
    //       {
    //         id: "queued_prompt.delete",
    //         title: "Delete pending prompt",
    //         group: "Prompt",
    //         run() {
    //           const item = controller.items()[controller.menu.selected()]
    //           if (!item) return false
    //           props.onDelete(item.prompt)
    //         },
    //       },
    //     ],
    //   }))
    //
    //   return (
    //     <PanelShell
    //       title="Pending prompts"
    //       layout={controller.layout()}
    //       query={controller.query()}
    //       count={controller.items().length}
    //       total={entries().length}
    //       placeholder="Search"
    //       theme={props.theme}
    //       inputRef={controller.inputRef}
    //       onQuery={controller.setQuery}
    //       hint={[
    //         controller.items()[controller.menu.selected()]?.prompt.delivery === "steer" ? "enter queue" : "enter steer",
    //         deleteShortcut() ? `${deleteShortcut()} delete` : undefined,
    //         undoShortcut() ? `${undoShortcut()} undo` : undefined,
    // // ... (truncated 23 lines)
}
pub fn RunVariantSelectBody(_props______theme__Accessor_RunFooterTheme____variants__Accessor_string______current__Accessor_string___undefined____onClose________void___onSelect___variant__string___undefined_____void___mono___boolean__: String) {
    // const entries = createMemo<VariantEntry[]>(() => [
    //     {
    //       category: "",
    //       display: "Default",
    //       footer: props.current() === undefined ? "current" : undefined,
    //       footerTone: "selection",
    //       keywords: "default",
    //       variant: undefined,
    //       current: props.current() === undefined,
    //     },
    //     ...props.variants().map((variant) => ({
    //       category: "",
    //       display: variant,
    //       footer: props.current() === variant ? "current" : undefined,
    //       footerTone: "selection" as const,
    //       keywords: variant,
    //       variant,
    //       current: props.current() === variant,
    //     })),
    //   ])
    //   const controller = createSearchablePanelController({
    //     entries,
    //     limit: PANEL_LIST_ROWS,
    //     onClose: props.onClose,
    //     onSelect: (item) => props.onSelect(item.variant),
    //     isCurrent: (item) => item.current,
    //   })
    //
    //   return (
    //     <PanelShell
    //       title="Select variant"
    //       layout={controller.layout()}
    //       query={controller.query()}
    //       count={controller.items().length}
    //       total={entries().length}
    //       placeholder="Search"
    //       theme={props.theme}
    //       inputRef={controller.inputRef}
    //       onQuery={controller.setQuery}
    //       mono={props.mono}
    //     >
    //       <RunFooterMenu
    //         theme={props.theme}
    //         items={controller.items}
    //         selected={controller.menu.selected}
    //         offset={controller.menu.offset}
    //         rows={controller.menu.limit}
    //         limit={controller.menu.limit()}
    //         compact={controller.layout().compact}
    //         empty="No results found"
    //         border={false}
    //         paddingLeft={panelPad(props.mono)}
    //         paddingRight={panelPad(props.mono)}
    //         grouped={false}
    //         background
    //         mono={props.mono}
    //       />
    //     </PanelShell>
    //   )
}
pub fn RunModelSelectBody(_props______theme__Accessor_RunFooterTheme____providers__Accessor_RunProvider_____undefined____current__Accessor_RunInput__model______onClose________void___onSelect___model__NonNullable_RunInput__model________void___mono___boolean__: String) {
    // const entries = createMemo<ModelEntry[]>(() =>
    //     (props.providers() ?? [])
    //       .flatMap((provider) =>
    //         Object.entries(provider.models)
    //           .filter(([, model]) => model.status !== "deprecated")
    //           .map(([modelID, model]) => {
    //             const title = model.name ?? modelID
    //             const current = props.current()?.providerID === provider.id && props.current()?.modelID === modelID
    //             const footer = current
    //               ? "current"
    //               : model.cost?.input === 0 && provider.id === "romacode"
    //                 ? "Free"
    //                 : title !== modelID
    //                   ? modelID
    //                   : undefined
    //             return {
    //               providerID: provider.id,
    //               modelID,
    //               providerName: provider.name,
    //               category: provider.name,
    //               display: title,
    //               footer,
    //               footerTone: current ? ("selection" as const) : undefined,
    //               keywords: `${provider.id} ${provider.name} ${modelID} ${title} ${footer ?? ""}`,
    //               current,
    //             }
    //           }),
    //       )
    //       .sort((a, b) => {
    //         const provider = Number(a.providerID !== "romacode") - Number(b.providerID !== "romacode")
    //         if (provider !== 0) {
    //           return provider
    //         }
    //
    //         const name = a.providerName.localeCompare(b.providerName)
    //         if (name !== 0) {
    //           return name
    //         }
    //
    //         return a.display.localeCompare(b.display)
    //       }),
    //   )
    //   const controller = createSearchablePanelController({
    //     entries,
    //     limit: PANEL_LIST_ROWS,
    //     onClose: props.onClose,
    //     onSelect: (item) => props.onSelect({ providerID: item.providerID, modelID: item.modelID }),
    //     isCurrent: (item) => item.current,
    //   })
    //
    //   return (
    //     <PanelShell
    //       title="Select model"
    //       layout={controller.layout()}
    //       query={controller.query()}
    //       count={controller.items().length}
    //       total={entries().length}
    //       placeholder="Search"
    //       theme={props.theme}
    //       inputRef={controller.inputRef}
    // // ... (truncated 27 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */














type PanelEntry = RunFooterMenuItem & {
  category: string
  keywords?: string
}

type CommandEntry =
  | (PanelEntry & { action: "agent" })
  | (PanelEntry & { action: "model" })
  | (PanelEntry & { action: "editor" })
  | (PanelEntry & { action: "queued" })
  | (PanelEntry & { action: "subagent" })
  | (PanelEntry & { action: "status" })
  | (PanelEntry & { action: "variant.cycle" })
  | (PanelEntry & { action: "variant.list" })
  | (PanelEntry & { action: "settings" })
  | (PanelEntry & { action: "slash"; name: string })
  | (PanelEntry & { action: "clear" })
  | (PanelEntry & { action: "exit" })

type ModelEntry = PanelEntry & {
  providerID: string
  modelID: string
  providerName: string
  current: boolean
}

type AgentEntry = PanelEntry & {
  id: string
  current: boolean
}

type VariantEntry = PanelEntry & {
  variant: string | undefined
  current: boolean
}

type QueuedPromptEntry = PanelEntry & {
  prompt: FooterQueuedPrompt
}

type SubagentEntry = PanelEntry & {
  sessionID: string
  current: boolean
}

type SettingEntry = PanelEntry & {
  key: keyof MiniSettings | "verbosity"
}

const PANEL_PAD = 2
const panelPad = (mono?: boolean) => (mono ? 1 : PANEL_PAD)
const PANEL_LIST_ROWS = 10
const PANEL_FRAME_ROWS = 6
const SUBAGENT_LIST_ROWS = 12

const HALF_BLOCK_BORDER = {
  topLeft: "",
  bottomLeft: "",
  vertical: "",
  topRight: "",
  bottomRight: "",
  horizontal: "▀",
  bottomT: "",
  topT: "",
  cross: "",
  leftT: "",
  rightT: "",
}

function countLabel(count: number, total: number, query: string) {
  if (!query.trim()) {
    return `${total}`
  }

  return `${count}/${total}`
}

function subagentStatusLabel(status: FooterSubagentTab["status"]) {
  if (status === "completed") {
    return "done"
  }

  if (status === "cancelled") {
    return "cancelled"
  }

  if (status === "error") {
    return "error"
  }

  return "running"
}

function match<T extends PanelEntry>(query: string, entries: T[]) {
  const text = query.trim()
  if (!text) {
    return entries
  }

  return fuzzysort
    .go(text, entries, { keys: ["display", "category", "description", "keywords"] })
    .map((item) => item.obj)
}

function createSearchablePanelController<T extends PanelEntry>(input: {
  entries: Accessor<T[]>
  limit: number
  onClose: () => void
  onSelect: (item: T) => void
  isCurrent?: (item: T) => boolean
  closeOnFirstUp?: boolean
  onKey?: (event: KeyEvent, item: T | undefined) => boolean
  onRows?: (rows: number) => void
}) {
  const renderer = useRenderer()
  const term = useTerminalDimensions()
  const layout = createMemo(() => {
    term()
    // The panel mounts before the footer expands, so its initial render height is stale.
    return footerPanelLayout(renderer.terminalHeight, input.limit)
  })
  let field: InputRenderable | undefined
  const [query, setQuery] = createSignal("")
  const items = createMemo<T[]>(() => match(query(), input.entries()))
  const menu = createFooterMenuState({ count: () => items().length, limit: () => layout().limit })
  const selected = () => items()[menu.selected()]

  createEffect(() => {
    query()
    menu.reset()
  })

  createEffect(() => {
    if (!input.isCurrent || query().trim()) {
      return
    }

    const index = items().findIndex(input.isCurrent)
    if (index !== -1) {
      menu.reveal(index)
    }
  })

  createEffect(() => {
    input.onRows?.(menu.rows() + layout().frame)
  })

  useKeyboard((event) => {
    if (event.defaultPrevented) {
      return
    }

    if (input.onKey?.(event, selected())) {
      return
    }

    const name = event.name.toLowerCase()
    if (input.closeOnFirstUp && name === "up" && menu.selected() === 0) {
      event.preventDefault()
      input.onClose()
      return
    }

    const ctrl = event.ctrl && !event.meta && !event.shift && !event.super
    if (name === "escape" || (ctrl && name === "c")) {
      event.preventDefault()
      input.onClose()
      return
    }

    if (name === "up" || (ctrl && name === "p")) {
      event.preventDefault()
      menu.move(-1)
      return
    }

    if (name === "down" || (ctrl && name === "n")) {
      event.preventDefault()
      menu.move(1)
      return
    }

    if (name === "pageup") {
      event.preventDefault()
      menu.reveal(menu.selected() - Math.max(1, menu.limit() - 1))
      return
    }

    if (name === "pagedown") {
      event.preventDefault()
      menu.reveal(menu.selected() + Math.max(1, menu.limit() - 1))
      return
    }

    if (name === "home") {
      event.preventDefault()
      menu.reveal(0)
      return
    }

    if (name === "end") {
      event.preventDefault()
      menu.reveal(Number.POSITIVE_INFINITY)
      return
    }

    if (name === "return") {
      event.preventDefault()
      const item = selected()
      if (item) {
        input.onSelect(item)
      }
      return
    }

    if (ctrl && name === "u") {
      event.preventDefault()
      setQuery("")
      field?.setText("")
    }
  })

  return {
    query,
    setQuery,
    items,
    menu,
    layout,
    inputRef(input: InputRenderable) {
      field = input
    },
  }
}

function PanelShell(props: {
  title: string
  countVisible?: boolean
  query: string
  count: number
  total: number
  placeholder: string
  theme: Accessor<RunFooterTheme>
  inputRef: (input: InputRenderable) => void
  onQuery: (query: string) => void
  children: JSX.Element
  hint?: string
  mono?: boolean
  background?: boolean
  layout: ReturnType<typeof footerPanelLayout>
}) {
  const term = useTerminalDimensions()
  const pad = () => (term().width < FOOTER_COMPACT_WIDTH ? 1 : panelPad(props.mono))
  const header = createMemo(() => {
    const width = Math.max(0, term().width - pad() * 2 - 4)
    const title = footerMenuText(props.title, width, props.mono)
    const count = countLabel(props.count, props.total, props.query)
    const showCount = props.countVisible !== false && stringWidth(props.title) + stringWidth(count) "#;
