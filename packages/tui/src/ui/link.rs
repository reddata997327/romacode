//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/link.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { JSX } from "solid-js"
//   import type { CliRenderer, MouseEvent, RGBA } from "@opentui/core"
//   import { openUrl } from "@romacode/util/open"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LinkProps {
    pub href: String,
    pub children: Option<String /* JSX.Element | string */>,
    pub fg: Option<RGBA>,
    pub bg: Option<RGBA>,
    pub width: Option<String /* number | "auto" | `${number}%` */>,
    pub wrapMode: Option<String /* "word" | "none" */>,
}
pub fn Link(_props: LinkProps) {
    // const displayText = props.children ?? props.href
    //
    //   return (
    //     <text
    //       fg={props.fg}
    //       bg={props.bg}
    //       width={props.width}
    //       wrapMode={props.wrapMode}
    //       onMouseUp={() => {
    //         openUrl(props.href).catch(() => {})
    //       }}
    //     >
    //       <a href={props.href}>{displayText}</a>
    //     </text>
    //   )
}
pub fn clickedLink(_renderer: CliRenderer, _event: MouseEvent) {
    // if (!plainClick(renderer, event)) return
    //   return renderer.getLinkAt(event.x, event.y) ?? undefined
}
pub fn urlRanges(_text: String) {
    // return Array.from(text.matchAll(/https?:\/\/[^\s<>"'`]+/g)).flatMap((match) => {
    //     // Sentence punctuation and closing brackets after a URL are almost never part of it.
    //     const href = match[0].replace(/[),.
}
pub fn plainClick(_renderer: CliRenderer, _event: MouseEvent) {
    // if (!event.isDragging || event.modifiers.ctrl || event.modifiers.alt || event.modifiers.shift) return false
    //   const selection = renderer.getSelection()
    //   return selection?.isStart === true && selection.behavior === "cell"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Link component that renders clickable hyperlinks.
 * Clicking anywhere on the link text opens the URL in the default browser.
 */


/**
 * Returns the hyperlink under a plain left click. opentui marks the release that ends a selection gesture with
 * `isDragging`, and a fresh "cell" selection means the pointer never moved; other releases, such as the end of a drag
 * that started outside text, are not clicks. Each rendered cell stores its full URL, so a click on any row of a wrapped
 * link resolves the whole link. Modified clicks are left to the terminal's own hyperlink handling.
 */


/** The http(s) URLs in plain text, split like the web app's linked text. */
:!?\]]+$/, "")
    if (!URL.canParse(href)) return []
    return [{ start: match.index, end: match.index + href.length, href }]
  })
}"#;
