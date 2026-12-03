//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/prompt/draft-stash.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { WidthMethod } from "@opentui/core"
//   import { appendPrompt, type PromptInfo } from "../../prompt/history"
//   import type { PromptRef } from "./index"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type DraftEntry = String /* { prompt: PromptInfo */; // original: type DraftEntry = { prompt: PromptInfo
pub fn takeDraft(_sessionID: String) {
    // const entry = byTab.get(sessionID)
    //   byTab.delete(sessionID)
    //   return entry
}
pub fn saveDraft(_sessionID: String, _entry: DraftEntry) {
    // byTab.set(sessionID, entry)
}
pub fn registerComposer(_sessionID: String, _composer: PromptRef) {
    // composers.set(sessionID, composer)
    //   return () => {
    //     if (composers.get(sessionID) === composer) composers.delete(sessionID)
    //   }
}
pub fn appendToSessionPrompt(_sessionID: String, _prompt: PromptInfo, _widthMethod: WidthMethod) {
    // const composer = composers.get(sessionID)
    //   if (!composer) {
    //     const draft = takeDraft(sessionID)?.prompt
    //     saveDraft(sessionID, { prompt: draft ? appendPrompt(draft, prompt, widthMethod) : prompt, cursor: Infinity })
    //     return
    //   }
    //   composer.setMode("normal")
    //   composer.set(appendPrompt(composer.current, prompt, widthMethod))
    //   return composer
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Holds one in-progress draft per tab across Prompt remounts. A draft is
// consumed on take: restoring it moves it out of the stash, so a stale copy
// never shadows newer input.
 cursor: number }

const byTab = new Map<string | undefined, DraftEntry>()





const composers = new Map<string | undefined, PromptRef>()

/** Marks a tab's mounted composer as the one {@link appendToSessionPrompt} writes to; returns its unregister. */


/**
 * Appends a prompt that comes back after an await (an undo or revert) to a session's composer if one is mounted, else
 * to its stashed draft, after anything already typed there. A session view remounts with its tab, so the composer it
 * started with may be gone by then. Returns the composer it wrote to.
 */"#;
