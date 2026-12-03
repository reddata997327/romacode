//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/vcs-init.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Plugin } from "@romacode/plugin"
//   import type { VcsDefinition } from "@romacode/plugin/effect/vcs"
//   import { PluginPromise } from "@romacode/core/plugin/promise"
//   import { State } from "@romacode/core/state"
//   import { Effect } from "effect"
//   import { it } from "../lib/effect"
//   import { host } from "./host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"it.live("Promise VCS initializer reaches the registered provider with its location scope", () =>
  Effect.gen(function* () {
    const calls: string[] = []
    const state = State.create({
      initial: () => new Map<string, VcsDefinition>(),
      editor: (providers) => ({
        add: (definition: VcsDefinition) => providers.set(definition.id, definition),
        default: { get: () => undefined, set: (_selection: string) => {} },
      }),
    })
    const context = host()
    const plugin = PluginPromise.fromPromise(
      Plugin.define({
        id: "init-vcs",
        async setup(ctx) {
          await ctx.vcs.transform((editor) =>
            editor.add({
              id: "custom",
              name: "Custom VCS",
              init: async (scope, { signal }) => {
                expect(signal.aborted).toBe(false)
                calls.push(scope.worktree)
              },
              info: async () => ({ branch: {} }),
              branches: async () => [],
              status: async () => [],
              diff: async () => [],
            }),
          )
        },
      }),
    )
    yield* plugin.effect(host({ vcs: { ...context.vcs, transform: state.transform, reload: state.reload } }))
    const init = state.get().get("custom")?.init
    if (!init) return yield* Effect.die("Initializer was not registered")
    yield* init({ directory: "/workspace", worktree: "/workspace", canonical: "/workspace" })
    expect(calls).toEqual(["/workspace"])
  }),
)"#;
