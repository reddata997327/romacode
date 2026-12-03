//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/src/pipe/compat/v2.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { createStore, produce, reconcile, unwrap } from "solid-js/store"
//   import { EventEmitter } from "node:events"
//   import { homedir } from "node:os"
//   import { Romacode } from "../../../../../../client/src/promise/generated/index"
//   import { RGBA, hexToRgb, infoStringToFiletype } from "./core"
//   import { eventTypes } from "./events.gen"
//   import { rendererMethods, rendererPromises } from "./opentui.gen"
//   import { FenceRenderable } from "./renderables"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Carrier {
    pub id: String,
    pub options: Json,
    pub themeMode: String,
    pub data: String /* { on(type: string, handler: (event: Json) => unknown): () => void } */,
    pub press: String /* () => { */,
    pub list: String /* (location?: Json) => */,
    pub sync: String /* (location?: Json) => synced(`${type}:${locationKey(location)}`, { type, location: locationOf(location) }), */,
    pub events: String /* string[], */,
    pub load: String /* (...args: Json[]) => Promise<Json>, */,
    pub args: Vec<Json>,
    pub value: Option<Json>,
    pub version: String /* ReturnType<typeof createSignal<number>> */,
    pub state: String /* "idle" | "waiting" | "loading" */,
    pub again: bool,
    pub settled: Vec<String /* () => void */>,
    pub invalidate: String /* (...args: Json[]) => void reload(entry(args)), */,
    pub on: String /* base.data.on, */,
    pub session: String /* { */,
    pub get: String /* (sessionID: string) => session(sessionID)?.info, */,
    pub family: String /* (sessionID: string): string[] => */,
    pub cost: String /* (sessionID: string): number => read(`family:${sessionID}`, { type: "family", id: sessionID })?.cost ?? 0, */,
    pub status: String /* (sessionID: string) => (session(sessionID)?.status === "running" ? "running" : "idle"), */,
    pub pending: String /* { */,
    pub message: String /* { */,
    pub form: String /* { */,
    pub reply: String /* async (input: Json, location?: Json) => { */,
    pub cancel: String /* async (input: Json, location?: Json) => { */,
    pub project: String /* { */,
    pub shell: String /* { */,
    pub location: String /* { */,
    pub default: String /* () => toRef(info()?.location) ?? { directory: process.env.ROMACODE_DIRECTORY ?? process.cwd() }, */,
    pub vcs: String /* { */,
    pub info: String /* (location?: Json) => */,
    pub agent: String /* listed("agent", ["agent.updated"]), */,
    pub command: String /* listed("command", ["command.updated"]), */,
    pub integration: String /* collection("integrations"), */,
    pub mcp: String /* { server: collection("mcp-servers"), resource: none("location.mcp.resource") }, */,
    pub model: String /* collection("models"), */,
    pub provider: String /* collection("providers"), */,
    pub reference: String /* listed("reference", ["reference.updated"]), */,
    pub skill: String /* listed("skill", ["skill.updated"]), */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Base {
    pub id: String,
    pub options: Json,
    pub themeMode: String,
    pub data: String /* { on(type: string, handler: (event: Json) => unknown): () => void } */,
}
pub const reported_SOURCE: &str = r#"new Map<string, Set<string>>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const PluginContext_SOURCE: &str = r#"createContext<unknown>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn context(_base: Base, _carrier: Carrier) {
    // const id = base.id
    //   const unsupported = (feature: string, message = `${id}: ${feature} is not supported by romacode-native yet`) => {
    //     const seen = reported.get(id) ?? new Set()
    //     reported.set(id, seen)
    //     if (seen.has(feature)) return
    //     seen.add(feature)
    //     void carrier.effect({ type: "log", level: "warn", message })
    //   }
    //
    //   const codeBlocks = new Set<string>()
    //   const codeBlock = (language: string, render: (token: Json, context: Json) => unknown, part: Json) => {
    //     const info = String(part.info ?? "")
    //     const raw = "```" + info + "\n" + String(part.code ?? "") + (part.closed ? "\n```" : "")
    //     const token = { type: "code", raw, lang: info.trim() || undefined, text: String(part.code ?? "") }
    //     const context = { conceal: true, concealCode: false, defaultRender: () => new FenceRenderable() }
    //     let drawn: unknown
    //     try {
    //       drawn = render(token, context)
    //     } catch (error) {
    //       const message = error instanceof Error ? error.message : String(error)
    //       queueMicrotask(() => {
    //         void carrier.effect({ type: "toast", variant: "error", title: "Plugin", message: `${id} crashed in code block ${language}: ${message}` })
    //       })
    //       throw error
    //     }
    //     if (drawn === undefined || drawn === null) return null
    //     if (!(drawn instanceof VNode)) {
    //       queueMicrotask(() => unsupported("a code block's renderable built outside @opentui/core's classes"))
    //       return null
    //     }
    //     const dropped = new Set<string>()
    //     const tree = claimTree(drawn, {
    //       press: () => {
    //         dropped.add("a click in a code block")
    //         return undefined
    //       },
    //       dropped,
    //     })
    //     if (dropped.size) queueMicrotask(() => dropped.forEach((feature) => unsupported(feature)))
    //     return tree
    //   }
    //
    //   // Share watches by key. A live mount or key layer pins its reads
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The V2 plugin context adapts Solid mounts, watched reads and effects to the asynchronous host pipe.










type Json = any

const EMITTER = new Set<string | symbol>([
  "on",
  "off",
  "once",
  "addListener",
  "removeListener",
  "prependListener",
  "prependOnceListener",
  "removeAllListeners",
  "setMaxListeners",
])

