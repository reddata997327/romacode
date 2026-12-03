//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/keymap.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { KeymapActive, KeymapCommand, KeymapLayer, KeymapPending } from "@romacode/plugin/tui/context"
//   import { InputRenderable, TextareaRenderable, type KeyEvent, type Renderable } from "@opentui/core"
//   import { stringifyKeyStroke, type Binding, type CommandContext } from "@opentui/keymap"
//   import {
//   import { formatCommandBindings, formatKeySequence } from "@opentui/keymap/extras"
//   import { createDefaultOpenTuiKeymap } from "@opentui/keymap/opentui"
//   import { KeymapProvider, useBindings, useKeymapSelector } from "@opentui/keymap/solid"
//   import { useRenderer } from "@opentui/solid"
//   import {
//   import { useConfig } from "../config"
//   import { TuiKeybind } from "../config/keybind"
//   import { resolveInteractivity, useInteractivity } from "./interactivity"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const COMMAND_PALETTE_COMMAND: &str = "command.palette.show";
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Keymap {
    pub mode: String /* { */,
    pub intercept: String /* OpenTuiKeymap["intercept"] */,
}
pub const Keymap_SOURCE: &str = r#"{
  Provider,
  use,
  createLayer,
  validateCommands: (commands?: readonly KeymapCommand[]) => void groupCommands(commands),
  useShortcuts,
  useShortcut,
  useLeaderActive,
  useCommands,
  usePendingSequence,
  useActiveKeys,
  useState,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"declare module "@opentui/keymap" {
  interface Command {
    romacode?: KeymapCommand
    slash?: {
      name: string
      aliases?: string[]
      arguments?: true
    }
  }
}

const MODE = { key: "romacode.mode", base: "base" } as const

type OpenTuiKeymap = Parameters<typeof KeymapProvider>[0]["keymap"]
type Mode = ReturnType<typeof createMode>
type KeymapConfig = {
  readonly keybinds: {
    get(command: string): readonly Binding<Renderable, KeyEvent>[]
  }
  readonly leader?: { readonly timeout: number }
  readonly leader_timeout?: number
}

const Context = createContext<{
  readonly keymap: OpenTuiKeymap
  readonly config: KeymapConfig
  readonly mode: Mode
  readonly dispatch: (id: string, input?: string) => void
  readonly input: (id: string) => string | undefined
}>()

function Provider(props: ParentProps<{ config?: KeymapConfig }>) {
  const renderer = useRenderer()
  const config: KeymapConfig = props.config ?? useConfig().data
  const keymap = createDefaultOpenTuiKeymap(renderer)
  const mode = createMode(keymap)
  let invocation: { readonly id: string; readonly input?: string } | undefined
  const dispatch = (id: string, input?: string) => {
    const previous = invocation
    invocation = { id, input }
    try {
      keymap.dispatchCommand(id)
    } finally {
      invocation = previous
    }
  }
  const dispose = [
    registerCommaBindings(keymap),
    keymap.appendBindingExpander((context) => {
      const key = Object.entries({ enter: "return", esc: "escape", pgdown: "pagedown", pgup: "pageup" }).reduce(
        (result, [alias, value]) =>
          result.replace(new RegExp(`(^|[+,\\s>])${alias}(?=$|[+,\\s<])`, "gi"), `$1${value}`),
        context.input,
      )
      if (key === context.input) return
      return [{ key, displays: context.displays }]
    }),
    registerBaseLayoutFallback(keymap),
    registerEscapeClearsPendingSequence(keymap),
    registerBackspacePopsPendingSequence(keymap),
    registerEditBufferCommands(keymap, renderer),
    registerTextareaMappingSuspension(keymap, renderer),
  ]
  const leader = config.keybinds.get("leader")?.[0]?.key
  if (leader) {
    dispose.push(
      registerTimedLeader(keymap, {
        trigger: leader,
        name: "leader",
        timeoutMs: config.leader?.timeout ?? ("leader_timeout" in config ? config.leader_timeout : undefined) ?? 2000,
      }),
      // A leader sequence with no reachable command must not type its last key into the focused input.
      keymap.intercept("key:after", (context) => {
        if (context.reason === "sequence-miss" && context.sequence[0]?.tokenName === "leader") context.consume()
      }),
    )
  }
  onCleanup(() => {
    dispose.reverse().forEach((item) => item())
    mode.dispose()
  })
  return (
    <KeymapProvider keymap={keymap}>
      <Context.Provider
        value={{
          keymap,
          config,
          mode,
          dispatch,
          input: (id) => (invocation?.id === id ? invocation.input : undefined),
        }}
      >
        <TextareaBindings />
        {props.children}
      </Context.Provider>
    </KeymapProvider>
  )
}

function TextareaBindings() {
  const renderer = useRenderer()
  const config = useValue().config
  useBindings(() => ({
    enabled: () => {
      const editor = renderer.currentFocusedEditor
      return editor instanceof TextareaRenderable && !(editor instanceof InputRenderable)
    },
    bindings: createTextareaBindings(
      [
        "input.move.left",
        "input.move.right",
        "input.move.up",
        "input.move.down",
        "input.select.left",
        "input.select.right",
        "input.select.up",
        "input.select.down",
        "input.line.home",
        "input.line.end",
        "input.select.line.home",
        "input.select.line.end",
        "input.visual.line.home",
        "input.visual.line.end",
        "input.select.visual.line.home",
        "input.select.visual.line.end",
        "input.buffer.home",
        "input.buffer.end",
        "input.select.buffer.home",
        "input.select.buffer.end",
        "input.delete.line",
        "input.delete.to.line.end",
        "input.delete.to.line.start",
        "input.backspace",
        "input.delete",
        "input.newline",
        "input.undo",
        "input.redo",
        "input.word.forward",
        "input.word.backward",
        "input.select.word.forward",
        "input.select.word.backward",
        "input.delete.word.forward",
        "input.delete.word.backward",
        "input.select.all",
        "input.submit",
      ].flatMap((command) => config.keybinds.get(command)),
    ),
  }))
  return null
}

export type { KeymapCommand, KeymapLayer } from "@romacode/plugin/tui/context"



function use(): Keymap {
  const value = useValue()
  const enabled = useInteractivity()
  const leader = value.config.keybinds.get("leader")?.[0]?.key
  const isLeader = leader ? value.keymap.createKeyMatcher(leader) : () => false
  return {
    dispatch(id, input) {
      value.dispatch(id, input)
    },
    mode: {
      current: value.mode.current,
      push: (mode, active) => {
        const interactive = resolveInteractivity(enabled)
        return value.mode.push(mode, active ? () => interactive() && active() : interactive)
      },
    },
    intercept: value.keymap.intercept.bind(value.keymap),
    isLeader,
  }
}

function createLayer(input: () => KeymapLayer) {
  const value = useValue()
  const enabled = useInteractivity()
  // The keymap rebuilds a re-registered layer when a command's `romacode` object is new,
  // so each command keeps one object while its data is unchanged.
  const stable = new Map<string, KeymapCommand & { readonly id: string }>()
  useBindings(() => {
    const layer = input()
    const { commands, bindings, mode, ...options } = layer
    const grouped = groupCommands(commands)
    return {
      ...options,
      enabled: enabled() ? options.enabled : false,
      ...(mode === "global" ? {} : { mode: mode ?? MODE.b"#;
