//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/prompt.shared.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { measureEditText, type WidthMethod } from "@romatui/core"
//   import type { RunPrompt } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptHistoryState {
    pub items: Vec<RunPrompt>,
    pub index: String /* number | null */,
    pub draft: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptMove {
    pub state: PromptHistoryState,
    pub text: Option<String>,
    pub cursor: Option<f64>,
    pub apply: bool,
}
// Original TypeScript signature (returns RunPrompt).
pub fn promptCopy(_prompt: RunPrompt) {
    // return {
    //     text: prompt.text,
    //     parts: structuredClone(prompt.parts),
    //     ...(prompt.mode ? { mode: prompt.mode } : {}),
    //     ...(prompt.command ? { command: prompt.command } : {}),
    //   }
}
// Original TypeScript signature (returns RunPrompt).
pub fn promptAppend(_prompt: RunPrompt, _following: RunPrompt, _widthMethod: WidthMethod) {
    // const text = prompt.text ? `${prompt.text}\n\n` : ""
    //   const offset = measureEditText(text, { widthMethod })
    //   const shift = <T extends { start: number; end: number }>(range: T) => ({
    //     ...range,
    //     start: range.start + offset,
    //     end: range.end + offset,
    //   })
    //   const command = prompt.text ? prompt.command : following.command
    //   return {
    //     text: text + following.text,
    //     parts: [
    //       ...structuredClone(prompt.parts),
    //       ...structuredClone(following.parts).map((part) => {
    //         if (!part.source) return part
    //         if (part.type === "file") return { ...part, source: { ...part.source, text: shift(part.source.text) } }
    //         return { ...part, source: shift(part.source) }
    //       }),
    //     ],
    //     ...(command ? { command } : {}),
    //   }
}
// Original TypeScript signature (returns boolean).
pub fn promptSame(_a: RunPrompt, _b: RunPrompt) {
    // return (
    //     a.mode === b.mode &&
    //     a.text === b.text &&
    //     JSON.stringify(a.parts) === JSON.stringify(b.parts) &&
    //     JSON.stringify(a.command) === JSON.stringify(b.command)
    //   )
}
pub const EXIT_COMMANDS: Vec<&str> = vec!["exit", "quit", "q"];
// Original TypeScript signature (returns boolean).
pub fn isExitCommand(_input: String) {
    // const text = input.trim().toLowerCase()
    //   return text === ":q" || EXIT_COMMANDS.some((name) => text === `/${name}`)
}
// Original TypeScript signature (returns boolean).
pub fn isNewCommand(_input: String) {
    // return input.trim().toLowerCase() === "/new"
}
// Original TypeScript signature (returns boolean).
pub fn isCompactCommand(_input: String) {
    // return input.trim().toLowerCase() === "/compact"
}
// Original TypeScript signature (returns PromptHistoryState).
pub fn createPromptHistory(_items: Vec<RunPrompt>) {
    // const list = (items ?? [])
    //     .filter((item) => item.text.trim().length > 0 || item.parts.some((part) => part.type === "file"))
    //     .map(promptCopy)
    //   const next: RunPrompt[] = []
    //   for (const item of list) {
    //     if (next.length > 0 && promptSame(next[next.length - 1], item)) {
    //       continue
    //     }
    //
    //     next.push(item)
    //   }
    //
    //   return {
    //     items: next.slice(-HISTORY_LIMIT),
    //     index: null,
    //     draft: "",
    //   }
}
// Original TypeScript signature (returns PromptHistoryState).
pub fn pushPromptHistory(_state: PromptHistoryState, _prompt: RunPrompt) {
    // if (!prompt.text.trim() && !prompt.parts.some((part) => part.type === "file")) {
    //     return state
    //   }
    //
    //   const next = promptCopy(prompt)
    //   if (state.items[state.items.length - 1] && promptSame(state.items[state.items.length - 1], next)) {
    //     return {
    //       ...state,
    //       index: null,
    //       draft: "",
    //     }
    //   }
    //
    //   const items = [...state.items, next].slice(-HISTORY_LIMIT)
    //   return {
    //     ...state,
    //     items,
    //     index: null,
    //     draft: "",
    //   }
}
// Original TypeScript signature (returns PromptMove).
pub fn movePromptHistory(_state: PromptHistoryState, _dir: String /* -1 | 1 */, _text: String, _cursor: f64, _widthMethod: WidthMethod) {
    // if (state.items.length === 0) {
    //     return { state, apply: false }
    //   }
    //
    //   if (dir === -1 && cursor !== 0) {
    //     return { state, apply: false }
    //   }
    //
    //   if (dir === 1 && cursor !== measureEditText(text, { widthMethod })) {
    //     return { state, apply: false }
    //   }
    //
    //   if (state.index === null) {
    //     if (dir === 1) {
    //       return { state, apply: false }
    //     }
    //
    //     const idx = state.items.length - 1
    //     return {
    //       state: {
    //         ...state,
    //         index: idx,
    //         draft: text,
    //       },
    //       text: state.items[idx].text,
    //       cursor: 0,
    //       apply: true,
    //     }
    //   }
    //
    //   const idx = state.index + dir
    //   if (idx < 0) {
    //     return { state, apply: false }
    //   }
    //
    //   if (idx >= state.items.length) {
    //     return {
    //       state: {
    //         ...state,
    //         index: null,
    //       },
    //       text: state.draft,
    //       cursor: measureEditText(state.draft, { widthMethod }),
    //       apply: true,
    //     }
    //   }
    //
    //   return {
    //     state: {
    //       ...state,
    //       index: idx,
    //     },
    //     text: state.items[idx].text,
    //     cursor: dir === -1 ? 0 : measureEditText(state.items[idx].text, { widthMethod }),
    //     apply: true,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Pure state machine for the prompt input.
//
// Handles history ring navigation and prompt text helpers. All functions are
// pure -- they take state in and return new state out, with no side effects.
//
// The history ring (PromptHistoryState) stores past prompts and tracks
// the current browse position. When the user arrows up at cursor offset 0,
// the current draft is saved and history begins. Arrowing past the end
// restores the draft.



const HISTORY_LIMIT = 200



// Part ranges are textarea offsets, so shift by the measured offset rather than string length."#;
