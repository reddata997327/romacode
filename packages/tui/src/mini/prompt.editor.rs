//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/prompt.editor.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { WidthMethod } from "@opentui/core"
//   import type { RunPromptPart } from "./types"
//   import { realignPromptMentions } from "../prompt/mention"
//   import { parseSlashHead } from "../prompt/parse"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn resolveEditorSlashValue(_text: String) {
    // const head = parseSlashHead(text)
    //   if (!head || head.name.toLowerCase() !== "editor") {
    //     return text
    //   }
    //
    //   return head.arguments
}
// Original TypeScript signature (returns RunPromptPart[]).
pub fn realignEditorPromptParts(_content: String, _parts: Vec<RunPromptPart>, _widthMethod: WidthMethod) {
    // const matches = realignPromptMentions(
    //     content,
    //     parts.map((part) => {
    //       if (part.type !== "file" && part.type !== "agent" && part.type !== "skill") return
    //       return promptPartMention(part)
    //     }),
    //     widthMethod,
    //   )
    //
    //   return parts.flatMap((part, index) => {
    //     if (part.type !== "file" && part.type !== "agent" && part.type !== "skill") return [part]
    //     const mention = promptPartMention(part)
    //     if (!mention?.text) return [part]
    //     const match = matches[index]
    //     return match ? [updatePromptPart(part, match.start, match.end, match.text)] : []
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Mention = Extract<RunPromptPart, { type: "file" | "agent" | "skill" }>





function promptPartMention(part: Mention) {
  const source = part.type === "file" ? part.source?.text : part.source
  if (!source) return
  return { start: source.start, end: source.end, text: source.value }
}

function updatePromptPart(part: Mention, start: number, end: number, text: string): Mention {
  if (part.type === "agent" || part.type === "skill") {
    return {
      ...part,
      source: {
        start,
        end,
        value: text,
      },
    }
  }

  if (!part.source?.text) {
    return part
  }

  return {
    ...part,
    source: {
      ...part.source,
      text: {
        ...part.source.text,
        start,
        end,
        value: text,
      },
    },
  }
}"#;
