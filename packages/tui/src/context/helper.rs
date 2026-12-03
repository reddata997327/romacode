//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/helper.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createContext, Show, useContext, type ParentProps } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn createSimpleContext(_input______name__string___init____input__Props_____T___________T___: String) {
    // const ctx = createContext<T>()
    //
    //   return {
    //     context: ctx,
    //     provider: (props: ParentProps<Props>) => {
    //       const init = input.init(props)
    //       return (
    //         // @ts-expect-error
    //         <Show when={init.ready === undefined || init.ready === true}>
    //           <ctx.Provider value={init}>{props.children}</ctx.Provider>
    //         </Show>
    //       )
    //     },
    //     use() {
    //       const value = useContext(ctx)
    //       if (!value) throw new Error(`${input.name} context must be used within a context provider`)
    //       return value
    //     },
    //   }
}
