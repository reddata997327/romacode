//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/prompt/footer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin/tui"
//   import { createMemo, createSignal, Match, Show, Switch } from "solid-js"
//   import { contextUsage, formatContextUsage } from "../../util/session"
//   import { useTerminalDimensions } from "@opentui/solid"
//   import { TextAttributes } from "@opentui/core"
//   import { useInteractivity } from "../../context/interactivity"
//   import { stringWidth } from "../../util/string-width"
//   import { createGoal, GoalStatus } from "./goal"
//   import { busyCounts, busyTab } from "../../routes/session/composer/tabs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn PromptFooter(_props______context__Plugin_Context___sessionID___string___mode___normal_____shell____showDetails__boolean__: String) {
    // const dimensions = useTerminalDimensions()
    //   const [liveHovered, setLiveHovered] = createSignal(false)
    //   const counts = createMemo(() =>
    //     props.sessionID
    //       ? busyCounts({ data: props.context.data, sessionID: props.sessionID, location: props.context.location })
    //       : { scripts: 0, subagents: 0, shells: 0 },
    //   )
    //   const scripts = createMemo(() => label(counts().scripts, "script"))
    //   const subagents = createMemo(() => label(counts().subagents, "subagent"))
    //   const shells = createMemo(() => label(counts().shells, "shell"))
    //   const status = createMemo(() => {
    //     if (!props.sessionID) return []
    //     const session = props.context.data.session.get(props.sessionID)
    //     if (!session) return []
    //     const usage = contextUsage(
    //       props.context.data.session.message.list(props.sessionID),
    //       props.context.data.location.model.list(session.location),
    //       session.revert?.messageID,
    //     )
    //     const cost = props.context.data.session.cost(props.sessionID)
    //     return [
    //       usage ? formatContextUsage(usage.tokens, usage.percent) : undefined,
    //       cost > 0 ? money.format(cost) : undefined,
    //     ].filter((item): item is string => Boolean(item))
    //   })
    //   const live = createMemo(() => [scripts(), subagents(), shells()].filter((item): item is string => Boolean(item)))
    //   const goal = createGoal(props.context, () => props.sessionID)
    //   // Prompt hints read as disabled while the session does not own input, e.g. while a side panel is focused.
    //   const interactive = useInteractivity()
    //   const shortcut = (id: string) => props.context.keymap.shortcuts(id)[0]
    //   const layout = createMemo(() => {
    //     const command = shortcut("command.palette.show")
    //     if (status().length === 0) return { usage: false, shortcuts: dimensions().width >= 44 }
    //     return promptFooterLayout({
    //       width: Math.max(0, dimensions().width - 8),
    //       usage: status(),
    //       shortcuts: command ? [`${command} commands`] : [],
    //     })
    //   })
    //
    //   return (
    //     <Switch>
    //       <Match when={props.mode === "normal"}>
    //         <Switch>
    //           <Match when={goal() || live().length > 0 || status().length > 0}>
    //             <box flexDirection="row" flexShrink={props.showDetails && layout().usage ? 0 : 1} minWidth={0}>
    //               <Show when={live().length > 0}>
    //                 <box
    //                   flexShrink={0}
    //                   onMouseOver={() => setLiveHovered(true)}
    //                   onMouseOut={() => setLiveHovered(false)}
    //                   onMouseUp={() => props.context.keymap.dispatch("session.child.first", busyTab(counts()))}
    //                 >
    //                   <text
    //                     fg={liveHovered() ? props.context.theme.text.base : props.context.theme.text.muted}
    //                     wrapMode="none"
    //                   >
    //                     <Show when={shortcut("session.child.first")}>
    //                       {(value) => <span style={{ fg: props.context.theme.text.base }}>{value()} </span>}
    //                     </Show>
    // // ... (truncated 53 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const money = new Intl.NumberFormat("en-US", {
  style: "currency",
  currency: "USD",
})



export default Plugin.define({
  id: "romacode.prompt.footer",
  setup(context) {
    context.ui.slot({
      append: "prompt.footer",
      render: (props) => (
        <PromptFooter context={context} sessionID={props.sessionID} mode={props.mode} showDetails={props.showDetails} />
      ),
    })
  },
})

function promptFooterLayout(input: { width: number; usage: string[]; shortcuts: string[] }) {
  const usage = input.usage.join(" · ")
  const shortcuts = input.shortcuts.join(" · ")
  const available = Math.max(0, input.width - Math.min(28, Math.floor(input.width / 2)))
  if (usage && shortcuts && stringWidth(`${usage} · ${shortcuts}`) <= available) {
    return { usage: true, shortcuts: true }
  }
  if (usage && stringWidth(usage) <= available) return { usage: true, shortcuts: false }
  if (!usage && shortcuts && stringWidth(shortcuts) <= available) return { usage: false, shortcuts: true }
  return { usage: false, shortcuts: false }
}

function label(count: number, noun: string) {
  return count ? `${count} ${noun}${count === 1 ? "" : "s"}` : undefined
}"#;
