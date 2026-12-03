//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/src/script/prelude.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const contract: &str = "2.0";
pub const IMAGE_BOUNDS: &str = "image-bounds";
pub const FOCUS_INPUT: &str = "focus-input";
pub const FENCE_NODE: &str = "fence-node";
pub const KEEP_SOURCE: &str = r#"Object.freeze({ type: "keep" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const HIDE_SOURCE: &str = r#"Object.freeze({ type: "hide" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const client_SOURCE: &str = r#"rawClient"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sleep_SOURCE: &str = r#"rawSleep"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn dispatch(_call: String) {
    // const token = call[0]
    //   const entry = handlers[call[1]]
    //   setCanWait(entry.syncKind === null)
    //   try {
    //     const value = entry.fn(call[2], call[3], call[4])
    //     if (value && typeof value.then === "function") {
    //       if (entry.syncKind) {
    //         fail(token, "TypeError", "a " + entry.syncKind + " cannot wait", waitErrorStack(entry))
    //         return
    //       }
    //       value.then(
    //         (res) => {
    //           try {
    //             done(token, res)
    //           } catch (err) {
    //             reportError(token, err)
    //           }
    //         },
    //         (err) => reportTaskError(token, err),
    //       )
    //       return
    //     }
    //     done(token, value)
    //   } catch (err) {
    //     if (entry.syncKind === null) {
    //       reportTaskError(token, err)
    //       return
    //     }
    //     reportError(token, err)
    //   } finally {
    //     // Continuations woken after dispatch return run as tasks.
    //     setCanWait(true)
    //   }
}
pub fn spawn(_f: String, ____args: String) {
    // if (typeof f !== "function") throw new TypeError("spawn needs a function")
    //   const prev = setCanWait(true)
    //   try {
    //     const result = f(...args)
    //     if (result && typeof result.then === "function") {
    //       result.then(undefined, (err) => reportTaskError(0, err))
    //     }
    //   } catch (err) {
    //     reportTaskError(0, err)
    //   } finally {
    //     setCanWait(prev)
    //   }
}
pub fn all(_fns: String) {
    // parkTry("all", false)
    //   const list = Array.from(fns)
    //   if (list.length === 0) return Promise.resolve([])
    //   const owner = rawOwner()
    //   parkTry("all")
    //   return new Promise((resolve, reject) => {
    //     const results = new Array(list.length)
    //     let left = list.length
    //     let failed = false
    //     let failure = null
    //     let settled = false
    //     const finish = () => {
    //       if (settled) return
    //       settled = true
    //       parkDone()
    //       rawSetOwner(owner)
    //       if (failed) reject(failure)
    //       else resolve(results)
    //     }
    //     for (let i = 0; i < list.length; i++) {
    //       const idx = i
    //       const onOk = (val) => {
    //         results[idx] = val
    //         if (--left === 0) finish()
    //       }
    //       const onErr = (err) => {
    //         if (!failed) {
    //           failed = true
    //           failure = err
    //         }
    //         if (--left === 0) finish()
    //       }
    //       try {
    //         const res = list[idx]()
    //         if (res && typeof res.then === "function") res.then(onOk, onErr)
    //         else onOk(res)
    //       } catch (err) {
    //         onErr(err)
    //       }
    //     }
    //   })
}
pub fn every(_ms: String, _f: String) {
    // if (typeof f !== "function") throw new TypeError("every needs a function")
    //   spawn(async () => {
    //     for (;;) {
    //       await sleep(ms)
    //       if ((await f(activeHost)) === false) return
    //     }
    //   })
}
pub fn define(_setup: String) {
    // if (typeof setup !== "function") throw new TypeError("define needs a setup function")
    //   return Object.freeze({ setup, stack: new Error().stack || "" })
}
pub fn tasked() {
    // setCanWait(false)
    //   const readObj = Object.freeze({ ...rawRead })
    //   const dialogs = new Map()
    //   const slots = new Array(SLOTS).fill(null)
    //   const closedCmd = setupId + ".task.closed"
    //   let shown = 0
    //
    //   function askDialog(name, kind, spec) {
    //     parkTry(name)
    //     const owner = rawOwner()
    //     shown += 1
    //     const number = shown
    //     let slot = null
    //     try {
    //       const shape = { ...spec, type: kind }
    //       delete shape.key
    //       if (kind !== "alert") {
    //         slot = slots.indexOf(null)
    //         if (slot === -1) {
    //           parkDone()
    //           return Promise.resolve(undefined)
    //         }
    //         slots[slot] = number
    //         shape.action = { type: "command", name: setupId + ".task.answer." + slot }
    //       }
    //       rawHost.dialog({
    //         type: "dismissable",
    //         dialog: shape,
    //         dismissed: { type: "command", name: closedCmd, input: String(number) },
    //       })
    //     } catch (err) {
    //       if (slot !== null) slots[slot] = null
    //       parkDone()
    //       throw err
    //     }
    //     return new Promise((resolve) => {
    //       dialogs.set(number, { resolve, kind, slot, owner })
    //     })
    //   }
    //
    //   const hostObj = Object.freeze({
    //     ...rawHost,
    //     select: (spec) => askDialog("host.select", "select", spec),
    //     prompt: (spec) => askDialog("host.prompt", "prompt", spec),
    //     confirm: (spec) => askDialog("host.confirm", "confirm", spec),
    //     alert: (spec) => askDialog("host.alert", "alert", spec),
    //   })
    //   activeHost = hostObj
    //
    //   // Hidden answer and close commands for waiting dialogs (same 64 slots + closed name as the Rust SDK).
    //   for (let i = 0; i < SLOTS; i++) {
    //     const slot = i
    //     regCommand(
    //       { name: setupId + ".task.answer." + slot },
    //       registerHandler((input) => {
    //         const number = slots[slot]
    //         slots[slot] = null
    //         if (number === null) return
    //         const asked = dialogs.get(number)
    //         if (!asked) return
    // // ... (truncated 80 lines)
}
pub fn span(_text: String, _style: String) {
    // return style ? { text, ...style } : { text }
}
pub fn text(_content: String, _props: String) {
    // const spans = typeof content === "string" ? [{ text: content }] : content
    //   return props ? { type: "text", spans, ...props } : { type: "text", spans }
}
pub fn column(_children: String, _props: String) {
    // return props ? { type: "box", row: false, children, ...props } : { type: "box", row: false, children }
}
pub fn row(_children: String, _props: String) {
    // return props ? { type: "box", row: true, children, ...props } : { type: "box", row: true, children }
}
pub fn show(_node: String) {
    // return { type: "show", node }
}
pub fn command(_name: String, _input: String) {
    // return input === undefined ? { type: "command", name } : { type: "command", name, input }
}
pub fn click(_name: String, _input: String) {
    // return { action: command(name, input), on: "up" }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// romacode:plugin: host-marked plugin API module so errors locate at the plugin's call frame and romacode:host stays
// unreachable from plugin code.

const SLOTS = 64
const CHANGED_LISTS = ["sessions", "lists", "messages", "locations"]
const handlers = []

let activeHost = null

function isExpectedTaskError(err) {
  return err && typeof err === "object" && (err.name === "HostError" || err.name === "AbortError")
}

function registerHandler(fn, syncKind = null, origin = null) {
  const id = handlers.length
  handlers.push({
    fn,
    syncKind,
    origin: syncKind !== null ? origin || fn : null,
    stack: syncKind !== null ? new Error().stack || "" : "",
  })
  return id
}

function waitErrorStack(entry) {
  const loc = entry.origin ? rawLocate(Function.prototype.toString.call(entry.origin)) : undefined
  const name = entry.origin && entry.origin.name ? entry.origin.name : "<anonymous>"
  const frame = loc ? "    at " + name + " (" + loc + ")" : ""
  if (!frame) return entry.stack
  if (!entry.stack) return frame
  return frame + "\n" + entry.stack
}

// Always pass `changed` as a lazy facade backed by a bitmask and `rawChanged(field)` instead of guessing arity
// from `fn.length` (which stops at rest/default parameters and misses `...args` or `arguments`).
function makeChanged(flags) {
  if (flags === 1) return { all: true }
  if (flags === 0) return {}
  const c = {}
  if (flags & 1) c.all = true
  if (flags & 2) c.local = true
  if (flags & 4) c.size = true
  if (flags & 8) c.woken = true
  for (let i = 0; i < 4; i++) {
    if (flags & (16 << i)) {
      const idx = i
      let v
      Object.defineProperty(c, CHANGED_LISTS[idx], {
        enumerable: true,
        configurable: true,
        get() {
          return v !== undefined ? v : (v = rawChanged(idx))
        },
      })
    }
  }
  return c
}

function reportError(token, err) {
  if (err && typeof err === "object") {
    const name = typeof err.name === "string" ? err.name : "Error"
    const message = typeof err.message === "string" ? err.message : String(err)
    const stack = typeof err.stack === "string" ? err.stack : ""
    fail(token, name, message, stack)
    return
  }
  fail(token, "", String(err), "")
}

function reportTaskError(token, err) {
  if (isExpectedTaskError(err)) {
    taskEnded(err.name, typeof err.message === "string" ? err.message : String(err))
    if (token !== 0) done(token, undefined)
    return
  }
  reportError(token, err)
}"#;
