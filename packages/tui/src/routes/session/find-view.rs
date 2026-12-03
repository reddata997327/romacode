//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/find-view.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { useTerminalDimensions } from "@opentui/solid"
//   import { createEffect, createMemo, For, on, onCleanup, Show } from "solid-js"
//   import { useCursorStyle } from "../../config"
//   import { Keymap } from "../../context/keymap"
//   import { useTheme } from "../../context/theme"
//   import { EmptyBorder, SplitBorder } from "../../ui/border"
//   import { useDialog } from "../../ui/dialog"
//   import { urlRanges } from "../../ui/link"
//   import { displayRanges, findRanges, offsetRow, paintChunks, type FindPart, type FindRange } from "./find"
//   import { use } from "./render-context"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FIND_MODE: &str = "find";
pub fn FindBar(_props______query__string___index__number___count__number___focus__number___onInput___value__string_____void___onMove___delta__1____1_____void___onClose________void__: String) {
    // const theme = useTheme()
    //   const cursorStyle = useCursorStyle()
    //   const dimensions = useTerminalDimensions()
    //   const dialog = useDialog()
    //   const keymap = Keymap.use()
    //   const active = () => dialog.stack.length === 0
    //   const background = createMemo(() => theme.decrease(theme.background.raised.base))
    //   let input: InputRenderable | undefined
    //
    //   onCleanup(keymap.mode.push(FIND_MODE, active))
    //   Keymap.createLayer(() => ({
    //     mode: FIND_MODE,
    //     commands: [
    //       { bind: "return,down", title: "Next match", group: "Find", run: () => props.onMove(1) },
    //       { bind: "shift+return,up", title: "Previous match", group: "Find", run: () => props.onMove(-1) },
    //       { bind: "escape", title: "Close find", group: "Find", run: props.onClose },
    //     ],
    //   }))
    //
    //   // The field keeps focus while Find is open: opening it again or closing a dialog refocuses it.
    //   createEffect(
    //     on([() => props.focus, active], () => {
    //       if (!active()) return
    //       setTimeout(() => {
    //         if (input && !input.isDestroyed) input.focus()
    //       }, 1)
    //     }),
    //   )
    //
    //   return (
    //     <box width="100%">
    //       <box
    //         width="100%"
    //         border={["left"]}
    //         borderColor={theme.border.base}
    //         customBorderChars={{ ...SplitBorder.customBorderChars, bottomLeft: "╹" }}
    //       >
    //         <box
    //           paddingLeft={dimensions().width < 44 ? 1 : 2}
    //           paddingRight={dimensions().width < 44 ? 1 : 2}
    //           paddingTop={1}
    //           flexShrink={0}
    //           backgroundColor={background()}
    //           flexGrow={1}
    //           width="100%"
    //         >
    //           <input
    //             ref={input}
    //             width="100%"
    //             onInput={props.onInput}
    //             placeholder="Find in session..."
    //             placeholderColor={theme.text.muted}
    //             backgroundColor="transparent"
    //             focusedBackgroundColor="transparent"
    //             textColor={theme.text.base}
    //             focusedTextColor={theme.text.base}
    //             cursorColor={theme.text.base}
    //             cursorStyle={cursorStyle()}
    //           />
    //           <box flexDirection="row" flexShrink={0} paddingTop={1}>
    // // ... (truncated 59 lines)
}
pub fn useFindHighlight(_part: String /* () => FindPart */) {
    // const ctx = use()
    //   const theme = useTheme()
    //   let markdown: MarkdownRenderable | undefined
    //   let links: MarkdownInlineHook | undefined
    //   let filter: readonly string[] | undefined
    //   // Whether every block goes through the hook, which the part needs while it shows a match.
    //   let painting = false
    //   let settling = false
    //   // What the part shows for the pattern, until a block is written again.
    //   let cache: { pattern: RegExp; items: ShownItem[] } | undefined
    //   const current = createMemo(() => {
    //     const match = ctx.find.current()
    //     return match?.messageID === part().messageID && match.partID === part().partID ? match.occurrence : -1
    //   })
    //   const paintMatch = <Chunk extends { bg?: RGBA }>(chunk: Chunk) => ({ ...chunk, bg: theme.find.background.match })
    //   const paintCurrent = <Chunk extends { fg?: RGBA; bg?: RGBA }>(chunk: Chunk) => ({
    //     ...chunk,
    //     fg: theme.find.text.current,
    //     bg: theme.find.background.current,
    //   })
    //
    //   // Paragraphs, headings and table cells, after session links. Once the blocks are written, the
    //   // part counts what it shows and marks the current match.
    //   const prose: MarkdownInlineHook = (spans, context) => {
    //     const linked = links ? links(spans, context) : spans
    //     const pattern = ctx.find.pattern()
    //     if (!pattern) return linked
    //     cache = undefined
    //     if (!settling) {
    //       settling = true
    //       queueMicrotask(settle)
    //     }
    //     return paintChunks(linked, findRanges(linked.map((span) => span.text).join(""), pattern), paintMatch)
    //   }
    //
    //   function settle() {
    //     settling = false
    //     const pattern = ctx.find.pattern()
    //     if (!pattern || !markdown || markdown.isDestroyed) return
    //     const items = shown(pattern)
    //     ctx.find.counted(part(), pattern, count(items))
    //     const occurrence = current()
    //     const item = items.find((item) => occurrence < item.first + item.ranges.length)
    //     const range = item?.ranges[occurrence - item.first]
    //     if (occurrence !== -1 && range) item?.mark?.(range, occurrence)
    //   }
    //
    //   // Everything the part shows, in order, with the matches each piece shows and how many come before.
    //   function shown(pattern: RegExp) {
    //     if (cache?.pattern === pattern) return cache.items
    //     const pieces = (markdown?.blocks ?? []).flatMap(({ renderable: node }): Omit<ShownItem, "first">[] => {
    //       if (node instanceof TextRenderable)
    //         return [
    //           {
    //             node,
    //             ranges: findRanges(node.plainText, pattern),
    //             mark: (range, occurrence) => {
    //               node.content = new StyledText(paintChunks(node.content.chunks, [range], paintCurrent))
    //               ctx.find.located({ ...part(), occurrence }, textRow(node, range.start))
    //             },
    // // ... (truncated 99 lines)
}
pub fn FindText(_props: String /* { part: FindPart; fg: TextRenderable["fg"] } */) {
    // const ctx = use()
    //   const theme = useTheme()
    //   let node: TextRenderable | undefined
    //   const current = createMemo(() => {
    //     const match = ctx.find.current()
    //     return match?.messageID === props.part.messageID && match.partID === props.part.partID ? match.occurrence : -1
    //   })
    //   const ranges = createMemo(() => findRanges(props.part.text, ctx.find.pattern()))
    //   const links = createMemo(() => urlRanges(props.part.text))
    //   const pieces = createMemo(() => {
    //     const cuts = [
    //       ...new Set([
    //         0,
    //         ...[...ranges(), ...links()].flatMap((range) => [range.start, range.end]),
    //         props.part.text.length,
    //       ]),
    //     ].sort((a, b) => a - b)
    //     return cuts.slice(1).map((end, index) => {
    //       const start = cuts[index]!
    //       const occurrence = ranges().findIndex((range) => range.start <= start && start < range.end)
    //       return {
    //         text: props.part.text.slice(start, end),
    //         occurrence: occurrence === -1 ? undefined : occurrence,
    //         href: links().find((link) => link.start <= start && start < link.end)?.href,
    //       }
    //     })
    //   })
    //   const found = (occurrence: number | undefined) => {
    //     if (occurrence === undefined) return {}
    //     if (occurrence === current()) return { fg: theme.find.text.current, bg: theme.find.background.current }
    //     return { bg: theme.find.background.match }
    //   }
    //
    //   createEffect(() => {
    //     const occurrence = current()
    //     const range = ranges()[occurrence]
    //     if (node && range) ctx.find.located({ ...props.part, occurrence }, textRow(node, range.start))
    //   })
    //
    //   return (
    //     <text ref={node} fg={props.fg}>
    //       <For each={pieces()}>
    //         {(piece) => (
    //           <Show when={piece.href} fallback={<span style={found(piece.occurrence)}>{piece.text}</span>}>
    //             {(href) => (
    //               <a href={href()} style={{ fg: theme.markdown.link, underline: true, ...found(piece.occurrence) }}>
    //                 {piece.text}
    //               </a>
    //             )}
    //           </Show>
    //         )}
    //       </For>
    //     </text>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Takes the prompt's place while Find is open, in the prompt's shape: the query on the input row,
 * the match counter where the agent and model go and the keys in the footer. Incremental.
 */"#;
