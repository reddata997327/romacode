//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/message-parts.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMemo, createSignal, Match, Show, Switch } from "solid-js"
//   import { RGBA, TextAttributes, type MouseEvent } from "@romatui/core"
//   import { useRenderer, type JSX } from "@romatui/solid"
//   import type {
//   import { Spinner } from "../../component/spinner"
//   import { createSyntaxStyleMemo, useTheme, useThemes } from "../../context/theme"
//   import { reasoningSummary } from "../../context/thinking"
//   import { usePlugin } from "../../plugin/context"
//   import { SplitBorder } from "../../ui/border"
//   import { Locale } from "../../util/locale"
//   import { use } from "./render-context"
//   import { generateThinkingSyntax } from "./thinking-syntax"
//   import { canonicalToolName } from "../../util/tool-display"
//   import { useSessionLinks } from "../../ui/session-link"
//   import { useFindHighlight } from "./find-view"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const INLINE_TOOL_ICON_WIDTH: i64 = 2;
pub fn toolDisplay(_tool: String) {
    // const normalized = canonicalToolName(tool)
    //   return toolDisplays.has(normalized) ? normalized : "generic"
}
pub fn ReasoningPart(_props______last__boolean___part__SessionMessageAssistantReasoning___message__SessionMessageAssistant__: String) {
    // const theme = useTheme()
    //   const ctx = use()
    //   // Collapsed by default in hide mode: a single line throughout, so the
    //   // layout never shifts. Click to open the full markdown block, click to close.
    //   const [expanded, setExpanded] = createSignal(false)
    //
    //   const content = createMemo(() => reasoningContent(props.part))
    //   const isDone = createMemo(
    //     () => props.part.time?.completed !== undefined || props.message.time.completed !== undefined,
    //   )
    //   const inMinimal = createMemo(() => ctx.thinkingMode() === "hide")
    //   const duration = createMemo(() => {
    //     const end = props.part.time?.completed ?? props.message.time.completed
    //     const start = props.part.time?.created ?? props.message.time.created
    //     return end === undefined ? 0 : Math.max(0, end - start)
    //   })
    //   const summary = createMemo(() => reasoningSummary(content()))
    //   const toggle = () => {
    //     if (!inMinimal()) return
    //     setExpanded((prev) => !prev)
    //   }
    //
    //   return (
    //     <Show when={content()}>
    //       <box paddingLeft={3} flexDirection="column" flexShrink={0}>
    //         <box
    //           border={!inMinimal() || expanded() ? ["left"] : undefined}
    //           customBorderChars={SplitBorder.customBorderChars}
    //           borderColor={theme.decrease(theme.background.base)}
    //           paddingLeft={!inMinimal() || expanded() ? 1 : 0}
    //         >
    //           <box onMouseUp={toggle}>
    //             <ReasoningHeader
    //               toggleable={inMinimal()}
    //               open={!inMinimal() || expanded()}
    //               done={isDone()}
    //               title={inMinimal() && !expanded() ? summary().title : null}
    //               duration={isDone() ? Locale.duration(duration()) : undefined}
    //             />
    //           </box>
    //         </box>
    //         <Show when={!inMinimal() || expanded()}>
    //           <box marginTop={1}>
    //             <box
    //               border={["left"]}
    //               customBorderChars={SplitBorder.customBorderChars}
    //               borderColor={theme.decrease(theme.background.base)}
    //               paddingLeft={inMinimal() ? 3 : 1}
    //             >
    //               <ReasoningBody content={content()} streaming={!isDone()} sourceStreaming={true} />
    //             </box>
    //           </box>
    //         </Show>
    //       </box>
    //     </Show>
    //   )
}
pub fn ReasoningBody(_props: String /* { content: string; streaming: boolean; sourceStreaming: boolean } */) {
    // const ctx = use()
    //   const theme = useTheme()
    //   const { currentSyntax: syntax } = useThemes()
    //   const renderer = useRenderer()
    //   const thinkingSyntax = createSyntaxStyleMemo(() =>
    //     generateThinkingSyntax(syntax(), theme.text.muted, renderer.nativeScene),
    //   )
    //   return (
    //     <Show
    //       when={ctx.markdownMode() === "rendered"}
    //       fallback={
    //         <code
    //           filetype="markdown"
    //           drawUnstyledText={false}
    //           streaming={props.sourceStreaming}
    //           syntaxStyle={thinkingSyntax()}
    //           content={props.content}
    //           conceal={false}
    //           fg={theme.text.muted}
    //         />
    //       }
    //     >
    //       <markdown
    //         streaming={props.streaming}
    //         syntaxStyle={thinkingSyntax()}
    //         content={props.content}
    //         tableOptions={{ style: "grid", cellPaddingX: 1, borderColor: theme.border.base }}
    //         conceal={true}
    //         fg={theme.text.muted}
    //       />
    //     </Show>
    //   )
}
pub fn reasoningContent(_part: SessionMessageAssistantReasoning) {
    // // OpenRouter encrypts some reasoning blocks; drop the placeholder.
    //   return part.text.replace("[REDACTED]", "").trim()
}
pub fn TextPart(_props______last__boolean___part__SessionMessageAssistantText___partID__string___message__SessionMessageAssistant__: String) {
    // const ctx = use()
    //   const theme = useTheme()
    //   const { currentSyntax: syntax } = useThemes()
    //   const plugins = usePlugin()
    //   const links = useSessionLinks()
    //   const find = useFindHighlight(() => ({
    //     messageID: props.message.id,
    //     partID: props.partID,
    //     text: props.part.text.trim(),
    //   }))
    //   return (
    //     <Show when={props.part.text.trim()}>
    //       <box paddingLeft={3} flexShrink={0}>
    //         {/* Configure custom nodes before parsing; apply content before streaming so completion keeps the final tokens. * /}
    //         <markdown
    //           ref={(renderable) => {
    //             links(renderable)
    //             find(renderable)
    //           }}
    //           syntaxStyle={syntax()}
    //           renderBlock={plugins.markdown()}
    //           content={props.part.text.trim()}
    //           streaming={props.message.time.completed === undefined}
    //           tableOptions={{ style: "grid", cellPaddingX: 1, borderColor: theme.border.base }}
    //           conceal={ctx.markdownMode() === "rendered"}
    //           fg={theme.markdown.text}
    //           bg={theme.background.base}
    //         />
    //       </box>
    //     </Show>
    //   )
}
pub fn InlineToolRow(_props______icon__string___iconColor___RGBA___color___RGBA___errorColor___RGBA___failed___boolean___denied___boolean___error___string___errorExpanded___boolean___complete__unknown___pending__string___failure___string___spinner___boolean___status___JSX_Element___children__JSX_Element___onMouseOver_________void___onMouseOut_________void___onMouseUp____event__MouseEvent_____void__: String) {
    // return (
    //     <box paddingLeft={3} onMouseOver={props.onMouseOver} onMouseOut={props.onMouseOut} onMouseUp={props.onMouseUp}>
    //       <Switch>
    //         <Match when={props.spinner}>
    //           <Show when={props.status} fallback={<Spinner color={props.color} children={props.children} />}>
    //             {(status) => (
    //               <box flexDirection="row" gap={1}>
    //                 <Spinner color={props.color} />
    //                 <InlineToolLabel color={props.color} status={status()}>
    //                   {props.children}
    //                 </InlineToolLabel>
    //               </box>
    //             )}
    //           </Show>
    //         </Match>
    //         <Match when={true}>
    //           <Show fallback={<Spinner color={props.color}>{props.pending}</Spinner>} when={props.complete || props.failed}>
    //             <box flexDirection="row">
    //               <text
    //                 width={INLINE_TOOL_ICON_WIDTH}
    //                 fg={props.failed ? props.errorColor : (props.iconColor ?? props.color)}
    //                 attributes={props.denied ? TextAttributes.STRIKETHROUGH : undefined}
    //               >
    //                 {props.icon}
    //               </text>
    //               <Show
    //                 when={props.status}
    //                 fallback={
    //                   <text
    //                     flexGrow={1}
    //                     fg={props.failed ? props.errorColor : props.color}
    //                     attributes={props.denied ? TextAttributes.STRIKETHROUGH : undefined}
    //                   >
    //                     {props.failed && !props.complete ? (props.failure ?? props.children) : props.children}
    //                   </text>
    //                 }
    //               >
    //                 {(status) => (
    //                   <InlineToolLabel
    //                     color={props.failed ? props.errorColor : props.color}
    //                     denied={props.denied}
    //                     status={status()}
    //                   >
    //                     {props.failed && !props.complete ? (props.failure ?? props.children) : props.children}
    //                   </InlineToolLabel>
    //                 )}
    //               </Show>
    //             </box>
    //           </Show>
    //         </Match>
    //       </Switch>
    //       <Show when={props.failed && props.errorExpanded}>
    //         <box paddingLeft={INLINE_TOOL_ICON_WIDTH}>
    //           <text fg={props.errorColor}>{props.error}</text>
    //         </box>
    //       </Show>
    //     </box>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const toolDisplays = new Set([
  "shell",
  "glob",
  "read",
  "grep",
  "webfetch",
  "websearch",
  "write",
  "edit",
  "subagent",
  "execute",
  "patch",
  "todowrite",
  "question",
  "skill",
])





