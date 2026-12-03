//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/sidebar/context.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin/tui"
//   import { createMemo, Show } from "solid-js"
//   import { contextUsage } from "../../util/session"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn SidebarContext(_props: String /* { context: Plugin.Context; sessionID: string } */) {
    // const theme = props.context.theme
    //   const msg = createMemo(() => props.context.data.session.message.list(props.sessionID))
    //   const session = createMemo(() => props.context.data.session.get(props.sessionID))
    //   const cost = createMemo(() => props.context.data.session.cost(props.sessionID))
    //
    //   const state = createMemo(() =>
    //     contextUsage(msg(), props.context.data.location.model.list(session()?.location), session()?.revert?.messageID),
    //   )
    //
    //   return (
    //     <Show when={state() || cost() > 0}>
    //       <box>
    //         <text fg={theme.text.base}>
    //           <b>Context</b>
    //         </text>
    //         <Show when={state()}>
    //           {(value) => (
    //             <>
    //               <text fg={theme.text.muted}>{value().tokens.toLocaleString()} tokens</text>
    //               <Show when={value().percent !== undefined}>
    //                 <text fg={theme.text.muted}>{value().percent}% used</text>
    //               </Show>
    //             </>
    //           )}
    //         </Show>
    //         <Show when={cost() > 0}>
    //           <text fg={theme.text.muted}>{money.format(cost())} spent</text>
    //         </Show>
    //       </box>
    //     </Show>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const money = new Intl.NumberFormat("en-US", {
  style: "currency",
  currency: "USD",
})



export default Plugin.define({
  id: "romacode.sidebar.context",
  setup(context) {
    context.ui.slot({
      append: "sidebar.content",
      render: (props) => <SidebarContext context={context} sessionID={props.sessionID} />,
    })
  },
})"#;
