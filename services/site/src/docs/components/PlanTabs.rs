//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/components/PlanTabs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { For, type JSX } from "solid-js"
//   import { SlotScope } from "./Slot"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn PlanTabs(_props: String /* { id: string; label: string; syncKey: string; children?: JSX.Element } */) {
    // return (
    //     <div data-component="plan-tabs" data-plan-tabs data-sync-key={props.syncKey}>
    //       <div role="tablist" aria-label={props.label}>
    //         <For each={plans}>
    //           {(plan, index) => (
    //             <button
    //               type="button"
    //               role="tab"
    //               id={`${props.id}-tab-${plan.id}`}
    //               aria-controls={`${props.id}-panel-${plan.id}`}
    //               aria-selected={index() === 0 ? "true" : "false"}
    //               tabindex={index() === 0 ? 0 : -1}
    //               data-plan-tab={plan.id}
    //               data-funnel={`plan-tab:${plan.id}`}
    //             >
    //               {plan.label}
    //             </button>
    //           )}
    //         </For>
    //       </div>
    //       <For each={plans}>
    //         {(plan, index) => (
    //           <div
    //             role="tabpanel"
    //             id={`${props.id}-panel-${plan.id}`}
    //             aria-labelledby={`${props.id}-tab-${plan.id}`}
    //             hidden={index() !== 0}
    //             data-plan-panel={plan.id}
    //           >
    //             <SlotScope name={plan.id}>{props.children}</SlotScope>
    //           </div>
    //         )}
    //       </For>
    //     </div>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const plans = [
  { id: "go", label: "Go" },
  { id: "go-plus", label: "Go Plus" },
  { id: "go-teams", label: "Go Teams" },
] as const

// One panel per plan, from the `slot="go"`, `slot="go-plus"` and `slot="go-teams"` children. The tabs
// switch, and stay in step across every PlanTabs with the same syncKey, through client.ts."#;
