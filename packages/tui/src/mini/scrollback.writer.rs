//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/scrollback.writer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createScrollbackWriter, useRenderer } from "@opentui/solid"
//   import {
//   import { For, Match, Switch, createMemo, onCleanup } from "solid-js"
//   import { entryBody, entryFlags } from "./entry.body"
//   import { monoMarkdownRenderable, monoMarkdownTableOptions } from "./mono"
//   import { entryColor, entryLook, entrySyntax } from "./scrollback.shared"
//   import { toolFiletype, toolStructuredFinal } from "./tool"
//   import { RUN_THEME_FALLBACK, transparent, type RunTheme } from "./theme"
//   import type { EntryLayout, RunEntryBody, ScrollbackOptions, StreamCommit, TurnSummary } from "./types"
//   import { todoMarker } from "../util/todo"
//   import { PatchDiff } from "../component/patch-diff"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns string | undefined).
pub fn entryGroupKey(_commit: StreamCommit) {
    // if (!commit.partID) {
    //     return undefined
    //   }
    //
    //   const part = `${commit.messageID ?? ""}\u0000${commit.partID}`
    //   if (toolStructuredFinal(commit)) {
    //     return `tool:${part}:final`
    //   }
    //
    //   return `${commit.kind}:${part}`
}
// Original TypeScript signature (returns boolean).
pub fn sameEntryGroup(_left: StreamCommit, _right: StreamCommit) {
    // if (!left) {
    //     return false
    //   }
    //
    //   const current = entryGroupKey(left)
    //   const next = entryGroupKey(right)
    //   return Boolean(current && next && current === next)
}
// Original TypeScript signature (returns number).
pub fn separatorRows(_prev: StreamCommit, _next: StreamCommit, _body: String /* RunEntryBody = entryBody(next) */) {
    // if (!prev || sameEntryGroup(prev, next)) {
    //     return 0
    //   }
    //
    //   if (entryLayout(prev) === "inline" && entryLayout(next, body) === "inline") {
    //     return 0
    //   }
    //
    //   return 1
}
pub fn RunEntryContent(_props______commit__StreamCommit___body___RunEntryBody___theme___RunTheme___opts___ScrollbackOptions__: String) {
    // const renderer = useRenderer()
    //   const borrowers: Renderable[] = []
    //   let fallback: SyntaxStyle | undefined
    //   const theme = createMemo(() => props.theme ?? RUN_THEME_FALLBACK)
    //   const body = createMemo(() => props.body ?? entryBody(props.commit, props.opts))
    //   const style = createMemo(() => entryLook(props.commit, theme().entry))
    //   const syntax = () => theme().block.syntax ?? (fallback ??= entrySyntax(RUN_THEME_FALLBACK, renderer.nativeScene))
    //   onCleanup(() => {
    //     if (!fallback) return
    //     // Solid defers removed-node destruction; release borrowers before their fallback style.
    //     borrowers.forEach((node) => node.destroyRecursively())
    //     fallback.destroy()
    //   })
    //   const color = createMemo(() => entryColor(props.commit, theme()))
    //   const suppressBackgrounds = createMemo(() => props.opts?.suppressBackgrounds === true)
    //   const diffBg = (color: ColorInput) => (suppressBackgrounds() ? transparent : color)
    //   const streaming = createMemo(() => props.commit.phase === "progress")
    //   const text = createMemo(() => {
    //     const next = body()
    //     return next.type === "text" ? next : undefined
    //   })
    //   const code = createMemo(() => {
    //     const next = body()
    //     return next.type === "code" ? next : undefined
    //   })
    //   const structured = createMemo(() => {
    //     const next = body()
    //     return next.type === "structured" ? next.snapshot : undefined
    //   })
    //   const markdown = createMemo(() => {
    //     const next = body()
    //     return next.type === "markdown" ? next : undefined
    //   })
    //   const code_snapshot = createMemo(() => {
    //     const next = structured()
    //     return next?.kind === "code" ? next : undefined
    //   })
    //   const diff_snapshot = createMemo(() => {
    //     const next = structured()
    //     return next?.kind === "diff" ? next : undefined
    //   })
    //   const task_snapshot = createMemo(() => {
    //     const next = structured()
    //     return next?.kind === "task" ? next : undefined
    //   })
    //   const todo_snapshot = createMemo(() => {
    //     const next = structured()
    //     return next?.kind === "todo" ? next : undefined
    //   })
    //   const todoColor = (status: string) => {
    //     if (status === "in_progress") return theme().block.warning
    //     if (status === "cancelled") return theme().block.faint
    //     return theme().block.muted
    //   }
    //   const question_snapshot = createMemo(() => {
    //     const next = structured()
    //     return next?.kind === "question" ? next : undefined
    //   })
    //
    //   return (
    // // ... (truncated 178 lines)
}
// Original TypeScript signature (returns ScrollbackWriter).
pub fn entryWriter(_input______commit__StreamCommit___body___RunEntryBody___theme___RunTheme___opts___ScrollbackOptions__: String) {
    // return createScrollbackWriter((ctx) => {
    //     const theme = input.theme ?? RUN_THEME_FALLBACK
    //     const syntax = entrySyntax(theme, ctx.renderContext.nativeScene)
    //     // The writer tears down its Solid root after destroying the snapshot tree.
    //     onCleanup(() => syntax.destroy())
    //     return (
    //       <RunEntryContent
    //         commit={input.commit}
    //         body={input.body}
    //         theme={{ ...theme, block: { ...theme.block, syntax } }}
    //         opts={{ ...input.opts, suppressBackgrounds: true }}
    //       />
    //     )
    //   }, entryFlags(input.commit))
}
// Original TypeScript signature (returns ScrollbackWriter).
pub fn spacerWriter() {
    // return (ctx: ScrollbackRenderContext) => ({
    //     root: new TextRenderable(ctx.renderContext, {
    //       width: Math.max(1, Math.trunc(ctx.width)),
    //       height: 1,
    //       content: "",
    //     }),
    //     width: Math.max(1, Math.trunc(ctx.width)),
    //     height: 1,
    //     startOnNewLine: true,
    //     trailingNewline: true,
    //   })
}
pub fn turnSummaryWriter(_input: String /* TurnSummary & { theme: RunTheme; mono?: boolean } */) {
    // return createScrollbackWriter(
    //     () => (
    //       <box width="100%" height={1}>
    //         <text wrapMode="none" truncate>
    //           <span style={{ fg: input.theme.block.text }}>{input.agent}</span>
    //           <span style={{ fg: input.theme.block.muted }}>
    //             {" "}
    //             {input.mono ? "-" : "·"} {input.model} {input.mono ? "-" : "·"} {input.duration}
    //           </span>
    //         </text>
    //       </box>
    //     ),
    //     { startOnNewLine: true, trailingNewline: false },
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function entryLayout(commit: StreamCommit, body: RunEntryBody = entryBody(commit)): EntryLayout {
  if (commit.image) return "block"
  if (commit.kind === "tool") {
    if (body.type === "structured" || body.type === "markdown") {
      return "block"
    }

    if (
      commit.phase === "progress" &&
      commit.toolState === "completed" &&
      body.type === "text" &&
      body.content.includes("\n")
    ) {
      return "block"
    }

    return "inline"
  }

  return "block"
}"#;