/**
 * Reasoning in the reasoning colors. Rendered mode draws it with RomaTui's native Markdown, as answers are drawn, so
 * none of it goes to the highlighter; source mode keeps the highlighted Markdown source.
 */




function ReasoningHeader(props: {
  toggleable: boolean
  open: boolean
  done: boolean
  title: string | null
  duration?: string
}) {
  const theme = useTheme()
  const fg = () =>
    props.open
      ? RGBA.fromValues(
          theme.text.feedback.warning.base.r,
          theme.text.feedback.warning.base.g,
          theme.text.feedback.warning.base.b,
          0.6,
        )
      : theme.text.feedback.warning.base

  return (
    <Switch>
      <Match when={!props.done}>
        <box flexDirection="row">
          <Spinner color={fg()}>{props.title ? "Thinking: " + props.title : "Thinking"}</Spinner>
        </box>
      </Match>
      <Match when={true}>
        <text fg={fg()} wrapMode="none">
          <Show when={props.toggleable}>
            <span>{props.open ? "- " : "+ "}</span>
          </Show>
          <span>Thought</span>
          <Show when={props.title || props.duration}>
            <span>: </span>
          </Show>
          <Show when={props.title}>
            <span>{props.title}</span>
          </Show>
          <Show when={props.duration}>
            <span>
              {props.title ? " · " : ""}
              {props.duration}
            </span>
          </Show>
        </text>
      </Match>
    </Switch>
  )
}





function InlineToolLabel(props: { color?: RGBA; denied?: boolean; status: JSX.Element; children: JSX.Element }) {
  return (
    <box flexDirection="row" flexWrap="wrap" columnGap={1} flexGrow={1}>
      <text
        maxWidth="100%"
        flexShrink={0}
        fg={props.color}
        attributes={props.denied ? TextAttributes.STRIKETHROUGH : undefined}
      >
        {props.children}
      </text>
      {props.status}
    </box>
  )
}"#;
