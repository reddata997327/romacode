//! Rust counterpart of the TypeScript module `romacode/packages/core/src/worktree/strategies.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Layer } from "effect"
//   import path from "path"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Global } from "@romacode/util/global"
//   import { Worktree } from "@romacode/schema/worktree"
//   import { AbsolutePath } from "../schema.js"
//   import { Git } from "../git.js"
//   import { Location } from "../location.js"
//   import { State } from "../state.js"
//   import { WorktreeGit } from "./git.js"
//   import { FSUtil } from "@romacode/util/fs-util"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strategy {
    pub id: String /* Worktree.StrategyID */,
    pub create: String /* (input: { */,
    pub sourceDirectory: AbsolutePath,
    pub directory: AbsolutePath,
    pub branch: Option<String>,
    pub list: String /* (directory: AbsolutePath) => Effect.Effect<readonly Worktree.ListEntry[], unknown> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Editor {
    pub add: String /* (strategy: Strategy) => void */,
    pub configure: String /* (settings: { readonly directory: AbsolutePath }) => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub directory: AbsolutePath,
    pub get: String /* () => { */,
    pub strategies: String /* ReadonlyMap<Worktree.StrategyID, Strategy> */,
    pub selected: String /* Worktree.StrategyID */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [Location.node, Global.node, Git.node, FSUtil.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const location = yield* Location.Service
    const global = yield* Global.Service
    const git = yield* WorktreeGit.make
    const state = State.create({
      name: "worktree",
      initial: () => ({
        directory: AbsolutePath.make(path.join(global.data, "worktree", location.project.id.slice(0, 6))),
        strategies: new Map<Worktree.StrategyID, Strategy>([[git.id, git]]),
        selected: git.id,
      }),
      editor: (value): Editor => ({
        configure: (settings) => {
          value.directory = settings.directory
        },
        add: (strategy) => {
          value.strategies.delete(strategy.id)
          value.strategies.set(strategy.id, strategy)
          value.selected = strategy.id
        },
      }),
    })
    return Service.of({ ...state, directory: location.directory })
  }),
)"#;
