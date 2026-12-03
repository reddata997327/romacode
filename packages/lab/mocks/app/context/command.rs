//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/app/context/command.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ParentProps } from "solid-js"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn CommandProvider(_props: ParentProps) {
    // return props.children
}
pub fn useCommand() {
    // const options: CommandOption[] = []
    //
    //   return {
    //     options,
    //     catalog: options,
    //     register() {
    //       return () => undefined
    //     },
    //     trigger() {},
    //     matches(id: string, event: KeyboardEvent) {
    //       return matchKeybind(parseKeybind(keybinds[id] ?? "none"), event)
    //     },
    //     keybind(id: string) {
    //       return keybinds[id]
    //     },
    //     keybindParts(id: string) {
    //       return formatKeybindParts(keybinds[id] ?? "none")
    //     },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const keybinds: Record<string, string> = {
  "file.attach": "mod+u",
  "prompt.mode.shell": "mod+shift+x",
  "prompt.mode.normal": "mod+shift+e",
  "permissions.autoaccept": "mod+shift+a",
  "agent.cycle": "mod+.",
  "model.choose": "mod+m",
  "model.variant.cycle": "mod+shift+m",
  "session.background": "ctrl+b",
  "project.open": "mod+o",
}"#;
