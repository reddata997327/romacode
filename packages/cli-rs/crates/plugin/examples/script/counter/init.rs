//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/script/counter/init.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { KEEP, click, column, command, define, show, span, text } from "romacode:plugin"
//   import type { Read } from "romacode:plugin"
//   import shout from "./shout.ts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A counter in the sidebar that `/count` and a click raise and storage keeps,
// `/count-reset` asks before it clears it, a toast on a finished session, and a `shout` fence.



const COUNT = "count"

function stored(read: Read): number {
  const value = read.storageGet(COUNT) as { value?: number } | undefined
  return value && typeof value.value === "number" ? value.value : 0
}

export default define((setup) => {
  setup.storageKey(COUNT)
  setup.command({ name: "counter.count", title: "Count", slash: "count", palette: true }, (host) => {
    host.storageSet(COUNT, { value: stored(host) + 1 })
  })
  setup.command({ name: "counter.reset", title: "Reset the count", slash: "count-reset", palette: true }, (host) => {
    host.dialog({
      type: "confirm",
      title: "Reset the count?",
      message: `The count is ${stored(host)}.`,
      action: command("counter.reset.answer"),
    })
  })
  // The confirm's answer: "true" for Confirm, "false" for Cancel and escape.
  setup.command({ name: "counter.reset.answer" }, (host, answer) => {
    if (answer === "true") {
      host.storageSet(COUNT, { value: 0 })
      host.toast({ variant: "info", title: "Counter", message: "The count is 0" })
    }
  })
  setup.slot({ path: "sidebar.content" }, (read, _, changed) => {
    if (!(changed.all || changed.local)) {
      return KEEP
    }
    const count = text([span(`Counted ${stored(read)}`, { fg: "text.muted" })])
    return show(column([count], { on_click: click("counter.count") }))
  })
  setup.onEvent(["session.execution.succeeded"], (host) => {
    host.toast({ variant: "info", title: "Counter", message: "A session finished" })
  })
  setup.codeBlock("shout", shout)
})"#;
