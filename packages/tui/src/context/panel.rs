//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/panel.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PanelPresentation } from "@romacode/plugin/tui/context"
//   import { batch, createContext, createMemo, createSignal, useContext, type ParentProps } from "solid-js"
//   import { SESSION_PANEL_SPLIT_MIN_WIDTH } from "../ui/layout"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelTarget {
    pub plugin: String,
    pub name: String,
    pub sessionID: String,
}
pub fn createPanelState() {
    // const [current, setCurrent] = createSignal<PanelTarget>()
    //   const [requested, setRequested] = createSignal<PanelPresentation>("panel")
    //   const [width, setWidth] = createSignal(0)
    //   const canSplit = () => width() >= SESSION_PANEL_SPLIT_MIN_WIDTH
    //   const presentation = createMemo(() => (canSplit() ? requested() : "fullscreen"))
    //   return {
    //     current,
    //     width,
    //     canSplit,
    //     presentation,
    //     setWidth,
    //     open(target: PanelTarget, presentation: PanelPresentation = "panel") {
    //       batch(() => {
    //         setRequested(presentation)
    //         setCurrent((current) =>
    //           current?.plugin === target.plugin && current.name === target.name && current.sessionID === target.sessionID
    //             ? current
    //             : target,
    //         )
    //       })
    //     },
    //     close: () => setCurrent(),
    //     release(plugin: string) {
    //       if (current()?.plugin !== plugin) return
    //       setCurrent()
    //     },
    //     toggleFullscreen() {
    //       if (!canSplit()) return
    //       setRequested((current) => (current === "panel" ? "fullscreen" : "panel"))
    //     },
    //   }
}
pub fn PanelProvider(_props: ParentProps) {
    // return <Context.Provider value={createPanelState()}>{props.children}</Context.Provider>
}
pub fn usePanel() {
    // const value = useContext(Context)
    //   if (!value) throw new Error("usePanel must be used within a PanelProvider")
    //   return value
}
pub fn useOptionalPanel() {
    // return useContext(Context)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Context = createContext<ReturnType<typeof createPanelState>>()"#;
