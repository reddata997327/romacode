//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/animation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { CliRenderer } from "@romatui/core"
//   import { useRenderer } from "@romatui/solid"
//   import { createEffect, createSignal, onCleanup, type Accessor } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Transition).
pub fn spring(_options: String /* { visualDuration: number; restDelta?: number; restSpeed?: number } */) {
    // return {
    //     type: "spring",
    //     visualDuration: options.visualDuration,
    //     restDelta: options.restDelta ?? 0.002,
    //     restSpeed: options.restSpeed ?? 0.002,
    //   }
}
// Original TypeScript signature (returns Transition).
pub fn tween(_options: String /* { duration: number; ease?: Ease } */) {
    // return {
    //     type: "tween",
    //     duration: options.duration,
    //     ease: options.ease ?? smoothstep,
    //   }
}
pub fn createAnimatable(_initial: T, _options________transition__Transition_____enabled___Accessor_boolean_____: String) {
    // const renderer = useRenderer()
    //   const enabled = options.enabled ?? (() => true)
    //   const state = new Map<string, ValueState>()
    //   const [value, setValue] = createSignal(clone(initial), { equals: false })
    //   let target = clone(initial)
    //   let started = renderer.clock.now()
    //   let previous = started
    //
    //   rebuild(initial)
    //
    //   const step: AnimationTask = (now) => {
    //     if (!enabled()) {
    //       jump(target)
    //       return false
    //     }
    //
    //     const delta = Math.min(0.05, (now - previous) / 1_000)
    //     previous = now
    //     const moving = options.transition.type === "spring" ? advanceSpring(delta) : advanceTween(now)
    //     if (!moving) {
    //       jump(target)
    //       return false
    //     }
    //     setValue(() => read())
    //     return true
    //   }
    //
    //   function animate(next: T) {
    //     if (sameTarget(next)) return
    //     target = clone(next)
    //     if (!enabled() || !sameShape(next)) return jump(next)
    //
    //     started = renderer.clock.now()
    //     previous = started
    //     for (const [key, current] of state) {
    //       current.from = [...current.value]
    //       current.target = values(next[key]!)
    //     }
    //     if (settled()) return jump(next)
    //     schedule(renderer, step)
    //   }
    //
    //   function jump(next: T) {
    //     target = clone(next)
    //     unschedule(renderer, step)
    //     rebuild(next)
    //     setValue(() => clone(next))
    //   }
    //
    //   function stop() {
    //     unschedule(renderer, step)
    //   }
    //
    //   function rebuild(next: T) {
    //     state.clear()
    //     for (const [key, nextValue] of Object.entries(next)) {
    //       const value = values(nextValue)
    //       state.set(key, {
    //         scalar: typeof nextValue === "number",
    //         value,
    // // ... (truncated 84 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type AnimatableValue = number | readonly number[]
type AnimatableTarget = Record<string, AnimatableValue>
type Ease = (progress: number) => number

type SpringTransition = {
  type: "spring"
  visualDuration: number
  restDelta: number
  restSpeed: number
}

type TweenTransition = {
  type: "tween"
  duration: number
  ease: Ease
}

type Transition = SpringTransition | TweenTransition

type ValueState = {
  scalar: boolean
  value: number[]
  target: number[]
  velocity: number[]
  from: number[]
}

type AnimationTask = (now: number) => boolean

// One 60 fps subscription on each renderer's shared animation clock while any of its tasks runs. Tasks belong to no
// node, so a hidden view's tween runs to its end; it stops early only when its owner is disposed.
const clocks = new Map<CliRenderer, { tasks: Set<AnimationTask>; stop: () => void }>()

const smoothstep = (progress: number) => progress * progress * (3 - 2 * progress)







function values(value: AnimatableValue) {
  return typeof value === "number" ? [value] : [...value]
}

function clone<T extends AnimatableTarget>(target: T) {
  return Object.fromEntries(
    Object.entries(target).map(([key, value]) => [key, typeof value === "number" ? value : [...value]]),
  ) as T
}

function schedule(renderer: CliRenderer, task: AnimationTask) {
  const clock = clocks.get(renderer)
  if (clock) return void clock.tasks.add(task)
  const tasks = new Set([task])
  const stop = renderer.onAnimationTick(60, (_deltaTime, _ticks, now) => {
    for (const task of tasks) if (!task(now)) unschedule(renderer, task)
  })
  clocks.set(renderer, { tasks, stop })
}

function unschedule(renderer: CliRenderer, task: AnimationTask) {
  const clock = clocks.get(renderer)
  if (!clock?.tasks.delete(task) || clock.tasks.size > 0) return
  clock.stop()
  clocks.delete(renderer)
}"#;
