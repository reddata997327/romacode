//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/signal.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createSignal, on, onCleanup, type Accessor } from "solid-js"
//   import { createAnimatable, tween } from "../ui/animation"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns [Accessor<T>, (value: T) => void]).
pub fn createDebouncedSignal(_value: T, _ms: f64) {
    // const [get, set] = createSignal(value)
    //   let timer: ReturnType<typeof setTimeout> | undefined
    //   const debounced = (next: T) => {
    //     if (timer) clearTimeout(timer)
    //     timer = setTimeout(() => {
    //       timer = undefined
    //       set(() => next)
    //     }, ms)
    //   }
    //   onCleanup(() => {
    //     if (timer) clearTimeout(timer)
    //   })
    //   return [get, debounced]
}
pub fn createFadeIn(_show: String /* Accessor<boolean> */, _enabled: String /* Accessor<boolean> */) {
    // const alpha = createAnimatable(
    //     { value: show() ? 1 : 0 },
    //     {
    //       enabled,
    //       transition: tween({ duration: 0.16 }),
    //     },
    //   )
    //   let revealed = show()
    //
    //   createEffect(
    //     on([show, enabled], ([visible, animate]) => {
    //       if (!visible) {
    //         alpha.jump({ value: 0 })
    //         return
    //       }
    //
    //       if (!animate || revealed) {
    //         revealed = true
    //         alpha.jump({ value: 1 })
    //         return
    //       }
    //
    //       revealed = true
    //       alpha.animate({ value: 1 })
    //     }),
    //   )
    //
    //   return () => alpha.value().value
}
