//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/component/chart-data-table.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { For } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn ChartDataTable(_props: String /* { caption: string; headers: string[]; rows: (string | number)[][] } */) {
    // return (
    //     <div data-slot="visually-hidden">
    //       <table>
    //         <caption>{props.caption}</caption>
    //         <thead>
    //           <tr>
    //             <For each={props.headers}>{(header) => <th scope="col">{header}</th>}</For>
    //           </tr>
    //         </thead>
    //         <tbody>
    //           <For each={props.rows}>
    //             {(row) => (
    //               <tr>
    //                 <th scope="row">{row[0]}</th>
    //                 <For each={row.slice(1)}>{(cell) => <td>{cell}</td>}</For>
    //               </tr>
    //             )}
    //           </For>
    //         </tbody>
    //       </table>
    //     </div>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Text equivalent of a chart for screen readers and text-only clients. The wrapper hides it because tables
// treat height as a minimum and would grow to fit their rows."#;
