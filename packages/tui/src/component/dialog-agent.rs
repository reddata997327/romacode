//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-agent.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMemo } from "solid-js"
//   import { useLocal } from "../context/local"
//   import { DialogSelect } from "../ui/dialog-select"
//   import { useDialog } from "../ui/dialog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn DialogAgent() {
    // const local = useLocal()
    //   const dialog = useDialog()
    //
    //   const options = createMemo(() =>
    //     local.agent.list().map((item) => {
    //       return {
    //         value: item.id,
    //         title: item.id,
    //         description: item.description,
    //       }
    //     }),
    //   )
    //
    //   return (
    //     <DialogSelect
    //       title="Select agent"
    //       searchInTitle
    //       titlePlaceholder="Search agents"
    //       current={local.agent.current()?.id}
    //       options={options()}
    //       onSelect={(option) => {
    //         local.agent.set(option.value)
    //         dialog.clear()
    //       }}
    //     />
    //   )
}
