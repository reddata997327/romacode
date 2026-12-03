//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/share/design.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal } from "solid-js"
//   import { createStore } from "solid-js/store"
//   import { defaultShareOptions, type ShareOptions } from "./card"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareControlsItem {
    pub key: String,
    pub label: String,
    pub options: String,
}

pub fn shareControls() -> Vec<ShareControlsItem> {
    vec![
        ShareControlsItem { key: "layout", label: "Layout", options: "[[\"headline\", \"Headline\"], [\"number\", \"Number\"], [\"chart\", \"Title\"]]" },
        ShareControlsItem { key: "size", label: "Size", options: "[[\"4:5\", \"4:5\"], [\"1:1\", \"1:1\"], [\"9:16\", \"9:16\"], [\"16:9\", \"16:9\"]]" },
        ShareControlsItem { key: "theme", label: "Theme", options: "[[\"dark\", \"Dark\"], [\"light\", \"Light\"], [\"leader\", \"Top\"]]" },
        ShareControlsItem { key: "background", label: "Background", options: "[[\"dots\", \"Dots\"], [\"band\", \"Band\"], [\"plain\", \"Plain\"]]" },
        ShareControlsItem { key: "logo", label: "Logo", options: "[[\"lockup\", \"DATA\"], [\"full\", \"ROMACODE DATA\"]]" },
        ShareControlsItem { key: "motion", label: "Motion", options: "[[\"highlight\", \"Highlight each\"], [\"build\", \"Build only\"]]" },
    ]
}
pub const designOnly: Vec<&str> = vec!["background", "logo", "motion"];
pub fn cycleShareOption(_key: String /* keyof ShareOptions */, _direction: String /* 1 | -1 */) {
    // const control = shareControls.find((item) => item.key === key)
    //   if (!control) return
    //   const values: readonly string[] = control.options.map((option) => option[0])
    //   const index = values.indexOf(shareOptions[key])
    //   setShareOption(key, values[(index + direction + values.length) % values.length] as ShareOptions[typeof key])
}
pub fn setShareOption(_key: K, _value: String /* ShareOptions[K] */) {
    // setShareOptions(key, value as never)
    //   if (import.meta.env.DEV) localStorage.setItem(optionsKey, JSON.stringify(shareOptions))
}
pub fn installShareDesign() {
    // if (localStorage.getItem(modeKey) === "1") setDesignModeState(true)
    //   const saved = readOptions(localStorage.getItem(optionsKey))
    //   if (saved) setShareOptions(saved)
    //   const key = (event: KeyboardEvent) => {
    //     if (event.key.toLowerCase() !== "d" || !event.ctrlKey || event.metaKey || event.altKey || event.repeat) return
    //     if ((event.target as HTMLElement).closest("input, textarea, select, [contenteditable]")) return
    //     event.preventDefault()
    //     setDesignModeState(!designMode())
    //     localStorage.setItem(modeKey, designMode() ? "1" : "0")
    //   }
    //   document.addEventListener("keydown", key)
    //   return () => document.removeEventListener("keydown", key)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The share card's options. Visitors set layout, size, style and motion in the share editor; Design mode, as on
// github.com/reddata997327/romacode (services/site design-mode.tsx), adds blue controls above the preview that cycle every option,
// including the ones visitors don't get (`designOnly`). Ctrl+D turns it on under `vite dev` only.



const modeKey = "romacode-data-design-mode"
const optionsKey = "romacode-data-share-options"

export const [designMode, setDesignModeState] = createSignal(false)
export const [shareOptions, setShareOptions] = createStore<ShareOptions>({ ...defaultShareOptions })



/** Sets one option. Under `vite dev` the choice is kept for the next visit, as Design mode's are. */


/** Development only: restores Design mode and its choices, and listens for Ctrl+D. Returns the cleanup. */


// localStorage can hold anything, including options an older build no longer has.
function readOptions(raw: string | null) {
  if (!raw) return undefined
  const parsed: unknown = (() => {
    try {
      return JSON.parse(raw)
    } catch {
      return undefined
    }
  })()
  if (!parsed || typeof parsed !== "object") return undefined
  return Object.fromEntries(
    shareControls.flatMap((control) => {
      const value = (parsed as Record<string, unknown>)[control.key]
      return control.options.some((option) => option[0] === value) ? [[control.key, value]] : []
    }),
  ) as Partial<ShareOptions>
}"#;
