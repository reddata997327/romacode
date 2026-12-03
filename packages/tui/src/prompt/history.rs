//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/prompt/history.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { measureEditText, type WidthMethod } from "@romatui/core"
//   import { onMount } from "solid-js"
//   import { createStore, produce, unwrap } from "solid-js/store"
//   import type { PromptInput } from "@romacode/schema"
//   import type { Types } from "effect"
//   import { createSimpleContext } from "../context/helper"
//   import { useTuiPaths } from "../context/runtime"
//   import { appendText, readText, writeText } from "../util/persistence"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PastedText {
    pub text: String,
    pub source: String /* { */,
    pub start: f64,
    pub end: f64,
}
pub type PromptFile = String /* Types.DeepMutable<PromptInput.FileAttachment> & { path?: string } */; // original: type PromptFile = Types.DeepMutable<PromptInput.FileAttachment> & { path?: string }
pub type PromptInfo = String /* Types.DeepMutable<Pick<PromptInput.Prompt, "text" | "agents" | "skills">> & {
  files?: PromptFile[]
  pasted: PastedText[]
  mode?: "normal" | "shell"
} */; // original: type PromptInfo = Types.DeepMutable<Pick<PromptInput.Prompt, "text" | "agents" | "skills">> & {
  files?: PromptFile[]
  pasted: PastedText[]
  mode?: "normal" | "shell"
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptPartRef {
    pub type: String /* "file" | "agent" | "skill" | "pasted" */,
    pub index: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChipData {
    pub file: Option<PromptFile>,
    pub agent: Option<String /* NonNullable<PromptInfo["agents"]>[number] */>,
    pub skill: Option<String /* NonNullable<PromptInfo["skills"]>[number] */>,
}
pub const emptyPrompt_SOURCE: &str = r#"(): PromptInfo => ({ text: "", files: [], agents: [], skills: [], pasted: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns PromptInfo).
pub fn appendPrompt(_prompt: PromptInfo, _following: PromptInfo, _widthMethod: WidthMethod) {
    // const text = prompt.text ? `${prompt.text}\n\n` : ""
    //   const offset = measureEditText(text, { widthMethod })
    //   const shift = <T extends { start: number; end: number }>(range: T, by: number) => ({
    //     ...range,
    //     start: range.start + by,
    //     end: range.end + by,
    //   })
    //   const mentions = <T extends { mention?: { start: number; end: number } }>(
    //     items: T[] | undefined,
    //     next: T[] | undefined,
    //   ) => [
    //     ...(items ?? []).map((item) => ({ ...item, mention: item.mention && shift(item.mention, 0) })),
    //     ...(next ?? []).map((item) => ({ ...item, mention: item.mention && shift(item.mention, offset) })),
    //   ]
    //   return {
    //     text: text + following.text,
    //     files: mentions(prompt.files, following.files),
    //     agents: mentions(prompt.agents, following.agents),
    //     skills: mentions(prompt.skills, following.skills),
    //     pasted: [
    //       ...prompt.pasted.map((part) => ({ ...part, source: shift(part.source, 0) })),
    //       ...following.pasted.map((part) => ({ ...part, source: shift(part.source, offset) })),
    //     ],
    //   }
}
pub const MAX_HISTORY_ENTRIES: i64 = 50;
pub fn parsePromptHistory(_text: String) {
    // return text
    //     .split("\n")
    //     .filter(Boolean)
    //     .map((line) => {
    //       try {
    //         return parsePromptInfo(JSON.parse(line))
    //       } catch {
    //         return undefined
    //       }
    //     })
    //     .filter((line): line is PromptInfo => line !== undefined)
    //     .slice(-MAX_HISTORY_ENTRIES)
}
// Original TypeScript signature (returns boolean).
pub fn isDuplicateEntry(_previous: PromptInfo, _next: PromptInfo) {
    // if (!previous) return false
    //   return JSON.stringify(previous) === JSON.stringify(next)
}
// Original TypeScript signature (returns PromptInfo | undefined).
pub fn parsePromptInfo(_value: String) {
    // if (!value || typeof value !== "object") return
    //   const input = value as Record<string, unknown>
    //   if (typeof input.text !== "string" || !Array.isArray(input.pasted)) return
    //   return input as PromptInfo
}
pub fn usePromptHistory(_currentDraft___emptyPrompt: String) {
    // const history = useHistoryEntries()
    //   let index = 0
    //   let draft: PromptInfo | undefined
    //   function reset() {
    //     index = 0
    //     draft = undefined
    //   }
    //   return {
    //     move(direction: 1 | -1, input: string) {
    //       const next = index + direction
    //       if (next < -history.entries.length || next > 0) return
    //       if (index < 0 && input && history.entries.at(index)?.text !== input) return
    //       if (index === 0) draft = structuredClone({ ...currentDraft(), text: input })
    //       index = next
    //       if (next !== 0) {
    //         const entry = history.entries.at(next)
    //         return entry ? { ...emptyPrompt(), ...structuredClone(unwrap(entry)) } : undefined
    //       }
    //       const restored = draft
    //       draft = undefined
    //       return restored
    //     },
    //     reset,
    //     append(item: PromptInfo) {
    //       reset()
    //       history.append(item)
    //     },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `path` is the local file a pasted attachment was read from. It stays in the TUI.
// A chip's extmark data. Undo restores it with the mark, so a restored chip keeps its part.
// Part ranges are textarea offsets, so shift by the measured offset rather than string length.








const { use: useHistoryEntries, provider: PromptHistoryProvider } = createSimpleContext({
  name: "PromptHistory",
  init: () => {
    const paths = useTuiPaths()
    const historyPath = path.join(paths.state, "prompt-history.jsonl")
    onMount(async () => {
      const lines = parsePromptHistory(await readText(historyPath).catch(() => ""))
      setStore("history", lines)

      // Rewrite valid retained entries to self-heal corruption and enforce the limit.
      if (lines.length > 0)
        writeText(historyPath, lines.map((line) => JSON.stringify(line)).join("\n") + "\n").catch(() => {})
    })

    const [store, setStore] = createStore({ history: [] as PromptInfo[] })

    return {
      get entries() {
        return store.history
      },
      append(item: PromptInfo) {
        const entry = structuredClone(unwrap(item))
        if (isDuplicateEntry(store.history.at(-1), entry)) return
        let trimmed = false
        setStore(
          produce((draft) => {
            draft.history.push(entry)
            if (draft.history.length > MAX_HISTORY_ENTRIES) {
              draft.history = draft.history.slice(-MAX_HISTORY_ENTRIES)
              trimmed = true
            }
          }),
        )

        if (trimmed) {
          writeText(historyPath, store.history.map((line) => JSON.stringify(line)).join("\n") + "\n").catch(() => {})
          return
        }
        appendText(historyPath, JSON.stringify(entry) + "\n").catch(() => {})
      },
    }
  },
})

export { PromptHistoryProvider }"#;