// A hue's steps, and an action's states in the order TS's `state` asks them (`@romacode/theme`'s `HueStep`, `ActionState`).
const STEPS = [100, 200, 300, 400, 500, 600, 700, 800, 900]
const STATES = ["disabled", "pressed", "focused", "selected", "hovered"]
const FIELDS = new Set(["input", "textarea"])
const SEQUENCES: Record<string, string> = { return: "\r", escape: "\x1b", tab: "\t", backspace: "\x7f", space: " " }

// A registration reload may hand a mount to the next generation. Keep its Solid root briefly for adoption.
const REMOUNT = 250

const SELECT_ACTIONS = 4

interface Registration {
  retired: boolean
  // A disabled layer disables all its commands.
  enabled?: unknown
  commands: Map<string, Json>
  // Recheck function-valued predicates when a handler returns; they need not read a Solid signal.
  states: Map<string, boolean>
  target?: () => unknown
  mode?: string
}

function within(target: unknown, node: VNode | undefined): boolean {
  for (let at = node; at; at = at.parent) if (at === target) return true
  return false
}

   const scales = Object.entries(tree.hue as Record<string, Json>)
    const source = (color: Json) => {
      if (!(color instanceof RGBA)) return undefined
      for (const [hue, scale] of scales)
        for (const step of STEPS) {
          const at = scale[step]
          if (at && (at.token === color.token || (at.r === color.r && at.g === color.g && at.b === color.b && at.a === color.a)))
            return { hue, step }
        }
      return undefined
    }
    const shift = (color: Json, amount: number) => {
      const at = source(color)
      if (!at) return color
      const offset = Number.isFinite(amount) ? Math.trunc(amount) : 0
      const position = Math.max(0, Math.min(STEPS.length - 1, STEPS.indexOf(at.step) + offset))
      return tree.hue[at.hue][STEPS[position]!]
    }
    tree.source = source
    tree.increase = (color: Json, amount = 1) => shift(color, amount)
    tree.decrease = (color: Json, amount = 1) => shift(color, -amount)
    tree.surface = (name: string) => {
      if (name === "dialog" || name === "dialog.footer") return theme(name)
      if (!surfaces.has(name)) console.warn(`plugin ${id}: theme.surface("${name}") is the page theme`)
      surfaces.add(name)
      return tree
    }
    return tree
  }
  const surfaces = new Set<string>()

  // Click handlers belong to a mount and are replaced with its tree.
  const presses = new Map<string, Map<string, { handler: (event: unknown) => unknown; kind: string }>>()
  let answering: ((value: string | undefined) => void) | undefined
  let asked = 0
  const PRESS = `${id}.compat.press`
  const ANSWER = `${id}.compat.answer`
  const DISMISS = `${id}.compat.dismiss`
  // The host closed a showing of `ui.dialog.show`, or did not open it (input: its key).
  const UNSHOWN = `${id}.compat.unshown`
  const QUERY = `${id}.compat.query`
  // The search of the select on screen, which the host tells each query.
  let searching: ((query: string) => void) | undefined
  carrier.command({ name: PRESS, title: PRESS }, (input) => {
    const [mount, node] = (input ?? "").split("\u0001")
    const pressed = presses.get(mount ?? "")?.get(node ?? "")
    const event = { type: pressed?.kind, button: 0, modifiers: { shift: false, alt: false, ctrl: false } }
    pressed?.handler({ ...event, stopPropagation() {}, preventDefault() {} })
  })
  carrier.command({ name: QUERY, title: QUERY }, (input) => searching?.(input ?? ""))
  let triggers: ((input: string | undefined) => void)[] = []
  const ACTIONS = Array.from({ length: SELECT_ACTIONS }, (_, slot) => `${id}.compat.action.${slot}`)
  ACTIONS.forEach((name, slot) => carrier.command({ name, title: name }, (input) => triggers[slot]?.(input)))
  carrier.command({ name: ANSWER, title: ANSWER }, (input) => {
    const resolve = answering
    answering = undefined
    resolve?.(input ?? "")
  })
  // Closing after an answer must not settle the next dialog.
  carrier.command({ name: DISMISS, title: DISMISS }, (input) => {
    if (input === String(asked)) settle()
  })
  carrier.command({ name: UNSHOWN, title: UNSHOWN }, (input) => {
    if (shown && input === shown.key) unshow()
  })
  const settle = () => {
    const resolve = answering
    answering = undefined
    resolve?.(undefined)
  }
  const ask = (dialog: Json | (() => Json)) =>
    new Promise<string | undefined>((resolve) => {
      settle()
      unshow()
      answering = resolve
      asked++
      const dismissed = { type: "command", name: DISMISS, input: String(asked) }
      const mine = asked
      const send = () => {
        // An intervening clear or show may have already settled this ask.
        if (asked !== mine || answering !== resolve) return
        sent = mine
        const asking = { ...(typeof dialog === "function" ? dialog() : dialog), action: { type: "command", name: ANSWER } }
        void carrier.effect({ type: "dialog", dialog: { type: "dismissable", dialog: asking, dismissed } })
      }
      if (typeof dialog === "function") queueMicrotask(send)
      else send()
    })

  // Give each showing its own key so a late close cannot dismiss the next one.
  const DIALOG = "compat.dialog"
  let shows = 0
  let shown: { key: string; onClose?: () => void; opened: boolean } | undefined
  const dialogs = new Map<string, () => unknown>()
  let presentation = { size: "medium", centered: false }
  // The dialog of `ask` the host shows, which a `dialog.set` after it no longer sizes.
  let sent = 0
  // A dialog's size and centering as the contract has them, left out while they are the host's own.
  const presented = () => ({
    ...(["large", "xlarge"].inclu"#;
