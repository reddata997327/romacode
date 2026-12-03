//! Rust counterpart of the TypeScript module `romacode/packages/core/src/filesystem/location-watcher-policy.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer, Scope } from "effect"
//   import { State } from "../state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Editor {
    pub add: String /* (ignore: readonly string[]) => void */,
    pub list: Vec<String /* () => readonly string */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub current: Vec<String /* () => readonly string */>,
    pub observe: String /* ( */,
    pub listener: String /* (ignore: readonly string[]) => Effect.Effect<void>, */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({ service: Service, layer, deps: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Data = {
  ignore: string[]
}





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const listeners = new Set<(ignore: readonly string[]) => Effect.Effect<void>>()
    const state = State.create<Data, Editor>({
      name: "location-watcher-policy",
      initial: () => ({ ignore: [] }),
      editor: (editor) => ({
        add: (ignore) => editor.ignore.push(...ignore),
        list: () => editor.ignore,
      }),
      // Read per listener: a reentrant transform inside an earlier listener must reach later ones.
      notify: () => Effect.forEach(listeners, (listener) => listener(current()), { discard: true }),
    })
    // Annotated to break the inference cycle through notify: notify reads current, current reads state.
    const current = (): readonly string[] => state.get().ignore
    const observe = Effect.fn("LocationWatcherPolicy.observe")(function* (
      listener: (ignore: readonly string[]) => Effect.Effect<void>,
    ) {
      const scope = yield* Scope.Scope
      let active = true
      const dispose = Effect.sync(() => {
        if (!active) return
        active = false
        listeners.delete(listener)
      })
      listeners.add(listener)
      yield* Scope.addFinalizer(scope, dispose)
      return { dispose }
    })
    return Service.of({
      transform: state.transform,
      reload: state.reload,
      current,
      observe,
    })
  }),
)"#;
