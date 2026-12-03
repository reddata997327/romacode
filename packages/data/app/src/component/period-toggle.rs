//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/component/period-toggle.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { For } from "solid-js"
//   import { useI18n } from "../context/i18n"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum Period {
    Weekly,
    Daily,
}
impl Period {
    pub fn as_str(&self) -> &'static str {
        match self {
            Period::Weekly => "weekly",
            Period::Daily => "daily",
        }
    }
}
pub const DEFAULT_PERIOD: &str = "daily";
pub fn PeriodToggle(_props: String /* { value: Period; onChange: (period: Period) => void; label: string } */) {
    // const i18n = useI18n()
    //   return (
    //     <div data-component="usage-filter" data-variant="range" role="group" aria-label={props.label}>
    //       <For each={["daily", "weekly"] as const}>
    //         {(period) => (
    //           <button
    //             type="button"
    //             data-active={props.value === period ? "true" : undefined}
    //             aria-pressed={props.value === period}
    //             onClick={() => props.onChange(period)}
    //           >
    //             {i18n.t(period === "weekly" ? "chart.period.weekly" : "chart.period.daily")}
    //           </button>
    //         )}
    //       </For>
    //     </div>
    //   )
}
