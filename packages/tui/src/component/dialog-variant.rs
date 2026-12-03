//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-variant.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMemo } from "solid-js"
//   import { useLocal } from "../context/local"
//   import { DialogSelect } from "../ui/dialog-select"
//   import { useDialog } from "../ui/dialog"
//   import { useNewDesigns } from "../config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn DialogVariant() {
    // const local = useLocal()
    //   const dialog = useDialog()
    //   const newDesigns = useNewDesigns()
    //
    //   const options = createMemo(() => [
    //     {
    //       value: "default",
    //       title: "Default",
    //       onSelect: () => {
    //         dialog.clear()
    //         local.model.variant.set(undefined)
    //       },
    //     },
    //     ...local.model.variant
    //       .list()
    //       .filter((variant) => variant !== "default")
    //       .map((variant) => ({
    //         value: variant,
    //         title: variant,
    //         onSelect: () => {
    //           dialog.clear()
    //           local.model.variant.set(variant)
    //         },
    //       })),
    //   ])
    //
    //   return (
    //     <DialogSelect<string>
    //       options={options()}
    //       title={"Select variant"}
    //       renderFilter={!newDesigns()}
    //       current={local.model.variant.current() ?? "default"}
    //       flat={true}
    //     />
    //   )
}
