//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/anchor-view.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createSignal, onCleanup, type Accessor } from "solid-js"
//   import type { BoxRenderable } from "@romatui/core"
//   import type { JSX } from "@romatui/solid"
//   import type { SessionEntry, SessionNode } from "./grouping/session"
//   import { entryRef } from "./anchors"
//   import { use } from "./render-context"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn visitEntries(_nodes: Vec<String /* readonly SessionNode */>, _visit: String /* (entry: SessionEntry) => void */) {
    // nodes.forEach((node) => {
    //     if (node.type === "entry") visit(node.entry)
    //     if (node.type === "group") visitEntries(node.children, visit)
    //   })
}
pub fn useEntryAnchor(_props______entry__Accessor_SessionEntry___undefined____node__Accessor_BoxRenderable___undefined___: String) {
    // const ctx = use()
    //   createEffect(() => {
    //     const entry = props.entry()
    //     const node = props.node()
    //     const ref = entry && entryRef(entry)
    //     if (!ref || !node) return
    //     onCleanup(ctx.anchors.register({ target: { type: "part", ref }, node }))
    //   })
}
pub fn EntryAnchor(_props: String /* { entry: SessionEntry; children: JSX.Element; marginTop?: number } */) {
    // const [node, setNode] = createSignal<BoxRenderable>()
    //   useEntryAnchor({ entry: () => props.entry, node })
    //   return (
    //     <box ref={setNode} marginTop={props.marginTop} flexShrink={0}>
    //       {props.children}
    //     </box>
    //   )
}
pub fn GroupAnchor(_props: String /* { groupID: string | undefined; active: boolean; children: JSX.Element } */) {
    // const ctx = use()
    //   const [node, setNode] = createSignal<BoxRenderable>()
    //   createEffect(() => {
    //     const target = node()
    //     const groupID = props.groupID
    //     if (!target || !groupID || !props.active) return
    //     onCleanup(ctx.anchors.register({ target: { type: "group", groupID }, node: target }))
    //   })
    //   return (
    //     <box ref={setNode} flexDirection="column" flexShrink={0}>
    //       {props.children}
    //     </box>
    //   )
}
