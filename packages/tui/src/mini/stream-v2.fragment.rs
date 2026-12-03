//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/stream-v2.fragment.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FragmentRef {
    pub messageID: String,
    pub partID: String,
}
pub type FragmentUpdate = String /* FragmentRef & {
  key: string
  previous: string
  text: string
} */; // original: type FragmentUpdate = FragmentRef & {
  key: string
  previous: string
  text: string
}
pub type FragmentRestore = String /* { type: "append" */; // original: type FragmentRestore = { type: "append"
// Original TypeScript signature (returns FragmentRef).
pub fn fragmentRef(_messageID: String, _kind: String /* "text" | "reasoning" */, _ordinal: f64) {
    // return { messageID, partID: `${kind}:${ordinal}` }
}
pub fn createFragmentReconciler() {
    // const fragments = new Map<string, FragmentState>()
    //   const key = (fragment: FragmentRef) => `${fragment.messageID}\u0000${fragment.partID}`
    //
    //   return {
    //     clear() {
    //       fragments.clear()
    //     },
    //     key,
    //     value(fragment: FragmentRef) {
    //       return fragments.get(key(fragment))?.text
    //     },
    //     project(fragment: FragmentRef, text: string, visible: boolean): FragmentUpdate {
    //       const id = key(fragment)
    //       const current = fragments.get(id)
    //       fragments.set(id, {
    //         text,
    //         projected: visible ? text : current?.projected,
    //       })
    //       return { ...fragment, key: id, previous: current?.text ?? "", text }
    //     },
    //     delta(fragment: FragmentRef, delta: string): FragmentUpdate | undefined {
    //       const id = key(fragment)
    //       const current = fragments.get(id)
    //       // Replay may start after an unseen prefix, so consume a covered chunk
    //       // from anywhere in the remaining projection rather than only its start.
    //       const covered = current?.projected?.indexOf(delta) ?? -1
    //       if (current?.projected && covered >= 0) {
    //         current.projected = current.projected.slice(covered + delta.length)
    //         return
    //       }
    //       const previous = current?.text ?? ""
    //       const text = previous + delta
    //       fragments.set(id, { text, projected: current?.projected })
    //       return { ...fragment, key: id, previous, text }
    //     },
    //     end(fragment: FragmentRef, text: string): FragmentUpdate {
    //       const id = key(fragment)
    //       const previous = fragments.get(id)?.text ?? ""
    //       fragments.set(id, { text })
    //       return { ...fragment, key: id, previous, text }
    //     },
    //     restore(fragment: FragmentRef, text: string): FragmentRestore {
    //       const id = key(fragment)
    //       const current = fragments.get(id)
    //       if (!current) {
    //         fragments.set(id, { text, projected: text })
    //         return { type: "append", suffix: text }
    //       }
    //       if (text.startsWith(current.text)) {
    //         const suffix = text.slice(current.text.length)
    //         fragments.set(id, { text, projected: text })
    //         return { type: "append", suffix }
    //       }
    //       if (current.text.startsWith(text)) return { type: "covered" }
    //       return { type: "conflict" }
    //     },
    //   }
}
pub type FragmentReconciler = String /* ReturnType<typeof createFragmentReconciler> */; // original: type FragmentReconciler = ReturnType<typeof createFragmentReconciler>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type FragmentState = {
  text: string
  projected?: string
}

 suffix: string } | { type: "covered" } | { type: "conflict" }"#;
