//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/chart-tooltip.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, onCleanup } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn dismissChartTooltipOnExit(_input______chart________HTMLElement___undefined___open________boolean___dismiss________void__: String) {
    // createEffect(() => {
    //     const chart = input.chart()
    //     if (!chart || !input.open()) return
    //     const dismissOutsidePointer = (event: PointerEvent) => {
    //       if (event.target instanceof Node && chart.contains(event.target)) return
    //       input.dismiss()
    //     }
    //     const observer = new IntersectionObserver((entries) => {
    //       if (entries.some((entry) => !entry.isIntersecting)) input.dismiss()
    //     })
    //     document.addEventListener("pointerdown", dismissOutsidePointer, true)
    //     observer.observe(chart)
    //     onCleanup(() => {
    //       document.removeEventListener("pointerdown", dismissOutsidePointer, true)
    //       observer.disconnect()
    //     })
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * While a chart tooltip is open, close it when a pointer goes down outside the chart or the chart scrolls fully
 * out of view. Chart pointerleave handlers ignore touch so a tap keeps its tooltip, and on narrow screens the
 * tooltip is a fixed bottom sheet, so without this a tapped tooltip stays pinned over the rest of the page.
 */"#;
